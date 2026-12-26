use std::sync::mpsc::{Receiver, channel};
use std::sync::{Barrier, Mutex};
use std::time::{Duration, Instant};

use ryn_api::{ApiResult, BookId, LibraryId};
use ryn_view::book::BookChange;
use ryn_view::state::ViewState;

use super::*;

struct Library;

impl ryn_api::PartialBackend for Library {}

#[test]
fn the_end_of_the_app_goes_on_after_the_limit_if_a_store_does_not_end() {
    let stores = OpenStores::default();
    let (go, wait) = channel::<()>();
    let _store = stores.begin(move |_| wait.recv());
    let backend: Arc<dyn Backend> = Arc::new(Library);
    let began = Instant::now();
    end_stores(&stores, &backend, Duration::from_millis(50));
    assert!(began.elapsed() >= Duration::from_millis(50));
    // The second end of a quit does not wait for it again.
    end_stores(&stores, &backend, Duration::from_secs(600));
    drop(go);
}

#[test]
fn the_end_of_the_app_waits_until_each_store_ended() {
    let stores = OpenStores::default();
    let (ends, end) = channel();
    for number in 0..3 {
        let ends = ends.clone();
        drop(stores.begin(move |_| ends.send(number)));
    }
    let backend: Arc<dyn Backend> = Arc::new(Library);
    end_stores(&stores, &backend, Duration::from_secs(600));
    assert_eq!(end.try_iter().collect::<Vec<_>>(), [0, 1, 2]);
}

/// `store` runs in each store of a rating.
struct Ratings<F>(F, Mutex<Vec<u64>>);

impl<F: Fn() + Send + Sync> ryn_api::PartialBackend for Ratings<F> {
    fn set_rating(&self, _: &LibraryId, book: BookId, _: Option<u8>) -> ApiResult<()> {
        (self.0)();
        self.1.lock().unwrap().push(book.0);
        Ok(())
    }
}

/// The user rates two books, and the app ends before a background call runs.
fn rated_at_the_end(store: impl Fn() + Send + Sync + 'static) -> Vec<u64> {
    let stores = OpenStores::default();
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("lib".into()));
    for book in [1, 2] {
        state.book.selected = Some(BookId(book));
        let begun = state.begin_field_change(&stores, BookChange::Rating(Some(3)));
        assert!(begun.is_some());
    }
    let library = Arc::new(Ratings(store, Mutex::default()));
    let backend: Arc<dyn Backend> = library.clone();
    end_stores(&stores, &backend, Duration::from_millis(50));
    let mut rated = library.1.lock().unwrap().clone();
    rated.sort_unstable();
    rated
}

#[test]
fn the_limit_ends_no_change_of_a_book() {
    let slow = || std::thread::sleep(Duration::from_millis(200));
    assert_eq!(rated_at_the_end(slow), [1, 2]);
}

#[test]
fn the_end_of_the_app_runs_changes_of_two_books_at_the_same_time() {
    let both = Arc::new(Barrier::new(2));
    let (met, meets) = channel();
    let rated = std::thread::spawn(move || {
        let rated = rated_at_the_end(move || {
            both.wait();
        });
        met.send(rated).unwrap();
    });
    // The time is only for a fault: two stores one after the other never meet.
    assert_eq!(within_10_s(&meets), Some(vec![1, 2]));
    rated.join().unwrap();
}

fn within_10_s<T>(from: &Receiver<T>) -> Option<T> {
    from.recv_timeout(Duration::from_secs(10)).ok()
}

#[test]
fn the_limit_begins_again_when_a_store_ends() {
    let stores = OpenStores::default();
    let (ends, end) = channel();
    for number in 0..4 {
        let ends = ends.clone();
        drop(stores.begin(move |_| {
            std::thread::sleep(Duration::from_millis(200));
            ends.send(number)
        }));
    }
    let backend: Arc<dyn Backend> = Arc::new(Library);
    end_stores(&stores, &backend, Duration::from_millis(600));
    assert_eq!(end.try_iter().collect::<Vec<_>>(), [0, 1, 2, 3]);
}

#[test]
fn the_end_of_the_app_does_not_wait_for_a_store_that_panicked() {
    let (over, is_over) = channel();
    std::thread::spawn(move || {
        rated_at_the_end(|| panic!("a fault of the test"));
        over.send(()).unwrap();
    });
    assert_eq!(within_10_s(&is_over), Some(()));
}
