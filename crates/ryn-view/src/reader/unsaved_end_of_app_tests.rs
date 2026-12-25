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

struct TakesOne;

impl PartialBackend for TakesOne {
    fn keep_waiting_notes(&self, _: &[WaitingNote], _: &[WaitingNote]) -> ApiResult<()> {
        Err(ApiError::other("The disk is full."))
    }

    fn store_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        let mut left = notes.to_vec();
        left.retain(|note| note.highlight.as_deref() != Some("h"));
        left
    }
}

fn texts(notes: &[WaitingNote]) -> Vec<Option<&str>> {
    notes.iter().map(|note| note.text.as_deref()).collect()
}

#[test]
fn a_quit_that_stops_keeps_the_list_and_knows_the_text_that_the_library_took() {
    let unsaved = UnsavedNotes::default();
    let _ = begin(&unsaved, "h", Some("old"), "one");
    let _ = begin(&unsaved, "other", None, "two");
    let typed = unsaved.typed_texts(|texts| {
        let _ = begin(texts, "field", None, "three");
        Vec::new()
    });
    let checked = unsaved.check_at_end(&TakesOne, typed);
    let lost = checked.lost(&checked.asked).expect("an answer");
    assert_eq!(texts(&lost), [Some("two"), Some("three")]);
    let in_library: Vec<_> = checked.notes_in_library().collect();
    assert_eq!(in_library.len(), 1);
    assert_eq!(in_library[0].0, Page::Reader);
    assert_eq!(in_library[0].1.text.as_deref(), Some("one"));
    for (id, kept) in [("h", false), ("other", true), ("field", false)] {
        assert_eq!(unsaved.kept(&target(), id).is_some(), kept, "{id}");
    }

    unsaved.notes.lock().kept.clear();
    let _ = begin(&unsaved, "h", Some("old"), "one and more");
    let waiting = unsaved.stop_at_end(&Takes);
    let change = HighlightChange::note(Some("one and more".into()));
    assert_eq!(waiting[0].change_of(Some("one")), Some(change));
}

struct Acts<'a> {
    before: &'a (dyn Fn() + Sync),
    during: &'a (dyn Fn() + Sync),
    asked: Mutex<Vec<WaitingNote>>,
}

impl PartialBackend for Acts<'_> {
    fn keep_waiting_notes(&self, _: &[WaitingNote], _: &[WaitingNote]) -> ApiResult<()> {
        (self.before)();
        Err(ApiError::other("The disk is full."))
    }

    fn store_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        self.asked.lock().extend_from_slice(notes);
        (self.during)();
        Vec::new()
    }
}

#[test]
fn a_text_that_the_user_saves_during_the_check_replaces_the_one_that_the_library_took() {
    let unsaved = UnsavedNotes::default();
    let typed = unsaved.typed_texts(|texts| {
        let _ = begin(texts, "h", Some("old"), "one");
        Vec::new()
    });
    let library = Acts {
        before: &|| (),
        during: &|| drop(begin(&unsaved, "h", Some("old"), "one and more")),
        asked: Mutex::default(),
    };
    unsaved.check_at_end(&library, typed);
    let waiting = unsaved.stop_at_end(&Takes);
    assert_eq!(texts(&waiting), [Some("one and more")]);
    let change = HighlightChange::note(Some("one and more".into()));
    assert_eq!(waiting[0].change_of(Some("one")), Some(change));
}

#[test]
fn a_text_that_the_user_discards_during_the_check_does_not_go_to_the_library() {
    let unsaved = UnsavedNotes::default();
    let review = ReviewSave::new(target(), None, "review".into());
    let typed = unsaved.typed_texts(|texts| {
        let _ = begin(texts, "h", None, "discarded");
        texts.review(review.clone());
        vec![review]
    });
    let library = Acts {
        before: &|| drop(unsaved.typed_texts(|_| Vec::new())),
        during: &|| (),
        asked: Mutex::default(),
    };
    let checked = unsaved.check_at_end(&library, typed);
    assert_eq!(texts(&library.asked.lock()), []);
    assert_eq!(checked.lost(&checked.asked), Some(Vec::new()));
    let _ = unsaved.typed_texts(|texts| {
        let _ = begin(texts, "h", None, "discarded");
        Vec::new()
    });
    assert_eq!(checked.lost(&unsaved.typed()), None, "ask again");
}

#[derive(Default)]
struct Disk {
    notes: Mutex<Vec<WaitingNote>>,
    writes: Mutex<u32>,
    is_full: Mutex<bool>,
    library_refuses: Mutex<Vec<&'static str>>,
}

impl PartialBackend for Disk {
    fn store_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        let refuses = self.library_refuses.lock();
        let mut left = notes.to_vec();
        left.retain(|note| {
            refuses
                .iter()
                .any(|text| note.text.as_deref() == Some(text))
        });
        left
    }

    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        _: &HighlightChange,
    ) -> ApiResult<()> {
        Ok(())
    }

    fn keep_waiting_notes(&self, notes: &[WaitingNote], old: &[WaitingNote]) -> ApiResult<()> {
        *self.writes.lock() += 1;
        let mut disk = self.notes.lock();
        let mut now = disk.clone();
        now.retain(|note| !old.contains(note));
        now.extend_from_slice(notes);
        if *self.is_full.lock() && !now.is_empty() {
            return Err(ApiError::other("The disk is full."));
        }
        *disk = now;
        Ok(())
    }
}

#[test]
fn the_end_takes_a_text_off_the_disk_whose_store_ended_after_the_question_of_the_quit() {
    let disk = Disk::default();
    let unsaved = UnsavedNotes::default();
    let store = begin(&unsaved, "h", Some("old"), "typed");
    let typed = unsaved.typed_texts(|_| Vec::new());
    let checked = unsaved.check_at_end(&disk, typed);
    assert_eq!(checked.lost(&checked.asked), Some(Vec::new()));
    assert_eq!(disk.notes.lock().len(), 1);
    store.run(&disk).unwrap();
    assert_eq!(unsaved.stop_at_end(&disk), []);
    assert_eq!(*disk.notes.lock(), []);
}

#[test]
fn one_write_replaces_the_text_on_the_disk_with_the_one_that_the_user_typed_on() {
    let disk = Disk::default();
    let unsaved = UnsavedNotes::default();
    for (at, text) in ["one", "one and more"].into_iter().enumerate() {
        let typed = unsaved.typed_texts(|texts| {
            let _ = begin(texts, "h", None, text);
            Vec::new()
        });
        if at == 0 {
            unsaved.check_at_end(&disk, typed);
        } else {
            unsaved.keep_typed_on_disk(&disk);
        }
        assert_eq!(texts(&disk.notes.lock()), [Some(text)]);
    }
    assert_eq!(*disk.writes.lock(), 2);
}

fn check(unsaved: &UnsavedNotes, disk: &Disk, fields: &[(&str, &str)]) -> Vec<WaitingNote> {
    let typed = unsaved.typed_texts(|texts| {
        for (id, text) in fields {
            let _ = begin(texts, id, None, text);
        }
        Vec::new()
    });
    let checked = unsaved.check_at_end(disk, typed);
    checked.lost(&checked.asked).expect("an answer")
}

#[test]
fn a_full_disk_keeps_the_old_text_only_while_no_place_has_the_new_one() {
    let disk = Disk::default();
    let unsaved = UnsavedNotes::default();
    assert_eq!(check(&unsaved, &disk, &[("h", "one")]), []);
    *disk.is_full.lock() = true;
    disk.library_refuses.lock().push("one and more");
    let lost = check(&unsaved, &disk, &[("h", "one and more")]);
    assert_eq!(texts(&lost), [Some("one and more")]);
    assert_eq!(texts(&disk.notes.lock()), [Some("one")]);
    let _ = begin(&unsaved, "h", None, "one and more");
    // A quit ends the window two times.
    for _ in 0..2 {
        let waiting = unsaved.stop_at_end(&disk);
        unsaved.store_at_end(&disk, &waiting);
        assert_eq!(texts(&disk.notes.lock()), [Some("one")]);
    }

    disk.library_refuses.lock().clear();
    let waiting = unsaved.stop_at_end(&disk);
    unsaved.store_at_end(&disk, &waiting);
    assert_eq!(texts(&disk.notes.lock()), []);
}

#[test]
fn a_check_takes_the_old_text_off_a_full_disk_after_the_library_took_the_new_one() {
    let disk = Disk::default();
    let unsaved = UnsavedNotes::default();
    let first = [("h", "one"), ("other", "two")];
    assert_eq!(check(&unsaved, &disk, &first), []);
    *disk.is_full.lock() = true;
    let more = [("h", "one and more"), ("other", "two and more")];
    assert_eq!(check(&unsaved, &disk, &more), []);
    assert_eq!(texts(&disk.notes.lock()), []);
}

#[test]
fn a_quit_does_not_ask_about_a_text_that_an_earlier_check_wrote() {
    let disk = Disk::default();
    let unsaved = UnsavedNotes::default();
    let fields = [("h", "one"), ("other", "two")];
    assert_eq!(check(&unsaved, &disk, &fields), []);
    *disk.is_full.lock() = true;
    disk.library_refuses.lock().push("two");
    let fields = [("h", "one and more"), ("other", "two")];
    assert_eq!(check(&unsaved, &disk, &fields), []);
    assert_eq!(texts(&disk.notes.lock()), [Some("one"), Some("two")]);
}
