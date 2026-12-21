//! A late reply of the library before a switch does not fill the Notebook of the library
//! after it. Book IDs belong to one library: book 5 of one library is an unrelated book of
//! another library.
//!
//! The reload of the highlights after a note edit, a delete, or an Undo
//! (`ViewState::annotations_request` → `apply_reloaded_annotations`) and the load of the
//! detail of a book (`ViewState::detail_request` → `apply_book_detail`) both compare the
//! library of their request with the library that shows.

use ryn_api::{Annotation, AnnotationKind, BookDetail, BookId, HighlightColor, LibraryId};

use super::super::tests::middlemarch;
use crate::book::DetailLoaded;
use crate::notebook::state::{NotebookDetailReply, OpenBookStart};
use crate::state::{Screen, ViewState};

fn highlight(id: &str) -> Annotation {
    Annotation {
        id: id.into(),
        source: "readwyn".into(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Yellow,
        text: format!("text of {id}"),
        note: None,
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: None,
    }
}

fn detail_of(book: BookId, annotations: Vec<Annotation>) -> BookDetail {
    let mut detail = middlemarch();
    detail.row.id = book;
    detail.annotations = annotations;
    detail
}

fn ids(annotations: &[Annotation]) -> Vec<String> {
    annotations.iter().map(|a| a.id.clone()).collect()
}

#[test]
fn a_late_reload_of_the_highlights_of_the_library_before_does_not_fill_the_notebook() {
    let novels = LibraryId("novels".into());
    let work = LibraryId("work".into());
    let book = BookId(5);
    let mut state = ViewState::default();
    state.library.current = Some(novels.clone());
    state.screen = Screen::Notebook;

    // The Notebook of "novels" shows book 5 with its highlights
    // (`LibraryWindow::select_notebook_book`).
    let select = state
        .notebook
        .begin_select_book(book, Some(novels.clone()))
        .expect("a library shows");
    assert_eq!(
        state.notebook_detail_reply(&select),
        NotebookDetailReply::Show {
            build_highlights: true
        }
    );
    let in_novels = detail_of(book, vec![highlight("novels-1"), highlight("novels-2")]);
    state.build_highlights(&in_novels);
    state.notebook.apply_detail(in_novels);

    // The user saves a note of a highlight. After the save, the window reloads the
    // highlights of the book (`LibraryWindow::reload_annotations`); the reply has not come.
    let reload = state
        .annotations_request()
        .expect("the highlights of book 5 show");
    assert_eq!(reload.target.library, novels, "precondition");

    // The user presses ⌘2 (`LibraryWindow::select_library` → `ViewState::choose_library`).
    let _ = state.choose_library(work.clone());

    // The Notebook of "work" loads its books. Book 5 of "work" comes first and is
    // selected, and its highlights show.
    let books = state
        .notebook
        .books_request(Some(work.clone()))
        .expect("a library shows");
    let row = detail_of(book, vec![]).row;
    assert_eq!(
        state.notebook.apply_books(&books, vec![row]),
        Some(book),
        "precondition: the Notebook of \"work\" selects its book 5"
    );
    let select = state
        .notebook
        .begin_select_book(book, Some(work.clone()))
        .expect("a library shows");
    assert_eq!(
        state.notebook_detail_reply(&select),
        NotebookDetailReply::Show {
            build_highlights: true
        },
        "precondition: the detail of book 5 of \"work\" is current"
    );
    let in_work = detail_of(book, vec![highlight("work-1")]);
    state.build_highlights(&in_work);
    state.notebook.apply_detail(in_work);

    // Now the reload of book 5 of "novels" ends.
    let late = detail_of(book, vec![highlight("novels-1")]);
    let _ = state.apply_reloaded_annotations(late, &reload);

    assert_eq!(
        state.notebook.detail.as_ref().map(|d| ids(&d.annotations)),
        Some(vec!["work-1".to_owned()]),
        "the Notebook of \"work\" shows the highlights of book 5 of \"novels\" under book 5 \
         of \"work\": the late reload of the library before a switch changed its detail"
    );
    assert_eq!(
        state.book.loaded_annotations(book).map(ids),
        Some(vec!["work-1".to_owned()]),
        "the highlights list of the Notebook of \"work\" shows the highlights of book 5 of \
         \"novels\": the late reload of the library before a switch rebuilt it"
    );
}

#[test]
fn a_late_detail_of_a_book_of_the_library_before_does_not_fill_the_notebook() {
    let novels = LibraryId("novels".into());
    let work = LibraryId("work".into());
    let book = BookId(5);
    let mut state = ViewState::default();
    state.library.current = Some(novels.clone());

    // The book screen of book 5 of "novels" loads its detail; the reply has not come.
    state.book.selected = Some(book);
    let load = state.detail_request(book).expect("a library shows");

    // The user presses ⌘2. The Notebook of "work" shows its book 5.
    let _ = state.choose_library(work.clone());
    state.go(Screen::Notebook);
    let select = state
        .notebook
        .begin_select_book(book, Some(work.clone()))
        .expect("a library shows");
    assert_eq!(
        state.notebook_detail_reply(&select),
        NotebookDetailReply::Show {
            build_highlights: true
        },
        "precondition: the detail of book 5 of \"work\" is current"
    );
    let in_work = detail_of(book, vec![highlight("work-1")]);
    state.build_highlights(&in_work);
    state.notebook.apply_detail(in_work);

    // The user opens a highlight of book 5 of "work" in the reader: book 5 is selected.
    assert!(
        matches!(
            state.begin_open_book_at(book),
            OpenBookStart::Open { library, .. } if library == work
        ),
        "precondition: book 5 of \"work\" opens"
    );

    // Now the detail of book 5 of "novels" comes.
    let late = detail_of(book, vec![highlight("novels-1")]);
    assert_eq!(
        state.apply_book_detail(&load, Some(late)),
        DetailLoaded::Ignored,
        "the detail of book 5 of \"novels\" was taken after the switch to \"work\""
    );
    assert_eq!(
        state.notebook.detail.as_ref().map(|d| ids(&d.annotations)),
        Some(vec!["work-1".to_owned()]),
        "the Notebook of \"work\" shows the highlights of book 5 of \"novels\""
    );
    assert!(
        state.book.detail.is_none(),
        "the book screen of \"work\" holds the detail of book 5 of \"novels\""
    );
}
