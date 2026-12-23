use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::{
    ApiError, BookId, HighlightChange, HighlightColor, LibraryId, PartialBackend, PlacedHighlight,
    ReaderBook, ReaderSettings, RenderChapter,
};

use super::*;
use crate::reader::source::Source;

/// A library whose store of a note fails while the flag is true.
struct Library(AtomicBool);

impl PartialBackend for Library {
    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        _: &HighlightChange,
    ) -> ApiResult<()> {
        if self.0.load(Ordering::Relaxed) {
            return Err(ApiError::other("The other computer is offline."));
        }
        Ok(())
    }
}

fn library(fails: bool) -> Library {
    Library(AtomicBool::new(fails))
}

fn highlight() -> PlacedHighlight {
    PlacedHighlight {
        id: "h".into(),
        start: 0,
        end: 5,
        color: HighlightColor::Yellow,
        note: Some("stored".into()),
    }
}

/// A reader of a book with [`highlight`], over the list `unsaved`.
fn reader(unsaved: &UnsavedNotes) -> ReaderModel {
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
    let mut model = ReaderModel::new(source, book, ReaderSettings::default());
    model.marks.unsaved = unsaved.clone();
    let chapter = RenderChapter {
        highlights: vec![highlight()],
        ..RenderChapter::default()
    };
    model.pages.chapters.insert(0, Arc::new(chapter));
    model
}

/// Opens the note editor of the highlight, and saves `text` as "Save note" does.
fn save(model: &mut ReaderModel, text: &str) -> NoteStore {
    model.open_highlight(&highlight());
    model.begin_note_edit().expect("the popover is open");
    let edit = model.marks.save_note(text.into()).expect("an edit");
    model.begin_note_store(edit).expect("a book of a library")
}

fn next_editor(model: &mut ReaderModel) -> Option<String> {
    model.open_highlight(&highlight());
    model.begin_note_edit()
}

#[test]
fn a_failed_store_keeps_the_text_also_for_the_next_reader() {
    let unsaved = UnsavedNotes::default();
    let mut model = reader(&unsaved);
    let note = save(&mut model, "typed");
    assert!(note.run(&library(true)).is_err());
    assert_eq!(
        note.failure().as_deref(),
        Some("The other computer is offline.")
    );
    assert_eq!(model.reopen_note("h").as_deref(), Some("typed"));
    drop(model);
    let mut next = reader(&unsaved);
    assert_eq!(next_editor(&mut next).as_deref(), Some("typed"));

    // The store works: the editor has the note of the library again.
    let note = save(&mut next, "typed");
    note.run(&library(false)).unwrap();
    assert_eq!(note.failure(), None);
    assert_eq!(next_editor(&mut next).as_deref(), Some("stored"));
}

#[test]
fn a_late_answer_does_not_touch_a_newer_text() {
    for late_fails in [false, true] {
        let mut model = reader(&UnsavedNotes::default());
        let first = save(&mut model, "first");
        let second = save(&mut model, "second");
        assert!(second.run(&library(true)).is_err());
        let _ = first.run(&library(late_fails));
        assert_eq!(first.failure(), None);
        assert_eq!(next_editor(&mut model).as_deref(), Some("second"));
    }
}

#[test]
fn only_the_same_highlight_of_the_same_book_has_the_text() {
    let unsaved = UnsavedNotes::default();
    let mut model = reader(&unsaved);
    let _ = save(&mut model, "typed").run(&library(true));
    let mut other = reader(&unsaved);
    other.doc.book.book = BookId(8);
    assert_eq!(next_editor(&mut other).as_deref(), Some("stored"));
}

/// Cancel and Escape drop the text of the editor. Escape on the bar without its editor, and
/// Cancel while the saved text is on its way to the library, drop nothing.
#[test]
fn only_cancel_and_escape_in_the_editor_drop_a_failed_text() {
    for end in [ReaderModel::cancel_note, ReaderModel::close_popover] {
        let mut model = reader(&UnsavedNotes::default());
        let note = save(&mut model, "typed");
        next_editor(&mut model);
        end(&mut model);
        assert_eq!(next_editor(&mut model).as_deref(), Some("typed"));
        let _ = note.run(&library(true));
        model.marks.popover = None;
        model.open_highlight(&highlight());
        model.close_popover();
        assert_eq!(next_editor(&mut model).as_deref(), Some("typed"));
        end(&mut model);
        assert_eq!(next_editor(&mut model).as_deref(), Some("stored"));
    }
}

#[test]
fn the_editor_does_not_open_again_over_something_else() {
    let mut model = reader(&UnsavedNotes::default());
    let _ = save(&mut model, "typed").run(&library(true));
    model.marks.selection = Some(1..3);
    assert_eq!(model.reopen_note("h"), None);
    model.marks.selection = None;
    model.open_highlight(&highlight());
    assert_eq!(model.reopen_note("h"), None);
    model.marks.popover = None;
    assert_eq!(model.reopen_note("h").as_deref(), Some("typed"));
}

/// A save without a text removes the note: there is no text to keep.
#[test]
fn an_empty_note_keeps_no_text() {
    let mut model = reader(&UnsavedNotes::default());
    let _ = save(&mut model, "typed").run(&library(true));
    let _ = save(&mut model, " ").run(&library(true));
    assert_eq!(next_editor(&mut model).as_deref(), Some("stored"));
    assert_eq!(model.reopen_note("h"), None);
}
