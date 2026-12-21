//! The search of the library: the keys from the search field to the books, the menu of a
//! result, and what a screen reader hears about the results.

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_view::state::Screen;

/// While the books of new letters have not come, the search results are those of the
/// letters before: the status of the results waits for them.
#[test]
fn the_search_waits_for_the_books_of_its_letters() {
    let mut state = ryn_view::library::LibraryState::default();
    assert!(state.rows_answer_search());
    state.set_search("dune");
    assert!(!state.rows_answer_search());
    state.rows_text = Some("dune".into());
    assert!(state.rows_answer_search());
}

#[test]
fn down_after_the_last_search_result_goes_to_the_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    vcx.simulate_input("e");
    settle(vcx);
    let mut reached = None;
    for _ in 0..4 {
        press(vcx, "down");
        if let Some((role, name)) = focused(vcx)
            && role == Role::Button
            && name.contains(", by ")
        {
            reached = Some(name);
            break;
        }
    }
    assert!(reached.is_some(), "Down reaches a book: {:?}", focused(vcx));
}

/// The introduction says that the arrow keys move through the books from the search, so
/// Down in an empty search goes to them too.
#[test]
fn down_in_an_empty_search_goes_to_the_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    press(vcx, "down");
    let book = focused(vcx);
    assert!(
        book.as_ref().is_some_and(|(_, n)| n.contains(", by ")),
        "{book:?}"
    );
}

/// The key of the menu of a book on the chosen result of the search opens the page of that
/// book with "More actions" open, as on a book of the grid.
#[test]
fn the_menu_key_on_a_book_result_of_the_search_opens_its_menu() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    vcx.simulate_input("Middle");
    settle(vcx);
    press(vcx, "shift-f10");
    // The page loads its book, its first action takes the focus, then the menu opens.
    settle(vcx);
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
    let item = focused(vcx);
    assert!(
        item.as_ref().is_some_and(|(r, _)| matches!(
            r,
            Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio
        )),
        "the menu takes the focus: {item:?}"
    );
}

/// Return on an author of the search shows only the books of the author, and the first book
/// takes the focus: the focus does not stay in the emptied search field.
#[test]
fn an_author_of_the_search_gives_the_focus_to_the_books() {
    let mut cx = TestAppContext::single();
    let mut books = Fake::new(vec![
        detail(row(1, "Dune", &["Frank Herbert"])),
        detail(row(2, "Children of Dune", &["Frank Herbert"])),
    ]);
    books.facets.total = 2;
    books.facets.authors = vec![value("Frank Herbert", 2)];
    let (view, vcx) = open_with(&mut cx, books);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    vcx.simulate_input("Herbert");
    settle(vcx);
    // Two books, then the author.
    press(vcx, "down");
    press(vcx, "down");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.library.extras.search_index),
        2,
        "the author is the chosen result"
    );
    press(vcx, "enter");
    let book = focused(vcx);
    assert!(
        book.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.contains(", by Frank Herbert")),
        "{book:?}"
    );
}

/// In a status tab such as Did not finish, a search that matches nothing names the tab: the
/// tabs do not show during a search, and the tab still narrows it. The status also names
/// the books that match in All.
#[test]
fn a_search_that_matches_nothing_names_the_hidden_status_tab() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two());
    update(&view, vcx, |v, _, cx| {
        let library = &mut v.state.library;
        library.set_status_tab(Some(StatusFilter::Is(ReadingStatus::DidNotFinish)));
        library.query.filter.text = Some("Meditations".into());
        library.rows_text = library.query.filter.text.clone();
        library.rows_filter = Some(library.query.filter.clone());
        library.query_facets = Some(Facets {
            total: 1,
            ..Facets::default()
        });
        library.rows.clear();
        library.rows_version += 1;
        cx.notify();
    });
    let heard = said(vcx);
    let none = heard
        .iter()
        .find(|w| w.starts_with("No books match"))
        .cloned()
        .unwrap_or_default();
    assert!(
        none.contains("in the tab Did not finish") && none.ends_with("1 book matches in All."),
        "{heard:?}"
    );
}

#[test]
fn the_search_says_that_f1_says_the_keys() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, eliot_books());
    let search = focused_node(vcx).expect("a node has the focus");
    assert_eq!(search.role(), Role::TextInput);
    let said = search.description().unwrap_or_default();
    assert!(said.contains("F1"), "{said:?}");
}

/// The words of the live status of the search results, as a screen reader hears them.
fn results_said(vcx: &mut VisualTestContext) -> Option<String> {
    tree(vcx)
        .values()
        .filter(|n| n.role() == Role::Status && n.live().is_some())
        .filter_map(|n| n.label().map(str::to_owned))
        .find(|l| l.contains("result ") && l.contains(" of "))
}

/// The status of the search results speaks after a pause in the typing, and at once after
/// an arrow key: with a status after each letter, Orca read the results of the letters
/// before in the middle of the typing.
#[test]
fn the_search_says_its_result_after_a_pause_in_the_typing() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    vcx.simulate_input("e");
    settle(vcx);
    let typing = results_said(vcx);
    assert!(typing.is_none(), "said while typing: {typing:?}");
    let half = ryn_ui::window::SEARCH_PAUSE / 2;
    vcx.executor().advance_clock(half);
    settle(vcx);
    vcx.simulate_input("r");
    settle(vcx);
    vcx.executor().advance_clock(half);
    settle(vcx);
    let again = results_said(vcx);
    assert!(
        again.is_none(),
        "a new letter starts the pause again: {again:?}"
    );
    vcx.executor().advance_clock(half);
    settle(vcx);
    let paused = results_said(vcx);
    assert!(
        paused.as_deref().is_some_and(|s| s.contains("result 1 of")),
        "said after the pause: {paused:?}"
    );
    // An arrow key ends the pause: the chosen result is said at once.
    press(vcx, "backspace");
    let typed = results_said(vcx);
    assert!(typed.is_none(), "said while typing: {typed:?}");
    press(vcx, "down");
    let moved = results_said(vcx);
    assert!(moved.is_some(), "said after Down: {moved:?}");
}
