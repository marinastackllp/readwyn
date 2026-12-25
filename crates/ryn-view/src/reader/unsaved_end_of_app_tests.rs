use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use ryn_api::{ApiError, BookId, HighlightChange, LibraryId, PartialBackend, ReviewStep};

use super::*;
use crate::book::ReviewDraft;

fn target() -> BookTarget {
    BookTarget {
        library: LibraryId("lib".into()),
        book: BookId(7),
    }
}

fn begin(unsaved: &UnsavedNotes, id: &str, base: Option<&str>, text: &str) -> NoteStore {
    let edit = NoteEdit::note(id.into(), text.into());
    unsaved.begin(target(), edit, base.map(str::to_owned), false)
}

#[test]
fn a_newer_text_replaces_the_texts_before_it_and_their_notes() {
    let unsaved = UnsavedNotes::default();
    let first = begin(&unsaved, "h", Some("stored"), "first");
    let _ = begin(&unsaved, "h", Some("stored"), "second");
    let kept = unsaved.kept(&target(), "h").expect("the text").note;
    assert_eq!(kept.text.as_deref(), Some("second"));
    for stored in ["stored", "first"] {
        let change = kept.change_of(Some(stored));
        assert_eq!(change, Some(HighlightChange::note(Some("second".into()))));
    }
    struct NoStore;
    impl PartialBackend for NoStore {
        fn update_highlight(
            &self,
            _: &LibraryId,
            _: BookId,
            _: &str,
            _: &HighlightChange,
        ) -> ApiResult<()> {
            panic!("an old text goes over a newer one");
        }
    }
    first.run(&NoStore).unwrap();
}

struct Takes;

impl PartialBackend for Takes {
    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        _: &HighlightChange,
    ) -> ApiResult<()> {
        Ok(())
    }

    fn set_review(&self, _: &LibraryId, _: BookId, _: Option<String>) -> ApiResult<()> {
        Ok(())
    }
}

fn on_book_page(unsaved: &UnsavedNotes, base: Option<&str>, text: &str) -> NoteStore {
    let edit = NoteEdit::note("h".into(), text.into());
    unsaved.book_page_note(target(), edit, Some(base.map(str::to_owned)))
}

#[test]
fn the_texts_of_the_reader_and_of_the_book_page_for_one_highlight_both_wait() {
    let unsaved = UnsavedNotes::default();
    let _ = begin(&unsaved, "h", Some("old"), "reader");
    let _ = on_book_page(&unsaved, Some("old"), "book page");
    let waiting = unsaved.stop_at_end(&Takes);
    let texts: Vec<_> = waiting.iter().map(|note| note.text.as_deref()).collect();
    assert_eq!(texts, [Some("book page"), Some("reader")]);
}

#[test]
fn a_text_does_not_undo_a_later_save_of_the_other_page() {
    let both = Some(HighlightChange::note(Some("old\n\ntyped".into())));
    for reader_first in [true, false] {
        let unsaved = UnsavedNotes::default();
        let save = |in_reader: bool, base: &str, text: &str| {
            if in_reader {
                begin(&unsaved, "h", Some(base), text)
            } else {
                on_book_page(&unsaved, Some(base), text)
            }
        };
        let _ = save(reader_first, "old", "typed");
        save(!reader_first, "old", "new").run(&Takes).unwrap();
        save(!reader_first, "new", "old").run(&Takes).unwrap();
        let waiting = unsaved.stop_at_end(&Takes);
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].change_of(Some("old")), both, "{reader_first}");
    }
}

#[test]
fn a_text_after_a_save_whose_reply_did_not_come_yet_replaces_that_save() {
    let unsaved = UnsavedNotes::default();
    on_book_page(&unsaved, Some("old"), "one")
        .run(&Takes)
        .unwrap();
    let _ = on_book_page(&unsaved, Some("old"), "one and two");
    let waiting = unsaved.stop_at_end(&Takes);
    let change = HighlightChange::note(Some("one and two".into()));
    assert_eq!(waiting[0].change_of(Some("one")), Some(change));

    for leaves in [false, true] {
        let mut draft = ReviewDraft::default();
        draft.load(Some(target().library), target().book, "old");
        draft.edited("one");
        let one = draft.save_request("one").expect("a changed review");
        assert!(draft.begin_save(&one));
        unsaved.review(one).run(&Takes).unwrap();
        draft.edited("one and two");
        if leaves {
            draft.leave("one and two");
            draft.load(Some(target().library), BookId(8), "");
        }
        let field = if leaves { "" } else { "one and two" };
        for save in draft.take_unsaved(field) {
            unsaved.review(save);
        }
        let waiting = unsaved.stop_at_end(&Takes);
        assert_eq!(waiting.len(), 1, "leaves: {leaves}");
        assert_eq!(waiting[0].text.as_deref(), Some("one and two"));
        let step = waiting[0].review_step(Some("one"));
        assert_eq!(step, ryn_api::ReviewStep::Store, "leaves: {leaves}");
    }
}

#[test]
fn a_review_typed_after_a_quit_that_stored_nothing_replaces_the_one_before() {
    struct Nowhere;
    impl PartialBackend for Nowhere {
        fn store_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
            notes.to_vec()
        }
    }
    let unsaved = UnsavedNotes::default();
    let review = |text: &str| ReviewSave::new(target(), Some("Old".into()), text.into());
    unsaved.review(review("older"));
    let waiting = unsaved.stop_at_end(&Takes);
    unsaved.store_at_end(&Nowhere, &waiting);
    unsaved.review(review("newer"));
    let waiting = unsaved.stop_at_end(&Takes);
    let texts: Vec<_> = waiting.iter().map(|note| note.text.as_deref()).collect();
    assert_eq!(texts, [Some("newer")]);
    for stored in ["Old", "older"] {
        assert_eq!(waiting[0].review_step(Some(stored)), ReviewStep::Store);
    }
}

/// The disk is full, and the library takes only the text of the highlight "h".
struct TakesOne;

impl PartialBackend for TakesOne {
    fn keep_waiting_notes(&self, _: &[WaitingNote]) -> ApiResult<()> {
        Err(ApiError::other("The disk is full."))
    }

    fn store_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        let mut left = notes.to_vec();
        left.retain(|note| note.highlight.as_deref() != Some("h"));
        left
    }
}

#[test]
fn a_quit_that_stops_keeps_the_list_and_knows_the_text_that_the_library_took() {
    let unsaved = UnsavedNotes::default();
    let _ = begin(&unsaved, "h", Some("old"), "one");
    let _ = begin(&unsaved, "other", None, "two");
    let lost = unsaved.lost_at_end(&TakesOne, |texts| {
        let _ = begin(texts, "field", None, "three");
        Vec::new()
    });
    let texts: Vec<_> = lost.iter().map(|note| note.text.as_deref()).collect();
    assert_eq!(texts, [Some("two"), Some("three")]);
    for (id, kept) in [("h", true), ("other", true), ("field", false)] {
        assert_eq!(unsaved.kept(&target(), id).is_some(), kept, "{id}");
    }

    unsaved.notes.lock().kept.clear();
    let _ = begin(&unsaved, "h", Some("old"), "one and more");
    let waiting = unsaved.stop_at_end(&Takes);
    let change = HighlightChange::note(Some("one and more".into()));
    assert_eq!(waiting[0].change_of(Some("one")), Some(change));
}

#[test]
fn the_end_takes_a_text_off_the_disk_whose_store_ended_after_the_question_of_the_quit() {
    let unsaved = UnsavedNotes::default();
    let store = begin(&unsaved, "h", Some("old"), "typed");
    assert_eq!(unsaved.lost_at_end(&Takes, |_| Vec::new()), []);
    store.run(&Takes).unwrap();
    let waiting = unsaved.stop_at_end(&Takes);
    let texts: Vec<_> = waiting.iter().map(|note| note.text.as_deref()).collect();
    assert_eq!(texts, [Some("typed")]);
}

/// The store of the library waits for the go, and the disk is full.
struct SlowLibrary {
    runs: Sender<()>,
    refuses: Sender<()>,
    go: Mutex<Receiver<()>>,
}

impl PartialBackend for SlowLibrary {
    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        _: &HighlightChange,
    ) -> ApiResult<()> {
        self.runs.send(()).unwrap();
        let go = self.go.lock();
        go.recv_timeout(Duration::from_secs(30)).unwrap();
        Ok(())
    }

    fn keep_waiting_notes(&self, _: &[WaitingNote]) -> ApiResult<()> {
        self.refuses.send(()).unwrap();
        Err(ApiError::other("The disk is full."))
    }

    fn store_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        notes.to_vec()
    }
}

#[test]
fn a_quit_does_not_ask_about_a_text_whose_store_ends_well_meanwhile() {
    let ((runs, running), (refuses, refused)) = (channel(), channel());
    let (go, wait) = channel();
    let library = SlowLibrary {
        runs,
        refuses,
        go: Mutex::new(wait),
    };
    let unsaved = UnsavedNotes::default();
    let store = begin(&unsaved, "h", None, "typed");
    std::thread::scope(|scope| {
        scope.spawn(|| store.run(&library).unwrap());
        running.recv().unwrap();
        let asks = scope.spawn(|| unsaved.lost_at_end(&library, |_| Vec::new()));
        refused.recv().unwrap();
        go.send(()).unwrap();
        assert_eq!(asks.join().unwrap(), []);
    });
}
