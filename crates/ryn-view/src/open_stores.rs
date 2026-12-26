use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::{Condvar, Mutex, MutexGuard};
use ryn_api::health::Check;
use ryn_api::{ApiResult, Backend, BookId, LibraryId};

use crate::book::BookField;
use crate::book::state::BookTarget;
use crate::import::quit::STORES_WAIT;

type Work = Box<dyn FnOnce(&dyn Backend) + Send>;

#[derive(Debug, Clone, PartialEq)]
enum Thing {
    Field(BookField),
    Highlight(String),
    HighlightInReader,
    Bookmark,
    Details,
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
}

impl Thing {
    fn is_part_of(&self, other: &Thing) -> bool {
        match (self, other) {
            (Thing::HighlightInReader, Thing::HighlightInReader)
            | (Thing::Bookmark, Thing::Bookmark) => false,
            (_, Thing::WholeBook)
            | (Thing::Highlight(_), Thing::HighlightInReader)
            | (Thing::Field(BookField::Shelf(_)), Thing::EachShelf) => true,
            _ => self == other,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Touched {
    library: Option<LibraryId>,
    /// `None`: each book.
    books: Option<HashSet<BookId>>,
    things: Vec<Thing>,
}

impl Touched {
    fn of_books(
        library: &LibraryId,
        books: impl IntoIterator<Item = BookId>,
        things: Vec<Thing>,
    ) -> Self {
        Touched {
            library: Some(library.clone()),
            books: Some(books.into_iter().collect()),
            things,
        }
    }

    fn of_app(things: Vec<Thing>) -> Self {
        Touched {
            things,
            ..Touched::default()
        }
    }

    pub fn fields(
        library: &LibraryId,
        books: impl IntoIterator<Item = BookId>,
        fields: Vec<BookField>,
    ) -> Self {
        let fields = fields.into_iter().map(Thing::Field);
        Self::of_books(library, books, fields.collect())
    }

    pub fn highlight(of: &BookTarget, id: &str) -> Self {
        Self::of_books(&of.library, [of.book], vec![Thing::Highlight(id.into())])
    }

    pub fn highlight_in_reader(library: &LibraryId, book: BookId) -> Self {
        Self::of_books(library, [book], vec![Thing::HighlightInReader])
    }

    pub fn bookmark(library: &LibraryId, book: BookId) -> Self {
        Self::of_books(library, [book], vec![Thing::Bookmark])
    }

    pub fn details(library: &LibraryId, books: impl IntoIterator<Item = BookId>) -> Self {
        Self::of_books(library, books, vec![Thing::Details])
    }

    pub fn not_duplicates(library: &LibraryId, books: &[BookId]) -> Self {
        Self::of_books(library, books.iter().copied(), vec![Thing::NotDuplicates])
    }

    pub fn finding(library: &LibraryId, book: BookId, check: Check) -> Self {
        Self::of_books(library, [book], vec![Thing::Finding(check)])
    }

    pub fn whole_books(library: &LibraryId, books: impl IntoIterator<Item = BookId>) -> Self {
        Self::of_books(library, books, vec![Thing::WholeBook])
    }

    pub fn each_shelf(library: &LibraryId) -> Self {
        Touched {
            library: Some(library.clone()),
            books: None,
            things: vec![Thing::EachShelf],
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
        Self::of_books(library, [book], vec![Thing::Audiobook])
    }

    fn touches(&self, other: &Self) -> bool {
        let one_book = match (&self.books, &other.books) {
            (Some(books), Some(others)) => !books.is_disjoint(others),
            _ => true,
        };
        let one_thing = |thing: &Thing| {
            let mut others = other.things.iter();
            others.any(|other| thing.is_part_of(other) || other.is_part_of(thing))
        };
        self.library == other.library && self.things.iter().any(one_thing) && one_book
    }

    fn is_one_value(&self) -> bool {
        let is_group = |thing: &Thing| matches!(thing, Thing::WholeBook | Thing::EachShelf);
        !self.things.iter().any(is_group)
    }

    fn is_of_fields(&self) -> bool {
        let is_field = |thing: &Thing| matches!(thing, Thing::Field(_));
        !self.things.is_empty() && self.things.iter().all(is_field)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum AtEnd {
    InTurn,
    Beside { has_limit: bool },
    Last,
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
    at_end: AtEnd,
    state: State,
    asked_at: Option<Instant>,
    /// The end of the app does not wait for it.
    is_let_go: bool,
}

impl Open {
    fn waits(&self) -> bool {
        matches!(self.state, State::Waits(_))
    }

    fn has_limit(&self) -> bool {
        matches!(
            self.at_end,
            AtEnd::InTurn | AtEnd::Beside { has_limit: true }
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

struct List {
    open: Vec<Open>,
    last_id: u64,
    limit: Duration,
    /// `None`: the app does not end.
    last_end: Option<Instant>,
}

impl List {
    fn push(&mut self, touched: Touched, at_end: AtEnd, work: Work) -> u64 {
        self.open.push(Open {
            id: self.last_id,
            touched,
            at_end,
            state: State::Waits(work),
            asked_at: None,
            is_let_go: false,
        });
        self.last_id += 1;
        self.last_id - 1
    }

    fn position(&self, id: u64) -> Option<usize> {
        self.open.iter().position(|open| open.id == id)
    }

    fn hold(older: &Open, newer: &Open, by: RunBy) -> Option<Hold> {
        let in_turn = older.at_end == AtEnd::InTurn && newer.at_end == AtEnd::InTurn;
        let is_held = newer.touched.touches(&older.touched);
        if is_held && older.touched.is_of_fields() && newer.touched.is_of_fields() {
            return Some(Hold::UntilItEnds);
        }
        (is_held || by == RunBy::End && in_turn).then_some(Hold::UntilItHangs)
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
            let others = |open: &Open| open.at_end != AtEnd::Last;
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
            if open.is_let_go || !counts(open) {
                continue;
            }
            if holds(open) {
                return None;
            }
            let from = match open.state {
                State::Runs { since, late, .. } => {
                    self.last_end.map_or(since, |end| since.max(end + late))
                }
                State::Waits(_) if self.starts_at(at, RunBy::End, now).is_some() => return None,
                State::Waits(_) => self.last_end?,
            };
            quiet = quiet.max(from + self.limit);
        }
        Some(quiet)
    }

    fn app_ends_at(&self, now: Instant) -> Option<Instant> {
        self.quiet_at(|_| true, |open| !open.has_limit(), now)
    }

    /// The store that a run of `at` must begin now, or the time to look again.
    fn next(&mut self, at: usize, by: RunBy, now: Instant) -> Result<usize, Option<Instant>> {
        self.open[at].asked_at.get_or_insert(now);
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
                Some(starts) if starts <= now => return Ok(one),
                Some(starts) => wakes = Some(wakes.map_or(starts, |wakes| wakes.min(starts))),
                None => {}
            }
        }
        Err(wakes)
    }

    fn begin(&mut self, at: usize, by: RunBy, now: Instant) -> Option<(u64, Work)> {
        let (older, newer) = self.open.split_at_mut(at);
        let newer = &mut newer[0];
        let mut patience = self.limit;
        let passed = older.iter_mut();
        for older in passed.filter(|older| Self::hold(older, newer, by).is_some()) {
            // Many stores that hang add less than one more limit.
            if let State::Runs { patience: of, .. } = older.state {
                patience = patience.min(of / 4);
            }
            let is_one_value = older.touched.is_one_value() && newer.touched.is_one_value();
            // An older mark of the reader can be of another highlight.
            older.is_let_go |= is_one_value && older.at_end != AtEnd::InTurn;
        }
        let runs = State::Runs {
            since: now,
            patience,
            late: newer
                .asked_at
                .map_or(Duration::ZERO, |asked| (now - asked).min(self.limit * 2)),
        };
        match std::mem::replace(&mut newer.state, runs) {
            State::Waits(work) => Some((newer.id, work)),
            State::Runs { .. } => None,
        }
    }

    fn end(&mut self, id: u64, now: Instant) {
        let Some(at) = self.position(id) else {
            return;
        };
        let ended = self.open.remove(at);
        let State::Runs { patience, .. } = ended.state else {
            return;
        };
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
        };
        OpenStores(Arc::new(Shared {
            list: Mutex::new(list),
            changed: Condvar::new(),
        }))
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

    pub fn begin_end(&self) -> Vec<StoreAtEnd> {
        let mut list = self.0.list.lock();
        list.last_end = Some(Instant::now());
        let waits = list.open.iter().filter(|open| open.waits());
        let at_end = |open: &Open| StoreAtEnd {
            id: open.id,
            stores: self.clone(),
        };
        waits.map(at_end).collect()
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
            let now = Instant::now();
            match list.next(at, by, now) {
                Err(wakes) => self.wait(&mut list, wakes),
                Ok(next) => {
                    if let Some((id, work)) = list.begin(next, by, now) {
                        self.0.changed.notify_all();
                        MutexGuard::unlocked(&mut list, || {
                            let _ends = Ends {
                                id,
                                shared: &self.0,
                            };
                            work(backend);
                        });
                    }
                }
            }
        }
    }
}

struct Ends<'a> {
    id: u64,
    shared: &'a Shared,
}

impl Drop for Ends<'_> {
    fn drop(&mut self) {
        self.shared.list.lock().end(self.id, Instant::now());
        self.shared.changed.notify_all();
    }
}

impl<T: Send + 'static> OpenStore<T> {
    pub fn run(&self, backend: &dyn Backend) -> Option<T> {
        self.stores.run(self.id, RunBy::Call, backend);
        self.reply.lock().take()
    }

    pub fn drop_if_not_begun(&self) {
        let mut list = self.stores.0.list.lock();
        match list.position(self.id) {
            Some(at) if !list.open[at].waits() => return,
            Some(at) => drop(list.open.remove(at)),
            None => {}
        }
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
        self.run(backend).unwrap_or(Ok(()))
    }
}

#[derive(Clone)]
pub struct StoreAtEnd {
    id: u64,
    stores: OpenStores,
}

impl StoreAtEnd {
    pub fn run(&self, backend: &dyn Backend) {
        self.stores.run(self.id, RunBy::End, backend);
    }

    pub fn run_with_older(&self, backend: &dyn Backend) {
        self.stores.run(self.id, RunBy::Call, backend);
    }
}

#[cfg(test)]
#[path = "open_stores_tests.rs"]
mod tests;
