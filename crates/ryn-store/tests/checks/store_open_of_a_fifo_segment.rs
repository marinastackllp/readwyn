#![cfg(unix)]

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use ryn_store::{Store, SystemClock};

fn temp_root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("ryn-hardening-{}-{}", std::process::id(), name));
    std::fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn sec_store_open_does_not_hang_on_fifo_segment() {
    let root = temp_root("sec_s44_1");
    let data = root.join("data");
    let log_dir = data.join("log");
    std::fs::create_dir_all(&log_dir).unwrap();
    let fifo = log_dir.join("000001.jsonl");
    if !fifo.exists() {
        let status = std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("mkfifo runs");
        assert!(status.success(), "mkfifo failed");
    }

    let cache = root.join("cache/index.db");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = Store::open(&data, &cache, Arc::new(SystemClock), "owner-1");
        let _ = tx.send(result.map(|_| ()).map_err(|e| e.to_string()));
    });

    match rx.recv_timeout(Duration::from_secs(10)) {
        // Either a skip of the entry or an error for this library is safe: the call
        // returns, so the global lock of the stores is released.
        Ok(_) => {}
        Err(_) => {
            // Release the blocked reader so that the thread ends: an open for writing
            // completes at once while a reader waits.
            let writer_path = fifo.clone();
            std::thread::spawn(move || {
                let _ = std::fs::OpenOptions::new().write(true).open(&writer_path);
            });
            panic!(
                "Store::open did not return within 10 s: it blocks on the FIFO {}",
                fifo.display()
            );
        }
    }
}
