use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use ryn_api::{ApiResult, BookId, LibraryId, PartialBackend};
use ryn_view::book::BookChange;
use ryn_view::book::actions::{send_field_change, store_field_changes_at_end};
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
        let mut state = ViewState::default();
        state.library.current = Some(LibraryId("lib".into()));
        state.book.selected = Some(BookId(7));
        let first = state
            .begin_field_change(BookChange::Rating(Some(3)))
            .expect("a book is selected");
        if newer.is_some() {
            assert_eq!(state.begin_field_change(BookChange::Rating(newer)), None);
        }
        thread::scope(|scope| {
            scope.spawn(|| send_field_change(&library, &first).unwrap());
            running.recv_timeout(Duration::from_secs(30)).unwrap();
            let end = scope.spawn(|| store_field_changes_at_end(&library, &mut state.book));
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
