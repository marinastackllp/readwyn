//! The search of the highlights and notes of the Notebook after a switch of the library:
//! the results and the late replies of the library before do not show.

use super::super::tests::highlight;
use super::*;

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

    // In Home, the user searches the highlights and notes for "whale".
    let turn = state.notebook.search.begin("whale").expect("a search runs");
    let applied = state
        .notebook
        .apply_hits(moby_dick_hits(), "whale".into(), turn);
    assert!(matches!(applied, SearchApplied::Shown { .. }));
    assert_eq!(titles(&state), ["Moby-Dick"]);

    // The user switches to the library Work, which has no "Moby-Dick".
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

    // In Home, the user searches for "whale". While the search runs, the user switches to
    // Work.
    let turn = state.notebook.search.begin("whale").expect("a search runs");
    state.select_library(LibraryId("work".into()));
    let asked = state
        .notebook
        .books_request(state.library.current.clone())
        .expect("a library shows");
    state.notebook.apply_books(&asked, vec![]);

    // The reply of the search of Home comes.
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
