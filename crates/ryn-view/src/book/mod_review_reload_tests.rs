use parking_lot::Mutex;
use ryn_api::{ApiResult, BookDetail, BookId, LibraryId, PartialBackend};

use super::actions;
use super::{DetailLoaded, ReviewField};
use crate::state::ViewState;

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

fn save_review(state: &mut ViewState, backend: &OneBook, field: &str) {
    let save = state
        .book
        .review
        .save_request(field)
        .expect("the review changed");
    backend
        .set_review(&save.target.library, save.target.book, save.review.clone())
        .expect("the fake saves");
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

    let asked = state.detail_request(book).expect("a library is open");
    let reply = actions::load_detail(&backend, &asked).expect("the fake answers");
    let mut field = take_detail(&mut state, &asked, reply, "");
    assert_eq!(field, "Slow start.");

    field.push_str(" Then it grips you.");
    assert!(state.book.review.edited(&field));

    let reload = state.detail_request(book).expect("a library is open");
    let reloaded = actions::load_detail(&backend, &reload).expect("the fake answers");

    save_review(&mut state, &backend, &field);
    assert_eq!(
        backend.0.lock().review.as_deref(),
        Some("Slow start. Then it grips you.")
    );

    field = take_detail(&mut state, &reload, reloaded, &field);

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
