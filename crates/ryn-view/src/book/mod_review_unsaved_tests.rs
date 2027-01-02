use std::collections::HashMap;

use parking_lot::Mutex;
use ryn_api::{ApiError, ApiResult, BookDetail, BookId, ErrorKind, LibraryId, PartialBackend};

use super::{ReviewDraft, ReviewField, ReviewLine, ReviewSave, ReviewSaved, actions};
use crate::failure::Place;
use crate::state::ViewState;

const A: BookId = BookId(1);
const B: BookId = BookId(2);

fn place() -> Place {
    let library = LibraryId("lib".into());
    Place::Library(ryn_api::Computer::default(), library)
}

#[derive(Default)]
struct OtherMac {
    away: Mutex<bool>,
    reviews: Mutex<HashMap<BookId, String>>,
}

impl PartialBackend for OtherMac {
    fn book(&self, _library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        let mut detail = super::tests::middlemarch();
        detail.row.id = book;
        detail.review = self.reviews.lock().get(&book).cloned();
        Ok(detail)
    }

    fn set_review(
        &self,
        _library: &LibraryId,
        book: BookId,
        review: Option<String>,
    ) -> ApiResult<()> {
        if *self.away.lock() {
            return Err(ApiError::new(ErrorKind::Network, "Can't reach the Mac."));
        }
        self.reviews.lock().insert(book, review.unwrap_or_default());
        Ok(())
    }
}

struct Window {
    state: ViewState,
    field: String,
    mac: OtherMac,
}

impl Window {
    fn new() -> Self {
        let mut state = ViewState::default();
        state.library.current = Some(LibraryId("home".into()));
        let mac = OtherMac::default();
        mac.reviews.lock().insert(A, "Old.".into());
        Self {
            state,
            field: String::new(),
            mac,
        }
    }

    fn open(&mut self, book: BookId) {
        self.state.open_book(book);
        let asked = self.state.detail_request(book).expect("a library is open");
        let reply = actions::load_detail(&self.mac, &asked).expect("the book loads");
        self.state.apply_book_detail(&asked, reply);
        let detail = self.state.book.detail.clone().expect("the detail came");
        let place = Some(asked.place.clone());
        let fields = self
            .state
            .book
            .apply_detail_fields(place, &detail, &self.field);
        if let Some(ReviewField::Sync(text) | ReviewField::Set(text)) = fields.review {
            self.field = text;
        }
        if let Some(save) = fields.save {
            self.send(&save);
        }
    }

    fn types(&mut self, text: &str) {
        self.field = text.to_owned();
        assert!(self.state.book.review.edited(text));
    }

    fn flush(&mut self) {
        let save = self.state.book.review.save_request(&self.field);
        self.send(&save.expect("the review changed"));
    }

    fn send(&mut self, save: &ReviewSave) {
        let book = &mut self.state.book;
        if !book.review.begin_save(save) {
            return;
        }
        if (self
            .mac
            .set_review(&save.target.library, save.target.book, save.review.clone()))
        .is_ok()
        {
            book.apply_review_saved(save, &self.field);
        } else {
            book.review.save_failed(save);
        }
    }

    fn stored(&self, book: BookId) -> Option<String> {
        self.mac.reviews.lock().get(&book).cloned()
    }
}

#[test]
fn a_review_that_did_not_save_is_in_the_field_again_after_another_book() {
    let mut window = Window::new();
    window.open(A);
    *window.mac.away.lock() = true;
    window.types("A long new review.");
    window.flush();

    window.open(B);
    assert_eq!(window.field, "", "book B has no review");
    window.open(A);
    assert_eq!(
        window.field, "A long new review.",
        "the review that the user typed is gone, and the library never got it"
    );
    assert!(window.state.book.review.dirty, "the save still waits");

    *window.mac.away.lock() = false;
    window.flush();
    assert_eq!(window.stored(A).as_deref(), Some("A long new review."));
    assert!(!window.state.book.review.dirty);
}

#[test]
fn a_review_of_a_book_that_the_window_left_goes_again_until_it_is_saved() {
    let mut window = Window::new();
    window.open(A);
    *window.mac.away.lock() = true;
    window.types("A long new review.");
    window.open(B);
    window.types("Not for me.");

    let again = |window: &mut Window| {
        let saves = window.state.book.review.unsaved_saves(&window.field);
        for save in &saves {
            window.send(save);
        }
        saves.len()
    };
    assert_eq!(again(&mut window), 2, "the reviews of both books wait");
    assert_eq!(again(&mut window), 2, "a try that fails keeps them");

    *window.mac.away.lock() = false;
    assert_eq!(again(&mut window), 2);
    assert_eq!(window.stored(A).as_deref(), Some("A long new review."));
    assert_eq!(window.stored(B).as_deref(), Some("Not for me."));
    assert_eq!(again(&mut window), 0, "no saved review goes again");
    assert_eq!(window.field, "Not for me.");
}

#[test]
fn the_save_of_an_older_text_keeps_the_newer_text_of_a_book_that_the_window_left() {
    let mut window = Window::new();
    window.open(A);
    window.types("First words.");
    let older = window.state.book.review.save_request(&window.field);
    let older = older.expect("the review changed");
    *window.mac.away.lock() = true;
    window.types("First words, and more.");
    window.open(B);

    *window.mac.away.lock() = false;
    window.send(&older);
    window.open(A);
    assert_eq!(window.field, "First words, and more.");
    assert!(window.state.book.review.dirty);
}

#[test]
fn a_text_taken_back_during_its_save_is_saved_again() {
    let mut window = Window::new();
    window.open(A);
    window.types("Bad");
    let save = window.state.book.review.save_request("Bad");
    let save = save.expect("the review changed");
    assert!(window.state.book.review.begin_save(&save));
    window.types("Old.");

    let mut closed = window.state.book.review.clone();
    let at_end = closed.take_unsaved("Old.");
    assert_eq!(at_end.len(), 1, "the end of the app stores the text");
    assert_eq!(closed.take_unsaved("Old."), [], "the text goes one time");
    let next = window.state.book.review.save_request("Old.");
    let next = next.expect("the library can hold the other text");
    assert!(!window.state.book.review.begin_save(&next), "it waits");

    let saved = |window: &mut Window| {
        let book = &mut window.state.book;
        book.apply_review_saved(&save, &window.field)
    };
    let mut left = Window::new();
    left.state = window.state.clone();
    left.field = window.field.clone();
    assert_eq!(saved(&mut window), ReviewSaved::Edited);
    assert!(window.state.book.review.begin_save(&next));

    left.open(B);
    let next = ReviewSave {
        saved: Some("Bad".into()),
        ..next
    };
    assert_eq!(saved(&mut left), ReviewSaved::Next(Box::new(next)));
}

#[test]
fn a_text_taken_back_goes_again_until_a_save_succeeds() {
    let mut window = Window::new();
    window.open(A);
    window.types("Bad");
    let bad = window.state.book.review.save_request("Bad");
    let bad = bad.expect("the review changed");
    assert!(window.state.book.review.begin_save(&bad));
    window.mac.reviews.lock().insert(A, "Bad".into());
    window.state.book.review.save_failed(&bad);

    window.types("Old.");
    *window.mac.away.lock() = true;
    window.flush();
    window.flush();
    *window.mac.away.lock() = false;
    window.flush();
    assert_eq!(window.stored(A).as_deref(), Some("Old."));
    assert!(!window.state.book.review.dirty);
    assert_eq!(window.state.book.review.save_request("Old."), None);
}

#[test]
fn a_review_stays_not_saved_from_a_failure_to_the_next_save_that_succeeds() {
    let mut window = Window::new();
    let line = |window: &Window| window.state.book.review.line();
    window.open(A);
    assert_eq!(line(&window), ReviewLine::Saved);
    window.types("A long new review.");
    assert_eq!(line(&window), ReviewLine::Saving);
    *window.mac.away.lock() = true;
    window.flush();
    assert_eq!(line(&window), ReviewLine::NotSaved);
    window.types("A longer new review.");
    assert_eq!(line(&window), ReviewLine::NotSaved, "the user types on");
    let save = window.state.book.review.save_request(&window.field);
    let save = save.expect("the review changed");
    assert!(window.state.book.review.begin_save(&save));
    assert_eq!(line(&window), ReviewLine::NotSaved, "the next try runs");
    window.state.book.review.save_failed(&save);

    window.open(B);
    assert_eq!(line(&window), ReviewLine::Saved, "the review of book B");
    window.open(A);
    assert_eq!(line(&window), ReviewLine::NotSaved, "the review of book A");

    *window.mac.away.lock() = false;
    window.flush();
    assert_eq!(line(&window), ReviewLine::Saved);
}

#[test]
fn an_earlier_review_put_back_during_the_check_of_a_quit_is_a_change_also_after_the_page_is_left() {
    let mut draft = ReviewDraft::default();
    let place = Some(place());
    draft.load(place.clone(), BookId(1), "Old");
    assert!(draft.edited("Typed"));
    draft.begin_check("Typed");
    assert!(draft.edited("Old"));
    let left = draft
        .leave("Old")
        .expect("the library can have the typed text");
    assert_eq!(left.text, "Old");
    draft.load(place, BookId(2), "");
    assert!(draft.end_check());
    let typed = ReviewSave {
        text: "Typed".into(),
        ..left
    };
    let next = draft.saved(&typed, "");
    assert!(matches!(next, ReviewSaved::Next(save) if save.text == "Old"));
}

#[test]
fn a_late_check_of_a_quit_sets_no_text_below_a_field_that_shows_an_older_one() {
    let place = Some(place());
    for save_runs in [false, true] {
        let mut draft = ReviewDraft::default();
        draft.load(place.clone(), BookId(1), "Old");
        assert!(draft.edited("Old and long"));
        draft.begin_check("Old and long");
        let save = draft.leave("Old and long").unwrap();
        assert!(draft.begin_save(&save));
        draft.load(place.clone(), BookId(2), "");
        let in_library = [save.clone()];
        if save_runs {
            let ended = draft.end_check_of(&in_library, &[], "");
            assert_eq!(ended, (Vec::new(), true));
            let shown = draft.load(place.clone(), BookId(1), "Old");
            assert_eq!(shown.as_deref(), Some("Old and long"));
        } else {
            let done = draft.saved(&save, "");
            assert_eq!(done, ReviewSaved::Done);
            let shown = draft.load(place.clone(), BookId(1), "Old");
            assert_eq!(shown.as_deref(), Some("Old"));
            assert_eq!(draft.to_save("Old"), None);
            assert_eq!(draft.end_check_of(&in_library, &[], "Old").0, []);
            assert_eq!(draft.saved, "Old");
        }
    }
}

fn on_computer(server: Option<&str>) -> Place {
    let computer = server.map_or_else(ryn_api::Computer::default, ryn_api::Computer::with_server);
    Place::Library(computer, LibraryId("lib".into()))
}

#[test]
fn a_review_for_one_computer_stays_out_of_the_same_book_on_another_one() {
    let (study, laptop) = (on_computer(None), on_computer(Some("laptop")));
    let mut draft = ReviewDraft::default();
    draft.load(Some(study.clone()), A, "Old");
    assert!(draft.edited("Typed"));
    let save = draft.save_request("Typed").expect("a changed review");
    assert_eq!(save.place, study);
    assert!(draft.begin_save(&save));
    draft.save_failed(&save);

    assert!(draft.flushes_before(Some(&laptop), A));
    draft.leave("Typed");
    let shown = draft.load(Some(laptop), A, "Old");
    assert_eq!(shown.as_deref(), Some("Old"), "the field has the old text");
    assert_eq!(draft.line(), ReviewLine::Saved);
    assert_eq!(draft.save_request("Old"), None);
    let waits = draft.unsaved_saves("Old");
    assert_eq!(waits.len(), 1);
    assert_eq!((&waits[0].place, &*waits[0].text), (&study, "Typed"));

    let shown = draft.load(Some(study), A, "Old");
    assert_eq!(shown.as_deref(), Some("Typed"));
    assert_eq!(draft.line(), ReviewLine::NotSaved);
}

#[test]
fn a_late_answer_of_one_computer_says_nothing_about_the_field_of_another_one() {
    let (study, laptop) = (on_computer(None), on_computer(Some("laptop")));
    for at_a_quit in [false, true] {
        let mut draft = ReviewDraft::default();
        draft.load(Some(study.clone()), A, "Old");
        assert!(draft.edited("Typed"));
        draft.begin_check("Typed");
        let save = draft.leave("Typed").expect("a changed review");
        assert!(draft.begin_save(&save));
        draft.load(Some(laptop.clone()), A, "Old");
        assert!(draft.edited("Typed"));
        if at_a_quit {
            draft.end_check_of(&[save], &[], "Typed");
        } else {
            assert_eq!(draft.saved(&save, "Typed"), ReviewSaved::Done);
        }
        assert!(draft.dirty, "the laptop did not take it: {at_a_quit}");
        let next = draft.save_request("Typed").expect("it still waits");
        assert_eq!(next.place, laptop);
    }
}

#[test]
fn a_review_that_waits_for_its_computer_does_not_end_a_save_that_runs() {
    let mut draft = ReviewDraft::default();
    draft.load(Some(on_computer(None)), A, "Old");
    assert!(draft.edited("Typed"));
    let save = draft.save_request("Typed").expect("a changed review");
    assert!(draft.begin_save(&save));
    draft.save_waits(&save);
    assert!(!draft.begin_save(&save), "one save runs already");
    draft.save_failed(&save);
    draft.save_waits(&save);
    assert_eq!(draft.line(), ReviewLine::NotSaved);
    assert!(draft.begin_save(&save));
}
