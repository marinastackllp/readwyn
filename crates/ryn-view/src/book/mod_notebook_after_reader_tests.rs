use parking_lot::Mutex;
use ryn_api::{
    Annotation, AnnotationKind, ApiResult, BookDetail, BookId, Facets, HighlightChange,
    HighlightColor, LibraryId, PageNumber, PartialBackend,
};

use super::{BookTarget, DetailLoaded, DetailRequest, NoteEdit, actions};
use crate::library::actions::RefreshReply;
use crate::notebook::state::{NotebookDetailReply, OpenBookStart};
use crate::state::{Screen, ViewState};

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
    ) -> ApiResult<ryn_api::ChangedNote> {
        let mut detail = self.0.lock();
        if let Some(annotation) = detail.annotations.iter_mut().find(|a| a.id == id) {
            let before = annotation.note.clone();
            ryn_api::queue::apply_change(annotation, change);
            return Ok(change.changed(before));
        }
        Ok(change.changed(None))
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

const REWRITTEN: &str = "First thought was wrong: Dorothea chooses.";

fn note_changed_in_the_reader() -> (OneBook, ViewState, BookId) {
    let library = LibraryId("home".into());
    let mut stored = super::tests::middlemarch();
    stored.annotations = vec![highlight("h1", "First thought.")];
    let book = stored.row.id;
    let backend = OneBook(Mutex::new(stored));

    let mut state = ViewState::default();
    state.library.current = Some(library);
    state.go(Screen::Notebook);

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
    assert_eq!(shown_note(&state), "First thought.");

    let OpenBookStart::Open {
        library: reader_library,
        ..
    } = state.begin_open_book_at(book)
    else {
        panic!("the book opens");
    };

    let reader_target = BookTarget {
        library: reader_library,
        book,
    };
    crate::reader::highlights::store_highlight(
        &backend,
        &reader_target,
        over(
            NoteEdit::note("h1".into(), REWRITTEN.into()),
            "First thought.",
        ),
    )
    .expect("the fake saves");
    (backend, state, book)
}

fn over(edit: NoteEdit, shown: &str) -> NoteEdit {
    NoteEdit {
        change: edit.change.over(Some(shown)),
        ..edit
    }
}

fn shown_note(state: &ViewState) -> String {
    state
        .book
        .dialog_annotation(0)
        .and_then(|a| a.note.clone())
        .unwrap_or_default()
}

fn list_without_the_book(state: &mut ViewState) {
    let asked = state.refresh_request().expect("a library is open");
    let reply = RefreshReply {
        tab_books: None,
        rows: vec![],
        facets: Facets::default(),
        query_facets: Facets::default(),
        notebook_counts: None,
        offline: vec![],
    };
    state.apply_refresh(reply, asked.generation);
}

fn take_detail(backend: &OneBook, state: &mut ViewState, asked: &DetailRequest) {
    let reply = actions::load_detail(backend, asked).expect("the fake answers");
    if let DetailLoaded::Stored { highlights: true } = state.apply_book_detail(asked, reply) {
        let detail = state.book.detail.clone().expect("the detail is stored");
        state.build_highlights(&detail);
    }
}

#[test]
fn a_note_changed_in_the_reader_is_not_overwritten_from_the_notebook() {
    let (backend, mut state, _) = note_changed_in_the_reader();
    if let Some(selected) = state.close_reader().detail {
        let asked = state.detail_request(selected).expect("a library is open");
        take_detail(&backend, &mut state, &asked);
    }

    let shown = shown_note(&state);
    let typed = format!("{shown} See chapter 20.");
    let target = state.highlight_target().expect("the dialog shows the book");
    let edit = state.book.note_edit(0, typed).expect("the highlight shows");
    let edit = over(edit, &shown);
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

#[test]
fn the_notebook_shows_the_note_of_the_reader_if_a_list_during_the_read_hides_the_book() {
    let (backend, mut state, book) = note_changed_in_the_reader();
    list_without_the_book(&mut state);
    let closed = state.close_reader();
    assert_eq!(closed.detail, Some(book));
    let asked = state.detail_request(book).expect("a library is open");
    take_detail(&backend, &mut state, &asked);
    assert_eq!(shown_note(&state), REWRITTEN);
}

#[test]
fn the_notebook_shows_the_note_of_the_reader_if_the_list_of_the_close_answers_first() {
    let (backend, mut state, book) = note_changed_in_the_reader();
    assert_eq!(state.close_reader().detail, Some(book));
    let asked = state.detail_request(book).expect("a library is open");
    list_without_the_book(&mut state);
    take_detail(&backend, &mut state, &asked);
    assert_eq!(shown_note(&state), REWRITTEN);
}
