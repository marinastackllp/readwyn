use std::fmt::Debug;

use super::super::tests::middlemarch;
use super::*;
use ryn_api::{ApiError, Backend, ErrorKind, Facets, PartialBackend, SeriesGroup};

struct Stores;

impl PartialBackend for Stores {
    fn set_rating(&self, _: &LibraryId, _: BookId, _: Option<u8>) -> ApiResult<()> {
        Ok(())
    }
    fn set_status(&self, _: &LibraryId, _: BookId, _: Option<ReadingStatus>) -> ApiResult<()> {
        Ok(())
    }
    fn set_shelf(&self, _: &LibraryId, _: BookId, _: &str, _: bool) -> ApiResult<()> {
        Ok(())
    }
    fn record_progress(&self, _: &LibraryId, _: BookId, _: f32) -> ApiResult<()> {
        Ok(())
    }
    fn set_review_spoilers(&self, _: &LibraryId, _: BookId, _: bool) -> ApiResult<()> {
        Ok(())
    }
}

struct Refuses;

fn refusal() -> ApiError {
    ApiError::new(ErrorKind::Forbidden, "This Mac can only read the library.")
}

impl PartialBackend for Refuses {
    fn set_rating(&self, _: &LibraryId, _: BookId, _: Option<u8>) -> ApiResult<()> {
        Err(refusal())
    }
    fn set_status(&self, _: &LibraryId, _: BookId, _: Option<ReadingStatus>) -> ApiResult<()> {
        Err(refusal())
    }
    fn set_shelf(&self, _: &LibraryId, _: BookId, _: &str, _: bool) -> ApiResult<()> {
        Err(refusal())
    }
    fn record_progress(&self, _: &LibraryId, _: BookId, _: f32) -> ApiResult<()> {
        Err(refusal())
    }
    fn set_review_spoilers(&self, _: &LibraryId, _: BookId, _: bool) -> ApiResult<()> {
        Err(refusal())
    }
}

fn library() -> LibraryId {
    LibraryId("a".into())
}

fn emma() -> BookRow {
    let mut row = middlemarch().row;
    row.id = BookId(2);
    row.title = "Emma".into();
    row
}

fn shows_middlemarch() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.book.selected = Some(BookId(1));
    state.book.detail = Some(middlemarch());
    state.library.rows = vec![middlemarch().row, emma()];
    state
}

fn detail_row(state: &ViewState) -> &BookRow {
    &state.book.detail.as_ref().expect("a detail").row
}

fn listed_row(state: &ViewState, book: BookId) -> &BookRow {
    ryn_api::book_rows(&state.library.rows)
        .find(|r| r.id == book)
        .expect("a row of the book")
}

fn reply(
    state: &mut ViewState,
    backend: &dyn Backend,
    request: &FieldChangeRequest,
) -> FieldChangeApplied {
    let result = super::super::actions::send_field_change(backend, request);
    state.apply_field_change(request, result)
}

fn check_stored<T: PartialEq + Debug>(change: BookChange, read: fn(&BookRow) -> T, after: T) {
    let mut state = shows_middlemarch();
    let field = change.field();
    let request = state
        .begin_field_change(&OpenStores::default(), change)
        .expect("a book is selected");
    assert_eq!(read(detail_row(&state)), after);
    assert_eq!(read(listed_row(&state, BookId(1))), after);
    assert!(state.is_pending(BookId(1), &field));
    assert_eq!(
        reply(&mut state, &Stores, &request),
        FieldChangeApplied::Confirmed
    );
    assert_eq!(read(detail_row(&state)), after);
    assert_eq!(read(listed_row(&state, BookId(1))), after);
    assert!(!state.is_pending(BookId(1), &field));
    assert_eq!(state.notices.message, None);
    assert_eq!(read(listed_row(&state, BookId(2))), read(&emma()));
}

fn check_refused<T: PartialEq + Debug>(
    change: BookChange,
    read: fn(&BookRow) -> T,
    before: T,
    after: T,
) -> String {
    let mut state = shows_middlemarch();
    let field = change.field();
    let request = state
        .begin_field_change(&OpenStores::default(), change)
        .expect("a book is selected");
    assert_eq!(read(detail_row(&state)), after);
    assert_eq!(read(listed_row(&state, BookId(1))), after);
    assert_eq!(
        reply(&mut state, &Refuses, &request),
        FieldChangeApplied::RolledBack
    );
    assert_eq!(read(detail_row(&state)), before);
    assert_eq!(read(listed_row(&state, BookId(1))), before);
    assert!(!state.is_pending(BookId(1), &field));
    assert!(state.notices.is_error);
    let message = state.notices.message.clone().expect("an error toast");
    assert!(message.contains("Middlemarch"), "{message}");
    assert!(
        message.contains("This Mac can only read the library."),
        "{message}"
    );
    message
}

#[test]
fn a_new_rating_shows_at_once_and_stays_once_stored() {
    check_stored(BookChange::Rating(Some(3)), |r| r.rating, Some(3));
    check_stored(BookChange::Rating(None), |r| r.rating, None);
}

#[test]
fn a_refused_rating_shows_the_rating_from_before_and_the_toast_names_the_book() {
    let message = check_refused(BookChange::Rating(Some(3)), |r| r.rating, Some(8), Some(3));
    assert_eq!(
        message,
        "The rating of Middlemarch was not saved. This Mac can only read the library."
    );
}

#[test]
fn a_new_status_shows_at_once_and_stays_once_stored() {
    check_stored(
        BookChange::Status(Some(ReadingStatus::Read)),
        |r| r.status,
        Some(ReadingStatus::Read),
    );
    check_stored(BookChange::Status(None), |r| r.status, None);
}

#[test]
fn a_refused_status_shows_the_status_from_before_and_the_toast_names_the_book() {
    let message = check_refused(
        BookChange::Status(Some(ReadingStatus::NextUp)),
        |r| r.status,
        Some(ReadingStatus::CurrentlyReading),
        Some(ReadingStatus::NextUp),
    );
    assert!(
        message.starts_with("The status of Middlemarch"),
        "{message}"
    );
}

#[test]
fn a_shelf_change_shows_at_once_and_stays_once_stored() {
    check_stored(
        BookChange::Shelf {
            name: "Victorian".into(),
            on: true,
        },
        |r| r.shelves.clone(),
        vec!["Victorian".to_owned()],
    );
    let mut state = shows_middlemarch();
    if let Some(detail) = state.book.detail.as_mut() {
        detail.row.shelves = vec!["Victorian".into(), "Classics".into()];
    }
    let request = state
        .begin_field_change(
            &OpenStores::default(),
            BookChange::Shelf {
                name: "Victorian".into(),
                on: false,
            },
        )
        .expect("a book is selected");
    assert_eq!(detail_row(&state).shelves, vec!["Classics".to_owned()]);
    assert!(state.is_pending(BookId(1), &BookField::Shelf("Victorian".into())));
    assert!(!state.is_pending(BookId(1), &BookField::Shelf("Classics".into())));
    assert_eq!(
        reply(&mut state, &Stores, &request),
        FieldChangeApplied::Confirmed
    );
    assert_eq!(detail_row(&state).shelves, vec!["Classics".to_owned()]);
}

#[test]
fn a_refused_shelf_change_shows_the_shelves_from_before_and_the_toast_names_the_book() {
    let message = check_refused(
        BookChange::Shelf {
            name: "Victorian".into(),
            on: true,
        },
        |r| r.shelves.clone(),
        Vec::new(),
        vec!["Victorian".to_owned()],
    );
    assert!(
        message.starts_with("Middlemarch was not added to Victorian."),
        "{message}"
    );
    let mut state = shows_middlemarch();
    for row in ryn_api::book_rows_mut(&mut state.library.rows) {
        row.shelves = vec!["Victorian".into()];
    }
    if let Some(detail) = state.book.detail.as_mut() {
        detail.row.shelves = vec!["Victorian".into()];
    }
    let request = state
        .begin_field_change(
            &OpenStores::default(),
            BookChange::Shelf {
                name: "Victorian".into(),
                on: false,
            },
        )
        .expect("a book is selected");
    assert!(detail_row(&state).shelves.is_empty());
    assert!(listed_row(&state, BookId(1)).shelves.is_empty());
    assert_eq!(
        reply(&mut state, &Refuses, &request),
        FieldChangeApplied::RolledBack
    );
    assert_eq!(detail_row(&state).shelves, vec!["Victorian".to_owned()]);
    assert_eq!(
        listed_row(&state, BookId(1)).shelves,
        vec!["Victorian".to_owned()]
    );
    let message = state.notices.message.clone().unwrap_or_default();
    assert!(
        message.starts_with("Middlemarch was not removed from Victorian."),
        "{message}"
    );
}

#[test]
fn a_new_progress_shows_at_once_and_stays_once_stored() {
    check_stored(BookChange::Progress(40.0), |r| r.percent_read, Some(40.0));
}

#[test]
fn a_refused_progress_shows_the_progress_from_before_and_the_toast_names_the_book() {
    let message = check_refused(
        BookChange::Progress(40.0),
        |r| r.percent_read,
        Some(22.3),
        Some(40.0),
    );
    assert!(
        message.starts_with("The progress of Middlemarch"),
        "{message}"
    );
}

fn next(applied: FieldChangeApplied) -> FieldChangeRequest {
    match applied {
        FieldChangeApplied::Next(next) => next,
        other => panic!("no change goes next: {other:?}"),
    }
}

#[test]
fn a_change_of_the_same_field_waits_for_the_reply_and_only_the_last_one_goes() {
    let mut state = shows_middlemarch();
    let first = state
        .begin_field_change(&OpenStores::default(), BookChange::Rating(Some(3)))
        .expect("a book is selected");
    for rating in [Some(5), Some(4)] {
        assert_eq!(
            state.begin_field_change(&OpenStores::default(), BookChange::Rating(rating)),
            None
        );
    }
    assert!(
        state
            .begin_field_change(&OpenStores::default(), BookChange::Progress(40.0))
            .is_some(),
        "another field does not wait"
    );
    let second = next(reply(&mut state, &Refuses, &first));
    assert_eq!(second.change, BookChange::Rating(Some(4)));
    assert_eq!(detail_row(&state).rating, Some(4));
    assert_eq!(listed_row(&state, BookId(1)).rating, Some(4));
    assert!(state.is_pending(BookId(1), &BookField::Rating));
    assert_eq!(state.notices.message, None);
    assert_eq!(
        reply(&mut state, &Stores, &second),
        FieldChangeApplied::Confirmed
    );
    assert_eq!(detail_row(&state).rating, Some(4));
    assert!(!state.is_pending(BookId(1), &BookField::Rating));
}

#[test]
fn a_refusal_shows_the_last_value_that_the_library_stored() {
    let mut state = shows_middlemarch();
    let first = state
        .begin_field_change(&OpenStores::default(), BookChange::Rating(Some(3)))
        .expect("a book is selected");
    state.begin_field_change(&OpenStores::default(), BookChange::Rating(Some(4)));
    let second = next(reply(&mut state, &Stores, &first));
    assert_eq!(detail_row(&state).rating, Some(4));
    assert_eq!(
        reply(&mut state, &Refuses, &second),
        FieldChangeApplied::RolledBack
    );
    assert_eq!(detail_row(&state).rating, Some(3));
    assert_eq!(listed_row(&state, BookId(1)).rating, Some(3));
}

#[test]
fn a_reload_during_a_pending_change_keeps_the_new_value() {
    let mut state = shows_middlemarch();
    let request = state
        .begin_field_change(&OpenStores::default(), BookChange::Rating(Some(3)))
        .expect("a book is selected");
    let asked = state.detail_request(BookId(1)).expect("a library is open");
    state.apply_book_detail(&asked, Some(middlemarch()));
    assert_eq!(detail_row(&state).rating, Some(3));
    state.set_rows(vec![middlemarch().row, emma()], Facets::default());
    assert_eq!(listed_row(&state, BookId(1)).rating, Some(3));
    assert_eq!(listed_row(&state, BookId(2)).rating, Some(8));

    assert_eq!(
        reply(&mut state, &Stores, &request),
        FieldChangeApplied::Confirmed
    );
    let asked = state.detail_request(BookId(1)).expect("a library is open");
    state.apply_book_detail(&asked, Some(middlemarch()));
    assert_eq!(detail_row(&state).rating, Some(8));
}

#[test]
fn a_refused_spoiler_flag_goes_back_to_the_last_flag_that_the_library_stored() {
    let flag = |state: &ViewState| state.book.detail.as_ref().map(|d| d.review_spoilers);
    let mut state = shows_middlemarch();
    let on = state
        .begin_field_change(&OpenStores::default(), BookChange::Spoilers(true))
        .expect("a book is selected");
    assert_eq!(flag(&state), Some(true));
    let asked = state.detail_request(BookId(1)).expect("a library is open");
    state.apply_book_detail(&asked, Some(middlemarch()));
    assert_eq!(flag(&state), Some(true), "an older load changes nothing");
    state.begin_field_change(&OpenStores::default(), BookChange::Spoilers(false));
    assert_eq!(flag(&state), Some(false));
    let off = next(reply(&mut state, &Stores, &on));
    assert_eq!(flag(&state), Some(false));
    assert_eq!(
        reply(&mut state, &Refuses, &off),
        FieldChangeApplied::RolledBack
    );
    assert_eq!(flag(&state), Some(true));
    assert_eq!(
        state.notices.message.as_deref(),
        Some("The spoiler flag of Middlemarch was not saved. This Mac can only read the library.")
    );
}

#[test]
fn a_change_shows_in_the_row_of_a_book_in_a_series_group() {
    let mut state = shows_middlemarch();
    let mut group = emma();
    group.series_group = Some(Box::new(SeriesGroup {
        name: "Novels".into(),
        rows: vec![emma(), middlemarch().row],
        size: None,
        read: None,
    }));
    state.library.rows = vec![group];
    let request = state
        .begin_field_change(
            &OpenStores::default(),
            BookChange::Status(Some(ReadingStatus::Read)),
        )
        .expect("a book is selected");
    assert_eq!(
        listed_row(&state, BookId(1)).status,
        Some(ReadingStatus::Read)
    );
    assert_eq!(
        listed_row(&state, BookId(2)).status,
        Some(ReadingStatus::CurrentlyReading)
    );
    reply(&mut state, &Refuses, &request);
    assert_eq!(
        listed_row(&state, BookId(1)).status,
        Some(ReadingStatus::CurrentlyReading)
    );
}

#[test]
fn a_switch_of_the_library_makes_the_replies_of_its_changes_stale() {
    let mut state = shows_middlemarch();
    let request = state
        .begin_field_change(&OpenStores::default(), BookChange::Rating(Some(3)))
        .expect("a book is selected");
    state.select_library(LibraryId("b".into()));
    state.book.selected = Some(BookId(1));
    state.book.detail = Some(middlemarch());
    assert!(!state.is_pending(BookId(1), &BookField::Rating));
    assert_eq!(
        reply(&mut state, &Refuses, &request),
        FieldChangeApplied::Stale
    );
    assert_eq!(detail_row(&state).rating, Some(8));
    assert_eq!(
        state.notices.message.as_deref(),
        Some("The rating of Middlemarch was not saved. This Mac can only read the library.")
    );
}

#[test]
fn no_change_begins_without_a_selected_book() {
    let mut state = shows_middlemarch();
    state.book.selected = None;
    assert_eq!(
        state.begin_field_change(&OpenStores::default(), BookChange::Rating(Some(3))),
        None
    );
    assert_eq!(detail_row(&state).rating, Some(8));
}

#[derive(Default)]
struct Records(std::sync::Mutex<Vec<String>>);
impl Records {
    fn push(&self, call: String) -> ApiResult<()> {
        if let Ok(mut calls) = self.0.lock() {
            calls.push(call);
        }
        Ok(())
    }
}
impl PartialBackend for Records {
    fn set_rating(&self, _: &LibraryId, book: BookId, rating: Option<u8>) -> ApiResult<()> {
        self.push(format!("rating {} {rating:?}", book.0))
    }
    fn set_status(
        &self,
        _: &LibraryId,
        book: BookId,
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.push(format!("status {} {status:?}", book.0))
    }
    fn set_shelf(&self, _: &LibraryId, book: BookId, shelf: &str, on: bool) -> ApiResult<()> {
        self.push(format!("shelf {} {shelf} {on}", book.0))
    }
    fn record_progress(&self, _: &LibraryId, book: BookId, percent: f32) -> ApiResult<()> {
        self.push(format!("progress {} {percent}", book.0))
    }
    fn set_review_spoilers(&self, _: &LibraryId, book: BookId, on: bool) -> ApiResult<()> {
        self.push(format!("spoilers {} {on}", book.0))
    }
}

#[test]
fn each_change_goes_to_its_call_of_the_backend() {
    let records = Records::default();
    let mut state = shows_middlemarch();
    for change in [
        BookChange::Rating(Some(3)),
        BookChange::Status(None),
        BookChange::Shelf {
            name: "Victorian".into(),
            on: true,
        },
        BookChange::Progress(40.0),
        BookChange::Spoilers(true),
    ] {
        let request = state
            .begin_field_change(&OpenStores::default(), change)
            .expect("a book is selected");
        reply(&mut state, &records, &request);
    }
    assert_eq!(
        records.0.lock().map(|c| c.clone()).unwrap_or_default(),
        vec![
            "rating 1 Some(3)",
            "status 1 None",
            "shelf 1 Victorian true",
            "progress 1 40",
            "spoilers 1 true",
        ]
    );
}

#[test]
fn the_end_sends_each_open_change_one_time() {
    for is_sent in [false, true] {
        let records = Records::default();
        let stores = OpenStores::default();
        let mut state = shows_middlemarch();
        let mut late = Vec::new();
        for change in [
            BookChange::Rating(Some(3)),
            BookChange::Status(None),
            BookChange::Progress(40.0),
            BookChange::Spoilers(true),
        ] {
            let request = state
                .begin_field_change(&stores, change)
                .expect("a book is selected");
            if is_sent {
                super::super::actions::send_field_change(&records, &request).unwrap();
            }
            late.push(request);
        }
        // The app ends its window two times.
        for _ in 0..2 {
            stores.take_at_end().run(&records);
        }
        let sent = || {
            let mut calls = records.0.lock().unwrap().clone();
            calls.sort();
            calls
        };
        let each = [
            "progress 1 40",
            "rating 1 Some(3)",
            "spoilers 1 true",
            "status 1 None",
        ];
        assert_eq!(sent(), each, "at the end, sent before it: {is_sent}");
        for request in &late {
            super::super::actions::send_field_change(&records, request).unwrap();
        }
        assert_eq!(sent(), each, "after the end, sent before it: {is_sent}");
    }
}

#[test]
fn the_end_sends_the_second_change_whose_call_began_after_the_reply_of_the_first() {
    let records = Records::default();
    let stores = OpenStores::default();
    let mut state = shows_middlemarch();
    let first = state
        .begin_field_change(&stores, BookChange::Rating(Some(3)))
        .expect("a book is selected");
    let second = state.begin_field_change(&stores, BookChange::Rating(Some(4)));
    assert_eq!(second, None, "it waits for the first");
    let reply = super::super::actions::send_field_change(&records, &first);
    let applied = state.apply_field_change(&first, reply);
    assert!(matches!(applied, FieldChangeApplied::Next(_)));
    stores.take_at_end().run(&records);
    let calls = records.0.lock().unwrap();
    assert_eq!(*calls, ["rating 1 Some(3)", "rating 1 Some(4)"]);
}
