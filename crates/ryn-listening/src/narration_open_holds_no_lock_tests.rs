//! The kept narration opens a book file without its lock (`LastNarration::of`): a file
//! that is slow to read (a book on a network volume that stalls) does not stop the
//! narration of another book.

#![cfg(unix)]

use super::*;

use std::sync::mpsc;
use std::time::Duration;

use ryn_fixtures::narration::{self, Voice};

fn mkfifo(path: &Path) {
    let status = std::process::Command::new("mkfifo")
        .arg(path)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn an_open_of_a_slow_file_does_not_stop_the_narration_of_another_book() {
    let dir = tempfile::tempdir().unwrap();
    // The open of a named pipe waits until a writer opens it.
    let slow = dir.path().join("slow.epub");
    mkfifo(&slow);
    let book = dir.path().join("book.epub");
    std::fs::write(&book, narration::epub(&Voice::Tone).unwrap()).unwrap();
    let last = LastNarration::default();
    let (last, slow, book) = (&last, &slow, &book);

    let (slow_tx, slow_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(move || {
            let _ = slow_tx.send(last.of(slow).is_none());
        });
        std::thread::sleep(Duration::from_millis(300));
        scope.spawn(move || {
            let _ = done_tx.send(last.of(book).is_some());
        });
        let answered = done_rx.recv_timeout(Duration::from_secs(10));
        // Let the slow open end: a writer that closes at once gives it the end of the
        // file, so the scope ends.
        drop(std::fs::OpenOptions::new().write(true).open(slow).unwrap());
        match answered {
            Ok(found) => assert!(found, "the book with media overlays gave no narration"),
            Err(_) => panic!(
                "the narration of a book did not answer within 10 s while the open of \
                 another book file waited: LastNarration::of holds its lock across \
                 BookNarration::open"
            ),
        }
    });
    assert!(slow_rx.recv().unwrap(), "an empty file gave a narration");
    // The open that ended last is kept; a book that opens again is the kept one.
    let first = last.of(book).unwrap();
    let again = last.of(book).unwrap();
    assert!(Arc::ptr_eq(&first, &again));
}
