#![cfg(unix)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use ryn_store::{Store, SystemClock};

fn scratch(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ryn-store-hardening-{}-{}",
        std::process::id(),
        test
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn sec_open_does_not_hang_on_fifo_segment() {
    let root = scratch("sec_open_does_not_hang_on_fifo_segment");
    let data = root.join("library");
    let other = data.join("log");
    fs::create_dir_all(&other).unwrap();
    let fifo = other.join("000001.jsonl");
    if !fifo.exists() {
        let status = Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("mkfifo runs");
        assert!(status.success(), "mkfifo failed");
    }
    let cache = root.join("cache.sqlite");

    let (tx, rx) = mpsc::channel();
    let data_t = data.clone();
    let cache_t = cache.clone();
    std::thread::spawn(move || {
        let result = Store::open(&data_t, &cache_t, Arc::new(SystemClock), "owner-1");
        let _ = tx.send(result.map(|_| ()).map_err(|e| e.to_string()));
    });

    match rx.recv_timeout(Duration::from_secs(10)) {
        // Either a clean error or an open that skips the pipe is safe.
        Ok(_) => {}
        Err(_) => {
            // Free the blocked reader: open the write end and close it, so the reader
            // sees the end of the file and the thread ends.
            let _ = fs::OpenOptions::new().write(true).open(&fifo);
            panic!(
                "Store::open did not return within 10 s: it blocks on the named pipe \
                 log/000001.jsonl"
            );
        }
    }
}
