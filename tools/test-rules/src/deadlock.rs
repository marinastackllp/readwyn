//! The check for deadlocks of the test builds. A thread looks for a cycle of threads that
//! wait for each other's `parking_lot` locks every 500 ms. If it finds one, it prints each
//! thread with its backtrace and aborts the process: the test run fails and does not hang.
//!
//! The check sees only the `parking_lot` locks. The lock of the store of a library is a `std`
//! lock on purpose (`ryn_host::store::StoreLock`), and the check does not see it. The unit tests of `ryn-core`
//! start the check in `Core::new`, its integration tests in their support code, and the tests
//! of an area crate in `ryn_host::TestHost::new`.
//!
//! The feature `deadlock` of this crate turns on the module and the feature
//! `deadlock_detection` of `parking_lot`. Only a test build turns it on: the feature makes
//! each lock slower.

use std::sync::Once;
use std::time::Duration;

/// How often the thread looks for a deadlock.
const EVERY: Duration = Duration::from_millis(500);

/// Starts the thread of the check, once for each process.
pub fn start() {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        // Without the thread, the tests still run: only the check is missing.
        let _ = std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("deadlock check".to_owned())
            .spawn(watch);
    });
}

/// Looks for a deadlock every [`EVERY`] until the process ends, and aborts the process at
/// the first one.
fn watch() {
    loop {
        std::thread::sleep(EVERY);
        let cycles = parking_lot::deadlock::check_deadlock();
        if cycles.is_empty() {
            continue;
        }
        eprintln!("deadlock check: {} cycles of locks", cycles.len());
        for (index, cycle) in cycles.iter().enumerate() {
            eprintln!("cycle {index}:");
            for thread in cycle {
                eprintln!("thread {:?}:\n{:?}", thread.thread_id(), thread.backtrace());
            }
        }
        std::process::abort();
    }
}
