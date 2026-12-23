use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::time::Duration;

use ryn_api::Timestamp;

use crate::Clock;

pub struct StepClock {
    now: AtomicI64,
    step: i64,
    held: AtomicBool,
    waited: AtomicBool,
}

impl StepClock {
    /// `now` and `step` are in milliseconds.
    pub fn at(now: i64, step: i64) -> Arc<StepClock> {
        Arc::new(StepClock {
            now: AtomicI64::new(now),
            step,
            held: AtomicBool::new(false),
            waited: AtomicBool::new(false),
        })
    }

    pub fn advance(&self, seconds: i64) {
        self.now.fetch_add(seconds * 1000, Ordering::SeqCst);
    }

    pub fn set(&self, now: i64) {
        self.now.store(now, Ordering::SeqCst);
    }

    pub fn hold(&self) {
        self.held.store(true, Ordering::SeqCst);
    }

    pub fn release(&self) {
        self.held.store(false, Ordering::SeqCst);
    }

    pub fn a_read_waited(&self) -> bool {
        self.waited.load(Ordering::SeqCst)
    }
}

impl Clock for StepClock {
    fn now(&self) -> Timestamp {
        while self.held.load(Ordering::SeqCst) {
            self.waited.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(5));
        }
        Timestamp(self.now.fetch_add(self.step, Ordering::SeqCst))
    }
}

#[cfg(test)]
#[path = "test_clock_tests.rs"]
mod tests;
