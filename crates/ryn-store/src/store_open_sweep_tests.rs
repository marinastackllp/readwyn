//! The test needs a process ID above the limit of the system, which no process has. Windows has no
//! such limit.

#![cfg(unix)]

use super::*;

#[test]
fn an_open_leaves_the_blobs_to_their_own_sweep() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let blobs = data.join("blobs");
    fs::create_dir_all(&blobs).unwrap();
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
