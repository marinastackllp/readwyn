//! The reader keeps the highlights of a chapter as it read them, until the book closes
//! (`docs/engine/server.md`: "The reader and the edit sheet wait until they close"). A change of
//! the colour in the popover must not store the note that the popover shows, and a save of
//! the note must not store the colour that the popover shows: another Mac (or the
//! Notebook) can have changed the other field meanwhile.

use parking_lot::Mutex;
use ryn_api::{
    ApiResult, BookId, HighlightChange, HighlightColor, LibraryId, PartialBackend, PlacedHighlight,
    ReaderBook, ReaderSettings,
};

use super::*;
use crate::reader::source::Source;

/// The server of the library. Its `update_highlight` stores the fields that the change
/// names, as `change_highlight` does (`crates/ryn-reading/src/highlights.rs`).
struct Server {
    stored: Mutex<(Option<String>, HighlightColor)>,
}

impl Server {
    fn with(note: &str, color: HighlightColor) -> Server {
        Server {
            stored: Mutex::new((Some(note.to_owned()), color)),
        }
    }

    fn note(&self) -> Option<String> {
        self.stored.lock().0.clone()
    }

    fn color(&self) -> HighlightColor {
        self.stored.lock().1
    }
}

impl PartialBackend for Server {
    fn update_highlight(
        &self,
        _library: &LibraryId,
        _book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<()> {
        assert_eq!(id, "h");
        let mut stored = self.stored.lock();
        *stored = change.applied(stored.0.clone(), stored.1);
        Ok(())
    }
}

/// The reader of this Mac, open on the book: it read the chapter while the highlight had
/// the note "Read this again" in yellow, and the user opened the popover of the highlight.
fn reader_with_popover() -> ReaderModel {
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        ReaderBook {
            opened_from_device: None,
            book: BookId(7),
            title: "Book".into(),
            chapters: vec!["a".into(), "b".into()],
            chapter_lengths: vec![10, 10],
            toc: vec![],
            position: None,
            language: None,
            bookmarks: vec![],
        },
        ReaderSettings::default(),
    );
    let placed = PlacedHighlight {
        id: "h".into(),
        start: 0,
        end: 5,
        color: HighlightColor::Yellow,
        note: Some("Read this again".into()),
    };
    assert!(model.open_highlight(&placed));
    model
}

#[test]
fn a_new_colour_keeps_the_note_that_another_mac_wrote() {
    let mut reader = reader_with_popover();
    // Meanwhile, on the other Mac, the user wrote a longer note in the Notebook.
    let server = Server::with(
        "Read this again: it explains the whole ending.",
        HighlightColor::Yellow,
    );
    // Here, the user only picks pink in the popover.
    let ColorPicked::Store(edit) = reader.marks.pick_color(HighlightColor::Pink) else {
        panic!("the colour of the highlight changes");
    };
    let target = reader.highlight_target().expect("a book of a library");
    store_highlight(&server, &target, edit).unwrap();
    assert_eq!(server.color(), HighlightColor::Pink);
    assert_eq!(
        server.note().as_deref(),
        Some("Read this again: it explains the whole ending."),
        "a change of the colour put back the old note of the reader: the note that the \
         other Mac wrote is lost"
    );
}

#[test]
fn a_saved_note_keeps_the_colour_that_another_mac_set() {
    let mut reader = reader_with_popover();
    // Meanwhile, on the other Mac, the user made the highlight blue.
    let server = Server::with("Read this again", HighlightColor::Blue);
    // Here, the user only edits the note.
    reader.marks.begin_note_edit().expect("the popover is open");
    let edit = reader
        .marks
        .save_note("Read this again, slowly".into())
        .expect("the popover is open");
    let target = reader.highlight_target().expect("a book of a library");
    store_highlight(&server, &target, edit).unwrap();
    assert_eq!(server.note().as_deref(), Some("Read this again, slowly"));
    assert_eq!(
        server.color(),
        HighlightColor::Blue,
        "a save of the note put back the old colour of the reader: the colour that the \
         other Mac set is lost"
    );
}
