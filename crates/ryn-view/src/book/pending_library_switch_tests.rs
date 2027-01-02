use super::super::tests::middlemarch;
use super::*;
use ryn_api::{ApiError, Connection, ErrorKind, LibraryId, Target};

const REASON: &str = "The other Mac does not answer.";

fn refused() -> ApiResult<()> {
    Err(ApiError::new(ErrorKind::Network, REASON))
}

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
        .begin_field_change(&OpenStores::default(), change)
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
        (
            BookChange::Spoilers(true),
            "The spoiler flag of Middlemarch was not saved.",
        ),
    ] {
        let mut state = ViewState::default();
        show_book(&mut state, "a");
        let request = begin(&mut state, change);
        show_book(&mut state, "b");
        let before = state.book.detail.clone();
        let rows = state.library.rows.clone();

        assert_eq!(
            state.apply_field_change(&request, refused()),
            FieldChangeApplied::Stale
        );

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

#[test]
fn a_change_that_waits_goes_to_its_library_after_a_switch_and_only_its_refusal_gives_a_toast() {
    let mut state = ViewState::default();
    show_book(&mut state, "a");
    let first = begin(&mut state, BookChange::Rating(Some(3)));
    state.begin_field_change(&OpenStores::default(), BookChange::Rating(Some(4)));
    show_book(&mut state, "b");
    let FieldChangeApplied::Next(second) = state.apply_field_change(&first, refused()) else {
        panic!("the change that waits is lost");
    };
    assert_eq!(second.target.library, LibraryId("a".into()));
    assert_eq!(second.change, BookChange::Rating(Some(4)));
    assert_eq!(state.notices.message, None);
    state.apply_field_change(&second, refused());
    assert!(state.notices.is_error);
}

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

/// Each computer has a copy of the same library. Only its rating of the book is different.
fn show_copy(state: &mut ViewState, address: &str, rating: u8) {
    state.server.connection = Connection {
        target: Target::AnotherMac {
            address: address.into(),
        },
        ..Connection::this_mac(address)
    };
    state.select_library(LibraryId("a".into()));
    let mut detail = middlemarch();
    detail.row.rating = Some(rating);
    state.set_rows(vec![detail.row.clone()], Default::default());
    state.book.selected = Some(BookId(1));
    let asked = state.detail_request(BookId(1)).expect("a library is open");
    state.apply_book_detail(&asked, Some(detail));
}

fn ratings(state: &ViewState) -> (Option<u8>, Option<u8>) {
    let (detail, row) = shown(state);
    (detail.rating, row.rating)
}

#[test]
fn a_refusal_of_one_computer_shows_while_a_copy_of_the_book_changes_on_another_computer() {
    let mut state = ViewState::default();
    show_copy(&mut state, "study:7313", 8);
    let of_study = begin(&mut state, BookChange::Rating(Some(3)));
    show_copy(&mut state, "office:7313", 6);
    let of_office = begin(&mut state, BookChange::Rating(Some(12)));

    assert_eq!(
        state.apply_field_change(&of_study, refused()),
        FieldChangeApplied::Stale
    );
    let message = state.notices.message.clone().unwrap_or_default();
    assert!(
        message.starts_with("The rating of Middlemarch was not saved.") && message.contains(REASON),
        "{message:?}"
    );
    assert!(state.notices.is_error);
    assert_eq!(state.refused_field_changes(), 1);

    assert!(state.is_pending(BookId(1), &BookField::Rating));
    assert_eq!(ratings(&state), (Some(12), Some(12)));
    assert_eq!(
        state.apply_field_change(&of_office, Ok(())),
        FieldChangeApplied::Confirmed
    );
    assert!(
        state.notices.is_error,
        "the other computer did not store it"
    );
}

#[test]
fn a_change_that_waits_for_one_computer_is_sent_after_a_change_on_another_computer() {
    let mut state = ViewState::default();
    show_copy(&mut state, "study:7313", 8);
    let first = begin(&mut state, BookChange::Rating(Some(3)));
    state.begin_field_change(&OpenStores::default(), BookChange::Rating(Some(4)));
    show_copy(&mut state, "office:7313", 6);
    begin(&mut state, BookChange::Rating(Some(12)));
    assert_eq!(state.open_field_changes().len(), 3);

    let FieldChangeApplied::Next(second) = state.apply_field_change(&first, Ok(())) else {
        panic!("the change that waits is lost");
    };
    assert_eq!(second.change, BookChange::Rating(Some(4)));
    assert_eq!(second.place, first.place);
    assert_eq!(ratings(&state), (Some(12), Some(12)));
}

#[test]
fn a_change_for_one_computer_does_not_show_in_the_copy_of_another_computer() {
    let mut state = ViewState::default();
    show_copy(&mut state, "study:7313", 8);
    let request = begin(&mut state, BookChange::Rating(Some(3)));
    show_copy(&mut state, "office:7313", 6);
    assert!(!state.is_pending(BookId(1), &BookField::Rating));
    assert_eq!(ratings(&state), (Some(6), Some(6)));

    show_copy(&mut state, "study:7313", 8);
    assert!(state.is_pending(BookId(1), &BookField::Rating));
    assert_eq!(ratings(&state), (Some(3), Some(3)));

    show_copy(&mut state, "office:7313", 6);
    assert_eq!(
        state.apply_field_change(&request, refused()),
        FieldChangeApplied::Stale
    );
    assert_eq!(ratings(&state), (Some(6), Some(6)));
    assert!(state.notices.is_error);
}
