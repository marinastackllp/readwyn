use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ryn_api::{ApiResult, BookId, LibraryId, PartialBackend, ReadingPosition, ReadingStatus};
use ryn_view::many::actions::set_selection_status;
use ryn_view::many::state::SelectionTarget;
use ryn_view::open_stores::{OpenStore, OpenStores};
use ryn_view::reader::place::{BookClose, CloseRequest};
use ryn_view::reader::source::Source;
use ryn_view::store_order::StoreOrder;

/// The first store runs until `go` gives a signal.
struct SlowLibrary {
    runs: Sender<()>,
    go: Mutex<Option<Receiver<()>>>,
    stored: Mutex<Vec<String>>,
}

impl SlowLibrary {
    fn store(&self, what: String) -> ApiResult<()> {
        let go = self.go.lock().unwrap().take();
        if let Some(go) = go {
            self.runs.send(()).unwrap();
            signal(&go);
        }
        self.stored.lock().unwrap().push(what);
        Ok(())
    }
}

impl PartialBackend for SlowLibrary {
    fn set_books_status(
        &self,
        _: &LibraryId,
        books: &[BookId],
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.store(format!("{} books {status:?}", books.len()))
    }

    fn set_reading_position(
        &self,
        _: &LibraryId,
        _: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        self.store(format!("place {}", position.offset))
    }

    fn close_reader(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        self.store("close".into())
    }
}

/// The time is only for a fault: without the signal the test fails and does not hang.
fn signal(from: &Receiver<()>) {
    from.recv_timeout(Duration::from_secs(30)).unwrap();
}

fn slow_library() -> (Arc<SlowLibrary>, Receiver<()>, Sender<()>) {
    let ((runs, running), (go, wait)) = (channel(), channel());
    let library = SlowLibrary {
        runs,
        go: Mutex::new(Some(wait)),
        stored: Mutex::default(),
    };
    (Arc::new(library), running, go)
}

fn status(stores: &OpenStores, status: Option<ReadingStatus>) -> OpenStore<ApiResult<()>> {
    let target = SelectionTarget {
        library: LibraryId("lib".into()),
        books: vec![BookId(1), BookId(2)],
    };
    stores.begin(move |backend| set_selection_status(backend, &target, status))
}

#[test]
fn the_end_waits_for_the_store_that_runs_and_then_runs_each_later_one_in_order() {
    let (library, running, go) = slow_library();
    let stores = OpenStores::default();
    let first = status(&stores, Some(ReadingStatus::CurrentlyReading));
    let second = status(&stores, Some(ReadingStatus::Read));
    let close = BookClose {
        note: None,
        save: None,
        close: CloseRequest {
            source: Source::Library(LibraryId("lib".into())),
            book: BookId(1),
            adding: false,
            spent: None,
            position: Some(ReadingPosition {
                chapter: "c.xhtml".into(),
                offset: 40,
            }),
        },
        turn: StoreOrder::default().next(),
    };
    let close = close.begin(&stores);
    thread::scope(|scope| {
        scope.spawn(|| first.store(&*library).unwrap());
        signal(&running);
        let end = scope.spawn(|| stores.take_at_end().run(&*library));
        // An end that does not wait is over before many later threads are.
        let is_over = (0..1_000).any(|_| {
            thread::spawn(|| {}).join().unwrap();
            end.is_finished()
        });
        go.send(()).unwrap();
        assert!(!is_over, "the end does not wait for the store");
    });
    let stored = [
        "2 books Some(CurrentlyReading)",
        "2 books Some(Read)",
        "place 40",
        "close",
    ];
    assert_eq!(*library.stored.lock().unwrap(), stored);
    // The background calls come after the end.
    second.store(&*library).unwrap();
    close.store.store(&*library).unwrap();
    assert_eq!(*library.stored.lock().unwrap(), stored);
    assert!(stores.take_at_end().is_empty());
}

#[test]
fn the_background_call_gets_the_reply_of_a_store_that_the_end_ran() {
    let (library, _running, _go) = slow_library();
    let stores = OpenStores::default();
    let store = stores.begin(|_| "the reply");
    stores.take_at_end().run(&*library);
    assert_eq!(store.run(&*library), Some("the reply"));
}

#[test]
fn the_list_keeps_no_store_that_ended() {
    let (library, _running, _go) = slow_library();
    let stores = OpenStores::default();
    let (first, second) = (stores.begin(|_| 1), stores.begin(|_| 2));
    assert_eq!(first.run(&*library), Some(1));
    assert!(!stores.take_at_end().is_empty());
    assert_eq!(second.run(&*library), Some(2));
    let third = stores.begin(|_| 3);
    assert_eq!(third.run(&*library), Some(3));
    assert!(stores.take_at_end().is_empty());
}
