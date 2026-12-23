use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use ryn_api::Timestamp;

use crate::Clock;

pub struct StepClock {
    now: AtomicI64,
    step: i64,
}

impl StepClock {
    /// `now` and `step` are in milliseconds.
    pub fn at(now: i64, step: i64) -> Arc<StepClock> {
        Arc::new(StepClock {
            now: AtomicI64::new(now),
            step,
        })
    }

    pub fn advance(&self, seconds: i64) {
        self.now.fetch_add(seconds * 1000, Ordering::SeqCst);
    }

    pub fn set(&self, now: i64) {
        self.now.store(now, Ordering::SeqCst);
    }
}

impl Clock for StepClock {
    fn now(&self) -> Timestamp {
        Timestamp(self.now.fetch_add(self.step, Ordering::SeqCst))
    }
}

#[cfg(test)]
#[path = "test_clock_tests.rs"]
mod tests;
