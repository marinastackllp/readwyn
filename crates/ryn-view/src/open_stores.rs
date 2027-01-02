use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use parking_lot::{Condvar, Mutex, MutexGuard};
use ryn_api::health::{Check, DetailField, FieldPick, FixChange, FixField};
use ryn_api::server::ChosenServer;
use ryn_api::{ApiError, ApiResult, Backend, BookId, HighlightChange, LibraryId, Script};

use crate::book::BookField;
use crate::book::state::BookTarget;
use crate::edit::writes::{DetailWrites, Writing, Written};
use crate::import::quit::STORES_WAIT;

type Work = Box<dyn FnOnce(&dyn Backend) + Send>;

#[derive(Debug, Clone, PartialEq)]
enum Thing {
    Field(BookField),
    Highlight(String),
    HighlightColour(String),
    HighlightNote(String),
    Mark,
    Cover,
    Found(DetailField),
    Fix(FixField),
    Voice,
    NotDuplicates,
    Finding(Check),
    WholeBook,
    EachShelf,
    Word(String),
    HealthFields,
    DeviceName(String),
    DeviceOptions(Option<String>),
    Service(String),
    Fonts,
    ListenSpeed,
    Audiobook,
    LibraryNames,
    Language,
    ScriptFont(Script),
    Speech,
    Materials,
    FolderAccess,
    Server,
}

impl Thing {
    fn is_part_of(&self, other: &Thing) -> bool {
        match (self, other) {
            (Thing::Mark, Thing::Mark) => false,
            (Thing::HighlightColour(id) | Thing::HighlightNote(id), Thing::Highlight(other)) => {
                id == other
            }
            (_, Thing::WholeBook)
            | (Thing::Found(DetailField::Cover), Thing::Cover)
            | (Thing::Field(BookField::Shelf(_)), Thing::EachShelf) => true,
            _ => self == other,
        }
    }

    fn is_in_edit_details(&self) -> bool {
        match self {
            Thing::Cover | Thing::Found(_) | Thing::Fix(_) | Thing::Voice | Thing::WholeBook => {
                true
            }
            Thing::Field(_)
            | Thing::Highlight(_)
            | Thing::HighlightColour(_)
            | Thing::HighlightNote(_)
            | Thing::Mark
            | Thing::NotDuplicates
            | Thing::Finding(_)
            | Thing::EachShelf
            | Thing::Word(_)
            | Thing::HealthFields
            | Thing::DeviceName(_)
            | Thing::DeviceOptions(_)
            | Thing::Service(_)
            | Thing::Fonts
            | Thing::ListenSpeed
            | Thing::Audiobook
            | Thing::LibraryNames
            | Thing::Language
            | Thing::ScriptFont(_)
            | Thing::Speech
            | Thing::Materials
            | Thing::FolderAccess
            | Thing::Server => false,
        }
    }

    /// It stays on this computer, whatever server has the libraries.
    fn is_of_this_computer(&self) -> bool {
        match self {
            Thing::DeviceOptions(_)
            | Thing::Fonts
            | Thing::ListenSpeed
            | Thing::Audiobook
            | Thing::Language
            | Thing::ScriptFont(_)
            | Thing::Speech
            | Thing::Materials
            | Thing::FolderAccess
            | Thing::Server => true,
            Thing::Field(_)
            | Thing::Highlight(_)
            | Thing::HighlightColour(_)
            | Thing::HighlightNote(_)
            | Thing::Mark
            | Thing::Cover
            | Thing::Found(_)
            | Thing::Fix(_)
            | Thing::Voice
            | Thing::NotDuplicates
            | Thing::Finding(_)
            | Thing::WholeBook
            | Thing::EachShelf
            | Thing::Word(_)
            | Thing::HealthFields
            | Thing::DeviceName(_)
            | Thing::Service(_)
            | Thing::LibraryNames => false,
        }
    }

    fn touches(&self, other: &Thing) -> bool {
        self.is_part_of(other) || other.is_part_of(self)
    }

    fn is_written_by(&self, newer: &Thing) -> bool {
        let is_one_value = !matches!(
            newer,
            Thing::WholeBook
                | Thing::EachShelf
                | Thing::Fonts
                | Thing::LibraryNames
                | Thing::Speech
                | Thing::FolderAccess
                | Thing::Server
        );
        is_one_value && self.is_part_of(newer)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Touched {
    library: Option<LibraryId>,
    of_books: HashMap<BookId, Vec<Thing>>,
    of_all: Vec<Thing>,
}

impl Touched {
    fn of_books(library: &LibraryId, things: impl IntoIterator<Item = (BookId, Thing)>) -> Self {
        let mut of_books: HashMap<BookId, Vec<Thing>> = HashMap::new();
        for (book, thing) in things {
            of_books.entry(book).or_default().push(thing);
        }
        Touched {
            library: Some(library.clone()),
            of_books,
            of_all: Vec::new(),
        }
    }

    fn of_app(of_all: Vec<Thing>) -> Self {
        Touched {
            of_all,
            ..Touched::default()
        }
    }

    pub fn fields(
        library: &LibraryId,
        books: impl IntoIterator<Item = BookId>,
        fields: Vec<BookField>,
    ) -> Self {
        let of_book = |book| {
            let fields = fields.iter().cloned().map(Thing::Field);
            fields.map(move |field| (book, field)).collect::<Vec<_>>()
        };
        Self::of_books(library, books.into_iter().flat_map(of_book))
    }

    pub fn highlight(of: &BookTarget, id: &str) -> Self {
        Self::of_books(&of.library, [(of.book, Thing::Highlight(id.into()))])
    }

    pub fn highlight_edit(of: &BookTarget, id: &str, change: &HighlightChange) -> Self {
        let colour = change.color.map(|_| Thing::HighlightColour(id.into()));
        let note = change.note.as_ref();
        let note = note.map(|_| Thing::HighlightNote(id.into()));
        let things = colour.into_iter().chain(note);
        Self::of_books(&of.library, things.map(|thing| (of.book, thing)))
    }

    /// A new highlight or a bookmark.
    pub fn mark(library: &LibraryId, book: BookId) -> Self {
        Self::of_books(library, [(book, Thing::Mark)])
    }

    pub fn covers(library: &LibraryId, books: &[BookId]) -> Self {
        Self::of_books(library, books.iter().map(|book| (*book, Thing::Cover)))
    }

    pub fn found_details(library: &LibraryId, picks: &[FieldPick]) -> Self {
        let picks = picks.iter();
        Self::of_books(
            library,
            picks.map(|pick| (pick.book, Thing::Found(pick.field))),
        )
    }

    pub fn fixes(library: &LibraryId, changes: &[FixChange]) -> Self {
        let changes = changes.iter();
        Self::of_books(
            library,
            changes.map(|fix| (fix.book, Thing::Fix(fix.field))),
        )
    }

    pub fn voice(library: &LibraryId, book: BookId) -> Self {
        Self::of_books(library, [(book, Thing::Voice)])
    }

    pub fn not_duplicates(library: &LibraryId, books: &[BookId]) -> Self {
        let books = books.iter();
        Self::of_books(library, books.map(|book| (*book, Thing::NotDuplicates)))
    }

    pub fn finding(library: &LibraryId, book: BookId, check: Check) -> Self {
        Self::of_books(library, [(book, Thing::Finding(check))])
    }

    pub fn whole_books(library: &LibraryId, books: impl IntoIterator<Item = BookId>) -> Self {
        let books = books.into_iter();
        Self::of_books(library, books.map(|book| (book, Thing::WholeBook)))
    }

    pub fn each_shelf(library: &LibraryId) -> Self {
        Touched {
            library: Some(library.clone()),
            ..Self::of_app(vec![Thing::EachShelf])
        }
    }

    pub fn words(terms: &[String]) -> Self {
        let keys = terms.iter().map(|term| ryn_api::word_key(term));
        Self::of_app(keys.map(Thing::Word).collect())
    }

    pub fn health_fields() -> Self {
        Self::of_app(vec![Thing::HealthFields])
    }

    pub fn device_name(key: &str) -> Self {
        Self::of_app(vec![Thing::DeviceName(key.into())])
    }

    pub fn device_options(key: Option<&str>) -> Self {
        Self::of_app(vec![Thing::DeviceOptions(key.map(str::to_owned))])
    }

    pub fn service(id: &str) -> Self {
        Self::of_app(vec![Thing::Service(id.into())])
    }

    pub fn fonts() -> Self {
        Self::of_app(vec![Thing::Fonts])
    }

    pub fn listen_speed() -> Self {
        Self::of_app(vec![Thing::ListenSpeed])
    }

    pub fn audiobook(library: &LibraryId, book: BookId) -> Self {
        Self::of_books(library, [(book, Thing::Audiobook)])
    }

    pub fn forgotten_device(key: &str) -> Self {
        let options = Thing::DeviceOptions(Some(key.into()));
        Self::of_app(vec![Thing::DeviceName(key.into()), options])
    }

    /// Also a new library and a deleted one: no two libraries have the same name.
    pub fn library_names() -> Self {
        Self::of_app(vec![Thing::LibraryNames])
    }

    pub fn language() -> Self {
        Self::of_app(vec![Thing::Language])
    }

    pub fn script_font(script: Script) -> Self {
        Self::of_app(vec![Thing::ScriptFont(script)])
    }

    /// The languages of the voices, and the voice of each one.
    pub fn speech() -> Self {
        Self::of_app(vec![Thing::Speech])
    }

    pub fn materials() -> Self {
        Self::of_app(vec![Thing::Materials])
    }

    pub fn folder_access() -> Self {
        Self::of_app(vec![Thing::FolderAccess])
    }

    pub fn server() -> Self {
        Self::of_app(vec![Thing::Server])
    }

    fn things(&self) -> impl Iterator<Item = (Option<BookId>, &Thing)> {
        let of_books = self.of_books.iter();
        let of_books = of_books.flat_map(|(book, all)| all.iter().map(|one| (Some(*book), one)));
        of_books.chain(self.of_all.iter().map(|one| (None, one)))
    }

    fn has(&self, book: Option<BookId>, is_it: impl Fn(&Thing) -> bool) -> bool {
        let of_book = |book| {
            self.of_books
                .get(&book)
                .is_some_and(|all| all.iter().any(&is_it))
        };
        let of_books = match book {
            Some(book) => of_book(book),
            None => self.of_books.values().flatten().any(&is_it),
        };
        of_books || self.of_all.iter().any(is_it)
    }

    fn touches(&self, other: &Self, counts: impl Fn(&Thing) -> bool) -> bool {
        let (few, many) = if self.of_books.len() < other.of_books.len() {
            (self, other)
        } else {
            (other, self)
        };
        let is_in_many = |(book, thing): (_, &Thing)| {
            many.has(book, |one| {
                one.touches(thing) && (counts(one) || counts(thing))
            })
        };
        self.library == other.library && few.things().any(is_in_many)
    }

    fn writes_all_of(&self, older: &Self, counts: impl Fn(&Thing) -> bool) -> bool {
        let is_written = |(book, thing): (_, &Thing)| {
            counts(thing) && self.has(book, |newer| thing.is_written_by(newer))
        };
        self.library == older.library && older.things().all(is_written)
    }

    fn writes_details(&self) -> Written {
        let books = self.of_books.iter();
        let books = books.filter(|(_, things)| things.iter().any(Thing::is_in_edit_details));
        Written::Books(books.map(|(book, _)| *book).collect())
    }

    fn is_of_fields(&self) -> bool {
        let mut things = self.things().peekable();
        things.peek().is_some() && things.all(|(_, thing)| matches!(thing, Thing::Field(_)))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum AtEnd {
    InTurn,
    Beside {
        has_limit: bool,
    },
    Last,
    /// In turn with the other choices of a server.
    Switch,
}

enum State {
    Waits(Work),
    Runs {
        since: Instant,
        patience: Duration,
        late: Duration,
    },
}

struct Open {
    id: u64,
    touched: Touched,
    waits_for: Vec<Older>,
    at_end: AtEnd,
    state: State,
    asked_at: Option<Instant>,
    /// The end of the app does not wait for it.
    is_let_go: bool,
    /// Its time in the quit of now is over. A store that begins after that gets its own time.
    is_passed: bool,
    is_begun_by_quit: bool,
    /// Where its calls go. `None`: no run asked for it yet, and no switch passed it.
    server: Option<Arc<dyn ChosenServer>>,
    /// The store can wait for an older one before its call marks the write.
    _writing: Writing,
}

impl Open {
    fn waits(&self) -> bool {
        matches!(self.state, State::Waits(_))
    }

    fn is_out(&self) -> bool {
        self.is_let_go || (self.is_passed && !self.waits())
    }

    /// `None`: not known yet.
    fn has_server_of(&self, other: &Open) -> Option<bool> {
        match (&self.server, &other.server) {
            // The backend has only one server.
            (None, None) => Some(true),
            (Some(one), Some(other)) => Some(one.computer()? == other.computer()?),
            _ => None,
        }
    }

    fn has_limit(&self) -> bool {
        matches!(
            self.at_end,
            AtEnd::InTurn | AtEnd::Beside { has_limit: true } | AtEnd::Switch
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
enum RunBy {
    Call,
    End,
}

#[derive(Clone, Copy, PartialEq)]
enum Hold {
    UntilItEnds,
    UntilItHangs,
}

struct Older {
    id: u64,
    hold: Hold,
    is_written_again: bool,
    /// Two computers can have a copy of one library. If the two changes go to different computers,
    /// only the things that stay on this one count.
    holds_here: bool,
    is_written_here: bool,
}

struct List {
    open: Vec<Open>,
    last_id: u64,
    limit: Duration,
    /// `None`: the app does not end, and no quit waits.
    last_end: Option<Instant>,
    /// The user does not want to wait: the end of the app then has this limit for all stores.
    ends_within: Option<Duration>,
    /// The start of the end of the app. An end of a store does not move it.
    end_began: Option<Instant>,
    /// A quit that waits looks again after each start, end, and drop of a store.
    on_change: Option<Box<dyn Fn() + Send>>,
    /// The switches that began and that no window shows yet.
    switches: usize,
    /// The server that the windows still show during a switch: a new change is for it.
    left: Option<Arc<dyn ChosenServer>>,
    detail_writes: DetailWrites,
}

struct Begun {
    id: u64,
    work: Work,
    server: Option<Arc<dyn ChosenServer>>,
}

impl List {
    fn push(&mut self, touched: Touched, at_end: AtEnd, work: Work) -> u64 {
        let is_of_fields = touched.is_of_fields();
        let writing = self.detail_writes.begin(touched.writes_details());
        let older = self
            .open
            .iter()
            .filter(|older| touched.touches(&older.touched, |_| true));
        let older = older.map(|older| Older {
            id: older.id,
            hold: if is_of_fields && older.touched.is_of_fields() {
                Hold::UntilItEnds
            } else {
                Hold::UntilItHangs
            },
            is_written_again: touched.writes_all_of(&older.touched, |_| true),
            holds_here: touched.touches(&older.touched, Thing::is_of_this_computer),
            is_written_here: touched.writes_all_of(&older.touched, Thing::is_of_this_computer),
        });
        let waits_for = older.collect();
        self.open.push(Open {
            id: self.last_id,
            touched,
            waits_for,
            at_end,
            state: State::Waits(work),
            asked_at: None,
            is_let_go: false,
            is_passed: false,
            is_begun_by_quit: false,
            server: self.left.clone(),
            _writing: writing,
        });
        self.last_id += 1;
        self.last_id - 1
    }

    fn position(&self, id: u64) -> Option<usize> {
        self.open.iter().position(|open| open.id == id)
    }

    fn hold(older: &Open, newer: &Open, by: RunBy) -> Option<Hold> {
        let in_turn = matches!(newer.at_end, AtEnd::InTurn | AtEnd::Switch);
        let in_turn = in_turn && older.at_end == newer.at_end;
        let hold = newer.waits_for.iter().find(|one| one.id == older.id);
        let hold = hold.filter(|one| one.holds_here || newer.has_server_of(older) != Some(false));
        let in_turn = (by == RunBy::End && in_turn).then_some(Hold::UntilItHangs);
        hold.map(|older| older.hold).or(in_turn)
    }

    /// The time when each store hangs, if it is still open then. `None`: it begins before that.
    fn hang_at(&self) -> Vec<Option<Instant>> {
        let mut hang: Vec<Option<Instant>> = Vec::new();
        for newer in &self.open {
            hang.push(match newer.state {
                State::Runs {
                    since, patience, ..
                } => Some(since + patience),
                State::Waits(_) => {
                    let older = self.open.iter().zip(&hang);
                    let holds = older.filter(|(older, _)| {
                        Self::hold(older, newer, RunBy::End) == Some(Hold::UntilItEnds)
                    });
                    holds.filter_map(|(_, hangs)| *hangs).min()
                }
            });
        }
        hang
    }

    /// `None`: another store must end first.
    fn starts_at(&self, at: usize, by: RunBy, now: Instant) -> Option<Instant> {
        let newer = &self.open[at];
        let mut starts = now;
        if newer.at_end == AtEnd::Last {
            // A removal makes an older change of the same books fail.
            let holds = |open: &Open| !open.has_limit() && open.touched.is_of_fields();
            let others = |open: &Open| !matches!(open.at_end, AtEnd::Last | AtEnd::Switch);
            starts = self.quiet_at(others, holds, now)?;
        }
        for (older, hangs) in self.open[..at].iter().zip(self.hang_at()) {
            match Self::hold(older, newer, by) {
                Some(Hold::UntilItEnds) => return None,
                Some(Hold::UntilItHangs) => starts = starts.max(hangs?),
                None => {}
            }
        }
        Some(starts)
    }

    fn quiet_at(
        &self,
        counts: impl Fn(&Open) -> bool,
        holds: impl Fn(&Open) -> bool,
        now: Instant,
    ) -> Option<Instant> {
        let mut quiet = now;
        for (at, open) in self.open.iter().enumerate() {
            if open.is_out() || !counts(open) {
                continue;
            }
            if holds(open) {
                return None;
            }
            quiet = quiet.max(match self.run_ends_at(open) {
                Some(ends) => ends,
                None if self.starts_at(at, RunBy::End, now).is_some() => return None,
                None => self.last_end? + self.limit,
            });
        }
        Some(quiet)
    }

    /// `None`: it did not begin.
    fn run_ends_at(&self, open: &Open) -> Option<Instant> {
        let State::Runs { since, late, .. } = open.state else {
            return None;
        };
        let from = self.last_end.map_or(since, |end| since.max(end + late));
        Some(from + self.limit)
    }

    /// A quit goes on without an awaited store with a limit when the end of the app does.
    fn quit_looks(&mut self, awaited: &[Awaited], now: Instant) -> Look {
        let mut look = Look::default();
        let (mut waits, mut over) = (false, Vec::new());
        for one in awaited {
            let Some(at) = self.position(one.store.id) else {
                continue;
            };
            let open = &self.open[at];
            let ends = self.run_ends_at(open).unwrap_or_else(|| {
                let from = self.last_end.unwrap_or(now);
                self.starts_at(at, RunBy::End, from).unwrap_or(from) + self.limit
            });
            let is_over = one.may_pass(open) && ends <= now;
            if open.is_let_go || open.is_passed || is_over {
                over.push(at);
                continue;
            }
            waits = true;
            let again = look.again.into_iter();
            look.again = again.chain((ends > now).then_some(ends)).min();
        }
        // The end of a store can give the others their time again: none is over before the last one.
        look.goes_on = !waits;
        if look.goes_on {
            for at in over {
                self.open[at].is_passed = true;
            }
            return look;
        }
        for at in 0..self.open.len() {
            self.open[at].asked_at.get_or_insert(now);
            let waits = self.open[at].waits() && !self.open[at].is_begun_by_quit;
            match self.starts_at(at, RunBy::End, now).filter(|_| waits) {
                Some(starts) if starts <= now => {
                    self.open[at].is_begun_by_quit = true;
                    look.begin.push(self.open[at].id);
                }
                starts => look.again = look.again.into_iter().chain(starts).min(),
            }
        }
        look
    }

    fn app_ends_at(&self, now: Instant) -> Option<Instant> {
        let ends = self.quiet_at(|_| true, |open| !open.has_limit(), now);
        let at_most = self.ends_within.zip(self.end_began);
        let at_most = at_most.map(|(limit, began)| began + limit);
        ends.into_iter().chain(at_most).min()
    }

    fn keep_server(&mut self, at: usize, server: Option<&Arc<dyn ChosenServer>>) {
        let open = &mut self.open[at];
        if open.at_end == AtEnd::Switch || open.server.is_none() {
            open.server = server.cloned();
        }
    }

    /// The store that a run of `at` must begin now, or the time to look again. `server` has the
    /// libraries now.
    fn next(
        &mut self,
        at: usize,
        by: RunBy,
        now: Instant,
        server: Option<&Arc<dyn ChosenServer>>,
    ) -> Result<usize, Option<Instant>> {
        self.open[at].asked_at.get_or_insert(now);
        if self.open[at].waits() {
            self.keep_server(at, server);
        }
        let mut needed = vec![false; at + 1];
        needed[at] = true;
        if by == RunBy::Call {
            for newer in (0..=at).rev() {
                for older in 0..newer {
                    let holds = Self::hold(&self.open[older], &self.open[newer], by).is_some();
                    needed[older] |= needed[newer] && holds;
                }
            }
        }
        let mut wakes: Option<Instant> = None;
        for one in (0..=at).filter(|one| needed[*one] && self.open[*one].waits()) {
            match self.starts_at(one, by, now) {
                Some(starts) if starts <= now => {
                    self.keep_server(one, server);
                    return Ok(one);
                }
                Some(starts) => wakes = Some(wakes.map_or(starts, |wakes| wakes.min(starts))),
                None => {}
            }
        }
        Err(wakes)
    }

    fn begin(&mut self, at: usize, by: RunBy, now: Instant) -> Option<Begun> {
        let (older, newer) = self.open.split_at_mut(at);
        let newer = &mut newer[0];
        let mut patience = self.limit;
        let passed = older.iter();
        for older in passed.filter(|older| Self::hold(older, newer, by).is_some()) {
            if let State::Runs { patience: of, .. } = older.state {
                patience = patience.min(of / 4);
            }
        }
        let runs = State::Runs {
            since: now,
            patience,
            late: newer
                .asked_at
                .map_or(Duration::ZERO, |asked| (now - asked).min(self.limit * 2)),
        };
        let State::Waits(work) = std::mem::replace(&mut newer.state, runs) else {
            return None;
        };
        newer.is_passed = false;
        let (id, mut server) = (newer.id, newer.server.clone());
        if newer.at_end == AtEnd::Switch {
            self.switches += 1;
            self.left = self.left.take().or(server.take());
            for open in self.open.iter_mut().filter(|open| open.waits()) {
                open.server = open.server.take().or_else(|| self.left.clone());
            }
        }
        Some(Begun { id, work, server })
    }

    fn tell_quit(&self) {
        if let Some(on_change) = &self.on_change {
            on_change();
        }
    }

    fn show_switch(&mut self, after: Option<Arc<dyn ChosenServer>>) {
        self.switches -= 1;
        self.left = after.filter(|_| self.switches > 0);
    }

    fn end(&mut self, id: u64, now: Instant) {
        let Some(at) = self.position(id) else {
            return;
        };
        let ended = self.open.remove(at);
        let State::Runs { patience, .. } = ended.state else {
            return;
        };
        for older in &mut self.open {
            let is_same = ended.has_server_of(older) == Some(true);
            let is_written = |one: &Older| match is_same {
                true => one.is_written_again,
                false => one.is_written_here,
            };
            let mut waited = ended.waits_for.iter();
            older.is_let_go |= waited.any(|one| one.id == older.id && is_written(one));
        }
        if patience == self.limit && ended.at_end != AtEnd::Last {
            self.last_end = self.last_end.map(|_| now);
        }
    }
}

struct Shared {
    list: Mutex<List>,
    changed: Condvar,
}

#[derive(Clone)]
pub struct OpenStores(Arc<Shared>);

impl Default for OpenStores {
    fn default() -> Self {
        Self::with_limit(STORES_WAIT)
    }
}

pub struct OpenStore<T> {
    id: u64,
    reply: Arc<Mutex<Option<T>>>,
    stores: OpenStores,
}

impl OpenStores {
    pub fn with_limit(limit: Duration) -> Self {
        let list = List {
            open: Vec::new(),
            last_id: 0,
            limit,
            last_end: None,
            ends_within: None,
            end_began: None,
            on_change: None,
            switches: 0,
            left: None,
            detail_writes: DetailWrites::default(),
        };
        OpenStores(Arc::new(Shared {
            list: Mutex::new(list),
            changed: Condvar::new(),
        }))
    }

    pub fn detail_writes(&self) -> DetailWrites {
        self.0.list.lock().detail_writes.clone()
    }

    pub fn begin<T: Send + 'static>(
        &self,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> OpenStore<T> {
        self.begin_in_turn(Touched::default(), work)
    }

    pub fn begin_in_turn<T: Send + 'static>(
        &self,
        touched: Touched,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> OpenStore<T> {
        self.push(touched, AtEnd::InTurn, work)
    }

    pub fn begin_change<T: Send + 'static>(
        &self,
        touched: Touched,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> OpenStore<T> {
        self.push(touched, AtEnd::Beside { has_limit: true }, work)
    }

    pub fn begin_change_without_limit<T: Send + 'static>(
        &self,
        touched: Touched,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> OpenStore<T> {
        self.push(touched, AtEnd::Beside { has_limit: false }, work)
    }

    pub fn begin_last<T: Send + 'static>(
        &self,
        touched: Touched,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> OpenStore<T> {
        self.push(touched, AtEnd::Last, work)
    }

    /// The choice of the server whose libraries the app shows. It waits for no change: a change that
    /// waits goes to the server that the app leaves.
    pub fn begin_switch<T: Send + 'static>(
        &self,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> OpenStore<Switched<T>> {
        let stores = Arc::downgrade(&self.0);
        self.push(Touched::default(), AtEnd::Switch, move |backend| {
            let mut unshown = Unshown {
                stores,
                after: None,
            };
            let reply = work(backend);
            unshown.after = backend.chosen_server();
            Switched {
                reply,
                _unshown: unshown,
            }
        })
    }

    fn push<T: Send + 'static>(
        &self,
        touched: Touched,
        at_end: AtEnd,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> OpenStore<T> {
        let reply = Arc::new(Mutex::new(None));
        let to = reply.clone();
        let work = move |backend: &dyn Backend| {
            let value = work(backend);
            *to.lock() = Some(value);
        };
        let mut list = self.0.list.lock();
        let id = list.push(touched, at_end, Box::new(work));
        drop(list);
        OpenStore {
            id,
            reply,
            stores: self.clone(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.list.lock().open.is_empty()
    }

    pub fn run_each(&self, backend: &dyn Backend) {
        let ids: Vec<u64> = self.0.list.lock().open.iter().map(|open| open.id).collect();
        for id in ids {
            self.run(id, RunBy::Call, backend);
        }
    }

    /// The limits count from now, as at the end of the app.
    pub fn begin_quit(&self, on_change: impl Fn() + Send + 'static) {
        let mut list = self.0.list.lock();
        list.last_end = Some(Instant::now());
        list.on_change = Some(Box::new(on_change));
    }

    pub fn at_end(&self, id: u64) -> StoreAtEnd {
        StoreAtEnd {
            id,
            stores: self.clone(),
        }
    }

    pub fn quit_looks(&self, awaited: &[Awaited], now: Instant) -> Look {
        self.0.list.lock().quit_looks(awaited, now)
    }

    /// True if a quit goes on only at the end of one of them: none of these has a limit.
    pub fn quit_waits_for_end(&self, awaited: &[Awaited]) -> bool {
        let list = self.0.list.lock();
        awaited.iter().any(|one| {
            let open = list.position(one.store.id).map(|at| &list.open[at]);
            open.is_some_and(|open| !open.is_let_go && !open.is_passed && !one.may_pass(open))
        })
    }

    pub fn limit(&self) -> Duration {
        self.0.list.lock().limit
    }

    pub fn end_quit(&self) {
        let mut list = self.0.list.lock();
        list.last_end = None;
        list.on_change = None;
    }

    /// A new quit gives each store its time again, unless the check of an earlier one still waits for
    /// it.
    pub fn wait_again(&self) {
        for open in &mut self.0.list.lock().open {
            open.is_passed = false;
        }
    }

    /// `None`: each store has its own time.
    pub fn end_within(&self, limit: Option<Duration>) {
        self.0.list.lock().ends_within = limit;
    }

    pub fn begin_end(&self) -> Vec<StoreAtEnd> {
        let mut list = self.0.list.lock();
        list.last_end = Some(Instant::now());
        list.end_began = list.last_end;
        let waits = list.open.iter().filter(|open| open.waits());
        waits.map(|open| self.at_end(open.id)).collect()
    }

    pub fn wait_until_each_ended(&self) -> bool {
        let mut list = self.0.list.lock();
        loop {
            let now = Instant::now();
            match list.app_ends_at(now) {
                Some(ends) if ends <= now => break,
                ends => self.wait(&mut list, ends),
            }
        }
        list.last_end = None;
        for open in &mut list.open {
            open.is_let_go = true;
        }
        list.open.is_empty()
    }

    fn wait(&self, list: &mut MutexGuard<'_, List>, until: Option<Instant>) {
        match until {
            Some(until) => {
                self.0.changed.wait_until(list, until);
            }
            None => self.0.changed.wait(list),
        }
    }

    fn run(&self, id: u64, by: RunBy, backend: &dyn Backend) {
        let mut list = self.0.list.lock();
        while let Some(at) = list.position(id) {
            if by == RunBy::End && !list.open[at].waits() {
                return;
            }
            let now = Instant::now();
            match list.next(at, by, now, backend.chosen_server().as_ref()) {
                Err(wakes) => self.wait(&mut list, wakes),
                Ok(next) => {
                    if let Some(Begun { id, work, server }) = list.begin(next, by, now) {
                        list.tell_quit();
                        self.0.changed.notify_all();
                        MutexGuard::unlocked(&mut list, || {
                            let _ends = Ends {
                                id,
                                shared: &self.0,
                            };
                            match server {
                                Some(server) => server.run(Box::new(|| work(backend))),
                                None => work(backend),
                            }
                        });
                    }
                }
            }
        }
    }
}

pub struct Switched<T> {
    reply: T,
    _unshown: Unshown,
}

impl<T> Switched<T> {
    /// `show` shows the new server in the windows: a later change is for that server.
    pub fn show<R>(self, show: impl FnOnce(T) -> R) -> R {
        show(self.reply)
    }
}

struct Unshown {
    stores: Weak<Shared>,
    after: Option<Arc<dyn ChosenServer>>,
}

impl Drop for Unshown {
    fn drop(&mut self) {
        if let Some(stores) = self.stores.upgrade() {
            stores.list.lock().show_switch(self.after.take());
        }
    }
}

struct Ends<'a> {
    id: u64,
    shared: &'a Shared,
}

impl Drop for Ends<'_> {
    fn drop(&mut self) {
        let mut list = self.shared.list.lock();
        list.end(self.id, Instant::now());
        list.tell_quit();
        drop(list);
        self.shared.changed.notify_all();
    }
}

impl<T: Send + 'static> OpenStore<T> {
    pub fn run(&self, backend: &dyn Backend) -> Option<T> {
        self.stores.run(self.id, RunBy::Call, backend);
        self.take_reply()
    }

    /// For a store that more than one thread runs: only the first call gets the reply.
    pub fn take_reply(&self) -> Option<T> {
        self.reply.lock().take()
    }

    pub fn without_reply(&self) -> StoreAtEnd {
        self.stores.at_end(self.id)
    }

    pub fn drop_if_not_begun(&self) {
        let mut list = self.stores.0.list.lock();
        match list.position(self.id) {
            Some(at) if !list.open[at].waits() => return,
            Some(at) => drop(list.open.remove(at)),
            None => {}
        }
        list.tell_quit();
        drop(list);
        self.reply.lock().take();
        self.stores.0.changed.notify_all();
    }
}

impl<T> Clone for OpenStore<T> {
    fn clone(&self) -> Self {
        OpenStore {
            id: self.id,
            reply: self.reply.clone(),
            stores: self.stores.clone(),
        }
    }
}

impl<T> PartialEq for OpenStore<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.reply, &other.reply)
    }
}

impl<T> fmt::Debug for OpenStore<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OpenStore")
    }
}

impl OpenStore<ApiResult<()>> {
    pub fn store(&self, backend: &dyn Backend) -> ApiResult<()> {
        self.stores.run(self.id, RunBy::Call, backend);
        // The reply stays: the check of a quit asks for it beside the call of the window.
        self.reply.lock().clone().unwrap_or(Ok(()))
    }

    pub fn refusal(&self) -> Option<ApiError> {
        self.reply.lock().clone()?.err()
    }
}

#[derive(Clone)]
pub struct StoreAtEnd {
    id: u64,
    stores: OpenStores,
}

impl PartialEq for StoreAtEnd {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && Arc::ptr_eq(&self.stores.0, &other.stores.0)
    }
}

impl StoreAtEnd {
    pub fn run(&self, backend: &dyn Backend) {
        self.stores.run(self.id, RunBy::End, backend);
    }

    pub fn run_with_older(&self, backend: &dyn Backend) {
        self.stores.run(self.id, RunBy::Call, backend);
    }

    pub fn is_open(&self) -> bool {
        self.stores.0.list.lock().position(self.id).is_some()
    }

    /// From now on, no quit and no end of the app waits for it.
    pub fn let_go(&self) {
        let mut list = self.stores.0.list.lock();
        if let Some(at) = list.position(self.id) {
            list.open[at].is_let_go = true;
        }
        list.tell_quit();
        drop(list);
        self.stores.0.changed.notify_all();
    }

    /// The quit of now does not wait for it.
    pub fn is_passed(&self) -> bool {
        let list = self.stores.0.list.lock();
        let open = list.position(self.id).map(|at| &list.open[at]);
        open.is_some_and(|open| open.is_let_go || open.is_passed)
    }
}

#[derive(Default)]
pub struct Look {
    /// Each awaited store ended or had its time.
    pub goes_on: bool,
    /// Each of them can begin now, and its own call can be in a pool whose threads all hang.
    pub begin: Vec<u64>,
    pub again: Option<Instant>,
}

#[derive(Clone)]
pub struct Awaited {
    pub store: StoreAtEnd,
    /// Else the quit waits until it ends, or until a newer change that holds it too ends.
    pub has_limit: bool,
}

impl Awaited {
    fn may_pass(&self, open: &Open) -> bool {
        self.has_limit && open.has_limit()
    }
}

#[cfg(test)]
#[path = "open_stores_tests.rs"]
mod tests;
