use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::health::Check;
use ryn_api::{ApiResult, Backend, BookId, LibraryId};

use crate::book::BookField;
use crate::book::state::BookTarget;

type Work<T> = Box<dyn FnOnce(&dyn Backend) -> T + Send>;

enum Step<T> {
    Open {
        before: Vec<Arc<dyn RunOnce>>,
        work: Work<T>,
    },
    Ended(Option<T>),
}

struct Slot<T>(Mutex<Step<T>>);

trait RunOnce: Send + Sync {
    fn run_once(&self, backend: &dyn Backend);
}

impl<T: Send> RunOnce for Slot<T> {
    fn run_once(&self, backend: &dyn Backend) {
        let mut step = self.0.lock();
        if let Step::Open { before, .. } = &mut *step {
            for older in std::mem::take(before) {
                older.run_once(backend);
            }
        }
        match std::mem::replace(&mut *step, Step::Ended(None)) {
            Step::Open { work, .. } => *step = Step::Ended(Some(work(backend))),
            ended => *step = ended,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Thing {
    Field(BookField),
    Highlight(String),
    /// A highlight or a bookmark that a reader changes.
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
}

#[derive(Clone, Copy, PartialEq)]
enum AtEnd {
    /// After each older store that is in turn.
    InTurn,
    Beside {
        has_limit: bool,
    },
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

    fn push<T: Send + 'static>(
        &self,
        touched: Touched,
        at_end: AtEnd,
        work: Work<T>,
    ) -> OpenStore<T> {
        let mut open = self.0.lock();
        let older = open.iter().filter(|older| touched.touches(&older.touched));
        let before = older.map(|older| older.store.clone()).collect();
        let slot = Arc::new(Slot(Mutex::new(Step::Open { before, work })));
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
        match &mut *self.slot.0.lock() {
            Step::Ended(reply) => reply.take(),
            Step::Open { .. } => None,
        }
    }

    pub fn drop_if_not_begun(&self) {
        if let Some(mut step) = self.slot.0.try_lock() {
            *step = Step::Ended(None);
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

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn has_limit(&self) -> bool {
        let without = AtEnd::Beside { has_limit: false };
        self.0.iter().all(|listed| listed.at_end != without)
    }

    pub fn parts(self) -> Vec<StoresAtEnd> {
        let (in_turn, beside): (Open, Open) =
            (self.0.into_iter()).partition(|listed| listed.at_end == AtEnd::InTurn);
        let beside = beside.into_iter().map(|store| vec![store]);
        let parts = std::iter::once(in_turn).chain(beside).map(StoresAtEnd);
        parts.filter(|part| !part.is_empty()).collect()
    }

    pub fn run(&self, backend: &dyn Backend) {
        self.run_each(backend, || {});
    }

    pub fn run_each(&self, backend: &dyn Backend, mut ended: impl FnMut()) {
        for listed in &self.0 {
            listed.store.run_once(backend);
            ended();
        }
    }
}
