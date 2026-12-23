//! A page turn opens its book (the detail in the store, and the parse of the text) before
//! it takes the lock of its session (`turn_page` of `ryn-reading`). A close of the session
//! (`Core::release_libraries`, a reader that closes) then does not wait for a page turn
//! that waits for the store of the library, and the page turn finds the session ended.

use super::*;

use std::sync::Arc;

use std::sync::mpsc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_fixtures::books::BookSpec;

#[test]
fn a_close_of_a_session_does_not_wait_for_a_page_turn_that_waits_for_the_store() {
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::config::Paths::for_home(&dir.path().join("home"));
    let core = Core::new(
        paths,
        crate::Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap();
    core.ensure_a_library().unwrap();
    let library = core.libraries().unwrap()[0].id.clone();
    let file = dir.path().join("book.epub");
    std::fs::write(
        &file,
        ryn_fixtures::books::epub(&BookSpec::new("Page Book", "Author")),
    )
    .unwrap();
    let book = core.add_books(&library, &[file]).unwrap().added[0];
    let owner = SessionOwner::ThisMac;
    let reader = core.open_reader_for(&owner, &library, book, false).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 1,
    };
    let (core, library, owner, position) = (&core, &library, &owner, &position);

    let (held_tx, held_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let (turned_tx, turned_rx) = mpsc::channel();
    let (closed_tx, closed_rx) = mpsc::channel();
    std::thread::scope(|scope| {
        // A long step holds the store of the library, as a send or a compaction does.
        scope.spawn(move || {
            core.with_store(library, |_| {
                let _ = held_tx.send(());
                let _ = release_rx.recv();
                Ok(())
            })
            .unwrap();
        });
        held_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("the step did not take the store");
        // The page turn opens the book, so it waits for the store.
        scope.spawn(move || {
            let _ = turned_tx.send(ryn_reading::reading_time::doors::turn_page(
                core.as_reading(),
                owner,
                library,
                book,
                position,
            ));
        });
        std::thread::sleep(Duration::from_millis(300));
        // No page was stored: the close has no time to write, and needs no store.
        scope.spawn(move || {
            let _ = closed_tx.send(
                ryn_reading::reading_time::doors::end_session(
                    core.as_reading(),
                    owner,
                    library,
                    book,
                )
                .is_ok(),
            );
        });
        let closed = closed_rx.recv_timeout(Duration::from_secs(10));
        // Let the step end before the checks, so that every thread of the scope ends.
        let _ = release_tx.send(());
        match closed {
            Ok(ok) => assert!(ok, "the close of the session failed"),
            Err(_) => panic!(
                "the close of a reading session did not answer within 10 s while a page \
                 turn of the session waited for the store: turn_page of ryn-reading holds the lock \
                 of the session across open_doc"
            ),
        }
    });
    // The page turn came after the close: it counts nothing.
    let turned = turned_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the page turn did not end");
    assert!(matches!(turned, Ok(None)), "{turned:?}");
}
