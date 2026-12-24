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

fn list(state: &mut ViewState, books: &[u64]) {
    let request = state.refresh_request().expect("a library shows");
    state.apply_refresh(
        RefreshReply {
            tab_books: None,
            rows: rows(books),
            facets: Facets::default(),
            query_facets: Facets::default(),
            notebook_counts: None,
            offline: Vec::new(),
        },
        request.generation,
    );
}

fn load(state: &mut ViewState, detail: BookDetail) -> DetailLoaded {
    let request = state
        .detail_request(detail.row.id)
        .expect("a library shows");
    state.apply_book_detail(&request, Some(detail))
}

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

    list(&mut state, &[1, 2]);
    assert!(state.held_menu_detail(BookId(9)).is_some());
    assert_eq!(state.library.current, Some(work));
}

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

    list(&mut state, &[3]);
    assert_eq!(state.book.selected, None);
}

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
