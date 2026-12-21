//! The clock of the tests of each crate. The feature `test-support` gives it, and only a
//! [dev-dependencies] table turns that feature on (`tools/repo-rules`).

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use ryn_api::Timestamp;

use crate::Clock;

/// A clock for a test that a test moves on. Each read gives a time `step` milliseconds after
/// the read before: a step of 1 ms keeps two events of one store at different times, and a
/// step of 1,000 ms moves a session or a cache on by a second at each read. A step of 0 keeps
/// the clock still until the test moves it. [`StepClock::advance`] moves the clock on by whole
/// seconds, and [`StepClock::set`] sets it to a time.
pub struct StepClock {
    now: AtomicI64,
    step: i64,
}

impl StepClock {
    /// A clock whose first read gives `now` (milliseconds since 1970), and whose each next
    /// read gives a time `step` milliseconds later.
    pub fn at(now: i64, step: i64) -> Arc<StepClock> {
        Arc::new(StepClock {
            now: AtomicI64::new(now),
            step,
        })
    }

    /// Moves the clock on by `seconds`.
    pub fn advance(&self, seconds: i64) {
        self.now.fetch_add(seconds * 1000, Ordering::SeqCst);
    }

    /// Sets the clock: the next read gives `now` (milliseconds since 1970).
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
