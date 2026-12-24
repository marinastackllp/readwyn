use crate::common;

use std::collections::HashMap;

use common::*;
use gpui::accesskit::{Node, NodeId, Role, Toggled};
use gpui::{Modifiers, TestAppContext};
use ryn_api::*;
use ryn_ui::window::Menu;
use ryn_view::state::{Layout, Screen};

#[test]
fn the_header_and_the_bar_fit_at_960_px_with_a_long_library_name() {
    for theme in [
        Appearance::default(),
        Appearance {
            scheme: Scheme::Dark,
            ..Appearance::default()
        },
    ] {
        let mut cx = TestAppContext::single();
        let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
        fake.libraries = vec![library(
            "home",
            "Siddharth's Calibre Library (imported 2026)",
        )];
        let (_view, vcx) = open(&mut cx, fake, theme, 960., 640.);
        let add = bounds(vcx, "add-books-more");
        let sort = bounds(vcx, "sort-button");
        let switcher = bounds(vcx, "library-switcher");
        assert!(f(add.right()) <= 960. - 24. + 0.5, "{theme:?}: {add:?}");
        assert!(f(sort.right()) <= 960. - 28. + 0.5, "{theme:?}: {sort:?}");
        assert_eq!(
            f(switcher.size.width),
            236. - 24. - 1.,
            "{theme:?}: {switcher:?}"
        );
    }
}

#[test]
fn the_bar_is_one_row_at_the_reference_window() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (_view, vcx) = open(
        &mut cx,
        fake,
        Appearance::default(),
        1280. + FAKE_TEXT_EXCESS,
        800.,
    );
    let tabs = bounds(vcx, "status-tabs");
    let sort = bounds(vcx, "sort-button");
    assert!(sort.top() < tabs.bottom(), "{sort:?} beside {tabs:?}");
}

#[test]
fn the_library_shows_its_books_when_the_sync_services_fail() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    fake.services_error = Some("A default keychain could not be found.".into());
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let (current, loaded, rows, message) = view.read_with(vcx, |view, _| {
        (
            view.state.library.current.clone(),
            view.state.library.loaded,
            view.state.library.rows.len(),
            view.state.notices.message.clone(),
        )
    });
    assert_eq!(current, Some(LibraryId("home".into())));
    assert!(loaded);
    assert_eq!(rows, 2);
    assert!(
        message.is_some_and(|m| m.contains("keychain")),
        "the error shows"
    );
}

#[test]
fn the_view_buttons_are_36_px_wide_as_the_seg_items_of_the_boards() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let mut buttons = vec![bounds(vcx, "layout-grid"), bounds(vcx, "layout-list")];
    if let Some(enter) = vcx.debug_bounds("enter-library-3d") {
        buttons.push(enter);
    }
    for button in &buttons {
        assert_eq!(
            (f(button.size.width), f(button.size.height)),
            (36., 28.),
            "{button:?}"
        );
    }
    for pair in buttons.windows(2) {
        assert_eq!(f(pair[1].left()) - f(pair[0].right()), 2., "{pair:?}");
    }
    let last = buttons.last().unwrap();
    assert_eq!(f(last.right()), 1280. - 28. - 2.);
    let sort = bounds(vcx, "sort-button");
    assert_eq!(f(buttons[0].left()) - 2. - 10., f(sort.right()));
}

#[test]
fn a_switch_asks_for_the_list_before_the_facets() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.libraries = vec![library("home", "Home library"), library("work", "Work")];
    let order = fake.call_order.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    order.lock().unwrap().clear();
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("work".into()), cx)
    });
    settle(vcx);
    let calls = order.lock().unwrap().clone();
    let facets = calls
        .iter()
        .position(|c| *c == "facets")
        .expect("the switch asks for the facets");
    assert!(
        calls[..facets].contains(&"list_books"),
        "the list comes before the facets: {calls:?}"
    );
    let current = view.read_with(vcx, |view, _| view.state.library.current.clone());
    assert_eq!(current, Some(LibraryId("work".into())));
}

#[test]
fn going_to_a_place_closes_the_menu() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(ryn_ui::window::Menu::Sort, cx)
    });
    assert_eq!(
        view.read_with(vcx, |v, _| v.desk.menu),
        Some(ryn_ui::window::Menu::Sort)
    );
    update(&view, vcx, |v, _, cx| {
        v.go(ryn_view::state::Screen::Notebook, cx)
    });
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), None);
}

fn list_columns(title: &str) -> (f32, f32, f32) {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, title, &["Gabrielle Zevin"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    let head = bounds(vcx, "th-title");
    let status = bounds(vcx, "th-status");
    let text = bounds(vcx, "list-title 1");
    (f(head.size.width), f(status.size.width), f(text.size.width))
}

#[test]
fn the_title_column_is_as_wide_as_the_longest_title_wants() {
    let long = "The Tomorrow of Tomorrow Rising";
    let (head, _, text) = list_columns(long);
    assert!(text >= 241.8 - 0.5, "the title has {text} px");
    assert!(head >= 62. + 241.8 - 0.5, "the column has {head} px");
}

#[test]
fn the_cells_of_the_table_are_13_px_text_in_lines_of_20_px() {
    let mut cx = TestAppContext::single();
    let title = "Project Hail Mary";
    let fake = Fake::new(vec![detail(row(1, title, &["Andy Weir"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    let text = bounds(vcx, "list-title 1");
    let second = bounds(vcx, "list-second 1");
    assert_eq!(f(text.size.height), 20., "{text:?}");
    assert_eq!(f(second.size.height), 20., "{second:?}");
    assert_eq!(
        f(second.top()) - f(text.top()),
        20.,
        "{second:?} under {text:?}"
    );
}

#[test]
fn a_selected_row_keeps_the_gap_after_its_cover_at_each_width() {
    let titles = ["Tomorrow, and Tomorrow, and Tomorrow", "Piranesi", "Walden"];
    let mut touching = Vec::new();
    for width in (960..=1700).step_by(20) {
        let mut cx = TestAppContext::single();
        let books = titles
            .iter()
            .zip(1..)
            .map(|(title, id)| detail(row(id, title, &["Susanna Clarke"])))
            .collect();
        let (view, vcx) = open(
            &mut cx,
            Fake::new(books),
            Appearance::default(),
            width as f32,
            800.,
        );
        update(&view, vcx, |v, _, cx| {
            v.state.library.layout = Layout::List;
            v.state.selection.toggle(BookId(2));
            cx.notify();
        });
        settle(vcx);
        let row = bounds(vcx, "picked-row 2");
        let title = bounds(vcx, "list-title 2");
        let gap = f(title.left()) - f(row.left()) - 10. - 30.;
        if (gap - 12.).abs() > 0.5 {
            touching.push((width, gap));
        }
    }
    assert!(touching.is_empty(), "(window width, gap): {touching:?}");
}

#[test]
fn short_titles_leave_more_room_to_the_other_columns() {
    let (long_head, long_status, _) = list_columns("The Tomorrow of Tomorrow Rising");
    let (short_head, short_status, _) = list_columns("Emma");
    assert!(short_head < long_head, "{short_head} {long_head}");
    assert!(short_status > long_status, "{short_status} {long_status}");
}

#[test]
fn a_status_tab_has_no_count_before_the_first_list() {
    let mut state = ryn_view::state::ViewState::default();
    assert_eq!(state.status_tab_shown_count(None), None);
    state.library.loaded = true;
    state.library.facets.total = 21;
    state.library.query_facets = Some(state.library.facets.clone());
    assert_eq!(state.status_tab_shown_count(None), Some(21));
}

#[test]
fn a_book_says_its_facts_and_its_place() {
    let mut comic = row(3, "Harbour Sketches", &["Ann Lee"]);
    comic.status = None;
    comic.languages = vec!["tam".into()];
    comic.formats = vec![Format::Cbz];
    assert_eq!(
        ryn_view::library::book_description(&comic),
        "4 of 5 stars, Comic, in Tamil"
    );
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    for layout in [Layout::Grid, Layout::List] {
        update(&view, vcx, |v, _, cx| v.set_layout(layout, cx));
        let nodes = tree(vcx);
        let (book, _) = with_role(&nodes, Role::Button)
            .into_iter()
            .find(|(_, n)| n.starts_with("Middlemarch, by George Eliot"))
            .expect("the book");
        assert!(
            book.description()
                .is_some_and(|d| d.starts_with("4 of 5 stars, in English")),
            "{layout:?}"
        );
        assert_eq!(book.size_of_set(), Some(2), "{layout:?}");
        assert!(book.position_in_set().is_some(), "{layout:?}");
    }
}

#[test]
fn the_column_that_sorts_says_its_order() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.set_layout(Layout::List, cx);
        v.sort_by(SortKey::LastRead, cx);
    });
    let nodes = tree(vcx);
    let (column, _) = with_role(&nodes, Role::Button)
        .into_iter()
        .find(|(_, n)| n == "Last read")
        .expect("the column Last read, without its arrow");
    assert_eq!(column.description(), Some("sorted, Newest first"));
}

#[test]
fn the_sort_menu_says_which_sort_is_on() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Sort, cx));
    let nodes = tree(vcx);
    let radios = with_role(&nodes, Role::MenuItemRadio);
    assert_eq!(radios.len(), 9, "seven sorts and two orders: {radios:?}");
    let on = radios
        .iter()
        .filter(|(n, _)| n.toggled() == Some(Toggled::True))
        .count();
    assert_eq!(on, 2, "one sort and one order");
    let sort = with_role(&nodes, Role::Button)
        .into_iter()
        .find(|(_, n)| n.starts_with("Sort:"))
        .expect("the sort button");
    assert_eq!(
        sort.0.description(),
        Some("Chooses the order of the books, and whether the books of a series show as one group")
    );
    assert!(
        with_role(&nodes, Role::TabList)
            .iter()
            .any(|(n, _)| n.label() == Some("View")),
        "the row of Grid and List has a name"
    );
}

#[test]
fn the_books_have_the_focus_after_a_removal() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    tab_into_middlemarch(vcx);
    update(&view, vcx, |v, _, cx| {
        v.state.book.ask_removal();
        cx.notify();
    });
    assert!(tab_to(vcx, "Remove book", 6), "the alert has Remove book");
    press(vcx, "enter");
    settle(vcx);
    let books = focused(vcx);
    assert!(
        books.as_ref().is_some_and(|(_, n)| n.contains(", by ")),
        "{books:?}"
    );
}

#[test]
fn a_book_without_a_status_says_so_in_its_name() {
    let mut walden = row(3, "Walden", &["Henry David Thoreau"]);
    walden.status = None;
    walden.percent_read = None;
    let mut cx = TestAppContext::single();
    let mut books = Fake::new(vec![detail(walden)]);
    books.facets.total = 1;
    let (_view, vcx) = open_with(&mut cx, books);
    let nodes = tree(vcx);
    let (book, _) = with_role(&nodes, Role::Button)
        .into_iter()
        .find(|(_, n)| n.starts_with("Walden, by Henry David Thoreau"))
        .expect("the book");
    assert_eq!(
        book.label(),
        Some("Walden, by Henry David Thoreau, no reading status")
    );
    assert_eq!(
        book.description(),
        Some("4 of 5 stars, in English, position 1 of 1, Return opens its page")
    );
}

#[test]
fn a_sheet_that_a_key_on_a_book_opened_gives_the_focus_back_to_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    assert!(tab_to(vcx, "Middlemarch", 60));
    press(vcx, &shortcut("cmd-e"));
    settle(vcx);
    settle(vcx);
    assert!(
        tree(vcx).values().any(|n| n.role() == Role::Dialog),
        "the sheet Edit details"
    );
    press(vcx, "escape");
    settle(vcx);
    settle(vcx);
    let book = focused(vcx);
    assert!(
        book.as_ref()
            .is_some_and(|(_, n)| n.starts_with("Middlemarch, by George Eliot")),
        "{book:?}"
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

#[test]
fn back_to_the_library_gives_the_focus_to_the_book() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_victorian_library(&mut cx);
    tab_into_middlemarch(vcx);
    press(vcx, "shift-tab");
    for _ in 0..40 {
        if focused(vcx).is_some_and(|(_, n)| n == "Back to the library") {
            break;
        }
        press(vcx, "shift-tab");
    }
    assert_eq!(
        focused(vcx).map(|(_, n)| n),
        Some("Back to the library".to_owned())
    );
    press(vcx, "enter");
    settle(vcx);
    let book = focused(vcx);
    assert!(
        book.as_ref()
            .is_some_and(|(_, n)| n.starts_with("Middlemarch, by George Eliot")),
        "{book:?}"
    );
}

#[test]
fn the_status_tabs_and_filter_say_what_they_count() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::Tab)
            .iter()
            .any(|(n, _)| n.label() == Some("All, 2 books")),
        "{:?}",
        with_role(&nodes, Role::Tab)
    );
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(ryn_view::state::FacetKind::Author, "George Eliot", cx)
    });
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::Tab).iter().any(|(n, _)| n
            .label()
            .is_some_and(|l| l.starts_with("All, ") && l.ends_with(" with the filters"))),
        "{:?}",
        with_role(&nodes, Role::Tab)
    );
    assert!(
        with_role(&nodes, Role::Button)
            .iter()
            .any(|(n, _)| n.label() == Some("Filter, 1 filter on")),
        "the Filter button"
    );
}

fn book(nodes: &HashMap<NodeId, Node>, start: &str) -> Node {
    nodes
        .values()
        .find(|n| n.role() == Role::Button && name(nodes, n).starts_with(start))
        .cloned()
        .unwrap_or_else(|| panic!("the book {start}"))
}

#[test]
fn the_name_of_a_book_says_the_word_status() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    for layout in [Layout::Grid, Layout::List] {
        update(&view, vcx, |v, _, cx| v.set_layout(layout, cx));
        let nodes = tree(vcx);
        let middlemarch = book(&nodes, "Middlemarch");
        assert_eq!(
            middlemarch.label(),
            Some("Middlemarch, by George Eliot, status Reading, 22 %"),
            "{layout:?}"
        );
    }
}

#[test]
fn a_book_of_the_grid_says_its_place() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_two_books(&mut cx);
    let nodes = tree(vcx);
    for start in ["Middlemarch", "Persuasion"] {
        let node = book(&nodes, start);
        let place = node.position_in_set().expect("the place of the book") + 1;
        let words = node.description().unwrap_or_default().to_owned();
        assert!(
            words.ends_with(&format!("position {place} of 2, Return opens its page")),
            "{start}: {words:?}"
        );
        assert!(words.starts_with("4 of 5 stars, in English"), "{words:?}");
    }
}

#[test]
fn a_selected_book_says_that_it_is_selected() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        cx.notify();
    });
    for layout in [Layout::Grid, Layout::List] {
        update(&view, vcx, |v, _, cx| v.set_layout(layout, cx));
        let nodes = tree(vcx);
        let picked = book(&nodes, "Middlemarch");
        let words = picked.description().unwrap_or_default().to_owned();
        assert!(words.starts_with("selected, "), "{layout:?}: {words:?}");
        let other = book(&nodes, "Persuasion");
        let words = other.description().unwrap_or_default().to_owned();
        assert!(!words.contains("selected"), "{layout:?}: {words:?}");
    }
}

#[test]
fn a_row_of_the_list_says_its_dates() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    let nodes = tree(vcx);
    let tile = book(&nodes, "Middlemarch");
    let words = tile.description().unwrap_or_default().to_owned();
    assert!(!words.contains("Last read"), "{words:?}");
    assert!(!words.contains("Added"), "{words:?}");
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    let nodes = tree(vcx);
    let row = book(&nodes, "Middlemarch");
    let words = row.description().unwrap_or_default().to_owned();
    assert!(words.contains(", Last read "), "{words:?}");
    assert!(
        words.contains(", Added 15\u{a0}Jan\u{a0}2024, "),
        "{words:?}"
    );
}

#[test]
fn a_book_that_left_the_list_gives_the_focus_to_the_status_tab_or_the_search() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    assert!(tab_to(vcx, "Middlemarch", 60), "Tab reaches the books");
    update(&view, vcx, |v, _, cx| {
        v.state.library.rows.clear();
        v.state.library.rows_version += 1;
        cx.notify();
    });
    let now = focused(vcx);
    assert!(
        now.as_ref().is_some_and(|(r, _)| *r == Role::Tab),
        "{now:?}"
    );

    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    assert!(tab_to(vcx, "Middlemarch", 60), "Tab reaches the books");
    update(&view, vcx, |v, _, cx| {
        let library = &mut v.state.library;
        library.query.filter.text = Some("Untitled".into());
        library.rows_text = library.query.filter.text.clone();
        library.rows_filter = Some(library.query.filter.clone());
        library.rows.clear();
        library.rows_version += 1;
        cx.notify();
    });
    let now = focused(vcx);
    assert!(
        now.as_ref().is_some_and(|(r, _)| *r == Role::TextInput),
        "{now:?}"
    );
}

fn many(count: u64) -> Fake {
    let details = (1..=count)
        .map(|i| detail(row(i, &format!("Volume {i:02}"), &["Ann Author"])))
        .collect();
    let mut books = Fake::new(details);
    books.facets.total = count as u32;
    books
}

#[test]
fn back_to_the_library_gives_the_focus_to_a_book_far_down_the_list() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, many(40));
    update(&view, vcx, |v, _, cx| {
        v.click_book(BookId(40), Modifiers::default(), cx)
    });
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
    assert!(
        key_to(vcx, "shift-tab", "Back to the library", 80),
        "Shift-Tab reaches Back to the library: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    let book = focused(vcx);
    assert!(
        book.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Volume 40, by ")),
        "{book:?}"
    );
}

#[test]
fn end_in_the_list_shows_the_last_book_and_tab_reaches_it_again() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, many(40));
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    assert!(
        key_to(vcx, "tab", "Volume 01", 80),
        "Tab reaches the first book: {:?}",
        focused(vcx)
    );
    press(vcx, "end");
    let last = focused(vcx);
    assert!(
        last.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Volume 40, by ")),
        "{last:?}"
    );
    press(vcx, "shift-tab");
    let before = focused(vcx);
    assert!(
        before.as_ref().is_some_and(|(_, n)| !n.contains(", by ")),
        "Shift-Tab leaves the books: {before:?}"
    );
    press(vcx, "tab");
    let again = focused(vcx);
    assert!(
        again
            .as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Volume 40, by ")),
        "{again:?}"
    );
}

#[test]
fn the_tab_list_of_the_views_holds_grid_and_list_only() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, two_books_counted());
    let nodes = tree(vcx);
    let list = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::TabList && n.label() == Some("View"))
        .map(|(id, _)| *id)
        .expect("the tab list of the views");
    let held = inside(&nodes, list);
    let tabs = held
        .iter()
        .filter(|id| nodes.get(*id).is_some_and(|n| n.role() == Role::Tab))
        .count();
    assert_eq!(tabs, 2, "Grid and List");
    let enter = ryn_view::library3d::state::enter_name();
    assert!(
        !held
            .iter()
            .filter_map(|id| nodes.get(id))
            .any(|n| name(&nodes, n).starts_with(enter)),
        "the button of the 3D library is not in the tab list"
    );
}

#[test]
fn the_place_of_a_book_says_position() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, two_books_counted());
    let nodes = tree(vcx);
    for start in ["Middlemarch", "Persuasion"] {
        let book = node_of(&nodes, Role::Button, start);
        let place = book.position_in_set().expect("the place of the book") + 1;
        let words = book.description().unwrap_or_default().to_owned();
        assert!(
            words.ends_with(&format!("position {place} of 2, Return opens its page")),
            "{start}: {words:?}"
        );
        assert!(!words.contains("books shown"), "{words:?}");
    }
}

#[test]
fn home_and_end_show_the_first_and_the_last_status_tab() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, middlemarch_on_shelves());
    assert!(key_to(vcx, "tab", "All, ", 20), "Tab reaches All");
    press(vcx, "end");
    let last = focused(vcx);
    assert!(
        last.as_ref()
            .is_some_and(|(r, n)| *r == Role::Tab && n.starts_with("Did not finish")),
        "{last:?}"
    );
    let node = focused_node(vcx).expect("the focus");
    assert_eq!(node.is_selected(), Some(true));
    press(vcx, "home");
    let first = focused(vcx);
    assert!(
        first
            .as_ref()
            .is_some_and(|(r, n)| *r == Role::Tab && n.starts_with("All, ")),
        "{first:?}"
    );
}

#[test]
fn a_book_that_is_not_kept_says_that_it_is_only_on_the_other_computer() {
    let mut cx = TestAppContext::single();
    let mut books = two();
    books.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7461".into(),
        },
        state: LinkState::Connected,
        name: "readwyn-robots".into(),
        level: Some(Level::Admin),
        ..Connection::default()
    };
    let (_view, vcx) = open_with(&mut cx, books);
    let nodes = tree(vcx);
    let book = node_of(&nodes, Role::Button, "Middlemarch, by ");
    let words = book.description().unwrap_or_default();
    assert!(words.contains("only on readwyn-robots"), "{words:?}");
}

#[test]
fn a_press_of_the_screen_reader_on_a_tile_half_out_of_sight_opens_the_book() {
    let mut cx = TestAppContext::single();
    let titles = [
        "Salt and Cedar",
        "The Long Voyage",
        "Winter Orchard",
        "Paper Lanterns",
        "The Quiet Harbour",
    ];
    let books = (1..)
        .zip(titles)
        .map(|(id, title)| long_detail(row(id, title, &["Mara Ellison"])))
        .collect();
    let (view, vcx) = open(&mut cx, Fake::new(books), Appearance::default(), 974., 600.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let nodes = tree(vcx);
    let tile = nodes
        .iter()
        .find(|(_, n)| {
            n.role() == Role::Button && name(&nodes, n).starts_with("The Quiet Harbour, by")
        })
        .map(|(id, _)| *id)
        .expect("the tile of The Quiet Harbour");
    let (_, top) = placed(&nodes, tile).expect("the place of the tile");
    let height = nodes[&tile].bounds().expect("the box of the tile").height();
    assert!(
        top < 600. && top + height / 2. > 600.,
        "the middle of the tile is under the window, its top in sight: {top} + {height}"
    );
    a11y_press(vcx, tile);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
}
