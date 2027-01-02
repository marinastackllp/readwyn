use super::super::tests::middlemarch;
use super::*;
use ryn_api::{
    ApiError, Backend, BookDetail, ErrorKind, Facets, LibraryId, PartialBackend, SeriesGroup,
};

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

fn shows(detail: BookDetail) -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.book.selected = Some(BookId(1));
    state.library.rows = vec![detail.row.clone(), emma()];
    state.book.detail = Some(detail);
    state
}

fn shows_middlemarch() -> ViewState {
    shows(middlemarch())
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

fn shelf(name: &str, on: bool) -> BookChange {
    BookChange::Shelf {
        name: name.into(),
        on,
    }
}

fn on_classics_and(more: &[&str]) -> BookDetail {
    let mut detail = middlemarch();
    let names = ["Classics"].iter().chain(more);
    detail.row.shelves = names.map(|name| (*name).to_owned()).collect();
    detail
}

struct Case {
    change: BookChange,
    before: BookDetail,
    after: fn(&mut BookRow),
    refused: &'static str,
}

fn cases() -> [Case; 5] {
    [
        Case {
            change: BookChange::Rating(Some(3)),
            before: middlemarch(),
            after: |row| row.rating = Some(3),
            refused: "The rating of Middlemarch was not saved.",
        },
        Case {
            change: BookChange::Status(Some(ReadingStatus::NextUp)),
            before: middlemarch(),
            after: |row| row.status = Some(ReadingStatus::NextUp),
            refused: "The status of Middlemarch was not saved.",
        },
        Case {
            change: BookChange::Progress(40.0),
            before: middlemarch(),
            after: |row| row.percent_read = Some(40.0),
            refused: "The progress of Middlemarch was not saved.",
        },
        Case {
            change: shelf("Victorian", true),
            before: on_classics_and(&[]),
            after: |row| row.shelves = vec!["Classics".into(), "Victorian".into()],
            refused: "Middlemarch was not added to Victorian.",
        },
        Case {
            change: shelf("Victorian", false),
            before: on_classics_and(&["Victorian"]),
            after: |row| row.shelves = vec!["Classics".into()],
            refused: "Middlemarch was not removed from Victorian.",
        },
    ]
}

#[track_caller]
fn check_rows(state: &ViewState, row: &BookRow, change: &BookChange) {
    assert_eq!(detail_row(state), row, "the page after {change:?}");
    assert_eq!(
        listed_row(state, BookId(1)),
        row,
        "the list after {change:?}"
    );
    assert_eq!(
        listed_row(state, BookId(2)),
        &emma(),
        "Emma after {change:?}"
    );
}

#[test]
fn a_change_shows_at_once_and_stays_once_stored() {
    for case in cases() {
        let change = &case.change;
        let mut after = case.before.row.clone();
        (case.after)(&mut after);
        let mut state = shows(case.before);
        let request = state
            .begin_field_change(&OpenStores::default(), change.clone())
            .expect("a book is selected");
        check_rows(&state, &after, change);
        assert!(state.is_pending(BookId(1), &change.field()), "{change:?}");
        assert_eq!(
            reply(&mut state, &Stores, &request),
            FieldChangeApplied::Confirmed
        );
        check_rows(&state, &after, change);
        assert!(!state.is_pending(BookId(1), &change.field()), "{change:?}");
        assert_eq!(state.notices.message, None, "{change:?}");
    }
}

#[test]
fn a_refused_change_shows_the_value_from_before_and_the_toast_names_the_book() {
    for case in cases() {
        let change = &case.change;
        let before = case.before.row.clone();
        let mut state = shows(case.before);
        let request = state
            .begin_field_change(&OpenStores::default(), change.clone())
            .expect("a book is selected");
        assert_ne!(detail_row(&state), &before, "{change:?}");
        assert_eq!(
            reply(&mut state, &Refuses, &request),
            FieldChangeApplied::RolledBack
        );
        check_rows(&state, &before, change);
        assert!(!state.is_pending(BookId(1), &change.field()), "{change:?}");
        assert!(state.notices.is_error);
        assert_eq!(
            state.notices.message,
            Some(format!(
                "{} This Mac can only read the library.",
                case.refused
            ))
        );
    }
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
    for name in ["Victorian", "Classics"] {
        let on = shelf(name, true);
        let begun = state.begin_field_change(&OpenStores::default(), on);
        assert!(begun.is_some(), "the shelf {name} waits for no other shelf");
    }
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
    fn set_rating(&self, from: &LibraryId, book: BookId, rating: Option<u8>) -> ApiResult<()> {
        self.push(format!("{}: rating {} {rating:?}", from.0, book.0))
    }
    fn set_status(
        &self,
        from: &LibraryId,
        book: BookId,
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.push(format!("{}: status {} {status:?}", from.0, book.0))
    }
    fn set_shelf(&self, from: &LibraryId, book: BookId, shelf: &str, on: bool) -> ApiResult<()> {
        self.push(format!("{}: shelf {} {shelf} {on}", from.0, book.0))
    }
    fn record_progress(&self, from: &LibraryId, book: BookId, percent: f32) -> ApiResult<()> {
        self.push(format!("{}: progress {} {percent}", from.0, book.0))
    }
    fn set_review_spoilers(&self, from: &LibraryId, book: BookId, on: bool) -> ApiResult<()> {
        self.push(format!("{}: spoilers {} {on}", from.0, book.0))
    }
}

#[test]
fn each_change_goes_to_its_call_of_the_backend() {
    let records = Records::default();
    let mut state = shows_middlemarch();
    for change in [
        BookChange::Rating(Some(3)),
        BookChange::Status(None),
        shelf("Victorian", true),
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
            "a: rating 1 Some(3)",
            "a: status 1 None",
            "a: shelf 1 Victorian true",
            "a: progress 1 40",
            "a: spoilers 1 true",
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
            stores.run_each(&records);
        }
        let sent = || {
            let mut calls = records.0.lock().unwrap().clone();
            calls.sort();
            calls
        };
        let each = [
            "a: progress 1 40",
            "a: rating 1 Some(3)",
            "a: spoilers 1 true",
            "a: status 1 None",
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
    stores.run_each(&records);
    let calls = records.0.lock().unwrap();
    assert_eq!(*calls, ["a: rating 1 Some(3)", "a: rating 1 Some(4)"]);
}

#[test]
fn a_change_that_two_calls_ask_for_gives_its_refusal_to_both_and_goes_back_one_time() {
    for case in cases() {
        let mut state = shows(case.before.clone());
        let request = state
            .begin_field_change(&OpenStores::default(), case.change.clone())
            .expect("a book is selected");
        let open = state.open_field_changes();
        assert_eq!(open, std::slice::from_ref(&request));
        let at_quit = super::super::actions::send_field_changes(&Refuses, open);
        assert_eq!(at_quit, [(request.clone(), Err(refusal()))]);

        assert_eq!(
            reply(&mut state, &Refuses, &request),
            FieldChangeApplied::RolledBack
        );
        assert_eq!(state.refused_field_changes(), 1);
        assert_eq!(state.open_field_changes(), []);

        let newer = state
            .begin_field_change(&OpenStores::default(), case.change)
            .expect("no change waits");
        let (older, result) = at_quit.into_iter().next().expect("one change");
        assert_eq!(
            state.apply_field_change(&older, result),
            FieldChangeApplied::Stale
        );
        assert_eq!(state.open_field_changes(), [newer]);
        assert_eq!(state.refused_field_changes(), 1);
    }
}
