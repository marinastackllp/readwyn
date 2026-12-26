//! The stores of user data that run in the background. The end of the app runs each one that did
//! not begin and waits for each one that runs, so that no change is lost. The changes of the books
//! of one library run in the order of the user, also without an end of the app.

use std::fmt;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiResult, Backend, LibraryId};

type Work<T> = Box<dyn FnOnce(&dyn Backend) -> T + Send>;

enum Step<T> {
    Open {
        /// They must end before the work begins.
        before: Vec<Arc<dyn RunOnce>>,
        work: Work<T>,
    },
    /// The reply, until the background call takes it.
    Ended(Option<T>),
}

/// Locked while the store runs: a second caller waits for the first one.
struct Slot<T>(Mutex<Step<T>>);

trait RunOnce: Send + Sync {
    fn run_once(&self, backend: &dyn Backend);
}

impl<T: Send> RunOnce for Slot<T> {
    fn run_once(&self, backend: &dyn Backend) {
        let mut step = self.0.lock();
        // No deadlock: a store waits only for older ones.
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

struct Listed {
    store: Arc<dyn RunOnce>,
    changes_books_of: Option<LibraryId>,
}

type Open = Vec<Listed>;

/// One list for the whole app, in the order of the changes of the user.
#[derive(Clone, Default)]
pub struct OpenStores(Arc<Mutex<Open>>);

/// Give it to the background call. The end of the app can run it first.
pub struct OpenStore<T> {
    slot: Arc<Slot<T>>,
    list: OpenStores,
}

impl OpenStores {
    pub fn begin<T: Send + 'static>(
        &self,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> OpenStore<T> {
        self.push(None, Box::new(work))
    }

    /// Begin it when the user makes the change, also if its call must wait. It runs after each
    /// older change of the books of `library`, so that the newest value is stored last.
    pub fn begin_change_of_books<T: Send + 'static>(
        &self,
        library: &LibraryId,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> OpenStore<T> {
        self.push(Some(library.clone()), Box::new(work))
    }

    fn push<T: Send + 'static>(
        &self,
        changes_books_of: Option<LibraryId>,
        work: Work<T>,
    ) -> OpenStore<T> {
        let mut open = self.0.lock();
        let older = open.iter().filter(|older| {
            changes_books_of.is_some() && older.changes_books_of == changes_books_of
        });
        let before = older.map(|older| older.store.clone()).collect();
        let slot = Arc::new(Slot(Mutex::new(Step::Open { before, work })));
        open.push(Listed {
            store: slot.clone(),
            changes_books_of,
        });
        drop(open);
        OpenStore {
            slot,
            list: self.clone(),
        }
    }

    /// Only for the end of the window or of the app.
    pub fn take_at_end(&self) -> StoresAtEnd {
        let open = std::mem::take(&mut *self.0.lock());
        StoresAtEnd(open.into_iter().map(|listed| listed.store).collect())
    }
}

impl<T: Send + 'static> OpenStore<T> {
    /// `None`: a caller took the reply before, the store was dropped, or it panicked.
    pub fn run(&self, backend: &dyn Backend) -> Option<T> {
        self.slot.run_once(backend);
        self.leave_list();
        match &mut *self.slot.0.lock() {
            Step::Ended(reply) => reply.take(),
            Step::Open { .. } => None,
        }
    }

    /// For a change that a newer change of the same value replaces. The main thread must not
    /// block, so a store that runs goes on: the newer one waits for it.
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
pub struct StoresAtEnd(Vec<Arc<dyn RunOnce>>);

impl StoresAtEnd {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn run(&self, backend: &dyn Backend) {
        for store in &self.0 {
            store.run_once(backend);
        }
    }
}
