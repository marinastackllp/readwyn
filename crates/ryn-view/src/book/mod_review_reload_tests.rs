//! A reload of the book details that read the review before its save, and that answers
//! after the save, does not take back the review in the field. The next words that the user
//! types save onto the new review.

use parking_lot::Mutex;
use ryn_api::{ApiResult, BookDetail, BookId, LibraryId, PartialBackend};

use super::actions;
use super::{DetailLoaded, ReviewField};
use crate::state::ViewState;

/// A backend that keeps one book: `book` reads it, and `set_review` writes its review without
/// the white space around it, as the library does.
struct OneBook(Mutex<BookDetail>);

impl PartialBackend for OneBook {
    fn book(&self, _library: &LibraryId, _book: BookId) -> ApiResult<BookDetail> {
        Ok(self.0.lock().clone())
    }

    fn set_review(
        &self,
        _library: &LibraryId,
        _book: BookId,
        review: Option<String>,
    ) -> ApiResult<()> {
        self.0.lock().review = review.map(|text| text.trim().to_owned());
        Ok(())
    }
}

/// What the front end does with the reply of a load of the details: `apply_book_detail`,
/// then `apply_detail_fields` with the text of the field (`LibraryWindow::load_detail` and
/// `LibraryWindow::detail_loaded`). Returns the text that the review field shows after it.
fn take_detail(
    state: &mut ViewState,
    asked: &super::DetailRequest,
    reply: Option<BookDetail>,
    field: &str,
) -> String {
    let loaded = state.apply_book_detail(asked, reply);
    assert!(
        matches!(loaded, DetailLoaded::Stored { .. }),
        "the reply is for the shown book: {loaded:?}"
    );
    let detail = state.book.detail.clone().expect("the detail is stored");
    let library = state.library.current.clone();
    let fields = state.book.apply_detail_fields(library, &detail, field);
    match fields.review {
        Some(ReviewField::Sync(text) | ReviewField::Set(text)) => text,
        None => field.to_owned(),
    }
}

/// The save of the review after the wait of one second (`LibraryWindow::flush_review` and
/// `LibraryWindow::send_review`): the request, the call, and the apply of its reply.
fn save_review(state: &mut ViewState, backend: &OneBook, field: &str) {
    let save = state
        .book
        .review
        .save_request(field)
        .expect("the review changed");
    actions::flush_review(backend, &save.target, save.review.clone()).expect("the fake saves");
    state
        .book
        .apply_review_saved(&save.target, &save.text, field);
}

#[test]
fn a_reload_that_read_before_the_save_does_not_take_back_the_review() {
    let library = LibraryId("home".into());
    let mut stored = super::tests::middlemarch();
    stored.review = Some("Slow start.".into());
    let book = stored.row.id;
    let backend = OneBook(Mutex::new(stored));

    let mut state = ViewState::default();
    state.library.current = Some(library);
    state.open_book(book);

    // The book screen opens: the review field shows the stored review.
    let asked = state.detail_request(book).expect("a library is open");
    let reply = actions::load_detail(&backend, &asked).expect("the fake answers");
    let mut field = take_detail(&mut state, &asked, reply, "");
    assert_eq!(field, "Slow start.");

    // The user types in the Review tab.
    field.push_str(" Then it grips you.");
    assert!(state.book.review.edited(&field));

    // A reload of the details starts (for example after "Contains spoilers", or the
    // refresh of the list while an import adds books). The backend reads the book now,
    // before the review is saved.
    let reload = state.detail_request(book).expect("a library is open");
    let reloaded = actions::load_detail(&backend, &reload).expect("the fake answers");

    // The wait of one second ends: the review saves, and its short reply comes first.
    save_review(&mut state, &backend, &field);
    assert_eq!(
        backend.0.lock().review.as_deref(),
        Some("Slow start. Then it grips you.")
    );

    // The reply of the reload comes after the reply of the save.
    field = take_detail(&mut state, &reload, reloaded, &field);

    // The user goes on typing, and the review saves again.
    field.push_str(" Five stars.");
    if state.book.review.edited(&field) {
        save_review(&mut state, &backend, &field);
    }

    let review = backend.0.lock().review.clone();
    assert_eq!(
        review.as_deref(),
        Some("Slow start. Then it grips you. Five stars."),
        "bug: the reply of a reload that read the book before the save of the review put the \
         old review back into the field (the field showed {field:?}), and the next save \
         wrote it over the words that the user typed"
    );
}

#[test]
fn a_reload_after_the_save_keeps_the_space_or_the_line_break_at_the_end_of_the_review() {
    for (typed, next, whole) in [
        (
            "Slow start. ",
            "Then it grips.",
            "Slow start. Then it grips.",
        ),
        (
            "Slow start.\n",
            "Then it grips.",
            "Slow start.\nThen it grips.",
        ),
        ("\n", "Slow start.", "Slow start."),
    ] {
        let mut stored = super::tests::middlemarch();
        stored.review = None;
        let book = stored.row.id;
        let backend = OneBook(Mutex::new(stored));
        let mut state = ViewState::default();
        state.library.current = Some(LibraryId("home".into()));
        state.open_book(book);
        let asked = state.detail_request(book).expect("a library is open");
        let reply = actions::load_detail(&backend, &asked).expect("the fake answers");
        let mut field = take_detail(&mut state, &asked, reply, "");

        // The user types and pauses: the review saves, and the change of the library loads
        // the details again.
        field.push_str(typed);
        assert!(state.book.review.edited(&field));
        save_review(&mut state, &backend, &field);
        let reload = state.detail_request(book).expect("a library is open");
        let reloaded = actions::load_detail(&backend, &reload).expect("the fake answers");
        field = take_detail(&mut state, &reload, reloaded, &field);
        assert_eq!(field, typed, "the field keeps what the user typed");

        field.push_str(next);
        assert!(state.book.review.edited(&field));
        save_review(&mut state, &backend, &field);
        assert_eq!(backend.0.lock().review.as_deref(), Some(whole));
    }
}
