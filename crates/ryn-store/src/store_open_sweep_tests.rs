//! The open of a store lists no folder of the blobs: in a library of 10,000 books the
//! blobs folder holds more than 20,000 files, and its list took 139 ms of the first open
//! in the VM (`docs/storage.md`, "The first read of a library"). The sweep of the
//! temporary files of the blobs is a step of its own, which the core runs on a thread of
//! its own after the open.
//!
//! The test needs a process ID that no process has: an ID above the limit of Linux and
//! macOS. Windows has no such limit, so the test runs on macOS and Linux only.

#![cfg(unix)]

use super::*;

#[test]
fn an_open_leaves_the_blobs_to_their_own_sweep() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let blobs = data.join("blobs");
    fs::create_dir_all(&blobs).unwrap();
    // A process ID that no process has: above the limit of Linux and macOS.
    let stopped = blobs.join(".tmp-99999999-0");
    fs::write(&stopped, b"part").unwrap();
    let store = Store::open(
        &data,
        &dir.path().join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    assert!(stopped.exists(), "the open listed the blobs");
    store.blobs().sweep();
    assert!(!stopped.exists());
}
