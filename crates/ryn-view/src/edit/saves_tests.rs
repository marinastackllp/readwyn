use ryn_api::PartialBackend;
use ryn_api::{ApiError, ApiResult, Backend, BookId, Connection, ErrorKind, LibraryId, LinkState};

use super::why_only_a_copy;
use crate::book::DetailRequest;
use crate::state::ViewState;

const BOOK: BookId = BookId(1);
const OTHER: BookId = BookId(2);
const SAVED: ApiResult<()> = Ok(());

fn home() -> LibraryId {
    LibraryId("home".into())
}

fn state() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(home());
    state.book.selected = Some(BOOK);
    state
}

fn ask(state: &mut ViewState) -> DetailRequest {
    state.detail_request(BOOK).expect("a library shows")
}

#[test]
fn the_details_are_old_from_the_start_of_a_save_to_the_first_load_after_its_end() {
    let mut state = state();
    assert!(!state.shows_old_details(BOOK));
    state.begin_details_save(&home(), &[BOOK]);
    assert!(state.shows_old_details(BOOK));
    let during = ask(&mut state);
    state.end_details_save(&home(), &[BOOK], &SAVED);
    state.details_read(&during);
    assert!(state.shows_old_details(BOOK), "it began before the end");
    let after = ask(&mut state);
    assert!(state.shows_old_details(BOOK), "no answer came");
    state.details_read(&after);
    assert!(!state.shows_old_details(BOOK));
}

#[test]
fn the_details_are_old_while_one_of_two_saves_runs() {
    let mut state = state();
    state.begin_details_save(&home(), &[BOOK]);
    state.begin_details_save(&home(), &[BOOK, OTHER]);
    state.end_details_save(&home(), &[BOOK], &SAVED);
    let between = ask(&mut state);
    state.details_read(&between);
    assert!(state.shows_old_details(BOOK));
    state.end_details_save(&home(), &[BOOK, OTHER], &SAVED);
    let after = ask(&mut state);
    state.details_read(&after);
    assert!(!state.shows_old_details(BOOK));
    assert!(state.shows_old_details(OTHER), "nothing read this book");
}

#[test]
fn only_a_save_that_can_be_stored_makes_the_details_old() {
    for (kind, old) in [
        (ErrorKind::Network, true),
        (ErrorKind::Other, false),
        (ErrorKind::Invalid, false),
        (ErrorKind::NotFound, false),
    ] {
        let mut state = state();
        state.begin_details_save(&home(), &[BOOK]);
        let refused: ApiResult<()> = Err(ApiError::new(kind, "no"));
        state.end_details_save(&home(), &[BOOK], &refused);
        assert_eq!(state.shows_old_details(BOOK), old, "{kind:?}");
    }
}

#[test]
fn a_save_does_not_make_the_same_number_in_another_library_old() {
    let mut state = state();
    state.begin_details_save(&home(), &[BOOK]);
    state.end_details_save(&home(), &[BOOK], &SAVED);
    state.library.current = Some(LibraryId("work".into()));
    assert!(!state.shows_old_details(BOOK));
    let of_work = ask(&mut state);
    state.details_read(&of_work);
    state.library.current = Some(home());
    assert!(state.shows_old_details(BOOK));
}

#[test]
fn a_late_reload_of_the_highlights_brings_the_old_details_back() {
    for reload_is_late in [true, false] {
        let mut state = state();
        let detail = crate::book::tests::middlemarch();
        state.build_highlights(&detail);
        let early = state.annotations_request().expect("the highlights show");
        state.begin_details_save(&home(), &[BOOK]);
        state.end_details_save(&home(), &[BOOK], &SAVED);
        let after = ask(&mut state);
        state.details_read(&after);
        let reload = if reload_is_late {
            early
        } else {
            state.annotations_request().expect("the highlights show")
        };
        state.apply_reloaded_annotations(detail, &reload);
        assert_eq!(state.shows_old_details(BOOK), reload_is_late);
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
