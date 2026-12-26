//! The stores of user data that run in the background. The end of the app runs each one that did
//! not begin and waits for each one that runs, so that no change is lost.

use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiResult, Backend};

type Work<T> = Box<dyn FnOnce(&dyn Backend) -> T + Send>;

enum Step<T> {
    Open(Work<T>),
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
        match std::mem::replace(&mut *step, Step::Ended(None)) {
            Step::Open(work) => *step = Step::Ended(Some(work(backend))),
            ended => *step = ended,
        }
    }
}

type Open = Vec<Arc<dyn RunOnce>>;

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
        let slot = Arc::new(Slot(Mutex::new(Step::Open(Box::new(work)))));
        self.0.lock().push(slot.clone());
        OpenStore {
            slot,
            list: self.clone(),
        }
    }

    /// Only for the end of the window or of the app.
    pub fn take_at_end(&self) -> StoresAtEnd {
        StoresAtEnd(std::mem::take(&mut *self.0.lock()))
    }
}

impl<T: Send + 'static> OpenStore<T> {
    /// `None` only if the store panicked at the end of the app.
    pub fn run(self, backend: &dyn Backend) -> Option<T> {
        self.slot.run_once(backend);
        let this = Arc::as_ptr(&self.slot);
        let mut open = self.list.0.lock();
        open.retain(|other| !std::ptr::addr_eq(Arc::as_ptr(other), this));
        drop(open);
        match &mut *self.slot.0.lock() {
            Step::Ended(reply) => reply.take(),
            Step::Open(_) => None,
        }
    }
}

impl OpenStore<ApiResult<()>> {
    pub fn store(self, backend: &dyn Backend) -> ApiResult<()> {
        self.run(backend).unwrap_or(Ok(()))
    }
}

#[derive(Clone)]
pub struct StoresAtEnd(Open);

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
