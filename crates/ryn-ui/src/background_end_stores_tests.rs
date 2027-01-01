use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Barrier, Condvar, Mutex};
use std::time::{Duration, Instant};

use ryn_api::health::BookMerge;
use ryn_api::{ApiResult, BookId, ChangedNote, HighlightChange, HighlightColor, LibraryId};
use ryn_test_rules::waits::until_the_other_threads_wait;
use ryn_view::book::actions::begin_highlight_edit;
use ryn_view::book::picked_colours::PickedColours;
use ryn_view::book::state::{BookTarget, NoteEdit};
use ryn_view::book::{BookChange, BookField};
use ryn_view::health::DuplicateMergeRequest;
use ryn_view::health::actions::begin_merge;
use ryn_view::open_stores::{OpenStore, Touched};
use ryn_view::state::ViewState;

use super::*;

const LONG: Duration = Duration::from_secs(10);

struct Library;

impl ryn_api::PartialBackend for Library {}

#[test]
fn the_end_of_the_app_goes_on_after_the_limit_if_a_store_does_not_end() {
    let limit = Duration::from_millis(50);
    let stores = OpenStores::with_limit(limit);
    let (go, wait) = channel::<()>();
    let _store = stores.begin(move |_| wait.recv());
    let backend: Arc<dyn Backend> = Arc::new(Library);
    let end = || {
        let began = Instant::now();
        end_stores(&stores, &backend);
        began.elapsed()
    };
    assert!(end() >= limit);
    let fastest = (0..5).map(|_| end()).min();
    assert!(fastest < Some(limit), "the next end waits again");
    drop(go);
}

#[test]
fn the_end_of_the_app_waits_until_each_store_ended() {
    let stores = OpenStores::with_limit(Duration::from_secs(600));
    let (ends, end) = channel();
    for number in 0..3 {
        let ends = ends.clone();
        drop(stores.begin(move |_| ends.send(number)));
    }
    let backend: Arc<dyn Backend> = Arc::new(Library);
    end_stores(&stores, &backend);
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
    let stores = OpenStores::with_limit(Duration::ZERO);
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("lib".into()));
    for book in [1, 2] {
        state.book.selected = Some(BookId(book));
        let begun = state.begin_field_change(&stores, BookChange::Rating(Some(3)));
        assert!(begun.is_some());
    }
    let library = Arc::new(Ratings(store, Mutex::default()));
    let backend: Arc<dyn Backend> = library.clone();
    end_stores(&stores, &backend);
    let mut rated = library.1.lock().unwrap().clone();
    rated.sort_unstable();
    rated
}

#[test]
fn the_limit_ends_no_change_of_a_book() {
    ryn_test_rules::own_process!();
    assert_eq!(rated_at_the_end(until_the_other_threads_wait), [1, 2]);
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
    from.recv_timeout(LONG).ok()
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
struct Slow {
    merge_ends_last: bool,
    stored: Mutex<Vec<String>>,
    changed: Condvar,
}

impl Slow {
    fn stores(&self, change: impl Into<String>) -> ApiResult<()> {
        until_the_other_threads_wait();
        self.stored.lock().unwrap().push(change.into());
        self.changed.notify_all();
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
    ) -> ApiResult<ChangedNote> {
        let stored = self.stores(format!("{:?}", change.color.unwrap()));
        stored.map(|()| ChangedNote::default())
    }
    fn delete_highlight(&self, _: &LibraryId, _: BookId, _: &str) -> ApiResult<()> {
        self.stores("deleted in the reader")
    }
    fn merge_duplicates(&self, _: &LibraryId, _: &BookMerge) -> ApiResult<()> {
        if self.merge_ends_last {
            let stored = self.stored.lock().unwrap();
            let waits = |stored: &mut Vec<String>| stored.len() < 3;
            let wait = self.changed.wait_timeout_while(stored, LONG, waits);
            drop(wait.unwrap());
        }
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
        drop(begin_highlight_edit(
            stores,
            &PickedColours::default(),
            target.clone(),
            edit,
        ));
    }
    let merge = BookMerge {
        keep: BookId(1),
        others: vec![BookId(2)],
        files: Vec::new(),
        progress: None,
    };
    let request = DuplicateMergeRequest {
        library: target.library.clone(),
        merge,
        title: String::new(),
    };
    drop(begin_merge(stores, request));
    let touched = Touched::highlight(&target, "one");
    stores.begin_in_turn(touched, move |backend| {
        backend.delete_highlight(&target.library, target.book, "one")
    })
}

const IN_ORDER: [&str; 4] = ["Pink", "Blue", "merged", "deleted in the reader"];

fn stored_at_the_end_by(library: Slow, limit: Duration) -> Vec<String> {
    let (stores, library) = (OpenStores::with_limit(limit), Arc::new(library));
    drop(changes_of_one_highlight(&stores));
    let backend: Arc<dyn Backend> = library.clone();
    end_stores(&stores, &backend);
    library.stored.lock().unwrap().clone()
}

#[test]
fn the_end_of_the_app_keeps_each_change_of_a_slow_library_in_the_order_of_the_user() {
    ryn_test_rules::own_process!();
    let stored = stored_at_the_end_by(Slow::default(), Duration::from_secs(600));
    assert_eq!(stored, IN_ORDER);
}

#[test]
fn a_change_that_takes_longer_than_the_limit_loses_no_change() {
    ryn_test_rules::own_process!();
    let library = Slow {
        merge_ends_last: true,
        ..Slow::default()
    };
    let mut stored = stored_at_the_end_by(library, Duration::from_millis(50));
    assert_eq!(stored[3], "merged");
    stored.sort_unstable();
    assert_eq!(stored, ["Blue", "Pink", "deleted in the reader", "merged"]);
}

#[test]
fn a_change_whose_call_comes_first_waits_for_the_older_changes_of_the_highlight() {
    ryn_test_rules::own_process!();
    let (stores, library) = (OpenStores::default(), Slow::default());
    let newest = changes_of_one_highlight(&stores);
    newest.store(&library).unwrap();
    assert_eq!(*library.stored.lock().unwrap(), IN_ORDER);
}

struct Quit {
    stores: OpenStores,
    stores_one: Sender<&'static str>,
    stored: Receiver<&'static str>,
    library: LibraryId,
}

impl Quit {
    fn after(limit: Duration) -> Quit {
        let (stores_one, stored) = channel();
        Quit {
            stores: OpenStores::with_limit(limit),
            stores_one,
            stored,
            library: LibraryId("lib".into()),
        }
    }

    fn change(&self, name: &'static str) -> impl FnOnce(&dyn Backend) + Send + use<> {
        let stored = self.stores_one.clone();
        move |_| stored.send(name).unwrap()
    }

    fn slow_change(&self, name: &'static str) -> impl FnOnce(&dyn Backend) + Send + use<> {
        let change = self.change(name);
        move |backend| {
            until_the_other_threads_wait();
            change(backend);
        }
    }

    fn colour(&self) -> Touched {
        let target = BookTarget {
            library: self.library.clone(),
            book: BookId(1),
        };
        Touched::highlight(&target, "one")
    }

    fn removal(&self) -> Touched {
        Touched::whole_books(&self.library, [BookId(1)])
    }

    fn rating(&self) -> Touched {
        Touched::fields(&self.library, [BookId(1)], vec![BookField::Rating])
    }

    fn stored_at_the_end(&self, count: usize) -> Vec<&'static str> {
        let stores = self.stores.clone();
        std::thread::spawn(move || {
            let backend: Arc<dyn Backend> = Arc::new(Library);
            end_stores(&stores, &backend);
        });
        (0..count)
            .map_while(|_| within_10_s(&self.stored))
            .collect()
    }
}

#[test]
fn a_change_that_hangs_holds_no_newer_change() {
    ryn_test_rules::own_process!();
    for a_call_waits in [false, true] {
        let quit = Quit::after(Duration::from_millis(400));
        let (go, hangs) = channel::<()>();
        let stores = &quit.stores;
        let hung = stores.begin_change_without_limit(quit.colour(), move |_| hangs.recv());
        let blue = stores.begin_change_without_limit(quit.colour(), quit.change("blue"));
        drop(stores.begin_change_without_limit(quit.colour(), quit.change("green")));
        drop(stores.begin_in_turn(quit.colour(), quit.change("mark")));
        drop(stores.begin(quit.change("place")));
        drop(stores.begin_last(quit.removal(), quit.change("removal")));
        if a_call_waits {
            std::thread::spawn(move || blue.run(&Library));
            until_the_other_threads_wait();
        }
        let mut stored = quit.stored_at_the_end(5);
        assert!(stored.contains(&"place"), "{stored:?}");
        stored.retain(|name| *name != "place");
        assert_eq!(
            stored,
            ["blue", "green", "mark", "removal"],
            "a call waits: {a_call_waits}"
        );
        drop((go, hung));
    }
}

#[test]
fn a_slow_change_of_a_field_comes_before_the_newer_ones_and_before_a_held_removal() {
    ryn_test_rules::own_process!();
    let quit = Quit::after(Duration::ZERO);
    let stores = &quit.stores;
    drop(stores.begin_change_without_limit(quit.rating(), quit.slow_change("3 stars")));
    drop(stores.begin_change_without_limit(quit.rating(), quit.slow_change("4 stars")));
    drop(stores.begin_last(quit.removal(), quit.change("removal")));
    assert_eq!(quit.stored_at_the_end(3), ["3 stars", "4 stars", "removal"]);
}

#[test]
fn a_held_removal_runs_if_the_status_of_the_book_hangs() {
    let (quit, (go, hangs)) = (Quit::after(Duration::ZERO), channel::<()>());
    let status = Touched::fields(&quit.library, [BookId(1)], vec![BookField::Status]);
    let hung = (quit.stores).begin_change(status, move |_| hangs.recv());
    drop(
        quit.stores
            .begin_last(quit.removal(), quit.change("removal")),
    );
    assert_eq!(quit.stored_at_the_end(1), ["removal"]);
    drop((go, hung));
}

#[test]
fn a_held_removal_comes_after_a_slow_status_while_a_field_of_another_book_is_stored() {
    ryn_test_rules::own_process!();
    let quit = Quit::after(Duration::ZERO);
    let stores = &quit.stores;
    let field = |book, field| Touched::fields(&quit.library, [BookId(book)], vec![field]);
    let (status, rating) = (quit.slow_change("status"), quit.slow_change("rating"));
    let (ends, has_ended) = channel();
    drop(
        stores.begin_change(field(1, BookField::Status), move |backend| {
            status(backend);
            ends.send(()).unwrap();
        }),
    );
    let of_another_book = field(2, BookField::Rating);
    drop(
        stores.begin_change_without_limit(of_another_book, move |backend| {
            has_ended.recv().unwrap();
            rating(backend);
        }),
    );
    drop(stores.begin_last(quit.removal(), quit.change("removal")));
    assert_eq!(quit.stored_at_the_end(3), ["status", "rating", "removal"]);
}

#[test]
fn a_mark_in_the_reader_is_stored_if_an_older_mark_or_colour_hangs() {
    ryn_test_rules::own_process!();
    for colour_hangs in [false, true] {
        let quit = Quit::after(Duration::from_millis(100));
        let ((go, hangs), (go_on, waits)) = (channel::<()>(), channel::<()>());
        let stores = &quit.stores;
        let colour = quit.change("colour");
        let calls = [
            stores.begin_in_turn(quit.colour(), move |_| {
                let _ = hangs.recv();
            }),
            stores.begin_change_without_limit(quit.colour(), move |backend| {
                if colour_hangs {
                    let _ = waits.recv();
                }
                colour(backend);
            }),
            stores.begin_in_turn(quit.colour(), quit.change("mark")),
        ];
        for call in calls {
            std::thread::spawn(move || call.run(&Library));
            until_the_other_threads_wait();
        }
        let stored: &[&str] = if colour_hangs {
            &["mark"]
        } else {
            &["colour", "mark"]
        };
        assert_eq!(quit.stored_at_the_end(stored.len()), stored);
        drop((go, go_on));
    }
}

#[test]
fn the_end_waits_for_covers_that_a_change_of_one_of_the_books_went_past() {
    ryn_test_rules::own_process!();
    let quit = Quit::after(Duration::from_millis(400));
    let stores = &quit.stores;
    let covers = |books: &[u64]| {
        let books: Vec<_> = books.iter().copied().map(BookId).collect();
        Touched::covers(&quit.library, &books)
    };
    let each = quit.slow_change("three covers");
    let (goes_past, has_gone_past) = channel();
    let (begins, has_begun) = channel();
    let running = stores.begin_change_without_limit(covers(&[1, 2, 3]), move |backend| {
        begins.send(()).unwrap();
        has_gone_past.recv().unwrap();
        each(backend);
    });
    std::thread::spawn(move || running.run(&Library));
    // `until_the_other_threads_wait` sleeps on macOS: the covers hang before the end begins.
    has_begun.recv().unwrap();
    let one = quit.change("one cover");
    drop(
        stores.begin_change_without_limit(covers(&[1]), move |backend| {
            one(backend);
            goes_past.send(()).unwrap();
        }),
    );
    let voice = Touched::voice(&quit.library, BookId(1));
    drop(stores.begin_change_without_limit(voice, quit.change("voice")));
    end_stores(stores, &(Arc::new(Library) as Arc<dyn Backend>));
    let stored: Vec<_> = quit.stored.try_iter().collect();
    assert_eq!(stored, ["voice", "one cover", "three covers"]);
}
