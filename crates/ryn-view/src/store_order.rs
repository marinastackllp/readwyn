use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use parking_lot::Mutex;
use ryn_api::ApiResult;

/// The stores of one value run in the background, where a later one can start first.
#[derive(Debug, Clone, Default)]
pub struct StoreOrder(Arc<Order>);

#[derive(Debug, Default)]
struct Order {
    newest: AtomicU64,
    storing: Mutex<()>,
}

#[derive(Debug, Clone)]
pub struct StoreTurn {
    order: StoreOrder,
    number: u64,
}

impl StoreOrder {
    pub fn next(&self) -> StoreTurn {
        StoreTurn {
            order: self.clone(),
            number: self.0.newest.fetch_add(1, Ordering::SeqCst) + 1,
        }
    }

    /// For a read and a store of what was read. It takes no turn: a store that waits, with a choice
    /// of the user, must still run.
    pub fn hold<T>(&self, work: impl FnOnce() -> T) -> T {
        let _storing = self.0.storing.lock();
        work()
    }
}

impl StoreTurn {
    pub fn is_newest(&self) -> bool {
        self.order.0.newest.load(Ordering::SeqCst) == self.number
    }

    pub fn store(&self, store: impl FnOnce() -> ApiResult<()>) -> ApiResult<()> {
        let _storing = self.order.0.storing.lock();
        if self.is_newest() { store() } else { Ok(()) }
    }

    /// Runs also if a last frame of the reader took a newer turn: the book must close.
    pub fn close(&self, close: impl FnOnce()) {
        let _storing = self.order.0.storing.lock();
        close();
    }
}
