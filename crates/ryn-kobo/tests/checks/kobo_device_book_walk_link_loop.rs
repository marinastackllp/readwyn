#![cfg(unix)]

use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn root(test: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("ryn-kobo-sec-s29-2-{}-{test}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn sec_book_files_does_not_follow_a_link_loop() {
    let root = root("loop");
    fs::write(root.join("x.epub"), b"book").unwrap();
    let link = root.join("a");
    if fs::symlink_metadata(&link).is_err() {
        std::os::unix::fs::symlink(".", &link).unwrap();
    }

    let walk_root = root.clone();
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
