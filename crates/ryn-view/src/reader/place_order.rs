use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use parking_lot::Mutex;
use ryn_api::ApiResult;

/// The places of one open book. Their stores run in the background, where a later one can start
/// first.
#[derive(Debug, Clone, Default)]
pub struct PlaceOrder(Arc<Order>);

#[derive(Debug, Default)]
struct Order {
    newest: AtomicU64,
    storing: Mutex<()>,
}

#[derive(Debug, Clone)]
pub struct PlaceTurn {
    order: PlaceOrder,
    number: u64,
}

impl PlaceOrder {
    pub fn next(&self) -> PlaceTurn {
        PlaceTurn {
            order: self.clone(),
            number: self.0.newest.fetch_add(1, Ordering::SeqCst) + 1,
        }
    }
}

impl PlaceTurn {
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
