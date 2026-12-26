use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

use parking_lot::{Condvar, Mutex};
use ryn_api::health::Check;
use ryn_api::{ApiResult, Backend, BookId, LibraryId};

use crate::book::BookField;
use crate::book::state::BookTarget;

type Work<T> = Box<dyn FnOnce(&dyn Backend) -> T + Send>;

enum Step<T> {
    Open {
        before: Vec<Before>,
        work: Work<T>,
        is_stuck: bool,
    },
    Runs {
        is_stuck: bool,
    },
    Ended(Option<T>),
}

struct Slot<T> {
    step: Mutex<Step<T>>,
    changed: Condvar,
}

#[derive(Clone)]
struct Before {
    store: Arc<dyn RunOnce>,
    goes_past_stuck: bool,
}

trait RunOnce: Send + Sync {
    fn run_once(&self, backend: &dyn Backend);
    fn run_at_end(&self, backend: &dyn Backend, previous: Option<&Before>);
    /// `on_stuck` runs if this store is stuck and the caller does not go past it.
    fn wait(&self, goes_past_stuck: bool, on_stuck: &dyn Fn());
    fn is_stuck_if_it_runs(&self) -> bool;
    fn can_go_past(&self) -> bool;
}

impl<T: Send> Slot<T> {
    fn before(&self) -> Vec<Before> {
        match &*self.step.lock() {
            Step::Open { before, .. } => before.clone(),
            _ => Vec::new(),
        }
    }

    fn run_now(&self, backend: &dyn Backend) {
        let mut step = self.step.lock();
        if !matches!(*step, Step::Open { .. }) {
            drop(step);
            return self.wait(false, &|| {});
        }
        let runs = Step::Runs { is_stuck: false };
        if let Step::Open { work, .. } = std::mem::replace(&mut *step, runs) {
            drop(step);
            let mut ends = Ends {
                slot: self,
                reply: None,
            };
            ends.reply = Some(work(backend));
        }
    }

    fn waits_for_stuck(&self) {
        if let Step::Open { is_stuck, .. } = &mut *self.step.lock() {
            *is_stuck = true;
            self.changed.notify_all();
        }
    }
}

struct Ends<'a, T> {
    slot: &'a Slot<T>,
    reply: Option<T>,
}

impl<T> Drop for Ends<'_, T> {
    fn drop(&mut self) {
        *self.slot.step.lock() = Step::Ended(self.reply.take());
        self.slot.changed.notify_all();
    }
}

impl<T: Send> RunOnce for Slot<T> {
    fn run_once(&self, backend: &dyn Backend) {
        for older in self.before() {
            older.store.run_once(backend);
        }
        self.run_now(backend);
    }

    fn run_at_end(&self, backend: &dyn Backend, previous: Option<&Before>) {
        for older in previous.into_iter().chain(&self.before()) {
            let on_stuck = || self.waits_for_stuck();
            older.store.wait(older.goes_past_stuck, &on_stuck);
        }
        self.run_now(backend);
    }

    fn wait(&self, goes_past_stuck: bool, on_stuck: &dyn Fn()) {
        let mut step = self.step.lock();
        loop {
            match *step {
                Step::Ended(_) => return,
                Step::Open { is_stuck: true, .. } | Step::Runs { is_stuck: true } => {
                    if goes_past_stuck {
                        return;
                    }
                    on_stuck();
                }
                Step::Open { .. } | Step::Runs { .. } => {}
            }
            self.changed.wait(&mut step);
        }
    }

    fn is_stuck_if_it_runs(&self) -> bool {
        let mut step = self.step.lock();
        let is_new = matches!(*step, Step::Runs { is_stuck: false });
        if is_new {
            *step = Step::Runs { is_stuck: true };
            self.changed.notify_all();
        }
        is_new
    }

    fn can_go_past(&self) -> bool {
        self.before().iter().any(|older| older.goes_past_stuck)
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Thing {
    Field(BookField),
    Highlight(String),
    MarkInReader,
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
            (Thing::MarkInReader, Thing::MarkInReader) => false,
            (_, Thing::WholeBook)
            | (Thing::Highlight(_), Thing::MarkInReader)
            | (Thing::Field(BookField::Shelf(_)), Thing::EachShelf) => true,
            _ => self == other,
        }
    }
}

/// A change waits for each older change that touches the same thing. The default touches nothing.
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

    pub fn mark_in_reader(library: &LibraryId, book: BookId) -> Self {
        Self::of_books(library, [book], vec![Thing::MarkInReader])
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

#[derive(Clone)]
struct Listed {
    store: Arc<dyn RunOnce>,
    touched: Touched,
    at_end: AtEnd,
}

type Open = Vec<Listed>;

#[derive(Clone, Default)]
pub struct OpenStores(Arc<Mutex<Open>>);

pub struct OpenStore<T> {
    slot: Arc<Slot<T>>,
    list: OpenStores,
}

impl OpenStores {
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
        self.push(touched, AtEnd::InTurn, Box::new(work))
    }

    pub fn begin_change<T: Send + 'static>(
        &self,
        touched: Touched,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> OpenStore<T> {
        self.push(touched, AtEnd::Beside { has_limit: true }, Box::new(work))
    }

    pub fn begin_change_without_limit<T: Send + 'static>(
        &self,
        touched: Touched,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> OpenStore<T> {
        self.push(touched, AtEnd::Beside { has_limit: false }, Box::new(work))
    }

    /// For a change that begins only at the end, after each other one.
    pub fn begin_last<T: Send + 'static>(
        &self,
        touched: Touched,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> OpenStore<T> {
        self.push(touched, AtEnd::Last, Box::new(work))
    }

    fn push<T: Send + 'static>(
        &self,
        touched: Touched,
        at_end: AtEnd,
        work: Work<T>,
    ) -> OpenStore<T> {
        let mut open = self.0.lock();
        let older = open.iter().filter(|older| touched.touches(&older.touched));
        let before = older.map(|older| Before {
            store: older.store.clone(),
            goes_past_stuck: !(touched.is_of_fields() && older.touched.is_of_fields()),
        });
        let before = before.collect();
        let step = Mutex::new(Step::Open {
            before,
            work,
            is_stuck: false,
        });
        let changed = Condvar::new();
        let slot = Arc::new(Slot { step, changed });
        open.push(Listed {
            store: slot.clone(),
            touched,
            at_end,
        });
        drop(open);
        OpenStore {
            slot,
            list: self.clone(),
        }
    }

    pub fn take_at_end(&self) -> StoresAtEnd {
        StoresAtEnd(std::mem::take(&mut *self.0.lock()))
    }
}

impl<T: Send + 'static> OpenStore<T> {
    pub fn run(&self, backend: &dyn Backend) -> Option<T> {
        self.slot.run_once(backend);
        self.leave_list();
        match &mut *self.slot.step.lock() {
            Step::Ended(reply) => reply.take(),
            _ => None,
        }
    }

    pub fn drop_if_not_begun(&self) {
        let mut step = self.slot.step.lock();
        if !matches!(*step, Step::Runs { .. }) {
            *step = Step::Ended(None);
            self.slot.changed.notify_all();
            drop(step);
            self.leave_list();
        }
    }

    fn leave_list(&self) {
        let this = Arc::as_ptr(&self.slot);
        let mut open = self.list.0.lock();
        open.retain(|other| !std::ptr::addr_eq(Arc::as_ptr(&other.store), this));
    }
}

impl<T> Clone for OpenStore<T> {
    fn clone(&self) -> Self {
        OpenStore {
            slot: self.slot.clone(),
            list: self.list.clone(),
        }
    }
}

impl<T> PartialEq for OpenStore<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.slot, &other.slot)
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
pub struct StoresAtEnd(Open);

impl StoresAtEnd {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn each(&self) -> Vec<StoreAtEnd> {
        let mut previous = None;
        let each = self.0.iter().map(|listed| {
            let mut store = StoreAtEnd {
                store: listed.store.clone(),
                previous: None,
                wait: match listed.at_end {
                    AtEnd::InTurn | AtEnd::Beside { has_limit: true } => Wait::Limited,
                    AtEnd::Beside { has_limit: false } if listed.touched.is_of_fields() => {
                        Wait::ForField
                    }
                    AtEnd::Beside { has_limit: false } => Wait::ForOther,
                    AtEnd::Last => Wait::Last,
                },
            };
            if listed.at_end == AtEnd::InTurn {
                store.previous = previous.replace(Before {
                    store: listed.store.clone(),
                    goes_past_stuck: false,
                });
            }
            store
        });
        each.collect()
    }

    pub fn run(&self, backend: &dyn Backend) {
        for listed in &self.0 {
            listed.store.run_once(backend);
        }
    }

    /// Each store that runs is stuck from now on. The answer is whether a store can go past one.
    pub fn go_past_stuck(&self) -> bool {
        let is_new = |listed: &&Listed| listed.store.is_stuck_if_it_runs();
        let new = self.0.iter().filter(is_new).count();
        new > 0 && self.0.iter().any(|listed| listed.store.can_go_past())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wait {
    Limited,
    ForField,
    ForOther,
    Last,
}

#[derive(Clone)]
pub struct StoreAtEnd {
    store: Arc<dyn RunOnce>,
    previous: Option<Before>,
    pub wait: Wait,
}

impl StoreAtEnd {
    /// Each older store has a thread of its own, so this one only waits for it.
    pub fn run(&self, backend: &dyn Backend) {
        self.store.run_at_end(backend, self.previous.as_ref());
    }

    pub fn run_with_older(&self, backend: &dyn Backend) {
        self.store.run_once(backend);
    }
}
