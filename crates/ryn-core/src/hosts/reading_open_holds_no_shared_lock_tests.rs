use std::sync::{Arc, mpsc};

use ryn_api::calls::*;
use ryn_fixtures::books::BookSpec;
use ryn_reading::reader::doors::open_doc_recent;

use crate::test_support::{WAIT, add_epub, core, pause_first_open};

#[test]
fn an_open_that_waits_for_the_store_of_one_library_does_not_stop_the_opens_of_another() {
    let dir = tempfile::tempdir().unwrap();
    let core = core(&dir.path().join("home"));
    let a = core.create_library("Home").unwrap().id;
    let b = core.create_library("Other").unwrap().id;
    let book_a = add_epub(&core, dir.path(), &a, &BookSpec::new("Alpha", "Author"));
    let book_b = add_epub(&core, dir.path(), &b, &BookSpec::new("Beta", "Author"));
    core.stores.lock().remove(&a);
    let (waits, gate) = pause_first_open(&core, &a);
    let (core, a, b) = (&core, &a, &b);

    std::thread::scope(|scope| {
        let gate = gate;
        let of_a = scope.spawn(move || core.as_reading().open_doc(a, book_a).is_ok());
        waits
            .recv_timeout(WAIT)
            .expect("the open of the book of library A did not come to the store of A");
        let (done_tx, done_rx) = mpsc::channel();
        scope.spawn(move || {
            let _ = done_tx.send(open_doc_recent(core.as_reading(), b, book_b).is_ok());
        });
        let answered = done_rx.recv_timeout(WAIT);
        drop(gate);
        assert_eq!(
            answered,
            Ok(true),
            "the open of a book of library B did not answer within 10 s while an open of a book \
             of library A waited for the store of A: `doc` of ryn-reading holds the slot of the \
             reader, which every library shares, across `with_store`"
        );
        assert!(of_a.join().unwrap(), "the open of the book of library A");
    });
    let (first, _) = open_doc_recent(core.as_reading(), b, book_b).unwrap();
    let (second, _) = open_doc_recent(core.as_reading(), b, book_b).unwrap();
    assert!(Arc::ptr_eq(&first, &second));
}
