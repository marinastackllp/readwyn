use std::sync::mpsc::{Receiver, Sender, channel};

use parking_lot::Mutex;
use ryn_api::{ApiResult, BookId, LibraryId, PartialBackend, ReadingPosition};
use ryn_test_rules::waits::until_the_other_threads_wait;
use ryn_view::reader::place::{
    BookClose, CloseRequest, PositionRequest, finish_close, save_position,
};
use ryn_view::reader::source::Source;
use ryn_view::store_order::StoreOrder;

struct SlowFirstStore {
    started: Sender<()>,
    go_on: Mutex<Option<Receiver<()>>>,
    stored: Mutex<Vec<u32>>,
}

impl PartialBackend for SlowFirstStore {
    fn set_reading_position(
        &self,
        _: &LibraryId,
        _: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        let first = self.go_on.lock().take();
        if let Some(go_on) = first {
            self.started.send(()).unwrap();
            go_on.recv().unwrap();
        }
        self.stored.lock().push(position.offset);
        Ok(())
    }

    fn close_reader(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        Ok(())
    }
}

#[test]
fn the_close_stores_its_place_after_a_store_that_still_runs() {
    ryn_test_rules::own_process!();
    let library = LibraryId("a".into());
    let book = BookId(7);
    let position = |offset| ReadingPosition {
        chapter: "c0.xhtml".into(),
        offset,
    };
    let (started, has_started) = channel();
    let (release, go_on) = channel();
    let backend = SlowFirstStore {
        started,
        go_on: Mutex::new(Some(go_on)),
        stored: Mutex::default(),
    };
    let order = StoreOrder::default();
    let turn = order.next();
    let request = PositionRequest {
        library: library.clone(),
        book,
        position: position(10),
    };
    std::thread::scope(|scope| {
        scope.spawn(|| turn.store(|| save_position(&backend, &request)));
        has_started.recv().unwrap();
        let close = BookClose {
            note: None,
            save: None,
            close: CloseRequest {
                source: Source::Library(library),
                book,
                adding: false,
                spent: None,
                added: None,
                position: Some(position(20)),
            },
            turn: order.next(),
        };
        let (closed, has_closed) = channel();
        let backend = &backend;
        scope.spawn(move || {
            finish_close(backend, &close).unwrap();
            let _ = closed.send(());
        });
        until_the_other_threads_wait();
        let early = has_closed.try_recv();
        release.send(()).unwrap();
        assert!(early.is_err(), "the close did not wait");
    });
    assert_eq!(*backend.stored.lock(), [10, 20]);
}
