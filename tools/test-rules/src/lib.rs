//! The rules of a test that the gate can trust: no check that ran nothing, a time budget that the
//! load of the machine does not move, and a wait for other threads that is no sleep (`waits`).
//! Without the feature `deadlock`, the crate has no dependencies, so that every crate of the
//! workspace can use it in its tests.

pub mod cpu;
#[cfg(unix)]
pub mod dbus;
#[cfg(feature = "deadlock")]
pub mod deadlock;
pub mod log;
pub mod ports;
pub mod private;
pub mod process;
pub mod script;
pub mod tree;
pub mod waits;

pub const REQUIRE_ALL: &str = "RYN_REQUIRE_ALL";

/// The limit of `tools/test-cpu` for the CPU time of one test, in ms.
pub const TEST_CPU_LIMIT: &str = "RYN_TEST_CPU_LIMIT";

/// `tools/readwyn-linux box` then builds with the incremental state of rustc.
pub const INCREMENTAL: &str = "RYN_INCREMENTAL";

pub const SKIP_PREFIX: &str = "skipped: ";

/// A test that cannot run on a platform by design uses `cfg` or `#[ignore = "reason"]` instead.
/// Root reads a file with mode 000: a test that expects a missing permission calls this if it runs
/// as root.
pub fn skip(reason: &str) {
    if require_all() {
        panic!("{reason}, and {REQUIRE_ALL} is set: this run must run every test");
    }
    eprintln!("{SKIP_PREFIX}{reason}");
}

pub fn require_all() -> bool {
    std::env::var_os(REQUIRE_ALL).is_some_and(|v| !v.is_empty() && v != "0")
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
