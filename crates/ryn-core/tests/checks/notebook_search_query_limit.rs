//! The Notebook search (`Call::SearchHighlights`, `Level::Guest`) runs under the store lock
//! of the library. A long query from a paired Mac must not hold that lock for minutes:
//! every other call on that library would wait.
//!
//! The test makes a library with many highlights with notes, and searches it for a long
//! query of 32 MB (the header limit of the wire is 256 MB). A search that folds the query
//! once, or refuses a query over a cap, returns at once.

#[path = "../support/mod.rs"]
mod support;

use std::sync::mpsc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{BookId, ErrorKind, HighlightColor, NewHighlight};
use support::Env;

const PIRANESI: BookId = BookId(7);
const HIGHLIGHTS: usize = 300;
const QUERY_CHARS: usize = 32 << 20;

#[test]
fn sec_notebook_search_with_a_long_query_returns_quickly() {
    let (ready_tx, ready_rx) = mpsc::channel::<()>();
    let (done_tx, done_rx) = mpsc::channel::<Result<usize, String>>();
    std::thread::spawn(move || {
        let env = Env::new();
        let lib = env.imported();
        let quote = "My notes for the year filled two notebooks and part of a third.";
        let (start, end) = {
            let path = env.core.book_file(&lib, PIRANESI).unwrap();
            let book = ryn_formats::BookText::open(&path).unwrap();
            let reader = env.core.open_reader(&lib, PIRANESI).unwrap();
            let text = book.chapter(&reader.chapters[0]).unwrap().text();
            let at = text.find(quote).unwrap();
            let start = text[..at].chars().count() as u32;
            (start, start + quote.chars().count() as u32)
        };
        for _ in 0..HIGHLIGHTS {
            env.core
                .create_highlight(
                    &lib,
                    PIRANESI,
                    &NewHighlight {
                        chapter: 0,
                        start,
                        end,
                        color: HighlightColor::Yellow,
                        note: Some("A note of the guest test.".to_owned()),
                    },
                )
                .unwrap();
        }
        let query = "q".repeat(QUERY_CHARS);
        let _ = ready_tx.send(());
        let result = env
            .core
            .search_highlights(&lib, &query)
            .map(|hits| hits.len())
            .map_err(|e| format!("{e:?}"));
        let _ = done_tx.send(result);
    });
    ready_rx
        .recv_timeout(Duration::from_secs(300))
        .expect("the library with the highlights was not made");
    match done_rx.recv_timeout(Duration::from_secs(10)) {
        // A refused query (an error) is safe too: only the time counts.
        Ok(Ok(hits)) => assert_eq!(hits, 0, "a query of only 'q' matched a highlight"),
        Ok(Err(_)) => {}
        Err(mpsc::RecvTimeoutError::Timeout) => panic!(
            "the Notebook search for a query of {QUERY_CHARS} characters over {HIGHLIGHTS} \
             highlights with notes did not return in 10 s: the query is folded again for \
             each highlight and note while the store lock is held"
        ),
        Err(mpsc::RecvTimeoutError::Disconnected) => panic!("the Notebook search panicked"),
    }
}

/// The Notebook search takes a query of up to 1024 characters and refuses a longer one,
/// so that the work under the store lock is at most the size of the texts times 1024.
#[test]
fn sec_notebook_search_refuses_a_query_over_1024_characters() {
    let env = Env::new();
    let lib = env.imported();
    let hits = env
        .core
        .search_highlights(&lib, &"\u{e9}".repeat(1024))
        .expect("a query of 1024 characters was refused");
    assert!(hits.is_empty(), "a query of only 'é' matched a highlight");
    let error = env
        .core
        .search_highlights(&lib, &"\u{e9}".repeat(1025))
        .expect_err("a query of 1025 characters was not refused");
    assert_eq!(error.kind, ErrorKind::Invalid);
}
