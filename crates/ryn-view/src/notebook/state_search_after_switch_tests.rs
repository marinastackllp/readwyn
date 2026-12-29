use super::super::tests::highlight;
use super::*;
use crate::book::tests::middlemarch;

fn moby_dick_hits() -> Vec<HighlightHits> {
    vec![HighlightHits {
        book: BookId(3),
        title: "Moby-Dick".into(),
        authors: vec!["Herman Melville".into()],
        annotations: vec![
            highlight("whale-1", HighlightColor::Yellow),
            highlight("whale-2", HighlightColor::Blue),
        ],
    }]
}

fn titles(state: &ViewState) -> Vec<String> {
    (0..state.notebook.book_row_count())
        .filter_map(|i| state.notebook.book_row(i).map(|r| r.title.to_owned()))
        .collect()
}

#[test]
fn a_library_switch_drops_the_search_results_of_the_library_before() {
    let mut state = ViewState::default();
    state.select_library(LibraryId("home".into()));
    state.screen = Screen::Notebook;

    let turn = state.notebook.search.begin("whale").expect("a search runs");
    let applied = state
        .notebook
        .apply_hits(moby_dick_hits(), "whale".into(), turn);
    assert!(matches!(applied, SearchApplied::Shown { .. }));
    assert_eq!(titles(&state), ["Moby-Dick"]);

    state.select_library(LibraryId("work".into()));
    let asked = state
        .notebook
        .books_request(state.library.current.clone())
        .expect("a library shows");
    state.notebook.apply_books(&asked, vec![]);

    assert!(
        !titles(&state).iter().any(|t| t == "Moby-Dick"),
        "bug: the Notebook of Work lists the book \"Moby-Dick\" of Home with its matches: {:?}",
        titles(&state)
    );
}

#[test]
fn a_search_reply_of_the_library_before_does_not_show() {
    let mut state = ViewState::default();
    state.select_library(LibraryId("home".into()));
    state.screen = Screen::Notebook;

    let turn = state.notebook.search.begin("whale").expect("a search runs");
    state.select_library(LibraryId("work".into()));
    let asked = state
        .notebook
        .books_request(state.library.current.clone())
        .expect("a library shows");
    state.notebook.apply_books(&asked, vec![]);

    let applied = state
        .notebook
        .apply_hits(moby_dick_hits(), "whale".into(), turn);
    assert_eq!(
        applied,
        SearchApplied::Stale,
        "bug: the search reply of Home shows in the Notebook of Work, and selects book 3 of \
         Work: {:?}",
        titles(&state)
    );
}

#[test]
fn a_library_switch_drops_the_books_the_open_book_and_the_late_replies_of_the_library_before() {
    let mut state = ViewState::default();
    state.select_library(LibraryId("home".into()));
    let home = state.library.current.clone();
    let notebook = &mut state.notebook;
    let books = notebook.books_request(home.clone()).expect("a library");
    notebook.apply_books(&books, vec![middlemarch().row]);
    let select = notebook.begin_select_book(middlemarch().row.id, home.clone());
    let select = select.expect("a library");
    notebook.apply_detail(middlemarch());
    let late_books = notebook.books_request(home).expect("a library");

    state.select_library(LibraryId("work".into()));
    let notebook = &mut state.notebook;
    assert_eq!(notebook.books, []);
    assert_eq!(notebook.books_load, BooksLoad::Waits);
    assert_eq!((notebook.book, &notebook.detail), (None, &None));
    let late = notebook.apply_books(&late_books, vec![middlemarch().row]);
    assert_eq!((late, notebook.books.len()), (None, 0));

    notebook.book = Some(select.book);
    assert_eq!(
        state.notebook_detail_reply(&select),
        NotebookDetailReply::Stale,
        "the same number is another book of Work"
    );
}
