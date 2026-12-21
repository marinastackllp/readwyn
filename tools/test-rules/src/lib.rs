//! The rules of a test that the gate can trust: no check that ran nothing
//! (`docs/build-and-test.md`, "Checks that ran nothing"), and a time budget that the load of
//! the machine does not move ("Tests with a time budget").
//!
//! - [`skip`]: a test that cannot run because a tool or a resource is missing skips with a
//!   skip line, or fails if `RYN_REQUIRE_ALL` is set. The Linux and Windows test runs of the
//!   wrappers set it.
//! - [`log`]: the rule that reads the log of a test binary. A log passes only if the binary
//!   exited with 0, libtest reported a result, and no test printed a skip line.
//! - [`cpu`]: the measure of a test with a time budget, the CPU time of its process, which
//!   the load of other processes does not move.
//! - [`tree`]: the root of the repository of the run, for a test that reads the source tree
//!   (or a skip) and for a tool of `tools/`, never the path of the build.
//! - [`private`]: the private files of Readwyn, which are not in this repository: their
//!   folder on this machine, a file of them for a test (or a skip), and the fetch.
//! - [`script`]: a stand-in program that a test writes (Unix) or copies and runs at once,
//!   without the failure "Text file busy".
//! - `deadlock` (the feature `deadlock`): the check for deadlocks of the `parking_lot` locks.
//!
//! Without the feature `deadlock`, the crate has no dependencies, so that every crate of the
//! workspace can use it in its tests. Its programs are `ryn-test-log` and `ryn-private-files`.

pub mod cpu;
#[cfg(feature = "deadlock")]
pub mod deadlock;
pub mod log;
pub mod private;
pub mod script;
pub mod tree;

/// The variable that turns each skip of [`skip`] into a failure.
pub const REQUIRE_ALL: &str = "RYN_REQUIRE_ALL";

/// The start of a skip line. A line that starts with it, or holds `": skipped: "` after
/// the name of a test binary, is a skip line ([`log::is_skip_line`]).
pub const SKIP_PREFIX: &str = "skipped: ";

/// The skip of a test whose tool or resource is missing, for example `7zz`, a file system
/// that keeps letter case, or the folder `locales/`. The caller returns right after the call.
///
/// If `RYN_REQUIRE_ALL` is set to a value other than empty or `0`, the call panics, and the
/// test fails. Else it prints the skip line `skipped: <reason>` to the standard error. The
/// reason has the form `"<what is missing>: the test does not run"`.
///
/// A test that cannot run on a platform by design does not call this: it uses `cfg` or
/// `#[ignore = "reason"]`, not an early return. Example: NTFS finds a name in any letter
/// case, so a test that needs a file system that keeps letter case apart has
/// `#[cfg_attr(windows, ignore = "…")]`.
///
/// Root reads and writes a file with mode 000, so a test that expects a missing permission
/// fails as root. Such a test calls this if it runs as root (`libc::geteuid`). The work
/// containers start such a test as a normal user (the wrapper `normal-user` of the profile
/// `container`), so the gate runs it (`docs/build-and-test.md`, "Tests as a normal user").
/// A test of a read that fails takes the memory file of its process on Linux
/// (`/proc/<pid>/mem`, or a link to it) instead: it opens, and its read fails with a disk
/// error. A test of a folder of an e-reader that does not read takes `ryn_device::files::test_faults::fail_reads_of` (the
/// feature `test-support` of `ryn-device`, which only `dev-dependencies` turn on).
pub fn skip(reason: &str) {
    if require_all() {
        panic!("{reason}, and {REQUIRE_ALL} is set: this run must run every test");
    }
    eprintln!("{SKIP_PREFIX}{reason}");
}

/// True if `RYN_REQUIRE_ALL` asks that every test runs.
pub fn require_all() -> bool {
    std::env::var_os(REQUIRE_ALL).is_some_and(|v| !v.is_empty() && v != "0")
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
