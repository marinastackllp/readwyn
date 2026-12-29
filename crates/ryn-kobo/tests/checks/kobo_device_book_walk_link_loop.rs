#![cfg(unix)]

use std::fs;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn sec_book_files_does_not_follow_a_link_loop() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("x.epub"), b"book").unwrap();
    std::os::unix::fs::symlink(".", root.path().join("a")).unwrap();

    let walk_root = root.path().to_owned();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(ryn_kobo::book_files(&walk_root));
    });
    let found = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("book_files did not return within 10 s on a device with a link loop");

    assert_eq!(
        found,
        vec!["x.epub".to_owned()],
        "the walk followed the link `a -> .` and listed the same book {} times",
        found.len()
    );
}
