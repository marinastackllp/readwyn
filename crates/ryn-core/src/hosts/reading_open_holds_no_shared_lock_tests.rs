//! The open of a book holds no lock that every library shares while it waits for the
//! store of its library or parses the book (`Core::doc`). A send or a compaction holds the
//! store of one library for minutes: the reader of another library still opens its books.

use super::*;

use std::sync::Arc;

use std::sync::mpsc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_fixtures::books::BookSpec;

fn new_core(dir: &tempfile::TempDir) -> Core {
    let paths = crate::config::Paths::for_home(&dir.path().join("home"));
    Core::new(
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
    .unwrap()
}

fn add_book(core: &Core, dir: &Path, library: &LibraryId, title: &str) -> BookId {
    let file = dir.join(format!("{title}.epub"));
    std::fs::write(
        &file,
        ryn_fixtures::books::epub(&BookSpec::new(title, "Author")),
    )
    .unwrap();
    let report = core.add_books(library, &[file]).unwrap();
    assert_eq!(report.added.len(), 1);
    report.added[0]
}

#[test]
fn an_open_that_waits_for_the_store_of_one_library_does_not_stop_the_opens_of_another() {
    let dir = tempfile::tempdir().unwrap();
    let core = new_core(&dir);
    core.ensure_a_library().unwrap();
    let a = core.libraries().unwrap()[0].id.clone();
    let b = core.create_library("Other").unwrap().id;
    let book_a = add_book(&core, dir.path(), &a, "Alpha");
    let book_b = add_book(&core, dir.path(), &b, "Beta");
    let (core, a, b) = (&core, &a, &b);

    let (held_tx, held_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let (done_tx, done_rx) = mpsc::channel();
    std::thread::scope(|scope| {
        // A long step holds the store of library A, as a send or a compaction does.
        scope.spawn(move || {
            core.with_store(a, |_| {
                let _ = held_tx.send(());
                let _ = release_rx.recv();
                Ok(())
            })
            .unwrap();
        });
        held_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("the step did not take the store of library A");
        // An open of a book of A waits for the store of A.
        scope.spawn(move || {
            let _ = core.as_reading().open_doc(a, book_a);
        });
        std::thread::sleep(Duration::from_millis(300));
        // An open of a book of B needs nothing of library A.
        scope.spawn(move || {
            let _ = done_tx.send(
                ryn_reading::reader::doors::open_doc_recent(core.as_reading(), b, book_b).is_ok(),
            );
        });
        let answered = done_rx.recv_timeout(Duration::from_secs(10));
        // Let the step end before the checks, so that every thread of the scope ends.
        let _ = release_tx.send(());
        match answered {
            Ok(ok) => assert!(ok, "the open of the book of library B failed"),
            Err(_) => panic!(
                "the open of a book of library B did not answer within 10 s while an open \
                 of a book of library A waited for the store of A: Core::doc holds the \
                 reader's slot, which every library shares, across with_store"
            ),
        }
    });
    // The book of A opened after the step, and the book of B is remembered.
    assert!(core.as_reading().open_doc(a, book_a).is_ok());
    let (first, _) =
        ryn_reading::reader::doors::open_doc_recent(core.as_reading(), b, book_b).unwrap();
    let (second, _) =
        ryn_reading::reader::doors::open_doc_recent(core.as_reading(), b, book_b).unwrap();
    assert!(Arc::ptr_eq(&first, &second));
}
