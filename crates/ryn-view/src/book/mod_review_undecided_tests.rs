use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, BookDetail, BookId, ErrorKind, LibraryId, PartialBackend, ReviewStep,
    WaitingNote,
};

use super::{ReviewField, ReviewLine, actions};
use crate::reader::unsaved::UnsavedNotes;
use crate::state::ViewState;

const BOOK: BookId = BookId(1);

fn library() -> LibraryId {
    LibraryId("home".into())
}

fn typed(text: &str) -> WaitingNote {
    WaitingNote {
        library: library(),
        book: BOOK,
        highlight: None,
        text: Some(text.into()),
        replaces: vec![Some("Old.".into())],
        joined: Vec::new(),
    }
}

#[derive(Default)]
struct Computer {
    review: Mutex<Option<String>>,
    file: Mutex<Vec<WaitingNote>>,
    stores: Mutex<usize>,
    is_away: Mutex<bool>,
}

impl PartialBackend for Computer {
    fn book(&self, _: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        let mut detail = super::tests::middlemarch();
        detail.row.id = book;
        detail.review = self.review.lock().clone().filter(|_| book == BOOK);
        Ok(detail)
    }

    fn set_review(&self, _: &LibraryId, _: BookId, review: Option<String>) -> ApiResult<()> {
        if *self.is_away.lock() {
            return Err(ApiError::new(ErrorKind::Network, "Can't reach the Mac."));
        }
        *self.stores.lock() += 1;
        *self.review.lock() = review.map(|text| text.trim().to_owned());
        Ok(())
    }

    fn keep_waiting_notes(&self, _: &[WaitingNote], old: &[WaitingNote]) -> ApiResult<()> {
        self.file.lock().retain(|note| !old.contains(note));
        Ok(())
    }

    fn waiting_reviews(
        &self,
        library: &LibraryId,
        book: BookId,
        stored: Option<&str>,
    ) -> Vec<WaitingNote> {
        let mut notes = self.file.lock().clone();
        notes.retain(|note| {
            note.is_of(library, book, None) && note.review_step(stored) == ReviewStep::KeepBoth
        });
        notes
    }
}

struct Page {
    state: ViewState,
    field: String,
    computer: Computer,
    unsaved: UnsavedNotes,
}

impl Page {
    fn open(review: Option<&str>, texts: &[&str]) -> Page {
        let computer = Computer {
            review: Mutex::new(review.map(str::to_owned)),
            file: Mutex::new(texts.iter().map(|text| typed(text)).collect()),
            ..Computer::default()
        };
        let mut state = ViewState::default();
        state.library.current = Some(library());
        let mut page = Page {
            state,
            field: String::new(),
            computer,
            unsaved: UnsavedNotes::default(),
        };
        page.load(BOOK);
        page
    }

    fn load(&mut self, book: BookId) {
        self.state.open_book(book);
        let asked = self.state.detail_request(book).expect("a library is open");
        let detail = actions::load_detail(&self.computer, &asked).expect("the book loads");
        let detail = detail.expect("the library has the book");
        let waiting = actions::load_waiting_reviews(&self.computer, &asked.target, &detail);
        self.state.apply_book_detail(&asked, Some(detail.clone()));
        self.state.book.apply_waiting_reviews(&asked, waiting);
        let fields = (self.state.book).apply_detail_fields(Some(library()), &detail, &self.field);
        assert_eq!(fields.save, None, "a load saves no text");
        if let Some(ReviewField::Sync(text) | ReviewField::Set(text)) = fields.review {
            self.field = text;
        }
    }

    fn change(&mut self, text: &str) {
        self.field = text.to_owned();
        self.state.book.review.edited(text);
    }

    fn save(&mut self) {
        let save = self.state.book.review.save_request(&self.field);
        let save = save.expect("the user changed the field");
        assert!(self.state.book.review.begin_save(&save));
        let store = self.unsaved.review(save.clone());
        if store.run(&self.computer).is_ok() {
            (self.state.book).apply_review_saved(&save.target, &save.text, &self.field);
        } else {
            self.state.book.review.save_failed(&save.target);
        }
    }

    fn line(&self) -> ReviewLine {
        self.state.book.review.line()
    }

    fn review(&self) -> Option<String> {
        self.computer.review.lock().clone()
    }

    fn waiting(&self) -> usize {
        self.computer.file.lock().len()
    }
}

#[test]
fn the_field_shows_each_typed_review_below_the_one_of_the_library_and_saves_none() {
    let cases: [(Option<&str>, &[&str], &str); 5] = [
        (Some("New."), &["Typed."], "New.\n\nTyped."),
        (Some("New."), &["One.", "Two."], "New.\n\nOne.\n\nTwo."),
        (Some("New.\n"), &["One.", " One.\n"], "New.\n\nOne."),
        (Some("New."), &["New.\n\nMore."], "New.\n\nMore."),
        (None, &["Typed."], "Typed."),
    ];
    for (review, texts, shown) in cases {
        let mut page = Page::open(review, texts);
        assert_eq!(page.field, shown);
        assert_eq!(page.line(), ReviewLine::NotSaved, "{shown:?}");
        let draft = &page.state.book.review;
        assert_eq!(draft.unsaved_saves(&page.field), [], "{shown:?}");
        // The field has only its own line breaks, and the review can have others.
        assert_eq!(draft.unsaved_saves("other line breaks"), [], "{shown:?}");
        page.load(BookId(2));
        assert_eq!(page.field, "", "book 2 has no review");
        assert_eq!(page.line(), ReviewLine::Saved, "book 2");
        page.load(BOOK);
        assert_eq!(page.field, shown);
    }
}

#[test]
fn a_typed_review_that_the_library_has_asks_nothing() {
    for review in ["Typed.", "Typed.\n", "New.\n\nTyped."] {
        let page = Page::open(Some(review), &[" Typed.\n"]);
        assert_eq!(page.field, review);
        assert_eq!(page.line(), ReviewLine::Saved, "{review:?}");
    }
}

#[test]
fn a_change_of_the_field_is_the_decision_about_all_texts() {
    for choice in ["Typed.", "New. And typed.", ""] {
        let mut page = Page::open(Some("New."), &["One.", "Typed."]);
        page.change(choice);
        page.save();
        assert_eq!(
            page.review().as_deref(),
            Some(choice).filter(|c| !c.is_empty())
        );
        assert_eq!(page.waiting(), 0, "{choice:?}");
        assert_eq!(page.line(), ReviewLine::Saved, "{choice:?}");
        page.load(BOOK);
        assert_eq!(page.field, choice);
    }
}

/// The library can have a third review by then, and the user did not see it.
#[test]
fn the_choice_of_the_review_of_the_library_stores_nothing_over_a_newer_one() {
    let mut page = Page::open(Some("New."), &["Typed."]);
    page.change("New.\n\n");
    *page.computer.review.lock() = Some("Newest.".into());
    page.save();
    assert_eq!(*page.computer.stores.lock(), 0);
    assert_eq!(page.waiting(), 0);
    page.load(BOOK);
    assert_eq!(page.field, "Newest.");
}

#[test]
fn the_choice_of_the_review_of_the_library_replaces_the_text_of_a_save_that_failed() {
    let mut page = Page::open(Some("New."), &["Typed."]);
    page.change("New.\n\nTyp");
    *page.computer.is_away.lock() = true;
    page.save();
    assert_eq!(
        page.waiting(),
        1,
        "no text goes before the library has the other one"
    );
    // The library took the text, and only the reply was lost.
    *page.computer.is_away.lock() = false;
    *page.computer.review.lock() = Some("New.\n\nTyp".into());
    page.change("New.");
    page.save();
    assert_eq!(page.review().as_deref(), Some("New."));
    assert_eq!(page.waiting(), 0);
}

/// The user took a letter back after its save, and the library has it: only the reply was lost.
fn page_after_a_step_back() -> Page {
    let mut page = Page::open(Some("New."), &["Typed."]);
    page.change("New.\n\nTyped.x");
    *page.computer.is_away.lock() = true;
    page.save();
    *page.computer.is_away.lock() = false;
    *page.computer.review.lock() = Some("New.\n\nTyped.x".into());
    page.change("New.\n\nTyped.");
    assert_eq!(page.line(), ReviewLine::NotSaved);
    page
}

#[test]
fn a_step_back_after_a_lost_reply_gives_the_library_its_own_review_again() {
    let mut page = page_after_a_step_back();
    page.load(BOOK);
    assert_eq!(page.field, "New.\n\nTyped.", "a load hides no text");
    page.save();
    assert_eq!(page.review().as_deref(), Some("New."));
    assert_eq!(page.waiting(), 1, "the user decided nothing");
    assert_eq!(page.line(), ReviewLine::NotSaved);
    let draft = &page.state.book.review;
    assert_eq!(draft.unsaved_saves(&page.field), []);
    page.load(BOOK);
    assert_eq!(page.field, "New.\n\nTyped.");
}

#[test]
fn the_choice_of_the_review_of_the_library_after_a_step_back_replaces_the_lost_text() {
    for restores in [false, true] {
        let mut page = page_after_a_step_back();
        if restores {
            page.save();
        }
        page.change("New.");
        page.save();
        assert_eq!(page.review().as_deref(), Some("New."), "{restores}");
        assert_eq!(page.line(), ReviewLine::Saved, "{restores}");
        assert_eq!(page.waiting(), 0, "{restores}");
    }
}

#[test]
fn a_step_back_replaces_no_review_of_another_computer() {
    let mut page = page_after_a_step_back();
    *page.computer.review.lock() = Some("Newest.".into());
    page.save();
    assert_eq!(page.review().as_deref(), Some("Newest."));
    page.load(BOOK);
    assert_eq!(page.field, "Newest.\n\nTyped.");
    assert_eq!(page.waiting(), 1);
}

/// The lost save had the typed text alone, and the user then put both texts back.
#[test]
fn a_step_back_from_the_typed_text_loses_neither_text() {
    let mut page = Page::open(Some("New."), &["Typed."]);
    page.change("Typed.");
    *page.computer.is_away.lock() = true;
    page.save();
    *page.computer.is_away.lock() = false;
    *page.computer.review.lock() = Some("Typed.".into());
    page.change("New.\n\nTyped.");
    page.save();
    assert_eq!(page.review().as_deref(), Some("New."));
    assert_eq!(page.waiting(), 1);
}

#[test]
fn a_review_that_changes_again_shows_above_the_typed_one_until_the_user_types() {
    let mut page = Page::open(Some("New."), &["Typed."]);
    *page.computer.review.lock() = Some("Newest.".into());
    page.load(BOOK);
    assert_eq!(page.field, "Newest.\n\nTyped.");
    page.change("Newest.\n\nTyped. More");
    *page.computer.review.lock() = Some("Last.".into());
    page.load(BOOK);
    assert_eq!(page.field, "Newest.\n\nTyped. More", "the user types here");
}

#[test]
fn a_decision_that_waits_at_the_end_names_all_texts_that_the_user_saw() {
    for leaves in [false, true] {
        let mut page = Page::open(Some("New."), &["Typed."]);
        *page.computer.is_away.lock() = true;
        page.change("Mine.");
        page.save();
        if leaves {
            page.state.book.review.leave("Mine.");
            let field = page.state.book.review.load(Some(library()), BookId(2), "");
            page.field = field.expect("another book");
        }
        for save in page.state.book.review.take_unsaved(&page.field) {
            page.unsaved.review(save);
        }
        let waiting = page.unsaved.stop_at_end(&page.computer);
        assert_eq!(waiting.len(), 1, "leaves: {leaves}");
        assert_eq!(waiting[0].text.as_deref(), Some("Mine."));
        assert!(waiting[0].is_over(&typed("Typed.")), "leaves: {leaves}");
        let step = |stored| waiting[0].review_step(Some(stored));
        assert_eq!(step("New."), ReviewStep::Store, "leaves: {leaves}");
        assert_eq!(step("Newest."), ReviewStep::KeepBoth, "leaves: {leaves}");
    }
}
