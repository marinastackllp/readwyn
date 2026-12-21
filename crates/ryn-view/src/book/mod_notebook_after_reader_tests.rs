//! A note that the user changes in the reader opened from the Notebook shows in the
//! Notebook after the reader closes. The next edit of the note in the Notebook starts from it.

use parking_lot::Mutex;
use ryn_api::{
    Annotation, AnnotationKind, ApiResult, BookDetail, BookId, HighlightChange, HighlightColor,
    LibraryId, PageNumber, PartialBackend,
};

use super::{BookTarget, DetailLoaded, NoteEdit, actions};
use crate::notebook::state::{NotebookDetailReply, OpenBookStart};
use crate::state::{Screen, ViewState};

/// A backend that keeps one book: `book` reads it, and `update_highlight` changes the note
/// and the colour of one of its highlights.
struct OneBook(Mutex<BookDetail>);

impl PartialBackend for OneBook {
    fn book(&self, _library: &LibraryId, _book: BookId) -> ApiResult<BookDetail> {
        Ok(self.0.lock().clone())
    }

    fn update_highlight(
        &self,
        _library: &LibraryId,
        _book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<()> {
        let mut detail = self.0.lock();
        if let Some(annotation) = detail.annotations.iter_mut().find(|a| a.id == id) {
            if let Some(note) = &change.note {
                annotation.note = note.clone();
            }
            if let Some(color) = change.color {
                annotation.color = color;
            }
        }
        Ok(())
    }
}

fn highlight(id: &str, note: &str) -> Annotation {
    Annotation {
        id: id.into(),
        source: "mac".into(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Yellow,
        text: "the growing good of the world".into(),
        note: Some(note.into()),
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: Some(PageNumber::Print("3".into())),
    }
}

#[test]
fn a_note_changed_in_the_reader_is_not_overwritten_from_the_notebook() {
    let library = LibraryId("home".into());
    let mut stored = super::tests::middlemarch();
    stored.annotations = vec![highlight("h1", "First thought.")];
    let book = stored.row.id;
    let backend = OneBook(Mutex::new(stored));

    let mut state = ViewState::default();
    state.library.current = Some(library);
    state.go(Screen::Notebook);

    // The Notebook shows the highlights of the book (`LibraryWindow::select_notebook_book`).
    let asked = state
        .notebook
        .begin_select_book(book, state.library.current.clone())
        .expect("a library is open");
    let detail =
        crate::notebook::actions::select_notebook_book(&backend, &asked).expect("the fake answers");
    let NotebookDetailReply::Show { build_highlights } = state.notebook_detail_reply(&asked) else {
        panic!("the reply is for the book that the Notebook shows");
    };
    if build_highlights {
        state.build_highlights(&detail);
    }
    state.notebook.apply_detail(detail);
    assert_eq!(
        state
            .book
            .dialog_annotation(0)
            .and_then(|a| a.note.as_deref()),
        Some("First thought.")
    );

    // "Open book" (or "Show in book") in the Notebook: the reader opens
    // (`LibraryWindow::open_book_at`).
    let OpenBookStart::Open {
        library: reader_library,
        ..
    } = state.begin_open_book_at(book)
    else {
        panic!("the book opens");
    };

    // In the reader, the user rewrites the note of the highlight (`ReaderView::save_note`).
    let reader_target = BookTarget {
        library: reader_library,
        book,
    };
    let rewritten = "First thought was wrong: Dorothea chooses.";
    crate::reader::highlights::store_highlight(
        &backend,
        &reader_target,
        NoteEdit::note("h1".into(), rewritten.into()),
    )
    .expect("the fake saves");

    // The reader closes (`LibraryWindow::reader_closed`): the details of the selected book
    // load again, and the highlights are built again if the reply says so.
    let closed = state.close_reader();
    if let Some(selected) = closed.detail {
        let asked = state.detail_request(selected).expect("a library is open");
        let reply = actions::load_detail(&backend, &asked).expect("the fake answers");
        if let DetailLoaded::Stored { highlights: true } = state.apply_book_detail(&asked, reply) {
            let detail = state.book.detail.clone().expect("the detail is stored");
            state.build_highlights(&detail);
        }
    }

    // Back in the Notebook, the user opens the note editor of the highlight
    // (`LibraryWindow::edit_annotation`: the editor starts with the note of the dialog),
    // adds a sentence, and presses Return (`LibraryWindow::save_annotation`).
    let shown = state
        .book
        .dialog_annotation(0)
        .and_then(|a| a.note.clone())
        .unwrap_or_default();
    let typed = format!("{shown} See chapter 20.");
    let target = state.highlight_target().expect("the dialog shows the book");
    let edit = state.book.note_edit(0, typed).expect("the highlight shows");
    actions::save_annotation(&backend, &target, edit).expect("the fake saves");

    let note = backend.0.lock().annotations[0].note.clone();
    assert_eq!(
        note.as_deref(),
        Some("First thought was wrong: Dorothea chooses. See chapter 20."),
        "bug: after the reader closed, the Notebook kept the old note of the highlight \
         (it showed {shown:?}), and the save of the note in the Notebook wrote it over the \
         note that the user wrote in the reader"
    );
}
