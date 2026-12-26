use std::sync::mpsc::{Receiver, channel};
use std::sync::{Barrier, Mutex};
use std::time::{Duration, Instant};

use ryn_api::health::BookMerge;
use ryn_api::{ApiResult, BookId, HighlightChange, HighlightColor, LibraryId};
use ryn_view::book::BookChange;
use ryn_view::book::actions::begin_highlight_edit;
use ryn_view::book::state::{BookTarget, NoteEdit};
use ryn_view::health::DuplicateMergeRequest;
use ryn_view::health::actions::begin_merge;
use ryn_view::open_stores::Touched;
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

struct Ratings<F>(F, Mutex<Vec<u64>>);

impl<F: Fn() + Send + Sync> ryn_api::PartialBackend for Ratings<F> {
    fn set_rating(&self, _: &LibraryId, book: BookId, _: Option<u8>) -> ApiResult<()> {
        (self.0)();
        self.1.lock().unwrap().push(book.0);
        Ok(())
    }
}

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

#[derive(Default)]
struct Slow(Mutex<Vec<String>>);

impl Slow {
    fn stores(&self, change: impl Into<String>) -> ApiResult<()> {
        std::thread::sleep(Duration::from_millis(100));
        self.0.lock().unwrap().push(change.into());
        Ok(())
    }
}

impl ryn_api::PartialBackend for Slow {
    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        change: &HighlightChange,
    ) -> ApiResult<()> {
        self.stores(format!("{:?}", change.color.unwrap()))
    }
    fn delete_highlight(&self, _: &LibraryId, _: BookId, _: &str) -> ApiResult<()> {
        self.stores("deleted in the reader")
    }
    fn merge_duplicates(&self, _: &LibraryId, _: &BookMerge) -> ApiResult<()> {
        std::thread::sleep(Duration::from_millis(700));
        self.stores("merged")
    }
}

fn changes_of_one_highlight(stores: &OpenStores) -> OpenStore<ApiResult<()>> {
    let target = BookTarget {
        library: LibraryId("lib".into()),
        book: BookId(1),
    };
    for colour in [HighlightColor::Pink, HighlightColor::Blue] {
        let edit = NoteEdit {
            id: "one".into(),
            change: HighlightChange::color(colour),
        };
        drop(begin_highlight_edit(stores, target.clone(), edit));
    }
    let merge = BookMerge {
        keep: BookId(1),
        others: vec![BookId(2)],
        files: Vec::new(),
    };
    let request = DuplicateMergeRequest {
        library: target.library.clone(),
        merge,
        title: String::new(),
    };
    drop(begin_merge(stores, request));
    let touched = Touched::mark_in_reader(&target.library, target.book);
    stores.begin_in_turn(touched, move |backend| {
        backend.delete_highlight(&target.library, target.book, "one")
    })
}

const IN_ORDER: [&str; 4] = ["Pink", "Blue", "merged", "deleted in the reader"];

#[test]
fn the_end_of_the_app_keeps_each_change_of_a_slow_library_in_the_order_of_the_user() {
    let (stores, library) = (OpenStores::default(), Arc::new(Slow::default()));
    drop(changes_of_one_highlight(&stores));
    let backend: Arc<dyn Backend> = library.clone();
    end_stores(&stores, &backend, Duration::from_millis(500));
    assert_eq!(*library.0.lock().unwrap(), IN_ORDER);
}

#[test]
fn a_change_whose_call_comes_first_waits_for_the_older_changes_of_the_highlight() {
    let (stores, library) = (OpenStores::default(), Slow::default());
    let newest = changes_of_one_highlight(&stores);
    newest.store(&library).unwrap();
    assert_eq!(*library.0.lock().unwrap(), IN_ORDER);
}
