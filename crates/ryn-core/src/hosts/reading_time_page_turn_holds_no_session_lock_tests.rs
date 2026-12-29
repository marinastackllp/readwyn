use super::*;

use std::sync::{Arc, mpsc};

use ryn_fixtures::books::BookSpec;
use ryn_reading::reading_time::doors;

use crate::test_support::{WAIT, core_with_a_book, pause_first_open};

#[test]
fn a_close_of_a_session_does_not_wait_for_a_page_turn_that_waits_for_the_store() {
    let spec = BookSpec::new("Page Book", "Author");
    let (_dir, core, library, book) = core_with_a_book(Arc::new(ryn_store::SystemClock), &spec);
    let owner = SessionOwner::ThisMac;
    let reader = core.open_reader_for(&owner, &library, book, false).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 1,
    };
    core.stores.lock().remove(&library);
    let (waits, gate) = pause_first_open(&core, &library);
    let (core, library, owner, position) = (&core, &library, &owner, &position);

    std::thread::scope(|scope| {
        let gate = gate;
        let turn = scope
            .spawn(move || doors::turn_page(core.as_reading(), owner, library, book, position));
        waits
            .recv_timeout(WAIT)
            .expect("the page turn did not come to the store");
        let (closed_tx, closed_rx) = mpsc::channel();
        scope.spawn(move || {
            let closed = doors::end_session(core.as_reading(), owner, library, book);
            let _ = closed_tx.send(closed.is_ok());
        });
        let closed = closed_rx.recv_timeout(WAIT);
        drop(gate);
        assert_eq!(
            closed,
            Ok(true),
            "the close of a reading session did not answer within 10 s while a page turn of the \
             session waited for the store: `turn_page` of ryn-reading holds the lock of the \
             session across `open_doc`"
        );
        let turned = turn.join().unwrap();
        assert!(matches!(turned, Ok(None)), "{turned:?}");
    });
}
