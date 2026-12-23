//! A late reply of the selection of a book in the Notebook, which the backend read before a
//! change of a note, does not put the old note back into the highlights dialog.

use std::collections::BTreeMap;
use std::sync::Mutex;

use ryn_api::{
    Annotation, AnnotationKind, ApiResult, BookDetail, BookId, BookRow, Format, HighlightChange,
    HighlightColor, LibraryId, PartialBackend, Timestamp,
};
use ryn_view::book::actions::{reload_annotations, save_annotation};
use ryn_view::notebook::actions::select_notebook_book;
use ryn_view::notebook::state::{NotebookDetailReply, NotebookSelect};
use ryn_view::state::{Screen, ViewState};

const BOOK: BookId = BookId(1);
const HIGHLIGHT: &str = "h1";

fn library() -> LibraryId {
    LibraryId("a".into())
}

fn annotation(note: Option<String>) -> Annotation {
    Annotation {
        id: HIGHLIGHT.into(),
        source: "mac".into(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Yellow,
        text: "It is a truth universally acknowledged".into(),
        note,
        chapter_title: None,
        chapter_index: Some(0),
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: None,
    }
}

fn detail(note: Option<String>) -> BookDetail {
    BookDetail {
        row: BookRow {
            id: BOOK,
            title: "Pride and Prejudice".into(),
            authors: vec!["Jane Austen".into()],
            series: None,
            status: None,
            shelves: vec![],
            rating: None,
            percent_read: None,
            last_read: None,
            date_added: Timestamp(0),
            languages: vec![],
            formats: vec![Format::Epub],
            readable: true,
            cover_path: None,
            thumb_path: None,
            highlights: 1,
            notes: 1,
            reviewed: false,
            series_group: None,
        },
        description: None,
        publisher: None,
        pubdate: None,
        identifiers: BTreeMap::new(),
        genres: vec![],
        tags: vec![],
        page_count: None,
        page_count_estimated: false,
        word_count: None,
        time_spent_seconds: None,
        rest_of_book_estimate_seconds: None,
        review: None,
        reads: vec![],
        annotations: vec![annotation(note)],
        bookmarks: vec![],
        files: vec![],
        extra: BTreeMap::new(),
        voice: Default::default(),
        review_spoilers: false,
        service_reviews: vec![],
        service_progress: Vec::new(),
        word_count_at: None,
        metadata_fetched: None,
        origin: Default::default(),
        time_left_seconds: None,
        section: Default::default(),
        comic: None,
        spine: None,
        file_spine: false,
        narrated: false,
    }
}

/// A library with one book and one highlight with a note.
struct OneNote {
    note: Mutex<Option<String>>,
}

impl OneNote {
    fn stored(&self) -> Option<String> {
        self.note.lock().expect("the lock of the note").clone()
    }
}

impl PartialBackend for OneNote {
    fn book(&self, _: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        assert_eq!(book, BOOK);
        Ok(detail(self.stored()))
    }

    fn update_highlight(
        &self,
        _: &LibraryId,
        book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<()> {
        assert_eq!((book, id), (BOOK, HIGHLIGHT));
        if let Some(note) = &change.note {
            *self.note.lock().expect("the lock of the note") = note.clone();
        }
        Ok(())
    }
}

/// What the `done` closure of `LibraryWindow::select_notebook_book` does with a reply.
fn reply_of_select(state: &mut ViewState, asked: &NotebookSelect, detail: BookDetail) {
    let NotebookDetailReply::Show { build_highlights } = state.notebook_detail_reply(asked) else {
        return;
    };
    if build_highlights {
        state.build_highlights(&detail);
    }
    state.notebook.apply_detail(detail);
}

/// What `LibraryWindow::save_annotation` and then `LibraryWindow::reload_annotations` do
/// when the user saves `text` in the note editor of the highlight.
fn save_note(state: &mut ViewState, backend: &OneNote, text: String) {
    let target = state.highlight_target().expect("the dialog shows a book");
    let index = state
        .book
        .dialog_index_of(HIGHLIGHT)
        .expect("the dialog shows the highlight");
    let edit = state
        .book
        .note_edit(index, text)
        .expect("an edit of the note");
    save_annotation(backend, &target, edit).expect("the note is saved");
    let request = state
        .annotations_request()
        .expect("a reload of the annotations");
    let reloaded = reload_annotations(backend, &request).expect("the reload");
    state.apply_reloaded_annotations(reloaded, &request);
}

/// The text that the note editor opens with (`LibraryWindow::edit_annotation`).
fn editor_text(state: &ViewState) -> String {
    let index = state
        .book
        .dialog_index_of(HIGHLIGHT)
        .expect("the dialog shows the highlight");
    state
        .book
        .dialog_annotation(index)
        .and_then(|a| a.note.clone())
        .unwrap_or_default()
}

#[test]
fn a_late_selection_reply_does_not_bring_back_an_old_note() {
    let backend = OneNote {
        note: Mutex::new(Some("Teh opening line.".into())),
    };
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.screen = Screen::Notebook;

    // The Notebook selects the book, and its highlights show.
    let asked = state
        .notebook
        .begin_select_book(BOOK, state.library.current.clone())
        .expect("a library is open");
    let first = select_notebook_book(&backend, &asked).expect("the detail");
    reply_of_select(&mut state, &asked, first);
    assert_eq!(editor_text(&state), "Teh opening line.");

    // The user clicks the book in the list again (or comes back with "Open in
    // Notebook"). The backend reads the book now; its reply is slow.
    let asked = state
        .notebook
        .begin_select_book(BOOK, state.library.current.clone())
        .expect("a library is open");
    let late = select_notebook_book(&backend, &asked).expect("the detail");

    // Meanwhile the user corrects the note in the dialog: the save and its reload end.
    save_note(&mut state, &backend, "The opening line.".into());
    assert_eq!(editor_text(&state), "The opening line.");
    assert_eq!(backend.stored().as_deref(), Some("The opening line."));

    // The slow reply of the second selection comes now.
    reply_of_select(&mut state, &asked, late);

    // The user opens the note again, adds a sentence, and saves.
    let text = format!("{} Read it aloud.", editor_text(&state));
    save_note(&mut state, &backend, text);

    assert_eq!(
        backend.stored().as_deref(),
        Some("The opening line. Read it aloud."),
        "a late reply of the selection of the book in the Notebook rebuilt the highlights \
         dialog with the note from before the correction, and the next edit wrote the old \
         note over the corrected note"
    );
}
