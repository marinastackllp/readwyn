use ryn_api::{
    ApiError, BookDetail, BookId, ErrorKind, HighlightChange, HighlightColor, LibraryId, NoteEnd,
    PartialBackend, ReviewStep,
};

use super::*;
use crate::book::ReviewDraft;
use crate::book::tests::middlemarch;
use crate::notebook::tests::highlight;

fn target() -> BookTarget {
    BookTarget {
        library: LibraryId("lib".into()),
        book: BookId(7),
    }
}

fn key() -> ReviewKey {
    (place(), target())
}

fn place() -> crate::failure::Place {
    let this = ryn_api::Computer::default();
    crate::failure::Place::Library(this, target().library)
}

trait Gives {
    fn gives(&self, stored: Option<&str>) -> Option<HighlightChange>;
}

impl Gives for WaitingNote {
    fn gives(&self, stored: Option<&str>) -> Option<HighlightChange> {
        let change = self.change_of(stored)?;
        let note = change.note_after(stored.map(str::to_owned));
        Some(HighlightChange::note(note))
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
        let change = kept.gives(Some(stored));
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
        ) -> ApiResult<ryn_api::ChangedNote> {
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
        change: &HighlightChange,
    ) -> ApiResult<ryn_api::ChangedNote> {
        Ok(change.changed(None))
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
        assert_eq!(waiting[0].gives(Some("old")), both, "{reader_first}");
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
    assert_eq!(waiting[0].gives(Some("one")), Some(change));

    for leaves in [false, true] {
        let mut draft = ReviewDraft::default();
        draft.load(Some(place()), target().book, "old");
        draft.edited("one");
        let one = draft.save_request("one").expect("a changed review");
        assert!(draft.begin_save(&one));
        unsaved.review(one).run(&Takes).unwrap();
        draft.edited("one and two");
        if leaves {
            draft.leave("one and two");
            draft.load(Some(place()), BookId(8), "");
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

struct Nowhere;

impl PartialBackend for Nowhere {
    fn store_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        notes.to_vec()
    }
}

#[test]
fn a_review_typed_after_a_quit_that_stored_nothing_replaces_the_one_before() {
    let unsaved = UnsavedNotes::default();
    let review = |text: &str| ReviewSave::new(&key(), 1, Some("Old".into()), text.into());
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

#[test]
fn a_review_of_a_new_field_replaces_none_that_a_quit_stored_nowhere() {
    let unsaved = UnsavedNotes::default();
    let review =
        |draft, text: &str| ReviewSave::new(&key(), draft, Some("Old".into()), text.into());
    unsaved.review(review(1, "older"));
    let waiting = unsaved.stop_at_end(&Takes);
    unsaved.store_at_end(&Nowhere, &waiting);
    unsaved.review(review(2, "newer"));
    let waiting = unsaved.stop_at_end(&Takes);
    let texts: Vec<_> = waiting.iter().map(|note| note.text.as_deref()).collect();
    assert_eq!(texts, [Some("older"), Some("newer")]);
    assert_eq!(waiting[1].review_step(Some("older")), ReviewStep::KeepBoth);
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

    let _ = begin(&unsaved, "h", Some("old"), "one and more");
    let waiting = unsaved.stop_at_end(&Takes);
    let of_h = |note: &&WaitingNote| note.highlight.as_deref() == Some("h");
    let newer = waiting.iter().find(of_h).expect("the newer text");
    let change = HighlightChange::note(Some("one and more".into()));
    assert_eq!(newer.gives(Some("one")), Some(change));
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
    for (stored, wanted) in [
        ("one", "one and more"),
        ("other\n\none", "other\n\none\n\none and more"),
    ] {
        let change = HighlightChange::note(Some(wanted.into()));
        assert_eq!(waiting[0].gives(Some(stored)), Some(change));
    }

    let unsaved = UnsavedNotes::default();
    let review = |text: &str| ReviewSave::new(&key(), 1, Some("old".into()), text.into());
    let typed = unsaved.typed_texts(|texts| {
        texts.review(review("one"));
        vec![review("one")]
    });
    let library = Acts {
        before: &|| (),
        during: &|| drop(unsaved.review(review("one and more"))),
        asked: Mutex::default(),
    };
    unsaved.check_at_end(&library, typed);
    let waiting = unsaved.stop_at_end(&Takes);
    assert_eq!(texts(&waiting), [Some("one and more")]);
    assert_eq!(waiting[0].review_step(Some("one")), ReviewStep::Store);
}

#[test]
fn a_text_that_the_user_discards_during_the_check_does_not_go_to_the_library() {
    let unsaved = UnsavedNotes::default();
    let review = ReviewSave::new(&key(), 1, None, "review".into());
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
}

#[test]
fn a_discarded_review_stays_discarded_if_another_book_has_a_review_of_the_same_words() {
    let review = |book| {
        let target = BookTarget {
            book: BookId(book),
            ..target()
        };
        ReviewSave::new(&(place(), target), 1, None, "Good.".into())
    };
    let unsaved = UnsavedNotes::default();
    let look = |books: &[u64]| {
        unsaved.typed_texts(|texts| {
            let reviews: Vec<_> = books.iter().map(|book| review(*book)).collect();
            for review in &reviews {
                texts.review(review.clone());
            }
            reviews
        })
    };
    let typed = look(&[7, 8]);
    let library = Acts {
        before: &|| drop(look(&[8])),
        during: &|| (),
        asked: Mutex::default(),
    };
    let checked = unsaved.check_at_end(&library, typed);
    let books: Vec<_> = library.asked.lock().iter().map(|note| note.book).collect();
    assert_eq!(books, [BookId(8)]);
    assert_eq!(checked.reviews_in_library, [review(8)]);
}

#[test]
fn a_text_that_the_user_types_after_the_check_needs_a_new_check() {
    let unsaved = UnsavedNotes::default();
    let look = |text| {
        unsaved.typed_texts(|texts| {
            let _ = begin(texts, "h", None, text);
            Vec::new()
        })
    };
    let checked = unsaved.check_at_end(&TakesOne, look("one"));
    assert_eq!(checked.lost(&unsaved.typed()), Some(Vec::new()));
    look("one and more");
    assert_eq!(checked.lost(&unsaved.typed()), None);
}

#[derive(Default)]
struct FullDisk {
    is_away: bool,
    stored: Mutex<Vec<Option<String>>>,
}

impl PartialBackend for FullDisk {
    fn keep_waiting_notes(&self, _: &[WaitingNote], _: &[WaitingNote]) -> ApiResult<()> {
        Err(ApiError::other("The disk is full."))
    }

    fn store_notes_in_libraries(&self, notes: &[WaitingNote]) -> Vec<NoteEnd> {
        if self.is_away {
            return NoteEnd::of_each(notes, notes);
        }
        let taken = notes.iter().map(|note| note.text.clone());
        self.stored.lock().extend(taken);
        NoteEnd::of_each(notes, &[])
    }
}

#[test]
fn a_check_with_a_full_disk_gives_the_typed_review_to_the_library_or_says_that_it_is_lost() {
    let typed = Some("typed".to_owned());
    for is_away in [false, true] {
        let library = FullDisk {
            is_away,
            ..FullDisk::default()
        };
        let unsaved = UnsavedNotes::default();
        let review = ReviewSave::new(&key(), 1, Some("old".into()), "typed".into());
        let look = unsaved.typed_texts(|texts| {
            texts.review(review.clone());
            vec![review]
        });
        let checked = unsaved.check_at_end(&library, look);
        let in_library = checked.reviews_in_library.iter();
        let in_library: Vec<_> = in_library.map(|save| save.review.clone()).collect();
        let lost = checked.lost(&checked.asked).expect("an answer");
        let lost: Vec<_> = lost.into_iter().map(|note| note.text).collect();
        let (has, has_not) = (vec![typed.clone()], vec![]);
        let (wanted, wanted_lost) = if is_away {
            (has_not, has)
        } else {
            (has, has_not)
        };
        assert_eq!(*library.stored.lock(), wanted, "away: {is_away}");
        assert_eq!(in_library, wanted, "away: {is_away}");
        assert_eq!(lost, wanted_lost, "away: {is_away}");
    }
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
        change: &HighlightChange,
    ) -> ApiResult<ryn_api::ChangedNote> {
        Ok(change.changed(None))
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
    assert!(unsaved.disk_can_have_old_texts());
    unsaved.keep_typed_on_disk(&disk);
    assert_eq!(*disk.notes.lock(), []);
    assert!(!unsaved.disk_can_have_old_texts());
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
    assert!(!unsaved.has_texts_on_disk());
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

type Fields<'a> = &'a [(Page, &'a str)];

/// Its disk is full.
struct OneNote<'a> {
    detail: Mutex<BookDetail>,
    during: &'a (dyn Fn() + Sync),
}

impl OneNote<'_> {
    fn new(note: &str) -> Self {
        let mut detail = middlemarch();
        detail.annotations = vec![highlight("h", HighlightColor::Yellow)];
        let library = Self {
            detail: Mutex::new(detail),
            during: &|| (),
        };
        library.write(note);
        library
    }

    fn write(&self, note: &str) {
        self.detail.lock().annotations[0].note = Some(note.into());
    }

    fn note(&self) -> Option<String> {
        self.detail.lock().annotations[0].note.clone()
    }

    fn check(&self, unsaved: &UnsavedNotes, fields: Fields) {
        self.check_opened(unsaved, "old", fields);
    }

    /// The user opened the fields when the note was `opened`.
    fn check_opened(&self, unsaved: &UnsavedNotes, opened: &str, fields: Fields) {
        let typed = unsaved.typed_texts(|texts| {
            for (page, text) in fields {
                let _ = save_over(texts, *page, opened, text);
            }
            Vec::new()
        });
        unsaved.check_at_end(self, typed);
    }
}

impl PartialBackend for OneNote<'_> {
    fn book(&self, _: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        Ok(self.detail.lock().clone())
    }

    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        change: &HighlightChange,
    ) -> ApiResult<ryn_api::ChangedNote> {
        let note = &mut self.detail.lock().annotations[0].note;
        let before = note.clone();
        *note = change.note_after(before.clone());
        Ok(change.changed(before))
    }

    fn keep_waiting_notes(&self, _: &[WaitingNote], _: &[WaitingNote]) -> ApiResult<()> {
        Err(ApiError::other("The disk is full."))
    }

    fn store_notes_in_libraries(&self, notes: &[WaitingNote]) -> Vec<NoteEnd> {
        for note in notes {
            if let Some(change) = note.change_of(self.note().as_deref()) {
                self.update_highlight(&note.library, note.book, "h", &change)
                    .unwrap();
            }
        }
        (self.during)();
        NoteEnd::of_each(notes, &[])
    }
}

fn save_on(unsaved: &UnsavedNotes, page: Page, text: &str) -> NoteStore {
    save_over(unsaved, page, "old", text)
}

fn save_over(unsaved: &UnsavedNotes, page: Page, opened: &str, text: &str) -> NoteStore {
    match page {
        Page::Book => on_book_page(unsaved, Some(opened), text),
        _ => begin(unsaved, "h", Some(opened), text),
    }
}

const PAGES: [(Page, Page); 2] = [(Page::Book, Page::Reader), (Page::Reader, Page::Book)];
const BOTH: Option<&str> = Some("newer\n\ntyped");

#[test]
fn a_removal_takes_the_own_text_out_of_the_note_of_another_computer() {
    for (page, _) in PAGES {
        let library = OneNote::new("newer");
        let unsaved = UnsavedNotes::default();
        // A second check asks again about the text that the first one gave to the library.
        for _ in 0..2 {
            library.check(&unsaved, &[(page, "typed")]);
            assert_eq!(library.note().as_deref(), BOTH, "{page:?}");
        }
        save_on(&unsaved, page, "").run(&library).unwrap();
        assert_eq!(library.note().as_deref(), Some("newer"), "{page:?}");
    }
}

#[test]
fn a_removal_keeps_a_text_of_another_computer_with_the_same_words() {
    for (page, _) in PAGES {
        for text in ["", "typed"] {
            let library = OneNote::new("newer\n\ntyped");
            let unsaved = UnsavedNotes::default();
            library.check(&unsaved, &[(page, "typed\n\nmore")]);
            let note = library.note();
            save_on(&unsaved, page, text).run(&library).unwrap();
            assert!(
                library.note().unwrap().contains("typed"),
                "{page:?}: {note:?}"
            );
        }

        let library = OneNote::new("newer\n\ntyped");
        let unsaved = UnsavedNotes::default();
        library.check(&unsaved, &[(page, "typed")]);
        save_on(&unsaved, page, "").run(&library).unwrap();
        assert_eq!(library.note().as_deref(), BOTH, "{page:?}");

        let library = OneNote::new("newer");
        let unsaved = UnsavedNotes::default();
        library.check(&unsaved, &[(page, "first")]);
        library.write("newer\n\ntyped");
        for text in ["typed", ""] {
            save_on(&unsaved, page, text).run(&library).unwrap();
            assert_eq!(library.note().as_deref(), BOTH, "{page:?}, {text:?}");
        }

        let library = OneNote::new("newer");
        let unsaved = UnsavedNotes::default();
        library.check(&unsaved, &[(page, "typed\n\nmore")]);
        library.write("newer\n\ntyped\n\ntyped\n\nmore");
        for text in ["typed", ""] {
            save_on(&unsaved, page, text).run(&library).unwrap();
            let later = Some("newer\n\ntyped\n\ntyped\n\nmore");
            assert_eq!(library.note().as_deref(), later, "{page:?}, {text:?}");
        }
    }
}

#[test]
fn a_removal_during_the_check_takes_out_only_the_text_of_its_page() {
    for (page, other) in PAGES {
        let cases: [(&str, Fields, Option<&str>); 3] = [
            ("newer", &[(page, "typed")], Some("newer")),
            ("newer\n\ntyped", &[(page, "typed")], BOTH),
            ("newer", &[(page, "typed"), (other, "typed")], BOTH),
        ];
        for (before, fields, wanted) in cases {
            let unsaved = UnsavedNotes::default();
            let removal = Mutex::new(None);
            let during = || *removal.lock() = Some(save_on(&unsaved, page, ""));
            let library = OneNote {
                during: &during,
                ..OneNote::new(before)
            };
            library.check(&unsaved, fields);
            let removal = removal.lock().take().expect("the check asked the library");
            removal.run(&library).unwrap();
            assert_eq!(library.note().as_deref(), wanted, "{before:?}, {fields:?}");
        }
    }
}

#[test]
fn a_removal_on_one_page_keeps_the_same_words_of_the_other_page() {
    for (page, other) in PAGES {
        let library = OneNote::new("newer");
        let unsaved = UnsavedNotes::default();
        library.check(&unsaved, &[(page, "typed"), (other, "typed")]);
        assert_eq!(library.note().as_deref(), BOTH);
        save_on(&unsaved, page, "").run(&library).unwrap();
        assert_eq!(library.note().as_deref(), BOTH, "{page:?}, one check");

        for removal_waits in [false, true] {
            let library = OneNote::new("newer");
            let unsaved = UnsavedNotes::default();
            library.check(&unsaved, &[(page, "typed")]);
            let waits = removal_waits.then(|| save_on(&unsaved, page, ""));
            save_on(&unsaved, other, "typed").run(&library).unwrap();
            let removal = waits.unwrap_or_else(|| save_on(&unsaved, page, ""));
            removal.run(&library).unwrap();
            let way = format!("{page:?}, the removal waits: {removal_waits}");
            assert_eq!(library.note().as_deref(), BOTH, "{way}");
        }
    }
}

#[test]
fn a_text_that_the_user_changes_after_the_check_replaces_only_its_own_text() {
    for (page, other) in PAGES {
        for text in ["typed\n\nmore", "typed", "other", "other words", ""] {
            for changes_other in [false, true] {
                let library = OneNote::new("newer");
                let unsaved = UnsavedNotes::default();
                library.check(&unsaved, &[(page, "typed\n\nmore"), (other, "other")]);
                let other_text = if changes_other { "last" } else { "other" };
                let last = changes_other.then(|| save_on(&unsaved, other, other_text));
                save_on(&unsaved, page, text).run(&library).unwrap();
                if let Some(last) = last {
                    last.run(&library).unwrap();
                }
                let mut wanted = [(page, text), (other, other_text)];
                wanted.sort();
                let mut note = "newer".to_owned();
                for (_, text) in wanted {
                    if !text.is_empty() && !note.ends_with(&format!("\n\n{text}")) {
                        note.push_str(&format!("\n\n{text}"));
                    }
                }
                let way = format!("{page:?}, {text:?}, {other_text:?}");
                assert_eq!(library.note(), Some(note), "{way}");
            }
        }
    }
}

#[test]
fn two_texts_that_wait_for_one_note_replace_their_earlier_texts() {
    let library = OneNote::new("newer");
    let unsaved = UnsavedNotes::default();
    library.check(
        &unsaved,
        &[(Page::Book, "one\n\ntwo"), (Page::Reader, "three\n\nfour")],
    );
    let _ = save_on(&unsaved, Page::Book, "one");
    let _ = save_on(&unsaved, Page::Reader, "four");
    let waiting = unsaved.stop_at_end(&library);
    for (refused, wanted) in [
        (None, "newer\n\none\n\nfour"),
        (Some(0), "newer\n\none\n\ntwo\n\nfour"),
        (Some(1), "newer\n\none\n\nthree\n\nfour"),
    ] {
        library.write("newer\n\none\n\ntwo\n\nthree\n\nfour");
        let taken = waiting
            .iter()
            .enumerate()
            .filter(|(at, _)| Some(*at) != refused);
        let taken: Vec<_> = taken.map(|(_, note)| note.clone()).collect();
        let ends = library.store_notes_in_libraries(&taken);
        assert_eq!(ends, vec![NoteEnd::InLibrary; taken.len()]);
        assert_eq!(library.note().as_deref(), Some(wanted), "{refused:?}");
    }
}

#[test]
fn a_page_that_saw_the_joined_note_can_change_all_of_it() {
    for (page, _) in PAGES {
        let library = OneNote::new("newer");
        let unsaved = UnsavedNotes::default();
        library.check(&unsaved, &[(page, "typed")]);
        for (base, text) in [(BOTH, "newer\n\ntyped\n\nmore"), (Some("old"), "")] {
            let store = match page {
                Page::Book => on_book_page(&unsaved, base, text),
                _ => begin(&unsaved, "h", base, text),
            };
            store.run(&library).unwrap();
        }
        assert_eq!(library.note(), None, "{page:?}");
    }
}

#[test]
fn a_page_that_saw_only_the_text_of_the_other_page_can_remove_it() {
    for (page, other) in PAGES {
        let library = OneNote::new("old");
        let unsaved = UnsavedNotes::default();
        library.check(&unsaved, &[(other, "typed")]);
        let store = save_over(&unsaved, page, "typed", "");
        store.run(&library).unwrap();
        assert_eq!(library.note(), None, "{page:?}");
    }
}

#[test]
fn two_pages_that_saw_the_joined_note_each_keep_the_new_text() {
    for (page, _) in PAGES {
        for (book, reader, wanted) in [
            ("one", "two", "one\n\ntwo"),
            ("typed", "", "typed"),
            ("", "typed", "typed"),
        ] {
            let library = OneNote::new("newer");
            let unsaved = UnsavedNotes::default();
            library.check(&unsaved, &[(page, "typed")]);
            let fields = [(Page::Book, book), (Page::Reader, reader)];
            library.check_opened(&unsaved, "newer\n\ntyped", &fields);
            assert_eq!(library.note().as_deref(), Some(wanted), "{page:?}");
        }
    }
}

#[test]
fn a_text_with_the_words_of_the_other_page_takes_them_out_of_no_other_text() {
    for (page, other) in PAGES {
        let library = OneNote::new("old");
        let unsaved = UnsavedNotes::default();
        library.check(&unsaved, &[(page, "one"), (other, "one\n\ntwo")]);
        assert_eq!(library.note().as_deref(), Some("one\n\ntwo"));
        let store = save_over(&unsaved, other, "one\n\ntwo", "two");
        store.run(&library).unwrap();
        let mut wanted = [(page, "one"), (other, "two")];
        wanted.sort();
        let wanted = wanted.map(|(_, text)| text).join("\n\n");
        assert_eq!(library.note(), Some(wanted), "{page:?}");
    }

    let library = OneNote::new("old");
    let unsaved = UnsavedNotes::default();
    library.check(&unsaved, &[(Page::Book, "one"), (Page::Reader, "two")]);
    let fields = [(Page::Book, "one\n\ntwo"), (Page::Reader, "three")];
    library.check(&unsaved, &fields);
    assert_eq!(library.note().as_deref(), Some("one\n\ntwo\n\nthree"));
}

#[test]
fn a_removal_stays_away_from_a_later_save_that_has_the_words_of_the_reader() {
    let library = OneNote::new("old");
    let unsaved = UnsavedNotes::default();
    library.check(&unsaved, &[(Page::Book, "one")]);
    library.write("one\n\ntwo");
    library.check(&unsaved, &[(Page::Book, ""), (Page::Reader, "two")]);
    assert_eq!(library.note().as_deref(), Some("one\n\ntwo"));
}

#[test]
fn a_check_knows_that_the_user_saw_the_joined_note() {
    for (page, other) in PAGES {
        let library = OneNote::new("newer");
        let unsaved = UnsavedNotes::default();
        library.check(&unsaved, &[(page, "typed")]);
        library.check_opened(&unsaved, "newer\n\ntyped", &[(page, "more")]);
        assert_eq!(library.note().as_deref(), Some("more"), "{page:?}");
        save_on(&unsaved, other, "other").run(&library).unwrap();
        save_on(&unsaved, page, "").run(&library).unwrap();
        assert_eq!(library.note().as_deref(), Some("other"), "{page:?}");
    }
}

#[test]
fn a_waiting_review_names_no_joined_note() {
    let unsaved = UnsavedNotes::default();
    let review = |text: &str| ReviewSave::new(&key(), 1, None, text.into());
    let typed = unsaved.typed_texts(|texts| {
        texts.review(review("one"));
        vec![review("one")]
    });
    unsaved.check_at_end(&OneNote::new("newer"), typed);
    unsaved.review(review("two"));
    let waiting = unsaved.stop_at_end(&Takes);
    assert_eq!(texts(&waiting), [Some("two")]);
    assert_eq!(waiting[0].joined, []);
}

#[test]
fn the_second_end_of_a_quit_knows_which_texts_the_library_took() {
    let ends = |note: &str, text: &str| {
        let library = OneNote::new(note);
        let unsaved = UnsavedNotes::default();
        library.check(&unsaved, &[(Page::Reader, "typed")]);
        for _ in 0..2 {
            let _ = save_on(&unsaved, Page::Reader, text);
            let waiting = unsaved.stop_at_end(&library);
            unsaved.store_at_end(&Nowhere, &waiting);
        }
        let waiting = unsaved.stop_at_end(&library);
        assert_eq!(waiting.len(), 1);
        waiting[0].gives(BOTH)
    };
    let more = HighlightChange::note(Some("newer\n\nmore typed".into()));
    assert_eq!(ends("newer", "more typed"), Some(more));
    assert_eq!(ends("newer\n\ntyped", ""), None);
}

#[test]
fn a_text_that_waits_after_an_ordinary_save_takes_nothing_out_of_a_later_save() {
    for (page, _) in PAGES {
        for text in ["typed", "more", "other words", ""] {
            for later in ["typed\n\nmore\n\nlater", "later\n\ntyped\n\nmore"] {
                let unsaved = UnsavedNotes::default();
                let library = OneNote::new("old");
                save_on(&unsaved, page, "typed\n\nmore")
                    .run(&library)
                    .unwrap();
                let _ = save_on(&unsaved, page, text);
                let waiting = unsaved.stop_at_end(&Takes);
                let change = waiting[0].gives(Some(later));
                let note = change.map_or(later.into(), |change| {
                    change.note.flatten().expect("a note")
                });
                assert!(note.contains(later), "{page:?}, {text:?}: {note:?}");
            }
        }
    }
}

#[test]
fn a_look_at_the_fields_keeps_what_a_check_recorded_meanwhile() {
    for (page, other) in PAGES {
        let library = OneNote::new("newer");
        let unsaved = UnsavedNotes::default();
        let add_open = |texts: &UnsavedNotes| {
            let _ = save_on(texts, page, "typed");
            let _ = save_on(texts, other, "other");
            Vec::new()
        };
        let checked = unsaved.typed_texts(add_open);
        unsaved.typed_texts(|texts| {
            unsaved.check_at_end(&library, checked);
            add_open(texts)
        });
        save_on(&unsaved, page, "last").run(&library).unwrap();
        let mut wanted = [(page, "last"), (other, "other")];
        wanted.sort();
        let wanted = wanted.map(|(_, text)| text).join("\n\n");
        assert_eq!(library.note(), Some(format!("newer\n\n{wanted}")));
    }
}

#[test]
fn a_look_does_not_say_that_the_user_saw_a_text_that_a_check_stored_meanwhile() {
    for (page, other) in PAGES {
        let library = OneNote::new("newer");
        let unsaved = UnsavedNotes::default();
        library.check(&unsaved, &[(other, "typed")]);
        let open = |texts: &UnsavedNotes, page, text| {
            let _ = save_over(texts, page, "newer\n\ntyped", text);
            Vec::new()
        };
        let checked = unsaved.typed_texts(|texts| open(texts, other, "later"));
        unsaved.typed_texts(|texts| {
            unsaved.check_at_end(&library, checked);
            open(texts, page, "more")
        });
        assert_eq!(library.note().as_deref(), Some("later"));
        let store = save_over(&unsaved, page, "newer\n\ntyped", "more");
        store.run(&library).unwrap();
        assert_eq!(library.note().as_deref(), Some("later\n\nmore"), "{page:?}");
    }
}

/// The library `away` answers no call, and the one of `target` refuses each read.
#[derive(Default)]
struct Away {
    asked: Mutex<Vec<LibraryId>>,
}

fn away() -> LibraryId {
    LibraryId("away".into())
}

impl PartialBackend for Away {
    fn book(&self, library: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        self.asked.lock().push(library.clone());
        if *library == away() {
            return Err(ApiError::new(ErrorKind::Network, "no answer"));
        }
        Err(ApiError::other("The file cannot be read."))
    }

    fn keep_waiting_notes(&self, _: &[WaitingNote], _: &[WaitingNote]) -> ApiResult<()> {
        Err(ApiError::other("The disk is full."))
    }

    fn store_notes_in_libraries(&self, notes: &[WaitingNote]) -> Vec<NoteEnd> {
        NoteEnd::of_each(notes, notes)
    }
}

#[test]
fn a_check_asks_a_library_that_is_away_only_one_time() {
    let library = Away::default();
    let unsaved = UnsavedNotes::default();
    let typed = unsaved.typed_texts(|texts| {
        for id in [away(), target().library] {
            for book in 1..=3 {
                let target = BookTarget {
                    library: id.clone(),
                    book: BookId(book),
                };
                let edit = NoteEdit::note("h".into(), "typed".into());
                let _ = texts.book_page_note(target, edit, Some(None));
            }
        }
        Vec::new()
    });
    let checked = unsaved.check_at_end(&library, typed);
    let asked = library.asked.lock();
    let times = |id| asked.iter().filter(|asked| **asked == id).count();
    assert_eq!((times(away()), times(target().library)), (1, 3));
    let lost = checked.lost(&checked.asked).unwrap();
    assert_eq!(lost.len(), 6, "a read that fails gives no text a place");
}

/// The page typed "second" over "first", and the library refused it. The other page then put "first"
/// back. A quit that no place helps, and "Cancel", come between.
#[test]
fn a_refused_quit_does_not_undo_a_later_save_of_the_other_page() {
    for (page, other) in PAGES {
        let library = OneNote::new("old");
        let unsaved = UnsavedNotes::default();
        library.check(&unsaved, &[(other, "first")]);
        let refused = save_over(&unsaved, page, "first", "second");
        let _ = refused.run(&Away::default());
        for (opened, text) in [("first", "x"), ("x", "first")] {
            save_over(&unsaved, other, opened, text)
                .run(&library)
                .unwrap();
        }
        let typed = unsaved.typed_texts(|_| Vec::new());
        let checked = unsaved.check_at_end(&Away::default(), typed);
        assert_eq!(checked.lost(&checked.asked).unwrap().len(), 1);
        library.check(&unsaved, &[]);
        let note = library.note().unwrap();
        let has_both = note.contains("first") && note.contains("second");
        assert!(has_both, "{page:?}: {note:?}");
    }
}

/// Another computer writes its note between the read of the check and the store.
struct OtherWrites<'a>(OneNote<'a>);

impl PartialBackend for OtherWrites<'_> {
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        self.0.book(library, book)
    }

    fn keep_waiting_notes(&self, _: &[WaitingNote], _: &[WaitingNote]) -> ApiResult<()> {
        Err(ApiError::other("The disk is full."))
    }

    fn store_notes_in_libraries(&self, notes: &[WaitingNote]) -> Vec<NoteEnd> {
        self.0.write("other");
        self.0.store_notes_in_libraries(notes)
    }
}

#[test]
fn a_check_gives_the_note_that_the_library_has_after_the_store() {
    for (page, _) in PAGES {
        let library = OtherWrites(OneNote::new("newer"));
        let unsaved = UnsavedNotes::default();
        let typed = unsaved.typed_texts(|texts| {
            let _ = save_on(texts, page, "typed");
            Vec::new()
        });
        let checked = unsaved.check_at_end(&library, typed);
        let shown = unsaved.in_library(&checked.asked[0]).text;
        assert_eq!(shown.as_deref(), Some("other\n\ntyped"), "{page:?}");
        assert_eq!(shown, library.0.note(), "{page:?}");
    }
}

#[test]
fn the_reviews_of_one_book_on_two_computers_both_wait_at_the_end() {
    let unsaved = UnsavedNotes::default();
    let this = ryn_api::Computer::default();
    let computers = [this, ryn_api::Computer::with_server("laptop")];
    for (computer, text) in computers.iter().zip(["study", "laptop"]) {
        let place = crate::failure::Place::Library(computer.clone(), target().library);
        let old = Some("old".into());
        unsaved.review(ReviewSave::new(&(place, target()), 1, old, text.into()));
    }
    let waiting = unsaved.stop_at_end(&Takes);
    assert_eq!(texts(&waiting), [Some("study"), Some("laptop")]);
    for (note, computer) in waiting.iter().zip(&computers) {
        assert_eq!(note.computer, *computer);
    }
}
