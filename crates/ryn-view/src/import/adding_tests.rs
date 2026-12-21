use ryn_api::{AddProgress, AddStep, ApiError, ApiResult, LibraryId, PartialBackend};

use super::*;
use crate::import::actions::poll_add_progress;

fn library() -> LibraryId {
    LibraryId("a".into())
}

fn progress(done: u32, total: u32, step: AddStep) -> AddProgress {
    AddProgress { done, total, step }
}

/// A state with one run of "Add books" in library "a" that got `progress` from a poll.
fn adding(progress: AddProgress) -> ViewState {
    let mut state = ViewState::default();
    state.begin_add(&library());
    let asked = state.add_poll().expect("a run goes on");
    state.apply_add_progress(&asked, Some(progress));
    state
}

fn shown(state: &ViewState) -> Option<(String, f32)> {
    state.busy_progress().map(|p| (p.line, p.percent))
}

#[test]
fn the_line_counts_the_file_in_work_and_the_meter_the_done_files() {
    let state = adding(progress(0, 12, AddStep::Reading));
    assert_eq!(shown(&state), Some(("Adding book 1 of 12".into(), 0.0)));
    let state = adding(progress(3, 12, AddStep::Reading));
    assert_eq!(shown(&state), Some(("Adding book 4 of 12".into(), 25.0)));
    let state = adding(progress(12, 12, AddStep::Reading));
    assert_eq!(shown(&state), Some(("Adding book 12 of 12".into(), 100.0)));
}

#[test]
fn the_step_chooses_the_line() {
    let state = adding(progress(2, 12, AddStep::Converting));
    assert_eq!(
        state.busy_progress().map(|p| p.line),
        Some("Converting book 3 of 12 to EPUB\u{a0}3".into())
    );
    let state = adding(progress(2, 12, AddStep::Uploading));
    assert_eq!(
        state.busy_progress().map(|p| p.line),
        Some("Uploading book 3 of 12".into())
    );
}

#[test]
fn no_line_before_the_first_progress_or_with_no_file() {
    let mut state = ViewState::default();
    assert_eq!(state.add_poll(), None);
    assert_eq!(state.busy_progress(), None);
    state.begin_add(&library());
    assert_eq!(state.add_poll().map(|p| p.library), Some(library()));
    assert_eq!(state.busy_progress(), None);
    let state = adding(progress(0, 0, AddStep::Reading));
    assert_eq!(state.busy_progress(), None);
}

#[test]
fn a_poll_without_progress_keeps_the_line() {
    let mut state = adding(progress(3, 12, AddStep::Reading));
    let asked = state.add_poll().expect("a run goes on");
    state.apply_add_progress(&asked, None);
    assert_eq!(shown(&state), Some(("Adding book 4 of 12".into(), 25.0)));
}

#[test]
fn a_reply_asked_before_a_run_ended_changes_nothing() {
    let mut state = ViewState::default();
    state.begin_add(&library());
    let asked = state.add_poll().expect("a run goes on");
    state.end_add();
    state.apply_add_progress(&asked, Some(progress(3, 12, AddStep::Reading)));
    assert_eq!(state.busy_progress(), None);
    assert_eq!(state.add_poll(), None);
}

#[test]
fn a_reply_asked_before_a_second_run_began_changes_nothing() {
    let mut state = adding(progress(3, 12, AddStep::Reading));
    let asked = state.add_poll().expect("a run goes on");
    state.begin_add(&library());
    state.apply_add_progress(&asked, Some(progress(5, 12, AddStep::Converting)));
    assert_eq!(shown(&state), Some(("Adding book 4 of 12".into(), 25.0)));
    let fresh = state.add_poll().expect("two runs go on");
    assert_ne!(fresh, asked);
    state.apply_add_progress(&fresh, Some(progress(5, 20, AddStep::Converting)));
    assert_eq!(
        shown(&state),
        Some(("Converting book 6 of 20 to EPUB\u{a0}3".into(), 25.0))
    );
}

#[test]
fn the_end_of_the_last_run_clears_the_progress() {
    let mut state = adding(progress(3, 12, AddStep::Reading));
    state.end_add();
    assert_eq!(state.busy_progress(), None);
    assert_eq!(state.add_poll(), None);
    // A run that begins later starts without the line of the run before.
    state.begin_add(&library());
    assert_eq!(state.busy_progress(), None);
}

#[test]
fn the_end_of_one_of_two_runs_keeps_the_poll() {
    let mut state = adding(progress(3, 12, AddStep::Reading));
    state.begin_add(&library());
    state.end_add();
    let asked = state.add_poll().expect("one run goes on");
    assert_eq!(asked.library, library());
    state.apply_add_progress(&asked, Some(progress(9, 12, AddStep::Reading)));
    assert_eq!(shown(&state), Some(("Adding book 10 of 12".into(), 75.0)));
    state.end_add();
    assert_eq!(state.add_poll(), None);
    assert_eq!(state.busy_progress(), None);
}

/// A backend that answers each poll with `answer`, and records the library of each poll.
struct Polled {
    answer: ApiResult<Option<AddProgress>>,
    asked: std::sync::Mutex<Vec<LibraryId>>,
}

impl Polled {
    fn new(answer: ApiResult<Option<AddProgress>>) -> Polled {
        Polled {
            answer,
            asked: std::sync::Mutex::new(Vec::new()),
        }
    }
}

impl PartialBackend for Polled {
    fn add_progress(&self, library: &LibraryId) -> ApiResult<Option<AddProgress>> {
        self.asked.lock().unwrap().push(library.clone());
        self.answer.clone()
    }
}

#[test]
fn a_poll_gives_the_progress_of_the_backend() {
    let asked = AddPoll {
        library: library(),
        seq: 1,
    };
    let backend = Polled::new(Ok(Some(progress(3, 12, AddStep::Uploading))));
    assert_eq!(
        poll_add_progress(&backend, &asked),
        Ok(Some(progress(3, 12, AddStep::Uploading)))
    );
    assert_eq!(*backend.asked.lock().unwrap(), vec![library()]);
    let backend = Polled::new(Ok(None));
    assert_eq!(poll_add_progress(&backend, &asked), Ok(None));
}

#[test]
fn a_failed_poll_gives_no_progress_and_no_error() {
    let asked = AddPoll {
        library: library(),
        seq: 1,
    };
    let backend = Polled::new(Err(ApiError::invalid("The server does not answer.")));
    assert_eq!(poll_add_progress(&backend, &asked), Ok(None));
}
