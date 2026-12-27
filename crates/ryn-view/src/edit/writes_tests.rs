use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::task::{Context, Wake, Waker};

use ryn_api::PartialBackend;
use ryn_api::{
    ApiResult, Backend, BookId, Connection, Job, JobId, JobKind, JobState, LibraryId, LinkState,
};

use super::{DetailWrites, Written, why_only_a_copy};
use crate::book::{BookTarget, DetailRequest};
use crate::state::ViewState;

const BOOK: BookId = BookId(1);
const OTHER: BookId = BookId(2);

fn home() -> LibraryId {
    LibraryId("home".into())
}

fn books(books: &[BookId]) -> Written {
    Written::Books(books.to_vec())
}

fn state() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(home());
    let detail = crate::book::tests::middlemarch();
    state.book.selected = Some(detail.row.id);
    state.book.detail = Some(detail);
    state
}

fn is_old(state: &ViewState) -> bool {
    state.shows_old_details(BOOK, 0)
}

fn load(state: &mut ViewState) -> DetailRequest {
    state.detail_request(BOOK).expect("a library shows")
}

#[test]
fn the_details_are_old_from_the_start_of_a_write_to_the_first_load_after_its_end() {
    let mut state = state();
    let writes = state.book.detail_writes.clone();
    assert!(!is_old(&state));
    let writing = writes.begin(books(&[BOOK]));
    assert!(is_old(&state));
    let during = load(&mut state);
    drop(writing);
    state.page_took_details(&during, false);
    assert!(is_old(&state), "it began before the end");
    let after = load(&mut state);
    assert!(is_old(&state), "no answer came");
    state.page_took_details(&after, false);
    assert!(!is_old(&state));
}

#[test]
fn the_details_are_old_while_one_of_two_writes_runs() {
    let writes = DetailWrites::default();
    let first = writes.begin(books(&[BOOK]));
    let second = writes.begin(books(&[BOOK, OTHER]));
    drop(first);
    let between = writes.now();
    assert!(writes.runs(BOOK));
    assert!(writes.is_old(BOOK, between, between));
    drop(second);
    assert!(!writes.runs(BOOK));
    let after = writes.now();
    for book in [BOOK, OTHER] {
        assert!(writes.is_old(book, between, between), "{book:?}");
        assert!(!writes.is_old(book, after, after), "{book:?}");
    }
    assert!(!writes.is_old(BookId(3), 0, 0), "nothing wrote this book");
}

#[test]
fn a_write_that_can_change_any_book_asks_for_one_load_while_it_runs_and_one_after_its_end() {
    let writes = DetailWrites::default();
    let before = writes.now();
    let writing = writes.begin(Written::AnyBook);
    let asked = writes.ask();
    assert!(writes.is_old(BOOK, before, asked));
    assert!(!writes.runs(BOOK), "the sheet does not wait for the end");
    let during = writes.now();
    assert!(!writes.is_old(BOOK, during, asked));
    drop(writing);
    assert!(writes.is_old(BOOK, during, asked));
    let after = writes.now();
    assert!(!writes.is_old(BOOK, after, writes.ask()));
}

fn job(id: u64, kind: JobKind, state: JobState) -> Job {
    Job {
        state,
        ..Job::running(JobId(id), kind, &home(), 1)
    }
}

#[test]
fn an_import_that_runs_in_the_background_is_a_write_of_any_book_until_a_later_list_shows_its_end() {
    let running = || job(1, JobKind::Import, JobState::Running);
    let ends = [vec![job(1, JobKind::Import, JobState::Done)], Vec::new()];
    for end in ends {
        let writes = DetailWrites::default();
        let early_list = writes.now();
        writes.import_began(JobId(1));
        writes.jobs_listed(early_list, &[]);
        let loaded = writes.now();
        let is_old = || writes.is_old(BOOK, loaded, writes.ask());
        assert!(is_old(), "the early list does not show the import");
        writes.jobs_listed(writes.now(), &[running()]);
        assert!(is_old());
        writes.jobs_listed(writes.now(), &end);
        assert!(is_old(), "the load began before the end");
        let after = writes.now();
        assert!(!writes.is_old(BOOK, after, writes.ask()), "{end:?}");
    }
}

#[test]
fn an_import_that_another_app_began_is_a_write_and_a_job_that_only_finds_details_is_none() {
    for (kind, old) in [(JobKind::Import, true), (JobKind::FetchDetails, false)] {
        let writes = DetailWrites::default();
        let loaded = writes.now();
        writes.jobs_listed(writes.now(), &[job(1, kind, JobState::Running)]);
        assert_eq!(writes.is_old(BOOK, loaded, writes.ask()), old, "{kind:?}");
    }
}

struct Wakes(AtomicU32);

impl Wake for Wakes {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn the_end_of_the_last_write_of_a_book_wakes_what_waits_for_it() {
    let writes = DetailWrites::default();
    let writing = writes.begin(books(&[BOOK]));
    let wakes = Arc::new(Wakes(AtomicU32::new(0)));
    let waker = Waker::from(wakes.clone());
    let mut cx = Context::from_waker(&waker);
    let mut ended = Box::pin(writes.ended(BOOK));
    assert!(ended.as_mut().poll(&mut cx).is_pending());
    assert_eq!(wakes.0.load(Ordering::Relaxed), 0);
    drop(writing);
    assert_eq!(wakes.0.load(Ordering::Relaxed), 1);
    assert!(ended.as_mut().poll(&mut cx).is_ready());
}

#[test]
fn the_offline_copy_is_as_old_as_the_last_answer_of_its_own_library() {
    let mut state = state();
    let of = |library: &str| BookTarget {
        library: LibraryId(library.into()),
        book: BOOK,
    };
    state.book.detail_writes.ask();
    let began = state.book.detail_writes.ask();
    assert_eq!(state.time_of_details(&of("home"), began, true), 0);
    assert_eq!(state.time_of_details(&of("home"), began, false), began);
    assert_eq!(state.time_of_details(&of("home"), began + 5, true), began);
    assert_eq!(state.time_of_details(&of("work"), began, true), 0);
}

#[test]
fn a_late_reload_of_the_highlights_brings_the_old_details_back() {
    for reload_is_late in [true, false] {
        let mut state = state();
        let detail = crate::book::tests::middlemarch();
        state.build_highlights(&detail);
        let early = state.annotations_request().expect("the highlights show");
        drop(state.book.detail_writes.begin(books(&[BOOK])));
        let after = load(&mut state);
        state.page_took_details(&after, false);
        let reload = if reload_is_late {
            early
        } else {
            state.annotations_request().expect("the highlights show")
        };
        state.apply_reloaded_annotations(detail, &reload);
        assert_eq!(is_old(&state), reload_is_late);
    }
}

struct Linked(LinkState);

impl PartialBackend for Linked {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection {
            state: self.0.clone(),
            message: Some("The study is away.".into()),
            ..Connection::this_mac("study")
        })
    }
}

#[test]
fn an_answer_is_only_a_copy_if_the_other_computer_is_away() {
    let away = why_only_a_copy(&Linked(LinkState::Unreachable) as &dyn Backend);
    assert_eq!(away.as_deref(), Some("The study is away."));
    let here = why_only_a_copy(&Linked(LinkState::Connected) as &dyn Backend);
    assert_eq!(here, None);
}
