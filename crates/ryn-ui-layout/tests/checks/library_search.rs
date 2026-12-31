use crate::common;

use std::time::Duration;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::{BookTab, FacetKind, Screen};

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

#[test]
fn down_in_an_empty_search_goes_to_the_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    focus_first_book(&view, vcx);
    let book = focused(vcx);
    assert!(
        book.as_ref()
            .is_some_and(|(_, n)| n.starts_with("Middlemarch, by ")),
        "{book:?}"
    );
    assert!(
        vcx.update(|window, _| window.focus_visible()),
        "the book shows the focus ring"
    );
}

#[test]
fn the_search_loses_the_look_of_the_focus_with_the_focus() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    press(vcx, "down");
    let width = |vcx: &mut VisualTestContext| f(bounds(vcx, "library-search").size.width);
    let without_focus = width(vcx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    let with_focus = width(vcx);
    assert!(with_focus > without_focus, "{with_focus} {without_focus}");
    // `settle` runs only one frame: a callback that waits for the next one would draw the search.
    for _ in 0..3 {
        vcx.simulate_next_frame();
    }
    vcx.simulate_keystrokes("down");
    vcx.simulate_next_frame();
    assert_eq!(width(vcx), without_focus);
}

fn screen_after_quick_keys(keys: &[&str]) -> (Screen, Option<BookId>) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, window, cx| {
        v.focus_search(window, cx);
        v.state.library.rows.retain(|row| row.id == BookId(2));
        cx.notify();
    });
    for key in keys {
        vcx.update(|window, cx| {
            window.dispatch_keystroke(gpui::Keystroke::parse(key).expect("a key"), cx)
        });
    }
    settle(vcx);
    view.read_with(vcx, |v, _| (v.state.screen, v.state.book.selected))
}

#[test]
fn return_before_the_answer_of_the_search_opens_the_first_book_of_the_answer() {
    assert_eq!(
        screen_after_quick_keys(&["m", "enter"]),
        (Screen::Book, Some(BookId(1)))
    );
}

#[test]
fn tab_after_return_in_the_search_keeps_the_library() {
    let (screen, _) = screen_after_quick_keys(&["m", "enter", "tab"]);
    assert_eq!(screen, Screen::Library);
}

#[test]
fn the_menu_key_on_a_book_result_of_the_search_opens_its_menu() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    type_text(vcx, "Middle");
    settle(vcx);
    press(vcx, "shift-f10");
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

fn choose_in_the_menu_of_a_search_result(
    view: &gpui::Entity<ryn_ui::LibraryWindow>,
    vcx: &mut VisualTestContext,
    item: &str,
) {
    update(view, vcx, |v, window, cx| v.focus_search(window, cx));
    type_text(vcx, "Middle");
    settle(vcx);
    press(vcx, "shift-f10");
    settle(vcx);
    settle(vcx);
    assert!(
        move_to(vcx, "down", 12, |role, name| role == Role::MenuItem
            && name.starts_with(item)),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    settle(vcx);
    vcx.executor().advance_clock(Duration::from_millis(500));
    settle(vcx);
}

#[test]
fn set_progress_in_the_menu_of_a_search_result_opens_the_progress_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    choose_in_the_menu_of_a_search_result(&view, vcx, "Set progress");
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.screen, Screen::Book);
        assert_eq!(v.state.shown_book_tab(), BookTab::Details);
    });
    let field = focused(vcx);
    assert!(
        field.as_ref().is_some_and(|(r, _)| *r == Role::TextInput),
        "{field:?}"
    );
}

#[test]
fn the_page_stays_after_highlights_in_the_menu_of_a_search_result() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    choose_in_the_menu_of_a_search_result(&view, vcx, "Highlights");
    let action = first_action(vcx).expect("the page shows its first action");
    let reached = (0..40).any(|_| {
        press(vcx, "shift-tab");
        focused_with_id(vcx).is_some_and(|(id, ..)| id == action)
            || view.read_with(vcx, |v, _| v.state.screen) != Screen::Book
    });
    assert!(reached, "{:?}", focused(vcx));
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.screen, Screen::Book);
        assert_eq!(v.state.shown_book_tab(), BookTab::Highlights);
    });
}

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
    type_text(vcx, "Herbert");
    settle(vcx);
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

#[test]
fn a_search_under_a_status_tab_says_nothing_of_the_tab() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two());
    update(&view, vcx, |v, _, cx| {
        v.set_status_tab(Some(StatusFilter::Is(ReadingStatus::DidNotFinish)), cx);
        v.toggle_facet(FacetKind::Shelf, "favorites", cx);
        v.type_search("Meditations", cx);
    });
    settle(vcx);
    let line = said(vcx)
        .into_iter()
        .find(|w| w.starts_with("Showing"))
        .expect("the line of the filters");
    assert!(line.ends_with(": Shelf: favorites"), "{line:?}");
    update(&view, vcx, |v, _, cx| {
        v.state.library.rows.clear();
        v.state.library.rows_version += 1;
        cx.notify();
    });
    let heard = said(vcx);
    let none = "No books match “Meditations” in titles, authors and series";
    assert!(heard.iter().any(|w| w == none), "{heard:?}");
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

fn results_said(vcx: &mut VisualTestContext) -> Option<String> {
    tree(vcx)
        .values()
        .filter(|n| n.role() == Role::Status && n.live().is_some())
        .filter_map(|n| n.label().map(str::to_owned))
        .find(|l| l.contains("result ") && l.contains(" of "))
}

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
    press(vcx, "backspace");
    let typed = results_said(vcx);
    assert!(typed.is_none(), "said while typing: {typed:?}");
    press(vcx, "down");
    let moved = results_said(vcx);
    assert!(moved.is_some(), "said after Down: {moved:?}");
}

/// Makes more lines of the grid than `FAR` and the three that the window shows.
const BOOKS: u64 = 60;
const FAR: usize = 6;

fn scroll_down(view: &gpui::Entity<ryn_ui::window::LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.scroll_books_to(gpui::ListOffset {
            item_ix: FAR,
            offset_in_item: gpui::px(0.),
        });
        cx.notify();
    });
    assert_eq!(top_line(view, vcx), FAR);
}

fn top_line(
    view: &gpui::Entity<ryn_ui::window::LibraryWindow>,
    vcx: &mut VisualTestContext,
) -> usize {
    view.read_with(vcx, |v, _| v.books_list_top().item_ix)
}

#[test]
fn a_new_list_of_books_starts_at_its_top() {
    type Change =
        fn(&mut ryn_ui::window::LibraryWindow, &mut gpui::Context<ryn_ui::window::LibraryWindow>);
    // The tab comes before the search: a search looks in the books of every status.
    let changes: [(&str, Change); 5] = [
        ("a status tab", |v, cx| {
            v.set_status_tab(Some(StatusFilter::Is(ReadingStatus::Read)), cx)
        }),
        ("a sort", |v, cx| v.sort_by(SortKey::Title, cx)),
        ("the other direction", |v, cx| v.set_descending(true, cx)),
        ("a search", |v, cx| v.type_search("Book", cx)),
        ("another library", |v, cx| {
            v.select_library(LibraryId("work".into()), cx)
        }),
    ];
    let mut cx = TestAppContext::single();
    let mut books = Fake::new(numbered_books(BOOKS));
    books.libraries = vec![library("home", "Home library"), library("work", "Work")];
    let (view, vcx) = open_with(&mut cx, books);
    for (name, change) in changes {
        scroll_down(&view, vcx);
        update(&view, vcx, |v, _, cx| change(v, cx));
        assert_eq!(top_line(&view, vcx), 0, "{name}");
        assert!(
            view.read_with(vcx, |v, _| v.book_in_view(BookId(1))),
            "{name}"
        );
    }
}

#[test]
fn a_refresh_of_the_same_list_keeps_its_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(numbered_books(BOOKS)));
    scroll_down(&view, vcx);
    let before = view.read_with(vcx, |v, _| v.state.library.rows_version);
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    settle(vcx);
    let after = view.read_with(vcx, |v, _| v.state.library.rows_version);
    assert!(after > before, "a new answer came");
    assert_eq!(top_line(&view, vcx), FAR);
}

#[test]
fn added_books_show_at_the_top_of_a_list_in_the_order_of_the_titles() {
    added_books_show_at_the_top(None);
}

#[test]
fn added_books_show_at_the_top_of_the_newest_first() {
    added_books_show_at_the_top(Some(SortKey::DateAdded));
}

fn added_books_show_at_the_top(sort: Option<SortKey>) {
    let mut cx = TestAppContext::single();
    let books = Fake::new(numbered_books(BOOKS));
    let answer = books.add_answer.clone();
    let (view, vcx) = open_with(&mut cx, books);
    if let Some(key) = sort {
        update(&view, vcx, |v, _, cx| v.sort_by(key, cx));
    }
    for on_books in [false, true] {
        let case = format!("on the books: {on_books}");
        focus_first_book(&view, vcx);
        press(vcx, "shift-tab");
        scroll_down(&view, vcx);
        let tab_stop = view.read_with(vcx, |v, _| v.desk.cursor_shown).unwrap();
        assert_ne!(tab_stop, BookId(1), "{case}");
        assert!(
            view.read_with(vcx, |v, _| v.book_in_view(tab_stop)),
            "{case}"
        );
        if on_books {
            press(vcx, "tab");
            assert!(focused(vcx).is_some_and(|(_, name)| name.starts_with("Book ")));
            assert_eq!(top_line(&view, vcx), FAR, "{case}");
        }
        *answer.lock().unwrap() = Some(Ok(AddReport {
            added: vec![BookId(1)],
            ..AddReport::default()
        }));
        update(&view, vcx, |v, _, cx| {
            v.add_files(LibraryId("home".into()), vec!["/books/a.epub".into()], cx)
        });
        assert_eq!(top_line(&view, vcx), 0, "{case}");
        assert_eq!(
            view.read_with(vcx, |v, _| v.desk.cursor_shown),
            Some(BookId(1)),
            "{case}"
        );
        assert!(
            view.read_with(vcx, |v, _| v.book_in_view(BookId(1))),
            "{case}"
        );
    }
}

#[test]
fn a_new_order_keeps_the_book_with_the_focus_in_view() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(numbered_books(BOOKS)));
    focus_first_book(&view, vcx);
    for _ in 0..FAR {
        press(vcx, "down");
    }
    let book = view.read_with(vcx, |v, _| v.desk.cursor_shown).unwrap();
    assert!(!view.read_with(vcx, |v, _| v.book_in_view(BookId(1))));
    update(&view, vcx, |v, _, cx| v.choose_sort(SortKey::Title, cx));
    assert_eq!(view.read_with(vcx, |v, _| v.desk.cursor_shown), Some(book));
    assert!(view.read_with(vcx, |v, _| v.book_in_view(book)));
}

#[test]
fn each_switch_of_the_library_empties_the_search_field() {
    type Switch = fn(
        &gpui::Entity<ryn_ui::LibraryWindow>,
        &mut VisualTestContext,
        &common::Shared<LibraryId>,
    );
    let switches: [(&str, &str, Switch); 3] = [
        ("an import shows its library", "work", |view, vcx, _| {
            crate::common::import_over_a_sheet::import_into(view, vcx, 1)
        }),
        ("the user chooses it", "home", |view, vcx, _| {
            update(view, vcx, |v, _, cx| {
                v.select_library(LibraryId("home".into()), cx)
            })
        }),
        ("the library is deleted", "work", |_, vcx, deleted| {
            deleted.lock().unwrap().push(LibraryId("home".into()));
            vcx.update(|_, cx| ryn_ui::shared::publish(ryn_ui::shared::Change::Libraries, cx));
        }),
    ];
    let mut cx = TestAppContext::single();
    let fake = crate::common::import_over_a_sheet::two_libraries();
    let deleted = fake.deleted_libraries.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 1200.);
    for (name, shown, switch) in switches {
        update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
        type_text(vcx, "dune");
        settle(vcx);
        assert_eq!(view.read_with(vcx, |v, cx| v.search_text(cx)), "dune");
        switch(&view, vcx, &deleted);
        settle(vcx);
        view.read_with(vcx, |v, cx| {
            let library = &v.state.library;
            assert_eq!(library.current, Some(LibraryId(shown.into())), "{name}");
            assert_eq!(library.query.filter.text, None, "{name}");
            assert_eq!(v.search_text(cx), "", "{name}");
        });
        update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
        press(vcx, "enter");
        let opened = view.read_with(vcx, |v, _| v.state.book.selected);
        assert_eq!(opened, None, "{name}: Return in the empty field");
    }
}

#[test]
fn a_book_that_the_wheel_moves_out_of_sight_and_back_keeps_the_focus() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(numbered_books(BOOKS)));
    focus_first_book(&view, vcx);
    let position = bounds(vcx, "tile 1").center();
    let book = focused(vcx);
    for (by, shows) in [(-3000., false), (3000., true)] {
        vcx.simulate_event(gpui::ScrollWheelEvent {
            position,
            delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(by))),
            ..Default::default()
        });
        settle(vcx);
        assert_eq!(vcx.debug_bounds("tile 1").is_some(), shows);
    }
    assert_eq!(focused(vcx), book);
    press(vcx, "right");
    assert_eq!(
        view.read_with(vcx, |v, _| v.desk.cursor_shown),
        Some(BookId(2))
    );
}

fn scroll_the_focused_book_out_of_sight(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    focus_first_book(view, vcx);
    let position = bounds(vcx, "tile 1").center();
    vcx.simulate_event(gpui::ScrollWheelEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(-3000.))),
        ..Default::default()
    });
    settle(vcx);
    assert!(vcx.debug_bounds("tile 1").is_none());
}

#[test]
fn an_arrow_key_goes_on_from_the_focused_book_that_is_out_of_sight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(numbered_books(BOOKS)));
    scroll_the_focused_book_out_of_sight(&view, vcx);
    press(vcx, "right");
    let cursor = view.read_with(vcx, |v, _| v.desk.cursor_shown);
    assert_eq!(cursor, Some(BookId(2)));
    assert!(vcx.debug_bounds("tile 2").is_some());
}

#[test]
fn the_search_shortcut_works_while_the_focused_book_is_out_of_sight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(numbered_books(BOOKS)));
    scroll_the_focused_book_out_of_sight(&view, vcx);
    press(vcx, &shortcut("cmd-f"));
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::TextInput));
}
