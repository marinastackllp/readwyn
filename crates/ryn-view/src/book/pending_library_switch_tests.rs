//! A change of a book whose reply comes after the user chose another library: a refusal
//! still gives its toast, and the books of the new library stay as they are.

use super::super::tests::middlemarch;
use super::*;
use ryn_api::{ApiError, ErrorKind};

const REASON: &str = "The other Mac does not answer.";

fn refused() -> ApiResult<()> {
    Err(ApiError::new(ErrorKind::Network, REASON))
}

/// Shows book 1 of `library`: Middlemarch in "a", and Emma, with the same ID, in "b".
fn show_book(state: &mut ViewState, library: &str) {
    state.select_library(LibraryId(library.into()));
    let mut detail = middlemarch();
    if library == "b" {
        detail.row.title = "Emma".into();
    }
    state.set_rows(vec![detail.row.clone()], Default::default());
    state.book.selected = Some(BookId(1));
    let asked = state.detail_request(BookId(1)).expect("a library is open");
    state.apply_book_detail(&asked, Some(detail));
}

fn begin(state: &mut ViewState, change: BookChange) -> FieldChangeRequest {
    state
        .begin_field_change(change)
        .expect("a book is selected")
}

fn shown(state: &ViewState) -> (&BookRow, &BookRow) {
    let detail = state.book.detail.as_ref().expect("a detail");
    (&detail.row, &state.library.rows[0])
}

#[test]
fn a_refusal_after_a_switch_of_the_library_gives_its_toast() {
    let shelf = |on| BookChange::Shelf {
        name: "Victorian".into(),
        on,
    };
    for (change, words) in [
        (
            BookChange::Rating(Some(3)),
            "The rating of Middlemarch was not saved.",
        ),
        (
            BookChange::Status(Some(ReadingStatus::Read)),
            "The status of Middlemarch",
        ),
        (BookChange::Progress(40.0), "The progress of Middlemarch"),
        (shelf(true), "Middlemarch was not added to Victorian."),
        (shelf(false), "Middlemarch was not removed from Victorian."),
    ] {
        let mut state = ViewState::default();
        show_book(&mut state, "a");
        let request = begin(&mut state, change);
        show_book(&mut state, "b");
        let before = state.book.detail.clone();
        let rows = state.library.rows.clone();

        state.apply_field_change(&request, refused());

        let message = state.notices.message.clone().unwrap_or_default();
        assert!(
            message.starts_with(words) && message.contains(REASON),
            "the toast after {:?}: {message:?}",
            request.change
        );
        assert!(state.notices.is_error);
        assert_eq!(state.book.detail, before);
        assert_eq!(state.library.rows, rows);
    }
}

#[test]
fn a_stored_change_after_a_switch_of_the_library_changes_nothing() {
    let mut state = ViewState::default();
    show_book(&mut state, "a");
    let request = begin(&mut state, BookChange::Rating(Some(3)));
    show_book(&mut state, "b");
    assert!(!state.is_pending(BookId(1), &BookField::Rating));
    assert_eq!(
        state.apply_field_change(&request, Ok(())),
        FieldChangeApplied::Stale
    );
    assert_eq!(shown(&state).0.rating, Some(8));
    assert_eq!(shown(&state).1.rating, Some(8));
    assert_eq!(state.notices.message, None);
}

/// Of two quick ratings, only the refusal of the later one gives a toast, as without a
/// switch.
#[test]
fn an_older_refusal_after_a_switch_of_the_library_gives_no_toast() {
    let mut state = ViewState::default();
    show_book(&mut state, "a");
    let first = begin(&mut state, BookChange::Rating(Some(3)));
    let second = begin(&mut state, BookChange::Rating(Some(4)));
    show_book(&mut state, "b");
    state.apply_field_change(&first, refused());
    assert_eq!(state.notices.message, None);
    state.apply_field_change(&second, refused());
    assert!(state.notices.is_error);
}

/// The user is back in the library before the reply: the change shows and is pending
/// still, and a refusal shows the value from before again.
#[test]
fn a_change_is_pending_still_after_a_switch_to_another_library_and_back() {
    let mut state = ViewState::default();
    show_book(&mut state, "a");
    let request = begin(&mut state, BookChange::Rating(Some(3)));
    show_book(&mut state, "b");
    show_book(&mut state, "a");
    assert!(state.is_pending(BookId(1), &BookField::Rating));
    assert_eq!(shown(&state).0.rating, Some(3));
    assert_eq!(shown(&state).1.rating, Some(3));
    assert_eq!(
        state.apply_field_change(&request, refused()),
        FieldChangeApplied::RolledBack
    );
    assert_eq!(shown(&state).0.rating, Some(8));
    assert_eq!(shown(&state).1.rating, Some(8));
    assert!(state.notices.is_error);
}
