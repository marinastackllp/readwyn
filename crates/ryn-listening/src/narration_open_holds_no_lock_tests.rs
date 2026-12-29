#![cfg(unix)]

use super::*;

use std::sync::mpsc;
use std::time::Duration;

use ryn_fixtures::narration::{self, Audio, Voice};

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
    let slow = dir.path().join("slow.epub");
    mkfifo(&slow);
    let missing = dir.path().join("missing.epub");
    let book = dir.path().join("book.epub");
    std::fs::write(&book, narration::epub_in(&Voice::Tone, Audio::Mp3).unwrap()).unwrap();
    let last = LastNarration::default();
    let (last, slow, book, missing) = (&last, &slow, &book, &missing);

    let (starts_tx, starts) = mpsc::channel();
    let (slow_tx, slow_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(move || {
            starts_tx.send(()).unwrap();
            let _ = slow_tx.send(last.of(slow).is_none());
        });
        starts.recv().unwrap();
        scope.spawn(move || {
            // The slow open starts at some time during these calls.
            for _ in 0..500 {
                assert!(last.of(missing).is_none());
            }
            let _ = done_tx.send(last.of(book).is_some());
        });
        let answered = done_rx.recv_timeout(Duration::from_secs(10));
        // A writer that closes at once ends the open of the pipe. Without it the scope never ends.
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
}
