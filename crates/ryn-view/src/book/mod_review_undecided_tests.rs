use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, BookDetail, BookId, ErrorKind, LibraryId, NoteEnd, PartialBackend,
    ReviewAnswer, ReviewStep, WaitingNote,
};

use super::{OtherReview, ReviewField, ReviewLine, ReviewSave, actions};
use crate::reader::unsaved::{Checked, ReviewOutcome, TypedTexts, UnsavedNotes};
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

fn typed_over(text: &str, replaced: &str) -> WaitingNote {
    WaitingNote {
        replaces: vec![Some(replaced.into())],
        ..typed(text)
    }
}

#[derive(Default)]
struct Computer {
    review: Mutex<Option<String>>,
    file: Mutex<Vec<WaitingNote>>,
    stores: Mutex<usize>,
    is_away: Mutex<bool>,
    loses_replies: Mutex<bool>,
    is_full: Mutex<bool>,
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
        if *self.loses_replies.lock() {
            return Err(ApiError::new(ErrorKind::Network, "Can't reach the Mac."));
        }
        Ok(())
    }

    fn keep_waiting_notes(&self, new: &[WaitingNote], old: &[WaitingNote]) -> ApiResult<()> {
        if *self.is_full.lock() {
            return Err(ApiError::other("No space is left."));
        }
        let mut file = self.file.lock();
        file.retain(|note| !old.iter().any(|old| old.has_text_of(note)));
        file.extend_from_slice(new);
        Ok(())
    }

    fn store_notes_in_libraries(&self, notes: &[WaitingNote]) -> Vec<NoteEnd> {
        let mut ends = vec![NoteEnd::Left; notes.len()];
        for (at, note) in notes.iter().enumerate().rev() {
            if ends[at] != NoteEnd::Left {
                continue;
            }
            let answer = self.change_review(&note.library, note.book, &note.review_change());
            let mut of_older = NoteEnd::BehindNewer;
            if answer == Ok(ReviewAnswer::Stored) {
                ends[at] = NoteEnd::InLibrary;
                of_older = NoteEnd::InLibrary;
            } else if answer.is_err() {
                ends[at] = NoteEnd::NoReply;
            }
            for (older, end) in notes[..at].iter().zip(&mut ends) {
                if *end == NoteEnd::Left && note.is_over(older) {
                    *end = of_older;
                }
            }
        }
        ends
    }

    fn waiting_reviews(
        &self,
        library: &LibraryId,
        book: BookId,
        stored: Option<&str>,
    ) -> Vec<WaitingNote> {
        let mut notes = self.file.lock().clone();
        notes.retain(|note| {
            note.is_of(library, book, None) && note.review_step(stored) != ReviewStep::Done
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
        let waiting =
            actions::load_waiting_reviews(&self.computer, &self.unsaved, &asked.target, &detail);
        self.state.apply_book_detail(&asked, Some(detail.clone()));
        self.state.book.apply_waiting_reviews(&asked, waiting);
        let fields = (self.state.book).apply_detail_fields(Some(library()), &detail, &self.field);
        assert_eq!(fields.save, None, "a load saves no text");
        if let Some(ReviewField::Sync(text) | ReviewField::Set(text)) = fields.review {
            self.field = text;
        }
        (self.unsaved).open_review(&asked.target, &self.state.book.review);
    }

    fn change(&mut self, text: &str) {
        self.field = text.to_owned();
        self.state.book.review.edited(text);
    }

    fn save(&mut self) {
        let save = self.begin_save();
        let result = self.unsaved.review(save.clone()).run(&self.computer);
        self.answer(&save, result);
    }

    fn begin_save(&mut self) -> ReviewSave {
        let save = self.state.book.review.save_request(&self.field);
        let save = save.expect("the user changed the field");
        assert!(self.state.book.review.begin_save(&save));
        save
    }

    fn answer(&mut self, save: &ReviewSave, result: ApiResult<ReviewOutcome>) {
        let book = &mut self.state.book;
        match result {
            Ok(ReviewOutcome::Stored) => {
                book.apply_review_saved(&save.target, &save.text, &self.field);
            }
            Ok(ReviewOutcome::NotSent) => {
                book.review.save_not_sent(&save.target, &self.field);
            }
            Ok(ReviewOutcome::Other { review, waiting }) => {
                let next =
                    book.apply_other_review(&save.target, &save.text, review, waiting, &self.field);
                if let OtherReview::Waits { field, waiting } = next {
                    self.field = field.unwrap_or_else(|| self.field.clone());
                    let unsaved = &self.unsaved;
                    let undecided = unsaved.take_back(&save.target, save.draft, &waiting);
                    unsaved.keep_undecided(&self.computer, &undecided);
                }
            }
            Err(_) => book.review.save_failed(&save.target),
        }
    }

    fn begin_check(&mut self) -> TypedTexts {
        let texts = typed_texts(self);
        self.state.book.review.begin_check(&self.field);
        texts
    }

    fn end_check(&mut self, checked: &Checked) {
        let (_, had_review) = (self.state.book).apply_check_of_quit(checked, &self.field);
        if had_review {
            self.state.book.review.edited(&self.field);
        }
    }

    fn open_another_book(&mut self) {
        let review = &mut self.state.book.review;
        review.leave(&self.field);
        self.field = review.load(Some(library()), BookId(2), "").unwrap();
    }

    fn texts_at_the_end(&mut self) -> Vec<Option<String>> {
        for save in self.state.book.review.take_unsaved(&self.field) {
            self.unsaved.review(save);
        }
        waiting_texts(self)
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

#[test]
fn the_choice_of_the_review_of_the_library_stores_nothing_over_a_newer_one() {
    let mut page = Page::open(Some("New."), &["Typed."]);
    page.change("New.\n\n");
    *page.computer.review.lock() = Some("Newest.".into());
    page.save();
    assert_eq!(*page.computer.stores.lock(), 0);
    assert_eq!(page.field, "Newest.\n\nNew.");
    assert_eq!(
        page.waiting(),
        1,
        "the choice took the place of the typed text"
    );
    page.load(BOOK);
    assert_eq!(page.field, "Newest.\n\nNew.");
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
    *page.computer.is_away.lock() = false;
    *page.computer.review.lock() = Some("New.\n\nTyp".into());
    page.change("New.");
    page.save();
    assert_eq!(page.review().as_deref(), Some("New."));
    assert_eq!(page.waiting(), 0);
}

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
    let all = "Newest.\n\nTyped.\n\nNew.";
    assert_eq!(page.field, all);
    page.load(BOOK);
    assert_eq!(page.field, all);
    assert_eq!(page.waiting(), 2);
    let file = page.computer.file.lock();
    let is_replaced = file.iter().any(|note| note.is_over(&typed("Typed.")));
    assert!(!is_replaced, "the next start keeps both: {file:?}");
}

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

fn page_with_a_refused_save_on_a_full_disk() -> Page {
    let mut page = Page::open(Some("Old."), &[]);
    page.change("Typed.");
    *page.computer.review.lock() = Some("New.".into());
    *page.computer.is_full.lock() = true;
    page.save();
    page
}

fn page_with_a_refused_save(field_since: &str) -> Page {
    let mut page = Page::open(Some("Old."), &[]);
    page.change("Typed.");
    *page.computer.review.lock() = Some("New.".into());
    let save = page.begin_save();
    let result = page.unsaved.review(save.clone()).run(&page.computer);
    page.change(field_since);
    page.answer(&save, result);
    assert_eq!(page.review().as_deref(), Some("New."), "{field_since:?}");
    page
}

#[test]
fn a_save_replaces_no_review_that_the_field_did_not_show() {
    let mut page = page_with_a_refused_save("Typed.");
    assert_eq!(page.field, "New.\n\nTyped.");
    assert_eq!(page.line(), ReviewLine::NotSaved);
    assert_eq!(page.waiting(), 1, "the disk has the typed text");
    page.load(BOOK);
    assert_eq!(page.field, "New.\n\nTyped.");
    page.change("Typed.");
    page.save();
    assert_eq!(page.review().as_deref(), Some("Typed."));
    assert_eq!(page.line(), ReviewLine::Saved);
    assert_eq!(page.waiting(), 0);
}

#[test]
fn the_user_types_on_while_the_library_refuses_a_text() {
    let mut page = page_with_a_refused_save("Typed. More");
    assert_eq!(page.field, "Typed. More", "the user types here");
    page.save();
    assert_eq!(page.review().as_deref(), Some("New."));
    assert_eq!(page.field, "New.\n\nTyped. More");
    assert_eq!(page.waiting(), 1);
}

#[test]
fn a_text_that_the_user_puts_back_after_a_newer_one_replaces_the_refused_text() {
    let mut page = Page::open(Some("New."), &["Typed."]);
    page.change("New.\n\nTyped.x");
    let save = page.begin_save();
    *page.computer.review.lock() = Some("Newest.".into());
    let result = page.unsaved.review(save.clone()).run(&page.computer);
    page.change("Mine.");
    page.answer(&save, result);
    page.change("New.\n\nTyped.");
    page.save();
    assert_eq!(page.field, "Newest.\n\nTyped.\n\nNew.");
    assert_eq!(page.waiting(), 2);
    page.load(BOOK);
    assert_eq!(page.field, "Newest.\n\nTyped.\n\nNew.");
}

#[test]
fn a_refused_text_that_the_user_types_again_waits() {
    let mut page = Page::open(Some("Old."), &[]);
    *page.computer.review.lock() = Some("New.".into());
    for (sent, next) in [("Typed.", "Mine."), ("Mine.", "Typed.")] {
        page.change(sent);
        let save = page.begin_save();
        let result = page.unsaved.review(save.clone()).run(&page.computer);
        page.change(next);
        page.answer(&save, result);
    }
    page.save();
    assert_eq!(page.field, "New.\n\nTyped.");
    assert_eq!(page.waiting(), 1);
}

#[test]
fn a_refused_text_that_the_user_took_back_does_not_wait() {
    let mut page = page_with_a_refused_save("Old.");
    assert_eq!(page.field, "New.");
    assert_eq!(page.line(), ReviewLine::Saved);
    assert_eq!(page.waiting(), 0);
    page.load(BOOK);
    assert_eq!(page.field, "New.");
}

#[test]
fn a_refused_text_that_the_user_took_back_ends_no_older_one() {
    for text in ["Typed.", "One.", "Two."] {
        let mut page = Page::open(Some("New."), &["One.", "Typed."]);
        let shown = page.field.clone();
        page.change(text);
        let save = page.begin_save();
        *page.computer.review.lock() = Some("Newest.".into());
        let result = page.unsaved.review(save.clone()).run(&page.computer);
        page.change(&shown);
        page.answer(&save, result);
        assert_eq!(page.field, "Newest.\n\nOne.\n\nTyped.", "{text}");
        assert_eq!(page.waiting(), 2, "{text}");
        page.load(BOOK);
        assert_eq!(page.field, "Newest.\n\nOne.\n\nTyped.", "{text}");
    }
}

#[test]
fn a_text_that_the_user_puts_back_after_a_failed_save_waits() {
    for leaves in [false, true] {
        let mut page = Page::open(Some("Old."), &[]);
        page.change("Typed.");
        *page.computer.is_away.lock() = true;
        page.save();
        *page.computer.is_away.lock() = false;
        *page.computer.review.lock() = Some("New.".into());
        let save = page.begin_save();
        let result = page.unsaved.review(save.clone()).run(&page.computer);
        page.change("Old.");
        if leaves {
            page.state.book.review.leave("Old.");
            let field = page.state.book.review.load(Some(library()), BookId(2), "");
            page.field = field.expect("another book");
        }
        page.answer(&save, result);
        for save in page.state.book.review.take_unsaved(&page.field) {
            page.unsaved.review(save);
        }
        let waiting = page.unsaved.stop_at_end(&page.computer);
        let texts: Vec<_> = waiting.iter().map(|note| note.text.as_deref()).collect();
        assert_eq!(texts, [Some("Old.")], "leaves: {leaves}");
        let step = waiting[0].review_step(Some("New."));
        assert_eq!(step, ReviewStep::KeepBoth, "leaves: {leaves}");
    }
}

#[test]
fn an_emptied_field_removes_no_review_that_it_did_not_show() {
    for texts in [&[][..], &["Typed."]] {
        let mut page = Page::open(Some("New."), texts);
        *page.computer.review.lock() = Some("Newest.".into());
        page.change("");
        page.save();
        assert_eq!(page.review().as_deref(), Some("Newest."), "{texts:?}");
        let shown = [&["Newest."][..], texts].concat().join("\n\n");
        assert_eq!(page.field, shown);
        assert_eq!(page.waiting(), texts.len(), "{texts:?}");
    }
}

#[test]
fn a_text_that_the_user_takes_back_after_the_library_has_it_loses_no_typed_review() {
    const LONGER: &str = "New.\n\nTyped.x\n\nTheirs.";
    for leaves in [false, true] {
        let mut page = Page::open(Some("New."), &["Typed."]);
        page.change("New.\n\nTyped.x");
        let save = page.begin_save();
        *page.computer.review.lock() = Some(LONGER.into());
        let result = page.unsaved.review(save.clone()).run(&page.computer);
        assert_eq!(page.waiting(), 0, "leaves: {leaves}");
        page.change("New.\n\nTyped.");
        if leaves {
            page.state.book.review.leave("New.\n\nTyped.");
            let field = page.state.book.review.load(Some(library()), BookId(2), "");
            page.field = field.expect("another book");
        }
        page.answer(&save, result);
        for save in page.state.book.review.take_unsaved(&page.field) {
            page.unsaved.review(save);
        }
        let waiting = page.unsaved.stop_at_end(&page.computer);
        assert_eq!(waiting.len(), 1, "leaves: {leaves}");
        assert_eq!(waiting[0].text.as_deref(), Some("New.\n\nTyped."));
        let step = waiting[0].review_step(Some(LONGER));
        assert_eq!(step, ReviewStep::KeepBoth, "leaves: {leaves}");
    }
}

#[test]
fn a_refused_text_of_another_book_waits_on_the_disk() {
    let mut page = Page::open(Some("Old."), &[]);
    page.change("Typed.");
    let save = page.begin_save();
    page.state.book.review.leave("Typed.");
    page.field = (page.state.book.review)
        .load(Some(library()), BookId(2), "")
        .expect("another book");
    *page.computer.review.lock() = Some("New.".into());
    let result = page.unsaved.review(save.clone()).run(&page.computer);
    page.answer(&save, result);
    assert_eq!(page.field, "", "book 2 has no review");
    assert_eq!(page.review().as_deref(), Some("New."));
    assert_eq!(page.waiting(), 1);
    page.load(BOOK);
    assert_eq!(page.field, "New.\n\nTyped.");
}

#[test]
fn an_old_load_hides_no_text_that_waits() {
    let mut page = Page::open(Some("Old."), &[]);
    let asked = page.state.detail_request(BOOK).expect("a library is open");
    let detail = actions::load_detail(&page.computer, &asked);
    let detail = detail.expect("the book loads").expect("the book");
    page.change("Typed.");
    *page.computer.review.lock() = Some("New.".into());
    page.save();
    page.state.apply_book_detail(&asked, Some(detail));
    page.state.book.apply_waiting_reviews(&asked, Vec::new());
    let detail = page.state.book.detail.clone().expect("the page has a book");
    assert_eq!(detail.review.as_deref(), Some("New."));
    let fields = (page.state.book).apply_detail_fields(Some(library()), &detail, &page.field);
    assert_eq!((fields.save, fields.review), (None, None));
    assert_eq!(page.line(), ReviewLine::NotSaved);
}

#[test]
fn a_quit_before_the_answer_of_a_save_keeps_the_text_that_the_user_put_back() {
    let mut page = Page::open(Some("New."), &["Typed."]);
    page.change("New.\n\nTyped.x");
    let save = page.begin_save();
    let result = page.unsaved.review(save).run(&page.computer);
    assert_eq!(result, Ok(ReviewOutcome::Stored));
    assert_eq!(page.waiting(), 0);
    page.change("New.\n\nTyped.");
    for save in page.state.book.review.take_unsaved(&page.field) {
        page.unsaved.review(save);
    }
    let waiting = page.unsaved.stop_at_end(&page.computer);
    let texts: Vec<_> = waiting.iter().map(|note| note.text.as_deref()).collect();
    assert_eq!(texts, [Some("Typed."), Some("New.")]);
    assert!(!waiting[1].is_over(&waiting[0]));
    let step = |stored| waiting[1].review_step(Some(stored));
    assert_eq!(step("New.\n\nTyped.x"), ReviewStep::Store);
    assert_eq!(page.waiting(), 2, "the disk has both");
}

#[test]
fn a_quit_beside_a_refused_save_keeps_each_text_that_the_user_put_back() {
    for with_answer in [false, true] {
        for text in ["Typed.", "Two."] {
            let mut page = Page::open(Some("New."), &["One.", "Typed."]);
            let shown = page.field.clone();
            page.change(text);
            let save = page.begin_save();
            *page.computer.review.lock() = Some("Newest.".into());
            let result = page.unsaved.review(save.clone()).run(&page.computer);
            page.change(&shown);
            if with_answer {
                let Ok(ReviewOutcome::Other { review, waiting }) = result else {
                    panic!("{result:?}");
                };
                let book = &mut page.state.book;
                let next =
                    book.apply_other_review(&save.target, text, review, waiting, &page.field);
                let OtherReview::Waits { waiting, .. } = next else {
                    panic!("{next:?}");
                };
                (page.unsaved).take_back(&save.target, save.draft, &waiting);
            }
            for save in page.state.book.review.take_unsaved(&page.field) {
                page.unsaved.review(save);
            }
            let left = page.unsaved.stop_at_end(&page.computer);
            let is_replaced = |old: &WaitingNote| left.iter().any(|note| note.is_over(old));
            for old in [typed("One."), typed("Typed.")] {
                assert!(!is_replaced(&old), "{with_answer} {text}: {left:?}");
            }
            let is_new = |note: &&WaitingNote| note.text.as_deref() == Some("Two.");
            assert_eq!(left.iter().find(is_new), None, "{with_answer}");
        }
    }
}

#[test]
fn a_field_replaces_no_text_of_another_field() {
    let mut page = Page::open(Some("New."), &["Typed."]);
    let mut second = super::ReviewDraft::default();
    second.load(Some(library()), BOOK, "New.");
    page.change("Mine of field one.");
    page.save();
    let save = second.save_request("Mine of field two.").unwrap();
    let result = page.unsaved.review(save.clone()).run(&page.computer);
    let one = Some("Mine of field one.".to_owned());
    let Ok(ReviewOutcome::Other { review, waiting }) = result else {
        panic!("{result:?}");
    };
    assert_eq!(review, one);
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].text.as_deref(), Some("Mine of field two."));
    assert_eq!(page.review(), one);
    let draft = page.state.book.review.number;
    let undecided = page.unsaved.take_back(&save.target, draft, &[]);
    page.unsaved.keep_undecided(&page.computer, &undecided);
    assert_eq!(page.unsaved.stop_at_end(&page.computer), waiting);
}

#[test]
fn a_save_over_an_older_load_names_no_later_text_of_the_field() {
    for other in [BOOK, BookId(2)] {
        let mut page = Page::open(Some("Old."), &[]);
        page.change("Old. Long.");
        page.save();
        assert_eq!(page.review().as_deref(), Some("Old. Long."));
        page.load(other);
        *page.computer.review.lock() = Some("Old.".into());
        page.load(BOOK);
        assert_eq!(page.field, "Old.");
        page.change("Old. Word.");
        let save = page.begin_save();
        *page.computer.review.lock() = Some("Old. Long.".into());
        let result = page.unsaved.review(save.clone()).run(&page.computer);
        page.answer(&save, result);
        assert_eq!(page.review().as_deref(), Some("Old. Long."));
        assert_eq!(page.field, "Old. Long.\n\nOld. Word.");
    }
}

#[test]
fn a_refused_text_that_the_disk_does_not_take_waits_beside_the_next_save() {
    let mut page = page_with_a_refused_save_on_a_full_disk();
    assert_eq!(page.field, "New.\n\nTyped.");
    assert_eq!(page.waiting(), 0);
    page.load(BookId(2));
    page.load(BOOK);
    assert_eq!(page.field, "New.\n\nTyped.", "the list has it");

    page.load(BookId(2));
    *page.computer.review.lock() = Some("Old.".into());
    page.load(BOOK);
    assert_eq!(page.field, "Old.");
    page.change("Old. Word.");
    page.save();
    assert_eq!(page.review().as_deref(), Some("Old. Word."));
    let waiting = page.unsaved.stop_at_end(&page.computer);
    let texts: Vec<_> = waiting.iter().map(|note| note.text.as_deref()).collect();
    assert_eq!(texts, [Some("Typed.")]);
}

fn typed_texts(page: &Page) -> TypedTexts {
    let saves = page.state.book.review.unsaved_saves(&page.field);
    page.unsaved.typed_texts(|texts| {
        for save in &saves {
            texts.review(save.clone());
        }
        saves.clone()
    })
}

fn check_a_quit(page: &Page) {
    page.unsaved.check_at_end(&page.computer, typed_texts(page));
}

fn refuse_a_text_of_a_second_field(page: &Page, text: &str) {
    let mut second = super::ReviewDraft::default();
    second.load(Some(library()), BOOK, "Old.");
    let save = second.save_request(text).unwrap();
    let result = page.unsaved.review(save.clone()).run(&page.computer);
    let Ok(ReviewOutcome::Other { waiting, .. }) = result else {
        panic!("{result:?}");
    };
    let undecided = (page.unsaved).take_back(&save.target, save.draft, &waiting);
    page.unsaved.keep_undecided(&page.computer, &undecided);
}

fn waiting_texts(page: &Page) -> Vec<Option<String>> {
    let waiting = page.unsaved.stop_at_end(&page.computer).into_iter();
    waiting.map(|note| note.text).collect()
}

#[test]
fn a_cancelled_quit_on_a_full_disk_ends_the_refused_text_that_the_library_took_a_text_over() {
    let mut page = page_with_a_refused_save_on_a_full_disk();
    page.change("Both.");
    check_a_quit(&page);
    assert_eq!(page.review().as_deref(), Some("Both."));
    page.change("Both.");
    assert_eq!(waiting_texts(&page), [None; 0]);
}

#[test]
fn a_cancelled_quit_on_a_full_disk_ends_only_the_refused_text_that_the_library_took() {
    let page = page_with_a_refused_save_on_a_full_disk();
    refuse_a_text_of_a_second_field(&page, "Second.");
    *page.computer.review.lock() = Some("Old.".into());
    check_a_quit(&page);
    assert_eq!(page.review().as_deref(), Some("Second."));
    assert_eq!(waiting_texts(&page), [Some("Typed.".to_owned())]);
}

#[test]
fn a_text_that_a_late_check_stored_is_no_text_of_a_field_that_did_not_show_it() {
    let page = page_with_a_refused_save_on_a_full_disk();
    let texts = typed_texts(&page);
    refuse_a_text_of_a_second_field(&page, "Second.");
    *page.computer.review.lock() = Some("Old.".into());
    page.unsaved.check_at_end(&page.computer, texts);
    assert_eq!(page.review().as_deref(), Some("Typed."));
    let waiting = page.unsaved.stop_at_end(&page.computer);
    assert_eq!(waiting.len(), 1, "{waiting:?}");
    let step = waiting[0].review_step(Some("Typed."));
    assert_eq!(step, ReviewStep::KeepBoth, "{waiting:?}");
}

#[test]
fn a_save_below_a_refused_text_names_no_earlier_saved_text() {
    let mut page = Page::open(Some("Old."), &[]);
    page.change("Mine.");
    page.save();
    *page.computer.review.lock() = Some("New.".into());
    page.change("Typed.");
    page.save();
    assert_eq!(page.field, "New.\n\nTyped.");
    *page.computer.review.lock() = Some("Mine.".into());
    page.change("Last.");
    page.save();
    assert_eq!(page.review().as_deref(), Some("Mine."));
    assert_eq!(page.field, "Mine.\n\nLast.");
}

#[test]
fn a_step_back_during_a_check_of_a_quit_is_no_text_that_has_a_place() {
    for is_on_disk in [false, true] {
        let mut page = page_with_a_refused_save_on_a_full_disk();
        if is_on_disk {
            *page.computer.is_full.lock() = false;
            check_a_quit(&page);
            *page.computer.is_full.lock() = true;
        }
        let shown = page.field.clone();
        *page.computer.review.lock() = Some("Newest.".into());
        page.change(&format!("{shown}x"));
        let texts = typed_texts(&page);
        let checked = page.unsaved.check_at_end(&page.computer, texts);
        let named = |typed: &[WaitingNote]| {
            let lost = checked.lost(typed).expect("the check knows each text");
            lost.into_iter().map(|note| note.text).collect::<Vec<_>>()
        };
        let newer = Some(format!("{shown}x"));
        assert_eq!(named(&checked.asked), [newer], "{is_on_disk}");
        page.change(&shown);
        typed_texts(&page);
        let typed = Some("Typed.".to_owned());
        let is_lost = (!is_on_disk).then(|| typed.clone());
        let lost = named(&page.unsaved.typed());
        assert_eq!(lost, Vec::from_iter(is_lost), "{is_on_disk}");
        assert_eq!(waiting_texts(&page), [typed], "{is_on_disk}");
    }
}

#[test]
fn a_page_learns_that_a_check_stored_its_review_also_if_another_text_of_the_book_waits() {
    let mut page = page_with_a_refused_save_on_a_full_disk();
    refuse_a_text_of_a_second_field(&page, "Second.");
    let shown = page.field.clone();
    let typed = format!("{shown}x");
    page.change(&typed);
    let texts = typed_texts(&page);
    let checked = page.unsaved.check_at_end(&page.computer, texts);
    assert_eq!(page.review(), Some(typed.clone()));
    let lost = checked.lost(&checked.asked).unwrap();
    assert_eq!(lost.len(), 1, "{lost:?}");
    page.end_check(&checked);
    assert_eq!(page.line(), ReviewLine::Saved);
    page.change(&shown);
    page.save();
    assert_eq!(page.review(), Some(shown));
}

#[test]
fn a_text_that_the_user_types_again_during_a_check_of_a_quit_is_lost() {
    let mut page = page_with_a_refused_save_on_a_full_disk();
    *page.computer.review.lock() = Some("Newest.".into());
    page.change("Last.");
    let texts = typed_texts(&page);
    let checked = page.unsaved.check_at_end(&page.computer, texts);
    page.change("Typed.");
    typed_texts(&page);
    let lost = checked.lost(&page.unsaved.typed()).unwrap().into_iter();
    let lost: std::collections::BTreeSet<_> = lost.filter_map(|note| note.text).collect();
    assert_eq!(lost, ["Typed.".to_owned()].into());
}

#[test]
fn a_save_that_a_check_of_a_quit_replaced_is_not_stored() {
    let mut page = Page::open(Some("Old."), &[]);
    *page.computer.is_full.lock() = true;
    page.change("One.");
    let save = page.begin_save();
    let store = page.unsaved.review(save.clone());
    page.change("Two.");
    let checked = (page.unsaved).check_at_end(&page.computer, typed_texts(&page));
    page.end_check(&checked);
    assert_eq!(page.review().as_deref(), Some("Two."));
    let result = store.run(&page.computer);
    assert_eq!(result, Ok(ReviewOutcome::NotSent));
    page.answer(&save, result);
    assert_eq!(page.line(), ReviewLine::Saved);
    page.change("One.");
    page.save();
    assert_eq!(page.review().as_deref(), Some("One."));
}

#[test]
fn a_text_whose_save_did_not_run_can_go_again() {
    for is_open in [true, false] {
        let mut page = Page::open(Some("Old."), &[]);
        page.change("One.");
        let save = page.begin_save();
        if !is_open {
            let review = &mut page.state.book.review;
            review.leave("One.");
            page.field = review.load(Some(library()), BookId(2), "").unwrap();
        }
        let review = &mut page.state.book.review;
        let left = review.unsaved_saves(&page.field);
        assert_eq!(left.len(), 1, "open: {is_open}");
        assert!(!review.begin_save(&left[0]), "a save runs");
        let is_changed = review.save_not_sent(&save.target, &page.field);
        assert_eq!(is_changed, is_open);
        assert_eq!(review.unsaved_saves(&page.field), left, "open: {is_open}");
        assert!(review.begin_save(&left[0]), "open: {is_open}");
    }
}

#[test]
fn a_step_back_from_a_text_with_other_spaces_ends_no_waiting_review() {
    for (typed, changed) in [("Typed.", "Typed.\n"), ("\n\nTyped.", "Typed.")] {
        let mut page = Page::open(Some("New."), &[typed]);
        let shown = page.field.clone();
        page.change(changed);
        let save = page.begin_save();
        page.unsaved.review(save);
        page.change(&shown);
        let waiting = typed_texts(&page);
        let checked = page.unsaved.check_at_end(&page.computer, waiting);
        let texts: Vec<_> = (checked.asked.iter())
            .map(|note| note.text.as_deref())
            .collect();
        assert_eq!(texts, [Some(typed), Some("New.")]);
        let [older, newer] = &checked.asked[..] else {
            panic!("two texts");
        };
        assert!(!newer.is_over(older), "{typed:?}: {newer:?}");
    }
}

#[test]
fn a_text_whose_save_fails_beside_a_late_check_of_a_quit_replaces_no_text_put_back() {
    for is_open in [true, false] {
        let mut page = Page::open(Some("Old."), &[]);
        *page.computer.is_full.lock() = true;
        page.change("Mine.");
        let texts = page.begin_check();
        let checked = page.unsaved.check_at_end(&page.computer, texts);
        assert_eq!(page.review().as_deref(), Some("Mine."));
        page.change("Wrong.");
        *page.computer.is_away.lock() = true;
        page.save();
        page.change("Mine.");
        if !is_open {
            page.open_another_book();
        }
        page.end_check(&checked);
        let at_the_end = page.texts_at_the_end();
        assert_eq!(at_the_end, [Some("Mine.".into())], "open: {is_open}");
    }
}

#[test]
fn a_text_put_back_beside_a_save_and_a_check_of_a_quit_is_a_change_until_a_save_has_it() {
    for (first, is_open) in [
        ("Mine.", true),
        ("Mine.", false),
        ("One.", true),
        ("One.", false),
    ] {
        let mut page = Page::open(Some("Old."), &[]);
        *page.computer.is_full.lock() = true;
        page.change(first);
        let save = page.begin_save();
        let result = page.unsaved.review(save.clone()).run(&page.computer);
        page.change("Mine.");
        let texts = page.begin_check();
        let checked = page.unsaved.check_at_end(&page.computer, texts);
        assert_eq!(page.review().as_deref(), Some("Mine."));
        page.end_check(&checked);
        page.change("");
        let emptied = page.state.book.review.save_request("").unwrap();
        let begins = page.state.book.review.begin_save(&emptied);
        assert!(!begins, "{first}: the reply of the first save is not here");
        page.change(first);
        if !is_open {
            page.open_another_book();
        }
        page.answer(&save, result);
        let left = page.state.book.review.unsaved_saves(&page.field);
        let texts: Vec<_> = left.iter().map(|save| save.text.as_str()).collect();
        assert_eq!(texts, [first], "open: {is_open}");
        assert!(page.state.book.review.begin_save(&left[0]));
        let result = page.unsaved.review(left[0].clone()).run(&page.computer);
        page.answer(&left[0], result);
        assert_eq!(page.review().as_deref(), Some(first), "open: {is_open}");
        assert_eq!(page.texts_at_the_end(), [None; 0], "{first} {is_open}");
    }
}

#[test]
fn a_review_put_back_after_a_check_of_a_quit_without_a_reply_goes_to_the_library() {
    for is_late in [false, true] {
        let mut page = Page::open(Some("Old."), &[]);
        *page.computer.is_full.lock() = true;
        *page.computer.loses_replies.lock() = true;
        page.change("Last.");
        let texts = if is_late {
            page.begin_check()
        } else {
            typed_texts(&page)
        };
        let checked = page.unsaved.check_at_end(&page.computer, texts);
        assert_eq!(page.review().as_deref(), Some("Last."));
        page.end_check(&checked);
        *page.computer.loses_replies.lock() = false;
        page.change("Old.");
        page.save();
        assert_eq!(page.review().as_deref(), Some("Old."), "late: {is_late}");
        assert_eq!(page.field, "Old.");
        assert_eq!(page.line(), ReviewLine::Saved);
    }
}

#[test]
fn a_review_put_back_after_a_check_of_a_quit_that_the_library_refused_is_no_change() {
    let mut page = Page::open(Some("Old."), &[]);
    *page.computer.is_full.lock() = true;
    *page.computer.review.lock() = Some("New.".into());
    page.change("Last.");
    let checked = (page.unsaved).check_at_end(&page.computer, typed_texts(&page));
    page.end_check(&checked);
    page.change("Old.");
    assert_eq!(page.texts_at_the_end(), [None; 0]);
}

#[test]
fn a_review_put_back_beside_a_refused_save_and_a_late_check_of_a_quit_waits() {
    for is_open in [true, false] {
        let mut page = Page::open(Some("Old."), &[]);
        *page.computer.is_full.lock() = true;
        page.change("Mine.");
        let texts = page.begin_check();
        let checked = page.unsaved.check_at_end(&page.computer, texts);
        assert_eq!(page.review().as_deref(), Some("Mine."));
        page.change("Wrong.");
        let save = page.begin_save();
        page.change("Old.");
        if !is_open {
            page.open_another_book();
        }
        *page.computer.review.lock() = Some("New.".into());
        let result = page.unsaved.review(save.clone()).run(&page.computer);
        page.answer(&save, result);
        page.end_check(&checked);
        let at_the_end = page.texts_at_the_end();
        assert!(at_the_end.contains(&Some("Old.".into())), "{at_the_end:?}");
    }
}

#[test]
fn a_late_check_of_a_quit_hides_no_newer_review_that_the_field_shows() {
    let mut page = Page::open(Some("Old."), &[]);
    *page.computer.is_full.lock() = true;
    page.change("Mine.");
    let texts = page.begin_check();
    let checked = page.unsaved.check_at_end(&page.computer, texts);
    *page.computer.review.lock() = Some("New.".into());
    page.change("");
    page.save();
    assert_eq!(page.field, "New.");
    page.end_check(&checked);
    page.change("Newer.");
    page.save();
    assert_eq!(page.review().as_deref(), Some("Newer."));
    assert_eq!(page.field, "Newer.");
}

#[test]
fn a_field_that_opens_again_during_a_late_check_of_a_quit_names_no_text_of_the_check() {
    for loses_reply in [false, true] {
        for saves_first in [false, true] {
            let mut page = Page::open(Some("Old."), &[]);
            *page.computer.is_full.lock() = true;
            page.change("Mine.");
            let texts = page.begin_check();
            let save = page.begin_save();
            page.open_another_book();
            let result = page.unsaved.review(save.clone()).run(&page.computer);
            page.answer(&save, result);
            let review = &mut page.state.book.review;
            // The copy of a computer without a connection is older.
            page.field = review.load(Some(library()), BOOK, "Old.").unwrap();
            assert_eq!(page.field, "Old.");
            let target = crate::book::BookTarget {
                library: library(),
                book: BOOK,
            };
            page.unsaved.open_review(&target, &page.state.book.review);
            page.change("Old. More.");
            let begun = saves_first.then(|| {
                let save = page.begin_save();
                (page.unsaved.review(save.clone()), save)
            });
            *page.computer.loses_replies.lock() = loses_reply;
            let checked = page.unsaved.check_at_end(&page.computer, texts);
            *page.computer.loses_replies.lock() = false;
            page.end_check(&checked);
            match begun {
                Some((store, save)) => {
                    let result = store.run(&page.computer);
                    page.answer(&save, result);
                }
                None => page.save(),
            }
            let way = format!("loses the reply: {loses_reply}, saves first: {saves_first}");
            assert_eq!(page.review().as_deref(), Some("Mine."), "{way}");
            assert_eq!(page.field, "Mine.\n\nOld. More.", "{way}");
        }
    }
}

#[test]
fn a_review_that_the_library_did_not_take_yet_is_the_text_of_the_field_and_goes_again() {
    // `None`: the page tries again with the same text.
    for change in [None, Some("Mine."), Some("Old.")] {
        for is_beside in [false, true] {
            let way = format!("{change:?}, beside an older one: {is_beside}");
            let mut page = Page::open(Some("Old."), &["Typed."]);
            assert_eq!(page.field, "Typed.", "{way}");
            if is_beside {
                let mut newest = typed("Typed.");
                newest.replaces.push(Some("First.".into()));
                let older = [typed_over("Other.", "Older."), typed("First.")];
                *page.computer.file.lock() = [&older[..], &[newest]].concat();
                page.state.book.review = Default::default();
                page.unsaved = UnsavedNotes::default();
                page.load(BOOK);
                assert_eq!(page.field, "Typed.\n\nOther.", "{way}");
            }
            assert_eq!(page.line(), ReviewLine::NotSaved, "{way}");
            page.load(BOOK);
            assert_eq!(page.line(), ReviewLine::NotSaved, "a second load, {way}");
            if let Some(text) = change {
                page.change(text);
            }
            page.save();
            let wanted = change.unwrap_or("Typed.");
            assert_eq!(page.review().as_deref(), Some(wanted), "{way}");
            let waits = change.is_none() && is_beside;
            assert_eq!(page.waiting(), usize::from(waits), "{way}");
            let line = [ReviewLine::Saved, ReviewLine::NotSaved][usize::from(waits)];
            assert_eq!(page.line(), line, "{way}");
        }
    }
}

#[test]
fn a_quit_before_the_next_try_keeps_a_review_that_waits() {
    for is_away in [false, true] {
        let mut page = Page::open(Some("Old."), &["Typed."]);
        *page.computer.is_away.lock() = is_away;
        assert_eq!(page.texts_at_the_end(), [Some("Typed.".to_owned())]);
    }
}
