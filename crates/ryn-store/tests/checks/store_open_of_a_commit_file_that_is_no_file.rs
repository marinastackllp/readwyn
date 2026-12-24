#![cfg(unix)]

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use ryn_store::{Store, SystemClock};

fn open_with(make: impl FnOnce(&Path)) -> Result<(), String> {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let commit = data.join("log/compaction.commit");
    std::fs::create_dir_all(data.join("log")).unwrap();
    make(&commit);
    let cache = root.path().join("cache/index.db");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let opened = Store::open(&data, &cache, Arc::new(SystemClock), "owner-1");
        let _ = tx.send(opened.map(drop).map_err(|e| e.to_string()));
    });
    rx.recv_timeout(Duration::from_secs(20))
        .expect("the open of the library ends")
}

#[test]
fn sec_store_open_does_not_hang_on_a_fifo_commit_file() {
    let error = open_with(|commit| {
        let made = std::process::Command::new("mkfifo").arg(commit).status();
        assert!(made.unwrap().success());
    })
    .unwrap_err();
    assert!(error.contains("compaction.commit"), "{error}");
}

#[test]
fn sec_store_open_does_not_follow_a_link_at_the_commit_file() {
    let error = open_with(|commit| {
        let target = commit.with_file_name("other");
        std::fs::write(&target, r#"{"at":1,"renames":[],"blobs":[]}"#).unwrap();
        std::os::unix::fs::symlink(&target, commit).unwrap();
    })
    .unwrap_err();
    assert!(error.contains("compaction.commit"), "{error}");
}
