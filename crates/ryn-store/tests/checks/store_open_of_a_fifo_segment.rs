#![cfg(unix)]

use std::sync::mpsc;
use std::time::Duration;

use crate::test_library::{added, dirs, open, titles};

#[test]
fn sec_store_open_does_not_hang_on_a_fifo_segment_and_keeps_the_library() {
    let d = dirs();
    open(&d).append(vec![added(1, "Emma")]).unwrap();
    let made = std::process::Command::new("mkfifo")
        .arg(d.data.join("log/000002.jsonl"))
        .status();
    assert!(made.unwrap().success());
    std::fs::remove_file(&d.cache).unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut store = open(&d);
        store.append(vec![added(2, "Middlemarch")]).unwrap();
        let _ = tx.send(titles(&store));
    });
    let titles = rx
        .recv_timeout(Duration::from_secs(20))
        .expect("the open of the library ends");
    assert_eq!(titles, ["Emma", "Middlemarch"]);
}
