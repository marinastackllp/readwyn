//! The book of "More actions" that the Menu key opened over the library or Stats
//! (`ViewState::hold_book_menu`) after a switch of the library: the menu keeps a valid book,
//! or the switch drops it. Book IDs belong to one library: book 1 of one library is an
//! unrelated book of another library.

use ryn_api::{BookDetail, BookId, BookRow, Facets, LibraryId};

use super::super::tests::middlemarch;
use crate::book::DetailLoaded;
use crate::library::actions::RefreshReply;
use crate::state::{Screen, ViewState};

fn detail_of(book: u64, title: &str) -> BookDetail {
    let mut detail = middlemarch();
    detail.row.id = BookId(book);
    detail.row.title = title.into();
    detail
}

fn rows(books: &[u64]) -> Vec<BookRow> {
    books
        .iter()
        .map(|b| detail_of(*b, &format!("Book {b}")).row)
        .collect()
}

/// The list of the library that shows, as the window loads it after a switch or a change.
fn list(state: &mut ViewState, books: &[u64]) {
    let request = state.refresh_request().expect("a library shows");
    state.apply_refresh(
        RefreshReply {
            rows: rows(books),
            facets: Facets::default(),
            query_facets: Facets::default(),
            notebook_counts: None,
            offline: Vec::new(),
        },
        request.generation,
    );
}

/// The detail of `book` loads, as `LibraryWindow::load_detail` loads it.
fn load(state: &mut ViewState, detail: BookDetail) -> DetailLoaded {
    let request = state
        .detail_request(detail.row.id)
        .expect("a library shows");
    state.apply_book_detail(&request, Some(detail))
}

/// The Menu key on a finished book of Stats of another library: the window switches the
/// library, then holds the menu of the book (`LibraryWindow::open_stats_book_menu`). The
/// first list of that library does not list the book (its filters or its first page leave
/// it out). Before, the list dropped the selected book: its detail was ignored, and the
/// menu stayed open with nothing in it.
#[test]
fn the_first_list_after_a_switch_keeps_the_book_of_a_menu_over_stats() {
    let main = LibraryId("main".into());
    let work = LibraryId("work".into());
    let mut state = ViewState::default();
    state.library.current = Some(main);
    state.screen = Screen::Stats;

    state.choose_library(work.clone());
    state.hold_book_menu(BookId(9));
    list(&mut state, &[1, 2]);
    assert_ne!(
        load(&mut state, detail_of(9, "Adam Bede")),
        DetailLoaded::Ignored
    );
    assert_eq!(
        state
            .held_menu_detail(BookId(9))
            .map(|d| d.row.title.clone()),
        Some("Adam Bede".to_owned()),
        "the menu shows its book"
    );
    assert_eq!(state.screen, Screen::Stats);

    // A later list keeps it too, with its detail.
    list(&mut state, &[1, 2]);
    assert!(state.held_menu_detail(BookId(9)).is_some());
    assert_eq!(state.library.current, Some(work));
}

/// A menu over the library whose book leaves the list (a new status under a status tab)
/// keeps its book and its detail.
#[test]
fn a_list_without_the_book_of_a_menu_over_the_library_keeps_it() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("main".into()));
    state.screen = Screen::Library;
    list(&mut state, &[1, 2]);
    state.hold_book_menu(BookId(2));
    load(&mut state, detail_of(2, "Persuasion"));
    list(&mut state, &[1]);
    assert_eq!(
        state.held_menu_detail(BookId(2)).map(|d| d.row.id),
        Some(BookId(2))
    );
}

/// A switch of the library while a menu over the library holds book 1: the book of the
/// menu goes, and book 1 of the new library, an unrelated book, does not take its place.
#[test]
fn a_switch_of_the_library_drops_the_book_of_a_menu_of_the_library_before() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("main".into()));
    state.screen = Screen::Library;
    list(&mut state, &[1, 2]);
    state.hold_book_menu(BookId(1));
    load(&mut state, detail_of(1, "Middlemarch"));
    assert!(state.held_menu_detail(BookId(1)).is_some(), "precondition");

    state.choose_library(LibraryId("work".into()));
    assert_eq!(state.held_menu_detail(BookId(1)), None);
    list(&mut state, &[1, 3]);
    assert_eq!(state.book.selected, None);
    assert_eq!(state.held_menu_detail(BookId(1)), None);
    assert!(!state.holds_menu_book());

    // A list of the new library without book 1 does not bring it back either.
    list(&mut state, &[3]);
    assert_eq!(state.book.selected, None);
}

/// Another book selected after the menu (its page, the Notebook) is not kept for the
/// menu: only the book of the menu is.
#[test]
fn another_selected_book_is_not_kept_for_the_menu() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("main".into()));
    state.screen = Screen::Library;
    list(&mut state, &[1, 2]);
    state.hold_book_menu(BookId(2));
    state.book.selected = Some(BookId(3));
    assert!(!state.holds_menu_book());
    list(&mut state, &[1, 2]);
    assert_eq!(state.book.selected, None);
}
