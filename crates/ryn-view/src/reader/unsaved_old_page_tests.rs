//! A page can show a note that is older than the one of the library.

use ryn_api::{
    BookId, HighlightChange, HighlightColor, LibraryId, PartialBackend, PlacedHighlight,
    ReaderBook, ReaderSettings, RenderChapter,
};

use super::*;
use crate::reader::source::Source;

type During = Box<dyn FnOnce() + Send>;

#[derive(Default)]
struct Library {
    note: Mutex<Option<String>>,
    /// Runs after the library took the next note, and before the page gets the reply.
    during: Mutex<Option<During>>,
}

impl PartialBackend for Library {
    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        change: &HighlightChange,
    ) -> ApiResult<ryn_api::ChangedNote> {
        let before = self.note.lock().clone();
        *self.note.lock() = change.note_after(before.clone());
        let during = self.during.lock().take();
        if let Some(during) = during {
            during();
        }
        Ok(change.changed(before))
    }
}

impl Library {
    fn with(note: &str) -> Self {
        let library = Self::default();
        *library.note.lock() = Some(note.into());
        library
    }

    fn note(&self) -> Option<String> {
        self.note.lock().clone()
    }

    fn page(&self) -> ReaderModel {
        let book = ReaderBook {
            book: BookId(7),
            title: "Book".into(),
            chapters: vec!["a".into()],
            chapter_lengths: vec![10],
            toc: vec![],
            position: None,
            language: None,
            bookmarks: vec![],
            opened_from_device: None,
        };
        let source = Source::Library(LibraryId("lib".into()));
        let mut page = ReaderModel::new(source, book, ReaderSettings::default());
        self.load(&mut page, 1);
        page
    }

    fn load(&self, page: &mut ReaderModel, read: u64) {
        let highlight = PlacedHighlight {
            id: "h".into(),
            start: 0,
            end: 5,
            color: HighlightColor::Yellow,
            note: self.note(),
        };
        let chapter = RenderChapter {
            highlights: vec![highlight],
            ..RenderChapter::default()
        };
        page.keep_chapter(0, read, chapter);
    }

    /// No chapter loads again.
    fn store(&self, page: &mut ReaderModel, store: &NoteStore) {
        if let Some(stored) = store.run(self).unwrap() {
            page.note_stored(&stored);
        }
    }
}

fn shown(page: &ReaderModel) -> Option<String> {
    page.pages.chapters[&0].highlights[0].note.clone()
}

fn open_field(page: &mut ReaderModel) -> Option<String> {
    let highlight = page.pages.chapters[&0].highlights[0].clone();
    page.open_highlight(&highlight);
    page.begin_note_edit()
}

fn save(page: &mut ReaderModel, text: &str) -> NoteStore {
    open_field(page).expect("the popover is open");
    page.save_note(text.into()).expect("a store")
}

#[test]
fn a_field_that_opens_before_the_chapter_loads_starts_with_the_stored_note() {
    let library = Library::with("old");
    let mut page = library.page();
    let store = save(&mut page, "one");
    library.store(&mut page, &store);
    assert_eq!(shown(&page).as_deref(), Some("one"));
    assert_eq!(open_field(&mut page).as_deref(), Some("one"));
    let store = page.save_note("one two".into()).expect("a store");
    library.store(&mut page, &store);
    assert_eq!(library.note().as_deref(), Some("one two"));
    assert_eq!(shown(&page).as_deref(), Some("one two"));
}

#[test]
fn an_open_card_shows_the_stored_note_and_a_field_keeps_its_text() {
    for is_field in [false, true] {
        let library = Library::with("old");
        let mut page = library.page();
        let store = save(&mut page, "one");
        let highlight = page.pages.chapters[&0].highlights[0].clone();
        page.open_highlight(&highlight);
        if is_field {
            assert_eq!(page.begin_note_edit().as_deref(), Some("one"));
        }
        library.store(&mut page, &store);
        let card = page.marks.popover.as_ref().expect("the card stays open");
        assert_eq!(card.editing, is_field);
        assert_eq!(card.note.as_deref(), Some("one"));
    }
}

#[test]
fn a_note_saved_in_two_windows_keeps_both_texts() {
    let library = Library::with("old");
    let (mut first, mut second) = (library.page(), library.page());
    let store = save(&mut first, "one");
    library.store(&mut first, &store);
    let store = save(&mut second, "two");
    library.store(&mut second, &store);
    assert_eq!(library.note().as_deref(), Some("one\n\ntwo"));
    assert_eq!(shown(&second).as_deref(), Some("one\n\ntwo"));

    // The user sees both texts now, and can replace them.
    let store = save(&mut second, "both");
    library.store(&mut second, &store);
    assert_eq!(library.note().as_deref(), Some("both"));
}

#[test]
fn a_page_that_loads_an_older_note_after_the_store_does_not_replace_the_stored_note() {
    let library = Library::with("old");
    let mut page = library.page();
    // A page that got no reply still shows the old note.
    save(&mut page, "one").run(&library).unwrap();
    assert_eq!(open_field(&mut page).as_deref(), Some("old"));
    let store = page.save_note("old more".into()).expect("a store");
    library.store(&mut page, &store);
    assert_eq!(library.note().as_deref(), Some("one\n\nold more"));
}

#[test]
fn an_empty_note_saved_on_an_old_page_keeps_the_newer_note() {
    let library = Library::with("old");
    let (mut first, mut second) = (library.page(), library.page());
    let store = save(&mut first, "one");
    library.store(&mut first, &store);
    let store = save(&mut second, "");
    library.store(&mut second, &store);
    assert_eq!(library.note().as_deref(), Some("one"));
    assert_eq!(shown(&second).as_deref(), Some("one"));

    let store = save(&mut second, "");
    library.store(&mut second, &store);
    assert_eq!(library.note(), None);
}

#[test]
fn a_text_that_the_user_changes_during_its_store_does_not_join_itself() {
    for other in [None, Some("other")] {
        let library = Library::with("old");
        let mut page = library.page();
        if let Some(other) = other {
            *library.note.lock() = Some(other.into());
        }
        let first = save(&mut page, "one");
        let page = Arc::new(Mutex::new(page));
        let later = Arc::new(Mutex::new(None));
        let (of_page, of_later) = (page.clone(), later.clone());
        *library.during.lock() = Some(Box::new(move || {
            let mut page = of_page.lock();
            assert_eq!(open_field(&mut page).as_deref(), Some("one"));
            *of_later.lock() = page.save_note("one two".into());
        }));
        let stored = first.run(&library).unwrap();
        let mut page = page.lock();
        if let Some(stored) = stored {
            page.note_stored(&stored);
        }
        let later = later.lock().take().expect("a store");
        library.store(&mut page, &later);
        let wanted = other.map_or("one two".into(), |other| format!("{other}\n\none two"));
        assert_eq!(library.note(), Some(wanted.clone()));
        assert_eq!(shown(&page), Some(wanted));
    }
}

fn save_on_book_page(page: &ReaderModel, shown: &str, text: &str) -> NoteStore {
    let target = BookTarget {
        library: LibraryId("lib".into()),
        book: BookId(7),
    };
    let edit = NoteEdit::note("h".into(), text.into());
    let opened = Some(shown.to_owned());
    page.marks
        .unsaved
        .book_page_note(target, edit, Some(opened))
}

#[test]
fn two_pages_that_save_the_same_words_at_once_get_the_note_of_the_library() {
    for (of_reader, of_book, both) in [("two", "one", "one\n\ntwo"), ("one", "two", "two\n\none")] {
        let library = Library::with("one");
        let mut page = library.page();
        let store = save(&mut page, "one");
        library.store(&mut page, &store);
        let mut stores = [
            save(&mut page, of_reader),
            save_on_book_page(&page, "one", of_book),
        ];
        // The new text goes to the library first.
        stores.sort_by_key(|store| store.edit.change.note == Some(Some("one".into())));
        for store in stores {
            let stored = store.run(&library).unwrap().expect("a stored note");
            assert_eq!(stored.text, library.note(), "{both}");
            page.note_stored(&stored);
            assert_eq!(shown(&page), library.note(), "{both}");
        }
        assert_eq!(library.note().as_deref(), Some(both));
    }
}

#[test]
fn a_text_that_the_other_page_saved_too_does_not_go_above_its_next_change() {
    let library = Library::with("one");
    let mut page = library.page();
    save_on_book_page(&page, "one", "one")
        .run(&library)
        .unwrap();
    let store = save(&mut page, "one\n\ntwo");
    library.store(&mut page, &store);
    save_on_book_page(&page, "one\n\ntwo", "one")
        .run(&library)
        .unwrap();
    for text in ["one", "one three"] {
        let store = save(&mut page, text);
        library.store(&mut page, &store);
        assert_eq!(library.note().as_deref(), Some(text));
    }
}

#[test]
fn the_same_text_saved_again_on_an_old_page_does_not_go_above_its_next_change() {
    let library = Library::with("one two");
    let mut page = library.page();
    for text in ["one two", "one"] {
        let store = save(&mut page, text);
        library.store(&mut page, &store);
    }
    Library::with("one two").load(&mut page, 2);
    for text in ["one", "one three"] {
        let store = save(&mut page, text);
        library.store(&mut page, &store);
        assert_eq!(library.note().as_deref(), Some(text));
    }
}

#[test]
fn a_stored_note_changes_only_its_highlight_in_its_book() {
    let library = Library::with("old");
    let mut page = library.page();
    let stored = save(&mut page, "one").run(&library).unwrap();
    let stored = stored.expect("a stored note");
    for other in [
        WaitingNote {
            book: BookId(8),
            ..stored.clone()
        },
        WaitingNote {
            library: LibraryId("other".into()),
            ..stored.clone()
        },
        WaitingNote {
            highlight: Some("other".into()),
            ..stored.clone()
        },
    ] {
        page.note_stored(&other);
        assert_eq!(shown(&page).as_deref(), Some("old"), "{other:?}");
    }
    page.note_stored(&stored);
    assert_eq!(shown(&page).as_deref(), Some("one"));
}

#[test]
fn a_note_that_is_only_older_than_the_page_is_not_stored() {
    let library = Library::with("old");
    let mut page = library.page();
    assert_eq!(open_field(&mut page).as_deref(), Some("old"));
    *library.note.lock() = Some("newer".into());
    library.load(&mut page, 2);
    assert!(page.save_note("old".into()).is_none());
    assert_eq!(page.marks.popover, None);
    assert_eq!(shown(&page).as_deref(), Some("newer"));
}

fn note_of_the_check(text: &str) -> WaitingNote {
    WaitingNote {
        computer: ryn_api::Computer::default(),
        library: LibraryId("lib".into()),
        book: BookId(7),
        highlight: Some("h".into()),
        text: Some(text.into()),
        replaces: vec![Some("old".into())],
        joined: Vec::new(),
    }
}

#[test]
fn a_note_that_the_check_of_a_quit_stored_shows_and_closes_its_own_field_only() {
    let other_book = WaitingNote {
        book: BookId(8),
        ..note_of_the_check("typed")
    };
    let other_highlight = WaitingNote {
        highlight: Some("other".into()),
        ..note_of_the_check("typed")
    };
    for (from, note, typed, of_reader, note_shows, field_closes) in [
        (
            Page::Reader,
            note_of_the_check("typed"),
            "typed",
            true,
            true,
            true,
        ),
        (
            Page::Reader,
            note_of_the_check("typed"),
            "typed more",
            true,
            true,
            false,
        ),
        (
            Page::Book,
            note_of_the_check("typed"),
            "typed",
            true,
            true,
            false,
        ),
        (Page::Reader, other_highlight, "typed", true, false, false),
        (Page::Reader, other_book, "typed", false, false, false),
    ] {
        let mut page = Library::with("old").page();
        open_field(&mut page);
        let way = format!("{from:?}, {typed:?}, {note:?}");
        assert_eq!(page.note_in_library(from, &note, typed), of_reader, "{way}");
        let wanted = if note_shows { "typed" } else { "old" };
        assert_eq!(shown(&page).as_deref(), Some(wanted), "{way}");
        assert_eq!(page.marks.popover.is_none(), field_closes, "{way}");
    }
}

#[test]
fn cancel_keeps_a_new_highlight_whose_note_the_check_of_a_quit_stored() {
    let mut page = Library::with("old").page();
    open_field(&mut page);
    page.marks.made_for_note = Some("h".into());
    page.note_in_library(Page::Reader, &note_of_the_check("typed"), "typed more");
    assert_eq!(page.marks.cancel_note(), None);
}

#[test]
fn a_chapter_that_loads_below_the_open_field_shows_the_note_of_the_next_save() {
    let library = Library::with("old");
    let mut page = library.page();
    open_field(&mut page);
    *library.note.lock() = Some("newer".into());
    library.load(&mut page, 2);
    *library.note.lock() = Some("newest".into());
    let store = page.save_note("typed".into()).expect("a store");
    library.store(&mut page, &store);
    assert_eq!(library.note().as_deref(), Some("newest\n\ntyped"));
    assert_eq!(shown(&page), library.note());
}
