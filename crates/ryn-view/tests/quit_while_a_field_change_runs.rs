use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use ryn_api::{ApiResult, BookId, LibraryId, PartialBackend, ReadingStatus};
use ryn_view::book::actions::send_field_change;
use ryn_view::book::{BookChange, BookField, FieldChangeApplied};
use ryn_view::many::actions::set_selection_status;
use ryn_view::many::state::SelectionTarget;
use ryn_view::open_stores::{OpenStore, OpenStores};
use ryn_view::state::ViewState;

/// The store of 3 runs until `go` gives a signal.
struct SlowLibrary {
    runs: Sender<()>,
    go: Mutex<Receiver<()>>,
    stored: Mutex<Vec<Option<u8>>>,
}

impl PartialBackend for SlowLibrary {
    fn set_rating(&self, _: &LibraryId, _: BookId, rating: Option<u8>) -> ApiResult<()> {
        if rating == Some(3) {
            self.runs.send(()).unwrap();
            // The time is only for a fault: without the signal the test fails and does not hang.
            let go = self.go.lock().unwrap();
            go.recv_timeout(Duration::from_secs(30)).unwrap();
        }
        self.stored.lock().unwrap().push(rating);
        Ok(())
    }
}

#[test]
fn the_end_waits_for_the_store_that_runs_and_stores_the_newest_value_last() {
    for (newer, stored) in [(None, vec![Some(3)]), (Some(4), vec![Some(3), Some(4)])] {
        let ((runs, running), (go, wait)) = (channel(), channel());
        let library = SlowLibrary {
            runs,
            go: Mutex::new(wait),
            stored: Mutex::default(),
        };
        let stores = OpenStores::default();
        let mut state = ViewState::default();
        state.library.current = Some(LibraryId("lib".into()));
        state.book.selected = Some(BookId(7));
        let first = state
            .begin_field_change(&stores, BookChange::Rating(Some(3)))
            .expect("a book is selected");
        if newer.is_some() {
            assert_eq!(
                state.begin_field_change(&stores, BookChange::Rating(newer)),
                None
            );
        }
        thread::scope(|scope| {
            scope.spawn(|| send_field_change(&library, &first).unwrap());
            running.recv_timeout(Duration::from_secs(30)).unwrap();
            let end = scope.spawn(|| stores.take_at_end().run(&library));
            // An end that does not wait is over before many later threads are.
            let is_over = (0..1_000).any(|_| {
                thread::spawn(|| {}).join().unwrap();
                end.is_finished()
            });
            go.send(()).unwrap();
            assert!(!is_over, "the end does not wait for the store: {newer:?}");
        });
        assert_eq!(*library.stored.lock().unwrap(), stored);
    }
}

/// The store of "Reading" runs until `go` gives a signal.
struct SlowStatus {
    runs: Sender<()>,
    go: Mutex<Receiver<()>>,
    stored: Mutex<Vec<String>>,
}

impl PartialBackend for SlowStatus {
    fn set_rating(&self, _: &LibraryId, book: BookId, _: Option<u8>) -> ApiResult<()> {
        let mut stored = self.stored.lock().unwrap();
        stored.push(format!("rating of {}", book.0));
        Ok(())
    }

    fn set_review_spoilers(&self, _: &LibraryId, book: BookId, _: bool) -> ApiResult<()> {
        let mut stored = self.stored.lock().unwrap();
        stored.push(format!("spoilers of {}", book.0));
        Ok(())
    }

    fn record_progress(&self, _: &LibraryId, book: BookId, _: f32) -> ApiResult<()> {
        let mut stored = self.stored.lock().unwrap();
        stored.push(format!("progress of {}", book.0));
        Ok(())
    }

    fn set_status(&self, _: &LibraryId, _: BookId, status: Option<ReadingStatus>) -> ApiResult<()> {
        if status == Some(ReadingStatus::CurrentlyReading) {
            self.runs.send(()).unwrap();
            let go = self.go.lock().unwrap();
            go.recv_timeout(Duration::from_secs(30)).unwrap();
        }
        self.stored.lock().unwrap().push(format!("one {status:?}"));
        Ok(())
    }

    fn set_books_status(
        &self,
        library: &LibraryId,
        _: &[BookId],
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        let mut stored = self.stored.lock().unwrap();
        stored.push(format!("many of {library} {status:?}"));
        Ok(())
    }
}

fn many(stores: &OpenStores, library: &str) -> OpenStore<ApiResult<()>> {
    let target = SelectionTarget {
        library: LibraryId(library.into()),
        books: vec![BookId(7), BookId(8)],
    };
    stores.begin_change(target.change_of(vec![BookField::Status]), move |backend| {
        set_selection_status(backend, &target, Some(ReadingStatus::Read))
    })
}

/// The user changes one book two times, then many books, and then the one book again if `newest`.
/// The call of the first change and the call of the many books run.
fn stored_in_order(quits: bool, newest: bool) -> Vec<String> {
    let ((runs, running), (go, wait)) = (channel(), channel());
    let library = SlowStatus {
        runs,
        go: Mutex::new(wait),
        stored: Mutex::default(),
    };
    let stores = OpenStores::default();
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("lib".into()));
    state.book.selected = Some(BookId(7));
    let mut change = |status| state.begin_field_change(&stores, BookChange::Status(status));
    let first = change(Some(ReadingStatus::CurrentlyReading)).expect("a book is selected");
    assert_eq!(change(None), None, "it waits for the first");
    let many = many(&stores, "lib");
    if newest {
        assert_eq!(change(Some(ReadingStatus::DidNotFinish)), None);
    }
    thread::scope(|scope| {
        scope.spawn(|| send_field_change(&library, &first).unwrap());
        running.recv_timeout(Duration::from_secs(30)).unwrap();
        let many = scope.spawn(|| many.store(&library).unwrap());
        let end = quits.then(|| scope.spawn(|| stores.take_at_end().run(&library)));
        // A call that does not wait is over before many later threads are.
        let is_over = (0..1_000).any(|_| {
            thread::spawn(|| {}).join().unwrap();
            many.is_finished() || end.as_ref().is_some_and(|end| end.is_finished())
        });
        go.send(()).unwrap();
        assert!(!is_over, "a newer change does not wait for the older one");
    });
    // The reply of the first change comes, and then the call of the change that waited.
    if let FieldChangeApplied::Next(next) = state.apply_field_change(&first, Ok(())) {
        send_field_change(&library, &next).unwrap();
    }
    library.stored.into_inner().unwrap()
}

#[test]
fn a_change_of_many_books_is_stored_after_an_older_change_that_waits() {
    for quits in [true, false] {
        assert_eq!(
            stored_in_order(quits, false),
            [
                "one Some(CurrentlyReading)",
                "one None",
                "many of lib Some(Read)"
            ],
            "quits: {quits}"
        );
    }
}

#[test]
fn the_newest_change_of_a_book_is_stored_after_a_change_of_many_books() {
    for quits in [true, false] {
        assert_eq!(
            stored_in_order(quits, true),
            [
                "one Some(CurrentlyReading)",
                "many of lib Some(Read)",
                "one Some(DidNotFinish)"
            ],
            "quits: {quits}"
        );
    }
}

#[test]
fn a_change_does_not_wait_for_the_books_of_another_library() {
    let ((runs, _running), (_go, wait)) = (channel(), channel());
    let library = SlowStatus {
        runs,
        go: Mutex::new(wait),
        stored: Mutex::default(),
    };
    let stores = OpenStores::default();
    let _open = many(&stores, "first");
    many(&stores, "second").store(&library).unwrap();
    let stored = library.stored.lock().unwrap().clone();
    assert_eq!(stored, ["many of second Some(Read)"]);
}

/// The library can set the progress to 0 with the status "Reading", and the status with a rating.
#[test]
fn a_change_waits_only_for_an_older_change_of_the_same_value_of_the_same_book() {
    let ((runs, running), (go, wait)) = (channel(), channel());
    let library = SlowStatus {
        runs,
        go: Mutex::new(wait),
        stored: Mutex::default(),
    };
    let stores = OpenStores::default();
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("lib".into()));
    let mut change = |book, change| {
        state.book.selected = Some(BookId(book));
        let request = state.begin_field_change(&stores, change);
        request.expect("each change is of another field or book")
    };
    let status = change(7, BookChange::Status(Some(ReadingStatus::CurrentlyReading)));
    let waits = [
        change(7, BookChange::Progress(40.0)),
        change(7, BookChange::Rating(Some(3))),
    ];
    let others = [
        change(7, BookChange::Spoilers(true)),
        change(8, BookChange::Status(Some(ReadingStatus::Read))),
        change(8, BookChange::Progress(40.0)),
    ];
    thread::scope(|scope| {
        scope.spawn(|| send_field_change(&library, &status).unwrap());
        running.recv_timeout(Duration::from_secs(30)).unwrap();
        for waits in &waits {
            scope.spawn(|| send_field_change(&library, waits).unwrap());
        }
        for other in &others {
            send_field_change(&library, other).unwrap();
        }
        go.send(()).unwrap();
    });
    let mut stored = library.stored.into_inner().unwrap();
    // The two that waited run at the same time.
    stored[4..].sort();
    assert_eq!(
        stored,
        [
            "spoilers of 7",
            "one Some(Read)",
            "progress of 8",
            "one Some(CurrentlyReading)",
            "progress of 7",
            "rating of 7"
        ]
    );
}
