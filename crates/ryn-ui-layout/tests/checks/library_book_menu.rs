//! The menu of a book in the library (`LibraryBookMenu.dc.html`): a right click on a book
//! of the grid or the list opens it at the pointer, over the library, inside the window. A
//! right click on a book of a selection opens the "…" menu of the selection bar there.
//! ⇧F10 and the Menu key open "More actions" of the book under the keyboard cursor at its
//! tile, with the same items.
//!
//! The items of the menu say their place and what they do.

use crate::common;

use std::path::PathBuf;
use std::time::Duration;

use common::*;
use gpui::accesskit::{Node, NodeId, Role, Toggled};
use gpui::{
    Bounds, Entity, Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext,
    point, px,
};
use ryn_api::*;
use ryn_ui::window::{LibraryMenu, LibraryWindow, Menu, MenuSpot};
use ryn_view::state::{BookTab, Layout, Screen};

fn right_click(vcx: &mut VisualTestContext, at: Point<Pixels>) {
    vcx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    vcx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    settle(vcx);
}

fn menu_of(view: &gpui::Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<Menu> {
    view.read_with(vcx, |v, _| v.desk.menu)
}

fn pointer(at: Point<Pixels>) -> MenuSpot {
    MenuSpot::Pointer(f(at.x).round() as i32, f(at.y).round() as i32)
}

/// The menu is inside a window of `width` x `height`, with a corner at the pointer: the
/// top-left corner if it fits there, else the corner on the other side of the pointer, as
/// the menus of the systems open (`AnchoredFitMode::SwitchAnchor`).
fn assert_at_pointer(menu: Bounds<Pixels>, at: Point<Pixels>, width: f32, height: f32) {
    let (w, h) = (f(menu.size.width), f(menu.size.height));
    assert!(f(menu.left()) >= 0. && f(menu.right()) <= width, "{menu:?}");
    assert!(
        f(menu.top()) >= 0. && f(menu.bottom()) <= height,
        "{menu:?}"
    );
    let (x, y) = (f(at.x).round(), f(at.y).round());
    if x + w <= width {
        assert!((f(menu.left()) - x).abs() <= 1., "{menu:?} at {at:?}");
    } else {
        assert!(
            (f(menu.right()) - x).abs() <= 1.,
            "{menu:?} flips left of {at:?}"
        );
    }
    if y + h <= height {
        assert!((f(menu.top()) - y).abs() <= 1., "{menu:?} at {at:?}");
    } else if y - h >= 0. {
        assert!(
            (f(menu.bottom()) - y).abs() <= 1.,
            "{menu:?} flips over {at:?}"
        );
    }
}

#[test]
fn a_right_click_on_a_tile_opens_the_menu_of_the_book_at_the_pointer_over_the_library() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(8)),
        Appearance::default(),
        1280.,
        800.,
    );
    let at = tile(vcx, 2).center();
    right_click(vcx, at);
    view.read_with(vcx, |v, _| {
        // The library stays, with the book as its one selected book.
        assert_eq!(v.state.screen, Screen::Library);
        assert_eq!(v.selection().len(), 1);
        assert!(v.selection().contains(BookId(2)));
        assert_eq!(v.state.book.selected, Some(BookId(2)));
        assert_eq!(
            v.desk.menu,
            Some(Menu::Library(LibraryMenu::Book, pointer(at)))
        );
    });
    assert!(vcx.debug_bounds("book-page").is_none(), "no page of a book");
    let menu = bounds(vcx, "library-book-menu");
    // 260 px, or the width of its widest item: the text of these tests is wider than Geist.
    assert!(f(menu.size.width) >= 260., "{menu:?}");
    assert_at_pointer(menu, at, 1280., 800.);
    // "Open", then the main button of the page, then the "…" items.
    let open = bounds(vcx, "book-menu-open");
    let read = bounds(vcx, "book-menu-read");
    assert!(menu.contains(&open.center()) && menu.contains(&read.center()));
    assert!(open.top() < read.top(), "{open:?} over {read:?}");
    assert!(
        vcx.debug_bounds("more-menu").is_none(),
        "one menu, not the page's"
    );
}

#[test]
fn the_menu_flips_at_the_right_and_the_bottom_edge_and_stays_in_the_window() {
    for (width, height) in [(1280., 800.), (1280., 560.), (900., 640.)] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open(
            &mut cx,
            Fake::new(numbered_books(12)),
            Appearance::default(),
            width,
            height,
        );
        // The last tile of the first row, and a tile of the second row.
        for book in [5, 6, 8] {
            let Some(shown) = vcx.debug_bounds(Box::leak(format!("tile {book}").into_boxed_str()))
            else {
                continue;
            };
            // A tile outside the window (below it, or beside it in a narrow window) gets no
            // click.
            if f(shown.center().y) >= height || f(shown.right()) > width {
                continue;
            }
            let at = point(shown.right() - px(10.), shown.center().y);
            update(&view, vcx, |v, _, cx| v.close_menu(cx));
            right_click(vcx, at);
            let menu = vcx
                .debug_bounds("library-book-menu")
                .unwrap_or_else(|| panic!("no menu: {width}×{height}, book {book}, at {at:?}"));
            assert_at_pointer(menu, at, width, height);
        }
    }
}

#[test]
fn a_right_click_on_a_selected_book_opens_the_menu_of_the_selection_bar_at_the_pointer() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(8)),
        Appearance::default(),
        1280.,
        800.,
    );
    for book in [2, 3] {
        let at = tile(vcx, book).center();
        vcx.simulate_click(at, Modifiers::secondary_key());
        settle(vcx);
    }
    let at = tile(vcx, 3).center();
    right_click(vcx, at);
    assert_eq!(
        menu_of(&view, vcx),
        Some(Menu::Library(LibraryMenu::Selection, pointer(at)))
    );
    view.read_with(vcx, |v, _| assert_eq!(v.selection().len(), 2));
    let menu = bounds(vcx, "selection-more-menu");
    assert_at_pointer(menu, at, 1280., 800.);
    // A right click outside the menu only closes it.
    let other = tile(vcx, 5).center();
    right_click(vcx, other);
    assert_eq!(menu_of(&view, vcx), None);
    view.read_with(vcx, |v, _| assert_eq!(v.selection().len(), 2));
    // A book outside the selection: the selection is that book, and its own menu opens.
    right_click(vcx, other);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.selection().len(), 1);
        assert!(v.selection().contains(BookId(5)));
        assert_eq!(
            v.desk.menu,
            Some(Menu::Library(LibraryMenu::Book, pointer(other)))
        );
    });
}

#[test]
fn escape_a_click_outside_and_a_choice_close_the_menu() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(8)),
        Appearance::default(),
        1280.,
        800.,
    );
    let at = tile(vcx, 2).center();
    right_click(vcx, at);
    assert!(menu_of(&view, vcx).is_some());
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    assert_eq!(menu_of(&view, vcx), None);

    // A click outside the menu closes it, and opens nothing.
    right_click(vcx, at);
    let menu = bounds(vcx, "library-book-menu");
    let outside = point(menu.right() + px(200.), menu.top() + px(20.));
    vcx.simulate_click(outside, Modifiers::none());
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.desk.menu, None);
        assert_eq!(v.state.screen, Screen::Library);
    });

    // "Open" opens the page of the book.
    right_click(vcx, at);
    let open = bounds(vcx, "book-menu-open");
    vcx.simulate_click(open.center(), Modifiers::none());
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.desk.menu, None);
        assert_eq!(v.state.screen, Screen::Book);
        assert_eq!(v.state.book.selected, Some(BookId(2)));
    });
}

#[test]
fn add_to_shelf_and_remove_act_on_the_book_over_the_library() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(8)),
        Appearance::default(),
        1280.,
        800.,
    );
    let at = tile(vcx, 2).center();
    right_click(vcx, at);
    // "Add to shelf": its submenu of the shelves opens beside the menu, which stays.
    let add = bounds(vcx, "more-shelves");
    vcx.simulate_click(add.center(), Modifiers::none());
    settle(vcx);
    assert_eq!(
        menu_of(&view, vcx),
        Some(Menu::Library(LibraryMenu::Book, pointer(at)))
    );
    let menu = bounds(vcx, "library-book-menu");
    let shelves = bounds(vcx, "more-shelves-menu");
    assert!(
        f(shelves.left()) >= f(menu.right()) - 1. || f(shelves.right()) <= f(menu.left()) + 1.,
        "{shelves:?} beside {menu:?}"
    );
    update(&view, vcx, |v, _, cx| v.close_menu(cx));

    // "Remove from library…": its alert shows over the library.
    right_click(vcx, at);
    let remove = bounds(vcx, "remove-item");
    vcx.simulate_click(remove.center(), Modifiers::none());
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.screen, Screen::Library);
        assert!(v.state.book.confirm_remove);
    });
    assert!(vcx.debug_bounds("remove-alert").is_some());
}

#[test]
fn a_right_click_on_a_row_of_the_list_opens_the_menu_at_the_pointer() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(8)),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    let at = bounds(vcx, "list-stars 3").center();
    right_click(vcx, at);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.screen, Screen::Library);
        assert!(v.selection().contains(BookId(3)));
        assert_eq!(
            v.desk.menu,
            Some(Menu::Library(LibraryMenu::Book, pointer(at)))
        );
    });
    let menu = bounds(vcx, "library-book-menu");
    assert_at_pointer(menu, at, 1280., 800.);
}

/// ⇧F10 on the book under the keyboard cursor opens its "More actions" over the library, at
/// its tile, as the Menu key does (`LibraryBookMenuKey.dc.html`): the same items as the
/// menu of a right click, with the book as its heading.
#[test]
fn shift_f10_opens_more_actions_at_the_book_under_the_cursor_and_a_screen_reader_hears_a_menu() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(8)),
        Appearance::default(),
        1280.,
        800.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let mut on_book = false;
    for _ in 0..80 {
        vcx.simulate_keystrokes("tab");
        settle(vcx);
        if focused(vcx)
            .is_some_and(|(role, name)| role == Role::Button && name.starts_with("Book 1"))
        {
            on_book = true;
            break;
        }
    }
    assert!(on_book, "Tab reaches the books");
    vcx.simulate_keystrokes("shift-f10");
    // The menu shows once the detail of the book loads.
    for _ in 0..4 {
        settle(vcx);
        if focused(vcx).is_some_and(|(role, _)| role == Role::MenuItem) {
            break;
        }
    }
    assert_eq!(menu_of(&view, vcx), Some(Menu::More));
    let menu = bounds(vcx, "more-menu");
    let first = tile(vcx, 1);
    // 12 px under the top of the cover, beside it; a menu that is too high for that place
    // moves up until it stays 8 px inside the window (the items of "More actions").
    let under = f(first.top()) + 12.;
    if under + f(menu.size.height) <= 800. - 8. {
        assert!((f(menu.top()) - under).abs() <= 1., "{menu:?} at {first:?}");
    } else {
        assert!(
            (f(menu.bottom()) - (800. - 8.)).abs() <= 1.,
            "{menu:?} at {first:?}"
        );
    }
    assert!(f(menu.left()) > f(first.left()), "{menu:?} at {first:?}");
    // The menu is a menu, and its first item takes the focus.
    let nodes = tree(vcx);
    assert!(nodes.values().any(|n| n.role() == Role::Menu));
    assert!(
        focused(vcx).is_some_and(|(role, _)| role == Role::MenuItem),
        "{:?}",
        focused(vcx)
    );
    view.read_with(vcx, |v, _| assert_eq!(v.state.screen, Screen::Library));
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    assert_eq!(menu_of(&view, vcx), None);
    assert!(
        focused(vcx).is_some_and(|(role, name)| role == Role::Button && name.starts_with("Book 1")),
        "the focus goes back to the book"
    );
}

fn is_item(role: Role) -> bool {
    matches!(
        role,
        Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio
    )
}

/// Middlemarch and Persuasion, with the shelves Book club and favorites in the library.
fn two_books_on_shelves() -> Fake {
    let mut books = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    books.facets.total = 2;
    books.facets.shelves = vec![
        FacetValue {
            value: "Book club".into(),
            count: 2,
        },
        FacetValue {
            value: "favorites".into(),
            count: 2,
        },
    ];
    books
}

fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(&format!("{text}T12:00:00Z")).unwrap()
}

/// Middlemarch finished on 12\u{a0}Oct\u{a0}2026, read to the end.
fn finished_middlemarch() -> Fake {
    let mut middlemarch = detail(row(1, "Middlemarch", &["George Eliot"]));
    middlemarch.row.status = Some(ReadingStatus::Read);
    middlemarch.row.percent_read = Some(100.0);
    middlemarch.reads = vec![ReadRecord {
        number: 1,
        started: Some(at("2026-10-02")),
        finished: Some(at("2026-10-12")),
        outcome: ReadOutcome::Finished,
        rating: Some(16),
    }];
    let mut books = Fake::new(vec![middlemarch]);
    books.facets.total = 1;
    books
}

/// Tab to the book `title` of the library, then the Menu key (Shift-F10): the menu opens
/// once the detail of the book loads.
fn open_menu_of(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, title: &str) {
    assert!(
        move_to(vcx, "tab", 60, |_, n| n.starts_with(title)),
        "Tab reaches {title}: {:?}",
        focused(vcx)
    );
    press(vcx, "shift-f10");
    for _ in 0..4 {
        settle(vcx);
        if focused(vcx).is_some_and(|(role, _)| is_item(role)) {
            break;
        }
    }
    assert_eq!(
        view.read_with(vcx, |v, _| v.desk.menu),
        Some(Menu::More),
        "the menu of the book is open"
    );
}

/// The names of the items of the menu named `menu`, in the order of the tree.
fn items_of(vcx: &mut VisualTestContext, menu: &str) -> Vec<String> {
    let nodes = tree(vcx);
    let Some((_, node)) = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Menu && n.label() == Some(menu))
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut stack: Vec<NodeId> = node.children().iter().rev().copied().collect();
    while let Some(id) = stack.pop() {
        let Some(child) = nodes.get(&id) else {
            continue;
        };
        if child.role() == Role::Menu {
            continue;
        }
        if is_item(child.role()) {
            out.push(name(&nodes, child));
        }
        stack.extend(child.children().iter().rev().copied());
    }
    out
}

/// October 2026: Middlemarch and Persuasion finished.
fn october_two_finished() -> ReadingStats {
    let first = Day::new(2026, 10, 1);
    ReadingStats {
        range: StatsRange::Month,
        first,
        last: Day::new(2026, 10, 31),
        previous: Some(Day::new(2026, 9, 30)),
        next: Some(Day::new(2026, 11, 1)),
        today: Day::new(2026, 11, 22),
        elapsed_days: 31,
        seconds: 21 * 3600,
        undated_seconds: 0,
        bars: (0..31)
            .map(|i| StatsBar {
                first: first.plus(i),
                seconds: (i as u64 % 5) * 900,
            })
            .collect(),
        finished: vec![finished(1, "Middlemarch", 9), finished(2, "Persuasion", 3)],
        finished_count: 2,
        finished_before: Some(0),
        pages: 880,
        paged_books: 1,
        words: 316_000,
        counted_books: 1,
        current_streak: 7,
        longest_streak: None,
        words_per_minute: Some(284),
        by_hour: (0..24).map(|h| h * 60).collect(),
        by_weekday: vec![1, 2, 3, 4, 5, 6, 7],
        total_seconds: 21 * 3600,
        average_seconds: Some(21 * 3600 / 22),
        busiest_hour: Some(23),
        busiest_weekday: Some(6),
        authors: TopLists::default(),
        genres: TopLists::default(),
        series: TopLists::default(),
        average_rating: None,
        rated_books: 0,
        review_years: vec![],
    }
}

/// The Menu key on a tile of the grid opens "More actions" over the library
/// (`LibraryBookMenuKey.dc.html`). No page of the book opens, the menu names its book, and
/// Escape gives the focus back to the tile.
#[test]
fn the_menu_key_on_a_tile_opens_more_actions_over_the_library() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_on_shelves());
    open_menu_of(&view, vcx, "Middlemarch");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    let nodes = tree(vcx);
    assert!(
        nodes
            .values()
            .any(|n| n.role() == Role::Menu && n.label() == Some("More actions for Middlemarch")),
        "the menu names its book"
    );
    assert!(
        !nodes
            .values()
            .any(|n| n.role() == Role::Button && name(&nodes, n) == "Back to the library"),
        "no page of the book shows"
    );
    let first = focused(vcx);
    assert!(
        first
            .as_ref()
            .is_some_and(|(r, n)| *r == Role::MenuItem && n.starts_with("Read privately")),
        "{first:?}"
    );
    press(vcx, "escape");
    settle(vcx);
    let book = focused(vcx);
    assert!(
        book.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Middlemarch, by")),
        "{book:?}"
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

/// The same menu over a row of the List view (`LibraryListBookMenu.dc.html`).
#[test]
fn the_menu_key_on_a_row_of_the_list_opens_more_actions_over_the_list() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_on_shelves());
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    settle(vcx);
    open_menu_of(&view, vcx, "Middlemarch");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    assert!(
        vcx.debug_bounds("more-menu").is_some(),
        "the menu shows over the list"
    );
    press(vcx, "escape");
    settle(vcx);
    let row = focused(vcx);
    assert!(
        row.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Middlemarch, by")),
        "{row:?}"
    );
}

/// `BookMenu.dc.html`: Listen, the status, the shelves, the rating, the progress, and the
/// highlights, each with its words; the items of a submenu say that they are collapsed
/// and the keys of their submenu.
#[test]
fn the_menu_of_a_book_has_its_status_shelves_rating_progress_and_highlights() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_on_shelves());
    open_menu_of(&view, vcx, "Middlemarch");
    let items = items_of(vcx, "More actions for Middlemarch");
    let at = |start: &str| {
        items
            .iter()
            .position(|i| i.starts_with(start))
            .unwrap_or_else(|| panic!("{start} in {items:?}"))
    };
    let order = [
        at("Read privately"),
        at("Listen"),
        at("Status: Reading"),
        at("Add to shelf"),
        at("Your rating: 4 of 5"),
        at("Set progress…, 22% read · on the Details tab"),
        at("Highlights, None yet · on the Highlights tab"),
        at("Edit details"),
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{items:?}");
    let nodes = tree(vcx);
    let shelf = nodes
        .values()
        .find(|n| n.role() == Role::MenuItem && n.label() == Some("Add to shelf"))
        .expect("Add to shelf");
    assert_eq!(shelf.is_expanded(), Some(false));
    assert_eq!(
        shelf.description(),
        Some(ryn_text::text!("book-menu-submenu-keys"))
    );
}

/// `BookMenuShelf.dc.html`: Right on "Add to shelf" opens the shelves on the first shelf;
/// Return changes a shelf, says it, and the menus stay; Left goes back to "Add to shelf".
#[test]
fn the_shelf_submenu_opens_with_right_and_closes_with_left() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_on_shelves());
    open_menu_of(&view, vcx, "Middlemarch");
    assert!(
        move_to(vcx, "down", 12, |r, n| r == Role::MenuItem
            && n == "Add to shelf"),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "right");
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::MenuItemCheckBox, "Book club".to_owned()))
    );
    let nodes = tree(vcx);
    assert!(
        nodes
            .values()
            .any(|n| n.role() == Role::Menu && n.label() == Some("Shelves of Middlemarch")),
        "the submenu names its book"
    );
    press(vcx, "enter");
    settle(vcx);
    assert!(
        said(vcx).iter().any(|s| s == "Added to Book club"),
        "{:?}",
        said(vcx)
    );
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), Some(Menu::More));
    press(vcx, "left");
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::MenuItem, "Add to shelf".to_owned()))
    );
    let nodes = tree(vcx);
    assert!(
        !nodes
            .values()
            .any(|n| n.role() == Role::Menu && n.label() == Some("Shelves of Middlemarch")),
        "Left closed the submenu"
    );
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), Some(Menu::More));
}

/// `BookMenuRating.dc.html`: the rating submenu opens on the rating of the book; Return on
/// 5 stars sets it, closes the menus, says the rating, and the tile has the focus again.
#[test]
fn the_rating_submenu_sets_a_whole_rating_and_says_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_on_shelves());
    open_menu_of(&view, vcx, "Middlemarch");
    assert!(
        move_to(vcx, "down", 12, |r, n| r == Role::MenuItem
            && n.starts_with("Your rating")),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    settle(vcx);
    let node = focused_node(vcx).expect("a focus");
    assert_eq!(node.role(), Role::MenuItemRadio);
    assert_eq!(node.label(), Some("4 stars"));
    press(vcx, "escape");
    settle(vcx);
    assert!(
        focused(vcx).is_some_and(|(r, n)| r == Role::MenuItem && n.starts_with("Your rating")),
        "Escape goes back to the item: {:?}",
        focused(vcx)
    );
    press(vcx, "right");
    settle(vcx);
    press(vcx, "up");
    assert_eq!(
        focused(vcx),
        Some((Role::MenuItemRadio, "5 stars".to_owned()))
    );
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), None);
    assert!(
        said(vcx).iter().any(|s| s == "Your rating: 5 of 5"),
        "{:?}",
        said(vcx)
    );
    let book = focused(vcx);
    assert!(
        book.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Middlemarch, by")),
        "{book:?}"
    );
}

/// `BookStatusReread.dc.html` and `BookReread.dc.html`: in the Status submenu of a finished
/// book, Read says its finish, and Reading says that it starts a new read. Reading shows
/// the toast of the new read.
#[test]
fn reading_of_a_finished_book_starts_a_new_read_and_says_so() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, finished_middlemarch());
    open_menu_of(&view, vcx, "Middlemarch");
    assert!(
        move_to(vcx, "down", 12, |r, n| r == Role::MenuItem
            && n == "Status: Read"),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "right");
    settle(vcx);
    let read = focused_node(vcx).expect("a focus");
    assert_eq!(read.role(), Role::MenuItemRadio);
    assert_eq!(read.label(), Some("Read"));
    press(vcx, "up");
    let reading = focused_node(vcx).expect("a focus");
    assert_eq!(reading.label(), Some("Reading"));
    assert_eq!(
        reading.description(),
        Some("Starts a new read. Your finish on 12\u{a0}Oct stays.")
    );
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.notices.message.clone()),
        Some(
            "Started a new read of Middlemarch. Your finish on 12\u{a0}Oct stays in Reading history."
                .to_owned()
        )
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

/// `BookMenu.dc.html`: "Set progress…" of the menu over the library opens the page of the
/// book on the Details tab, with the focus in the progress field.
#[test]
fn set_progress_opens_the_details_tab_on_the_progress_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_on_shelves());
    open_menu_of(&view, vcx, "Middlemarch");
    assert!(
        move_to(vcx, "down", 12, |r, n| r == Role::MenuItem
            && n.starts_with("Set progress")),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    settle(vcx);
    settle(vcx);
    vcx.executor().advance_clock(Duration::from_millis(500));
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.shown_book_tab()),
        BookTab::Details
    );
    let field = focused(vcx);
    assert!(
        field.as_ref().is_some_and(|(r, _)| *r == Role::TextInput),
        "{field:?}"
    );
}

/// `BookMenu.dc.html`: a book with a copy on the connected device has "Remove from device"
/// with its device, after "Send to device again".
#[test]
fn a_book_on_the_device_has_remove_from_device_in_its_menu() {
    let mut cx = TestAppContext::single();
    let mut books = two_books_on_shelves();
    books.devices = vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from("/Volumes/KOBOeReader"),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }];
    books.device_files = vec![DeviceFile {
        key: "kobo:1".into(),
        device_name: "Kobo Clara 2E".into(),
        mount: "/Volumes/KOBOeReader".into(),
        path: "Readwyn/Middlemarch.kepub.epub".into(),
        format: DeviceFileFormat::Kepub,
        size: 1_900_000,
        sent: Some(Timestamp(1_791_000_000_000)),
    }];
    let (view, vcx) = open_with(&mut cx, books);
    open_menu_of(&view, vcx, "Middlemarch");
    let items = items_of(vcx, "More actions for Middlemarch");
    assert!(
        items
            .iter()
            .any(|i| i == "Remove from device, Kobo Clara 2E · stays in the library"),
        "{items:?}"
    );
}

/// The Menu key on a tile of Books finished of Stats opens "More actions" over Stats
/// (`StatsBookMenu.dc.html`). Stats stays, and Escape gives the focus back to the tile.
#[test]
fn the_menu_key_on_a_finished_book_of_stats_opens_more_actions_over_stats() {
    let mut cx = TestAppContext::single();
    let mut books = two_books_on_shelves();
    books.stats = Some(october_two_finished());
    let (view, vcx) = open(&mut cx, books, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    assert!(
        move_to(vcx, "tab", 80, |role, n| role == Role::Button
            && n.starts_with("Middlemarch, finished")),
        "Tab reaches Middlemarch: {:?}",
        focused(vcx)
    );
    press(vcx, "shift-f10");
    for _ in 0..4 {
        settle(vcx);
        if focused(vcx).is_some_and(|(role, _)| is_item(role)) {
            break;
        }
    }
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Stats);
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), Some(Menu::More));
    let item = focused(vcx);
    assert!(
        item.as_ref().is_some_and(|(r, _)| is_item(*r)),
        "the menu takes the focus: {item:?}"
    );
    // Left and Right stay in the menu: they do not move to the next tile.
    press(vcx, "right");
    assert!(
        focused(vcx).is_some_and(|(r, _)| is_item(r)),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "escape");
    settle(vcx);
    let tile = focused(vcx);
    assert!(
        tile.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Middlemarch, finished")),
        "{tile:?}"
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Stats);
}

// "Listen" of the menu of a book (BookMenu.dc.html).
fn voice_of_quality(id: &str, name: &str, accent: &str, quality: VoiceQuality) -> VoiceOption {
    VoiceOption {
        id: id.into(),
        name: name.into(),
        tag: "en-US".into(),
        accent: accent.into(),
        quality,
        pack: "natural".into(),
        ready: true,
        prepares_ahead: false,
    }
}

/// "Listen" of the menu of a book says the voice as "Create audiobook" says it, with
/// "(Automatic)" for a book without a voice of its own; the screen keeps "Heart · Natural".
/// Otherwise the reader takes the automatic voice for the voice of the book.
#[test]
fn the_listen_item_of_the_book_menu_says_that_the_voice_is_automatic() {
    let mut cx = TestAppContext::single();
    let books = Fake::new(vec![detail(row(
        1,
        "Pride and Prejudice",
        &["Jane Austen"],
    ))]);
    let (view, vcx) = open(&mut cx, books, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    // The menu asks for the audiobook state of the book when it opens (a voice downloaded
    // since the book showed): the state of the test comes after that reply.
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        let target = v.state.book_target().expect("the book");
        let heart = voice_of_quality("natural-heart", "Heart", "American", VoiceQuality::Natural);
        v.state.apply_audiobook(
            &target,
            AudiobookState::None {
                voice: Some(heart.clone()),
                voices: vec![heart],
                automatic: true,
                kept: None,
            },
        );
        cx.notify();
    });
    settle(vcx);
    let items = names_of_role(vcx, Role::MenuItem);
    let listen = items
        .iter()
        .find(|i| i.starts_with("Listen"))
        .unwrap_or_else(|| panic!("Listen in {items:?}"));
    assert_eq!(
        listen, "Listen, voice: Heart, American, Natural (Automatic)",
        "{items:?}"
    );
    // A voice that the book chose says no "(Automatic)".
    update(&view, vcx, |v, _, cx| {
        let target = v.state.book_target().expect("the book");
        let heart = voice_of_quality("natural-heart", "Heart", "American", VoiceQuality::Natural);
        v.state.apply_audiobook(
            &target,
            AudiobookState::None {
                voice: Some(heart.clone()),
                voices: vec![heart],
                automatic: false,
                kept: None,
            },
        );
        cx.notify();
    });
    let items = names_of_role(vcx, Role::MenuItem);
    assert!(
        items
            .iter()
            .any(|i| i == "Listen, voice: Heart, American, Natural"),
        "{items:?}"
    );
}

// "Create audiobook…" of the menu of a book over the library (LibraryBookMenuKey.dc.html,
// BookAudiobookVoice.dc.html).
/// The Menu key on a book of the library opens "More actions" over the library. Return on
/// "Create audiobook…" opens the sheet "Create audiobook" over the library, as from the
/// page, and Escape gives the focus back to the book.
#[test]
fn create_audiobook_of_the_menu_over_the_library_opens_its_sheet_there() {
    let mut cx = TestAppContext::single();
    let books = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    let (view, vcx) = open(&mut cx, books, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    assert!(
        press_to(vcx, "tab", 60, Role::Button, "Middlemarch"),
        "Tab reaches Middlemarch: {:?}",
        focused(vcx)
    );
    press(vcx, "shift-f10");
    for _ in 0..4 {
        settle(vcx);
        if focused(vcx).is_some_and(|(role, _)| role == Role::MenuItem) {
            break;
        }
    }
    assert_eq!(
        view.read_with(vcx, |v, _| v.desk.menu),
        Some(Menu::More),
        "the menu of the book is open"
    );
    // Two ready voices: "Create audiobook…" asks which one reads.
    update(&view, vcx, |v, _, cx| {
        let target = v.state.book_target().expect("the book of the menu");
        let heart = voice_of_quality("natural-heart", "Heart", "American", VoiceQuality::Natural);
        let emma = voice_of_quality("natural-emma", "Emma", "British", VoiceQuality::Natural);
        v.state.apply_audiobook(
            &target,
            AudiobookState::None {
                voice: Some(heart.clone()),
                voices: vec![heart, emma],
                automatic: true,
                kept: None,
            },
        );
        cx.notify();
    });
    assert!(
        press_to(vcx, "down", 30, Role::MenuItem, "Create audiobook"),
        "Down reaches Create audiobook: {:?} in {:?}",
        focused(vcx),
        names_of_role(vcx, Role::MenuItem)
    );
    press(vcx, "enter");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        ryn_view::state::Screen::Library,
        "the library stays"
    );
    let dialogs = names_of_role(vcx, Role::Dialog);
    assert!(
        dialogs.iter().any(|d| d == "Create audiobook"),
        "the dialog Create audiobook opens over the library: {dialogs:?}, focus {:?}",
        focused(vcx)
    );
    press(vcx, "escape");
    settle(vcx);
    assert!(
        !names_of_role(vcx, Role::Dialog)
            .iter()
            .any(|d| d == "Create audiobook"),
        "Escape closes the dialog"
    );
    let book = focused(vcx);
    assert!(
        book.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Middlemarch, by")),
        "the book takes the focus back: {book:?}"
    );
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        ryn_view::state::Screen::Library
    );
}

/// The Menu key on a book of the library opens the menu over a page that only holds it.
/// Escape gives the focus from the menu straight to the book. If the first action of that
/// page has the focus for a frame before the library shows again, Orca says "Read X" in
/// place of the book.
#[test]
fn escape_in_the_menu_of_a_book_of_the_library_never_gives_the_focus_to_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, middlemarch_on_shelves());
    assert!(tab_to(vcx, "Middlemarch", 60), "Tab reaches the book");
    press(vcx, "shift-f10");
    settle(vcx);
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.desk.menu == Some(Menu::More)),
        "the menu of the book is open"
    );
    assert_eq!(
        first_action(vcx),
        None,
        "the menu opens over the library, without the page"
    );
    press(vcx, "escape");
    settle(vcx);
    let book = focused(vcx);
    assert!(
        book.as_ref().is_some_and(
            |(r, n)| *r == Role::Button && n.starts_with("Middlemarch, by George Eliot")
        ),
        "{book:?}"
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

/// After Escape closes the menu of a book (Shift-F10), the library shows again, and the
/// book has the focus. The focus does not fall to the window or to "Read Middlemarch" of a
/// page that the reader never asked for.
#[test]
fn escape_in_the_menu_of_a_book_gives_the_focus_back_to_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    assert!(tab_to(vcx, "Middlemarch", 60));
    press(vcx, "shift-f10");
    // The page loads its book, its first action takes the focus, then the menu opens.
    settle(vcx);
    settle(vcx);
    let item = focused(vcx);
    assert!(
        item.as_ref().is_some_and(|(r, _)| matches!(
            r,
            Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio
        )),
        "the menu takes the focus: {item:?}"
    );
    press(vcx, "escape");
    settle(vcx);
    settle(vcx);
    let book = focused(vcx);
    assert!(
        book.as_ref().is_some_and(
            |(r, n)| *r == Role::Button && n.starts_with("Middlemarch, by George Eliot")
        ),
        "{book:?}"
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

/// The menu "More actions" of a book, which the Menu key on a book of the library opens
/// too, has no heading, and Orca said only "menu": the menu says its book.
#[test]
fn the_menu_more_actions_says_its_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    settle(vcx);
    let nodes = tree(vcx);
    let menus: Vec<Option<&str>> = nodes
        .values()
        .filter(|n| n.role() == Role::Menu)
        .map(|n| n.label())
        .collect();
    assert!(
        menus.contains(&Some("More actions for Middlemarch")),
        "the menu says its book: {menus:?}"
    );
}

/// True if the focus is on the button whose name starts with `start`.
fn focus_on(vcx: &mut VisualTestContext, start: &str) -> bool {
    focused(vcx).is_some_and(|(r, n)| r == Role::Button && n.starts_with(start))
}

/// Tab to the button that starts with `book` (a tile or a row of the library, or a tile of
/// Books finished), then the Menu key (Shift-F10): "More actions" opens over the screen once
/// the detail of the book loads.
fn open_menu_of_button(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, book: &str) {
    assert!(
        press_to(vcx, "tab", 80, Role::Button, book),
        "Tab reaches {book}: {:?}",
        focused(vcx)
    );
    press(vcx, "shift-f10");
    for _ in 0..4 {
        settle(vcx);
        if focused(vcx).is_some_and(|(role, _)| role == Role::MenuItem) {
            break;
        }
    }
    assert_eq!(
        view.read_with(vcx, |v, _| v.desk.menu),
        Some(Menu::More),
        "the menu of the book is open"
    );
}

/// Down in the open menu to the item that starts with `item`, then Return.
fn choose(vcx: &mut VisualTestContext, item: &str) {
    assert!(
        press_to(vcx, "down", 30, Role::MenuItem, item),
        "Down reaches {item}: {:?} in {:?}",
        focused(vcx),
        names_of_role(vcx, Role::MenuItem)
    );
    press(vcx, "enter");
    settle(vcx);
}

/// Two ready voices for the book of the open menu: "Create audiobook…" asks which one reads
/// (`BookAudiobookVoice.dc.html`).
fn two_voices(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        let target = v.state.book_target().expect("the book of the menu");
        let heart = natural_voice("natural-heart", "Heart", "American");
        let emma = natural_voice("natural-emma", "Emma", "British");
        v.state.apply_audiobook(
            &target,
            AudiobookState::None {
                voice: Some(heart.clone()),
                voices: vec![heart, emma],
                automatic: true,
                kept: None,
            },
        );
        cx.notify();
    });
}

fn goodreads() -> ServiceInfo {
    ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected: true,
        last_synced: None,
        developer_key: Default::default(),
    }
}

/// Middlemarch and Persuasion. Middlemarch is on currently-reading on Goodreads.
fn reading_on_goodreads() -> Fake {
    let mut middlemarch = detail(row(1, "Middlemarch", &["George Eliot"]));
    middlemarch.service_progress = vec![ServiceProgress {
        service: "goodreads".into(),
        currently_reading: true,
        last_sent: None,
    }];
    let mut books = Fake::new(vec![
        middlemarch,
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    books.facets.total = 2;
    books
}

/// Stats over `books`, with October 2026 and the tree for screen readers.
fn open_stats(
    cx: &mut TestAppContext,
    mut books: Fake,
    stats: ReadingStats,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    books.stats = Some(stats);
    let (view, vcx) = open_with(cx, books);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    (view, vcx)
}

fn finished_in(library: &str, id: u64, title: &str, day: u8) -> FinishedBook {
    FinishedBook {
        library: LibraryId(library.into()),
        row: row(id, title, &["George Eliot"]),
        finished: Day::new(2026, 10, day),
        rating: None,
        pages: None,
    }
}

/// October 2026 with the books finished `finished`.
fn october_with(finished: Vec<FinishedBook>) -> ReadingStats {
    let first = Day::new(2026, 10, 1);
    ReadingStats {
        range: StatsRange::Month,
        first,
        last: Day::new(2026, 10, 31),
        previous: Some(Day::new(2026, 9, 30)),
        next: Some(Day::new(2026, 11, 1)),
        today: Day::new(2026, 11, 22),
        elapsed_days: 31,
        seconds: 21 * 3600,
        undated_seconds: 0,
        bars: (0..31)
            .map(|i| StatsBar {
                first: first.plus(i),
                seconds: (i as u64 % 5) * 900,
            })
            .collect(),
        finished_count: finished.len() as u32,
        finished,
        finished_before: Some(0),
        pages: 880,
        paged_books: 1,
        words: 316_000,
        counted_books: 1,
        current_streak: 7,
        longest_streak: None,
        words_per_minute: Some(284),
        by_hour: (0..24).map(|h| h * 60).collect(),
        by_weekday: vec![1, 2, 3, 4, 5, 6, 7],
        total_seconds: 21 * 3600,
        average_seconds: Some(21 * 3600 / 22),
        busiest_hour: Some(23),
        busiest_weekday: Some(6),
        authors: TopLists::default(),
        genres: TopLists::default(),
        series: TopLists::default(),
        average_rating: None,
        rated_books: 0,
        review_years: vec![],
    }
}

/// Middlemarch and Persuasion finished in October, in the library that shows.
fn october_home() -> ReadingStats {
    october_with(vec![
        finished_in("home", 1, "Middlemarch", 9),
        finished_in("home", 2, "Persuasion", 3),
    ])
}

fn outline() -> SplitOutline {
    let e = |label: &str, depth, words_before| SplitEntry {
        label: label.into(),
        depth,
        words_before,
        splittable: true,
        front_page: false,
    };
    SplitOutline {
        entries: vec![
            e("Prelude", 0, 0),
            e("Book One", 0, 300),
            e("Book Two", 0, 25300),
        ],
        words: 50300,
        words_per_page: 250,
    }
}

// Item 3: the second line of Listen (BookMenu.dc.html).
/// The book has a recorded narration: Listen plays it with no voice, and the item says so
/// ("Narration · From the book" on the screen). Before, the item said only "Listen": the
/// detail of a book did not know the narration.
#[test]
fn listen_of_a_narrated_book_says_narration_from_the_book() {
    let mut cx = TestAppContext::single();
    let books = reading_on_goodreads();
    books.details.lock().unwrap()[0].narrated = true;
    let (view, vcx) = open_with(&mut cx, books);
    open_menu_of_button(&view, vcx, "Middlemarch");
    let items = names_of_role(vcx, Role::MenuItem);
    assert!(
        items
            .iter()
            .any(|i| i == "Listen, Narration, from the book"),
        "{items:?}"
    );
    // A voice that the user chose for the book reads in place of the narration.
    update(&view, vcx, |v, _, cx| {
        let target = v.state.book_target().expect("the book of the menu");
        let heart = natural_voice("natural-heart", "Heart", "American");
        v.state.apply_audiobook(
            &target,
            AudiobookState::None {
                voice: Some(heart.clone()),
                voices: vec![heart],
                automatic: false,
                kept: None,
            },
        );
        cx.notify();
    });
    let items = names_of_role(vcx, Role::MenuItem);
    assert!(
        items
            .iter()
            .any(|i| i == "Listen, voice: Heart, American, Natural"),
        "{items:?}"
    );
}

// Item 5: the focus after a sheet or an alert of the menu over Stats or the library.
/// "Create audiobook…" of the menu over Stats: Escape on its sheet gives the focus back to
/// the tile of the book. Before, it went to the window, and Tab started again at the top
/// of the sidebar.
#[test]
fn the_sheet_create_audiobook_over_stats_gives_the_focus_back_to_the_tile() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_stats(&mut cx, reading_on_goodreads(), october_home());
    open_menu_of_button(&view, vcx, "Middlemarch, finished");
    two_voices(&view, vcx);
    choose(vcx, "Create audiobook");
    assert!(
        names_of_role(vcx, Role::Dialog)
            .iter()
            .any(|d| d == "Create audiobook"),
        "the sheet opens over Stats: {:?}",
        focused(vcx)
    );
    press(vcx, "escape");
    settle(vcx);
    assert!(
        !names_of_role(vcx, Role::Dialog)
            .iter()
            .any(|d| d == "Create audiobook"),
        "Escape closes the sheet"
    );
    assert!(
        focus_on(vcx, "Middlemarch, finished"),
        "the tile takes the focus back: {:?}",
        focused(vcx)
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Stats);
}

/// "Remove from library…" of the menu over Stats: Cancel (Escape) of its alert gives the
/// focus back to the tile of the book.
#[test]
fn cancel_of_remove_from_library_over_stats_gives_the_focus_back_to_the_tile() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_stats(&mut cx, reading_on_goodreads(), october_home());
    open_menu_of_button(&view, vcx, "Middlemarch, finished");
    choose(vcx, "Remove from library");
    assert!(
        view.read_with(vcx, |v, _| v.state.book.confirm_remove),
        "the alert asks: {:?}",
        focused(vcx)
    );
    press(vcx, "escape");
    settle(vcx);
    assert!(!view.read_with(vcx, |v, _| v.state.book.confirm_remove));
    assert!(
        focus_on(vcx, "Middlemarch, finished"),
        "the tile takes the focus back: {:?}",
        focused(vcx)
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Stats);
}

/// "Send progress to Goodreads" of the menu over Stats: Cancel (Escape) of its alert gives
/// the focus back to the tile of the book.
#[test]
fn cancel_of_send_progress_over_stats_gives_the_focus_back_to_the_tile() {
    let mut cx = TestAppContext::single();
    let mut books = reading_on_goodreads();
    books.services = vec![goodreads()];
    let (view, vcx) = open_stats(&mut cx, books, october_home());
    update(&view, vcx, |v, _, cx| {
        v.state.sync.services = vec![goodreads()];
        cx.notify();
    });
    open_menu_of_button(&view, vcx, "Middlemarch, finished");
    choose(vcx, "Send progress to Goodreads");
    assert!(
        view.read_with(vcx, |v, _| v.state.book.send_progress.is_some()),
        "the alert asks: {:?}",
        focused(vcx)
    );
    press(vcx, "escape");
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.state.book.send_progress.is_none()));
    assert!(
        focus_on(vcx, "Middlemarch, finished"),
        "the tile takes the focus back: {:?}",
        focused(vcx)
    );
}

/// "Remove from library…" of the menu over the library: Cancel (Escape) of its alert gives
/// the focus back to the book.
#[test]
fn cancel_of_remove_from_library_over_the_library_gives_the_focus_back_to_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, reading_on_goodreads());
    open_menu_of_button(&view, vcx, "Middlemarch");
    choose(vcx, "Remove from library");
    assert!(view.read_with(vcx, |v, _| v.state.book.confirm_remove));
    press(vcx, "escape");
    settle(vcx);
    assert!(
        focus_on(vcx, "Middlemarch, by"),
        "the book takes the focus back: {:?}",
        focused(vcx)
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

/// "Split into books…" of the menu over the library: Escape on its sheet gives the focus
/// back to the book.
#[test]
fn the_sheet_split_into_books_over_the_library_gives_the_focus_back_to_the_book() {
    let mut cx = TestAppContext::single();
    let mut books = reading_on_goodreads();
    books.outline = Some(outline());
    let (view, vcx) = open_with(&mut cx, books);
    open_menu_of_button(&view, vcx, "Middlemarch");
    choose(vcx, "Split into books");
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.split_form().is_some()),
        "the sheet opens: {:?}",
        focused(vcx)
    );
    press(vcx, "escape");
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.split_form().is_none()));
    assert!(
        focus_on(vcx, "Middlemarch, by"),
        "the book takes the focus back: {:?}",
        focused(vcx)
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

// Item 6: the menu over Stats of a book of another library.
/// The Menu key on a finished book of another library switches the library, then opens the
/// menu of the book over Stats. The first list of that library does not list the book: the
/// menu keeps its book and shows. Before, the list dropped the book of the menu, and the
/// menu stayed open with nothing in it.
#[test]
fn the_menu_over_stats_of_a_book_of_another_library_shows_its_book() {
    let mut cx = TestAppContext::single();
    let mut books = reading_on_goodreads();
    books
        .details
        .lock()
        .unwrap()
        .push(detail(row(7, "Adam Bede", &["George Eliot"])));
    books.libraries.push(library("work", "Work"));
    // The list of each library holds Middlemarch and Persuasion, not Adam Bede.
    let stats = october_with(vec![
        finished_in("work", 7, "Adam Bede", 12),
        finished_in("home", 1, "Middlemarch", 9),
    ]);
    let (view, vcx) = open_stats(&mut cx, books, stats);
    open_menu_of_button(&view, vcx, "Adam Bede, finished");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.library.current.clone()),
        Some(LibraryId("work".into()))
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Stats);
    let menus = names_of_role(vcx, Role::Menu);
    assert!(
        tree(vcx)
            .values()
            .any(|n| n.role() == Role::Menu && n.label() == Some("More actions for Adam Bede")),
        "the menu shows its book: {menus:?}"
    );
    assert!(
        focused(vcx).is_some_and(|(r, _)| r == Role::MenuItem),
        "the menu takes the focus: {:?}",
        focused(vcx)
    );
}

/// The node of the role `role` whose label is `label`, if the last frame drew one.
fn node(vcx: &mut VisualTestContext, role: Role, label: &str) -> Option<Node> {
    tree(vcx)
        .into_values()
        .find(|n| n.role() == role && n.label() == Some(label))
}

/// The labels of the menu items of the last frame.
fn item_labels(vcx: &mut VisualTestContext) -> Vec<String> {
    tree(vcx)
        .into_values()
        .filter(|n| {
            matches!(
                n.role(),
                Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio
            )
        })
        .filter_map(|n| n.label().map(str::to_owned))
        .collect()
}

/// Middlemarch on the shelf Book club, and the shelves Book club and favorites in the
/// library.
fn shelved() -> Fake {
    let mut middlemarch = detail(row(1, "Middlemarch", &["George Eliot"]));
    middlemarch.row.shelves = vec!["Book club".into()];
    let mut books = Fake::new(vec![
        middlemarch,
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    books.facets.total = 2;
    books.facets.shelves = vec![
        FacetValue {
            value: "Book club".into(),
            count: 1,
        },
        FacetValue {
            value: "favorites".into(),
            count: 0,
        },
    ];
    books
}

/// Middlemarch finished on 20\u{a0}Oct\u{a0}2026 with 4 stars, and Persuasion.
fn finished_and_rated() -> Fake {
    let mut middlemarch = detail(row(1, "Middlemarch", &["George Eliot"]));
    middlemarch.row.status = Some(ReadingStatus::Read);
    middlemarch.row.percent_read = Some(100.0);
    middlemarch.row.rating = Some(16);
    middlemarch.reads = vec![ReadRecord {
        number: 1,
        started: Some(at("2026-10-02")),
        finished: Some(at("2026-10-20")),
        outcome: ReadOutcome::Finished,
        rating: Some(16),
    }];
    let mut books = Fake::new(vec![
        middlemarch,
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    books.facets.total = 2;
    books.stats = Some(october_rated());
    books
}

fn rated_finished(id: u64, title: &str, day: u8) -> FinishedBook {
    FinishedBook {
        library: LibraryId("home".into()),
        row: row(id, title, &["George Eliot"]),
        finished: Day::new(2026, 10, day),
        rating: Some(16),
        pages: None,
    }
}

/// October 2026: Middlemarch and Persuasion finished.
fn october_rated() -> ReadingStats {
    let first = Day::new(2026, 10, 1);
    ReadingStats {
        range: StatsRange::Month,
        first,
        last: Day::new(2026, 10, 31),
        previous: Some(Day::new(2026, 9, 30)),
        next: Some(Day::new(2026, 11, 1)),
        today: Day::new(2026, 11, 22),
        elapsed_days: 31,
        seconds: 21 * 3600,
        undated_seconds: 0,
        bars: (0..31)
            .map(|i| StatsBar {
                first: first.plus(i),
                seconds: (i as u64 % 5) * 900,
            })
            .collect(),
        finished: vec![
            rated_finished(1, "Middlemarch", 20),
            rated_finished(2, "Persuasion", 3),
        ],
        finished_count: 2,
        finished_before: Some(0),
        pages: 880,
        paged_books: 1,
        words: 316_000,
        counted_books: 1,
        current_streak: 7,
        longest_streak: None,
        words_per_minute: Some(284),
        by_hour: (0..24).map(|h| h * 60).collect(),
        by_weekday: vec![1, 2, 3, 4, 5, 6, 7],
        total_seconds: 21 * 3600,
        average_seconds: Some(21 * 3600 / 22),
        busiest_hour: Some(23),
        busiest_weekday: Some(6),
        authors: TopLists::default(),
        genres: TopLists::default(),
        series: TopLists::default(),
        average_rating: Some(4.0),
        rated_books: 2,
        review_years: vec![],
    }
}

/// "More actions" of Middlemarch over the library, as the Menu key opens it, once its
/// detail is loaded.
fn menu_over_library(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.open_book_menu_over_library(BookId(1), cx)
    });
    settle(vcx);
    assert_eq!(
        view.read_with(vcx, |v, _| v.desk.menu),
        Some(Menu::More),
        "the menu of the book is open"
    );
}

/// `StatsBookMenu.dc.html`: the menu of a finished book of Stats shows the state of that
/// book: "Status: Read", its rating, its progress, and in the Status submenu, Reading says
/// that it starts a new read and keeps the finish.
#[test]
fn the_menu_of_a_finished_book_of_stats_shows_its_status_and_its_rating() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, finished_and_rated());
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    update(&view, vcx, |v, _, cx| {
        v.open_book_menu_over_stats(BookId(1), 0, cx)
    });
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Stats);
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), Some(Menu::More));
    let items = item_labels(vcx);
    for want in [
        "Status: Read",
        "Your rating: 4 of 5",
        "Set progress…, 100% read · on the Details tab",
    ] {
        assert!(
            items.iter().any(|i| i.starts_with(want)),
            "{want} in {items:?}"
        );
    }
    assert!(
        !items.iter().any(|i| i.contains("Not rated")),
        "the menu does not say Not rated: {items:?}"
    );
    update(&view, vcx, |v, _, cx| v.open_more_status(cx));
    settle(vcx);
    let reading = node(vcx, Role::MenuItemRadio, "Reading").expect("Reading in the submenu");
    assert_eq!(
        reading.description(),
        Some("Starts a new read. Your finish on 20\u{a0}Oct stays.")
    );
    let read = node(vcx, Role::MenuItemRadio, "Read").expect("Read in the submenu");
    assert_eq!(read.toggled(), Some(Toggled::True), "Read is checked");
}

/// `BookMenuShelf.dc.html`: each shelf of the shelf submenu has its check box, filled when
/// the book is on the shelf and empty when not. Before, only the shelves of the book had a
/// mark, a check without a box.
#[test]
fn each_shelf_of_the_shelf_submenu_has_its_check_box() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, shelved());
    menu_over_library(&view, vcx);
    update(&view, vcx, |v, _, cx| v.open_more_shelves(cx));
    settle(vcx);
    let on = bounds(vcx, "menu-check Book club");
    let off = bounds(vcx, "menu-check favorites");
    for b in [on, off] {
        assert_eq!((f(b.size.width), f(b.size.height)), (16., 16.), "{b:?}");
    }
    assert_eq!(f(on.right()), f(off.right()), "the boxes end at one edge");
}

/// `BookMenuRating.dc.html`: each choice of the rating submenu draws its five stars in a
/// box of one width, so that the words of the choices line up, and "Clear rating" starts
/// under them.
#[test]
fn the_stars_of_the_rating_choices_line_up_their_words() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, shelved());
    menu_over_library(&view, vcx);
    update(&view, vcx, |v, _, cx| v.open_more_rating(cx));
    settle(vcx);
    let leads = [
        bounds(vcx, "rating-stars 0"),
        bounds(vcx, "rating-stars 1"),
        bounds(vcx, "rating-stars 2"),
        bounds(vcx, "rating-stars 3"),
        bounds(vcx, "rating-stars 4"),
        bounds(vcx, "rating-clear-lead"),
    ];
    for lead in leads {
        assert_eq!(f(lead.left()), f(leads[0].left()), "{leads:?}");
        assert_eq!(f(lead.size.width), 72., "{leads:?}");
    }
}

/// The open submenu of the last frame: "Status", "Your rating", or "Shelves", from the
/// name of its menu ("Status of Book 2"). The window builds its tree
/// ([`open_a11y`]).
fn open_submenu(vcx: &mut VisualTestContext) -> Option<String> {
    tree(vcx).into_values().find_map(|n| {
        let label = n.label()?;
        ["Status", "Your rating", "Shelves"]
            .into_iter()
            .find(|name| n.role() == Role::Menu && label.starts_with(&format!("{name} of ")))
            .map(str::to_owned)
    })
}

/// The library of 8 books in a window of 1280 x 800 that builds its accessibility tree.
fn open_a11y(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(
        cx,
        Fake::new(numbered_books(8)),
        Appearance::default(),
        1280.,
        800.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// Moves the pointer to `at`, and lets `ms` pass.
fn move_and_wait(vcx: &mut VisualTestContext, at: Point<Pixels>, ms: u64) {
    vcx.simulate_mouse_move(at, None, Modifiers::none());
    settle(vcx);
    vcx.executor().advance_clock(Duration::from_millis(ms));
    settle(vcx);
}

/// `BookMenu.dc.html`: a rest of the pointer on
/// "Status" opens its submenu, without the focus. A slow move to the last status over "Add
/// to shelf" and "Your rating" keeps it open. A rest on "Your rating" opens the rating
/// submenu, and the submenu stays while the pointer is in the library.
#[test]
fn a_submenu_opens_on_a_rest_of_the_pointer_and_stays_on_the_way_to_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_a11y(&mut cx);
    let at = tile(vcx, 2).center();
    right_click(vcx, at);
    let status = bounds(vcx, "more-status");
    move_and_wait(vcx, status.center(), 50);
    assert_eq!(open_submenu(vcx), None, "no submenu before the rest");
    move_and_wait(vcx, status.center() + point(px(1.), px(0.)), 200);
    assert_eq!(open_submenu(vcx).as_deref(), Some("Status"));
    let submenu = bounds(vcx, "more-status-menu");
    // The safe triangle and the place of the pointer take the submenu as it is drawn.
    let kept = view.read_with(vcx, |v, _| v.more_submenu_bounds());
    assert_eq!(kept, Some(submenu));
    assert!(
        !focused(vcx).is_some_and(|(role, _)| role == Role::MenuItemRadio),
        "the focus stays in the menu: {:?}",
        focused(vcx)
    );

    // From the inner side of Status to the last status, in steps of 170 ms: each step is
    // longer than the rest.
    let right = f(submenu.left()) >= f(status.right()) - 1.;
    let start = point(
        if right {
            status.left() + status.size.width * 0.6
        } else {
            status.right() - status.size.width * 0.6
        },
        status.center().y,
    );
    let end = point(submenu.center().x, submenu.bottom() - px(12.));
    move_and_wait(vcx, start, 20);
    let mut crossed = Vec::new();
    for step in 1..=12 {
        let k = step as f32 / 12.;
        let p = point(
            start.x + (end.x - start.x) * k,
            start.y + (end.y - start.y) * k,
        );
        for name in ["more-shelves", "more-rating"] {
            if bounds(vcx, name).contains(&p) && !crossed.contains(&name) {
                crossed.push(name);
            }
        }
        move_and_wait(vcx, p, 170);
    }
    assert_eq!(
        crossed,
        ["more-shelves", "more-rating"],
        "the path crosses both"
    );
    assert_eq!(open_submenu(vcx).as_deref(), Some("Status"), "Status stays");

    // A rest on Your rating: its submenu opens in place of the statuses.
    let rating = bounds(vcx, "more-rating");
    move_and_wait(vcx, rating.center(), 400);
    assert_eq!(open_submenu(vcx).as_deref(), Some("Your rating"));

    // Into the library: the submenu stays.
    move_and_wait(vcx, point(px(20.), px(780.)), 400);
    assert_eq!(open_submenu(vcx).as_deref(), Some("Your rating"));
}

/// A press on "Add to shelf" opens its submenu at once, and a second press keeps it open.
#[test]
fn a_press_on_the_item_of_the_open_submenu_keeps_it_open() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_a11y(&mut cx);
    let at = tile(vcx, 2).center();
    right_click(vcx, at);
    let add = bounds(vcx, "more-shelves");
    vcx.simulate_click(add.center(), Modifiers::none());
    settle(vcx);
    assert_eq!(open_submenu(vcx).as_deref(), Some("Shelves"));
    vcx.simulate_click(add.center(), Modifiers::none());
    settle(vcx);
    assert_eq!(open_submenu(vcx).as_deref(), Some("Shelves"));
}

/// A click outside the menu while its rating submenu is open: the menu of the next book
/// opens without a submenu, with the focus on "Open", and Return opens that book.
#[test]
fn the_menu_of_the_next_book_opens_without_the_submenu_of_the_menu_before() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_a11y(&mut cx);
    let at = tile(vcx, 2).center();
    right_click(vcx, at);
    let rating = bounds(vcx, "more-rating");
    vcx.simulate_click(rating.center(), Modifiers::none());
    settle(vcx);
    assert_eq!(open_submenu(vcx).as_deref(), Some("Your rating"));
    vcx.simulate_click(point(px(20.), px(780.)), Modifiers::none());
    settle(vcx);
    assert_eq!(menu_of(&view, vcx), None);

    let next = tile(vcx, 1).center();
    right_click(vcx, next);
    settle(vcx);
    assert!(menu_of(&view, vcx).is_some());
    assert_eq!(open_submenu(vcx), None);
    let item = focused(vcx);
    assert!(
        item.as_ref()
            .is_some_and(|(r, n)| *r == Role::MenuItem && n.starts_with("Open")),
        "{item:?}"
    );
    press(vcx, "enter");
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.screen, Screen::Book);
        assert_eq!(v.state.book.selected, Some(BookId(1)));
    });
}

/// The menu of a right click on a book that the next list leaves out (a shelf that the user
/// ticked, a filter of the library): the menu stays, and ⌘E edits its book as its item does.
#[test]
fn the_menu_of_a_right_click_stays_when_the_list_leaves_its_book_out() {
    let mut cx = TestAppContext::single();
    let mut books = two_books_on_shelves();
    books.rows.retain(|row| row.id != BookId(2));
    let (view, vcx) = open_with(&mut cx, books);
    update(&view, vcx, |v, _, cx| {
        v.open_book_menu(BookId(2), MenuSpot::Pointer(400, 300), cx)
    });
    settle(vcx);
    let shelves = bounds(vcx, "more-shelves");
    vcx.simulate_click(shelves.center(), Modifiers::none());
    settle(vcx);
    assert_eq!(open_submenu(vcx).as_deref(), Some("Shelves"));
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    settle(vcx);
    assert_eq!(open_submenu(vcx).as_deref(), Some("Shelves"));
    press(vcx, &shortcut("cmd-e"));
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert!(v.edit_open(), "the sheet opens");
        assert_eq!(v.state.book.selected, Some(BookId(2)));
    });
}

/// Middlemarch and Persuasion, which the reader can open, with both in Books finished.
fn two_readable_books() -> Fake {
    let chapter = chapter(PROSE, 4, vec![]);
    let mut books = two_books_on_shelves();
    books.reader = Some((reader_book("Persuasion", &chapter, 3), chapter));
    books.stats = Some(october_two_finished());
    books
}

/// ⌥⌘R opened `book` in private reading, and no menu waits under the reader.
fn assert_reads_privately(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    book: BookId,
    from: &str,
) {
    view.read_with(vcx, |v, _| {
        assert!(v.reader.is_some(), "{from}: the reader opens");
        assert_eq!(v.state.book.selected, Some(book), "{from}");
        assert_eq!(v.desk.menu, None, "{from}");
    });
    assert!(read_reader(view, vcx, |r| r.model.doc.private), "{from}");
}

/// ⌥⌘R reads the one book that a ⌘-click selected, without a menu and in its menu of the
/// Menu key, which shows the key.
#[test]
fn the_key_of_read_privately_reads_the_one_selected_book() {
    for menu in [false, true] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_with(&mut cx, two_readable_books());
        let at = tile(vcx, 2).center();
        vcx.simulate_click(at, Modifiers::secondary_key());
        settle(vcx);
        if menu {
            press(vcx, "shift-f10");
            settle(vcx);
            assert_eq!(menu_of(&view, vcx), Some(Menu::More));
        }
        press(vcx, &shortcut("alt-cmd-r"));
        settle(vcx);
        let from = if menu { "the menu" } else { "the selection" };
        assert_reads_privately(&view, vcx, BookId(2), from);
    }
}

/// ⌥⌘R in the menu of a book acts on that book: over the library without a selected book,
/// over Stats, and in the menu of a right click.
#[test]
fn the_key_of_read_privately_reads_the_book_of_the_open_menu() {
    type Opens = fn(&Entity<LibraryWindow>, &mut VisualTestContext);
    let menus: [(&str, Opens); 3] = [
        ("the library", |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.open_book_menu_over_library(BookId(2), cx)
            })
        }),
        ("Stats", |view, vcx| {
            update(view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
            settle(vcx);
            update(view, vcx, |v, _, cx| {
                v.open_book_menu_over_stats(BookId(2), 1, cx)
            });
        }),
        ("a right click", |_, vcx| {
            let at = tile(vcx, 2).center();
            right_click(vcx, at);
        }),
    ];
    for (from, opens) in menus {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_with(&mut cx, two_readable_books());
        opens(&view, vcx);
        settle(vcx);
        assert!(menu_of(&view, vcx).is_some(), "{from}");
        press(vcx, &shortcut("alt-cmd-r"));
        settle(vcx);
        assert_reads_privately(&view, vcx, BookId(2), from);
    }
}

/// ⌥⌘R on a selected book that is not available offline names the book, as a click does.
#[test]
fn the_key_of_read_privately_names_a_book_that_is_not_available_offline() {
    let mut cx = TestAppContext::single();
    let mut books = two_readable_books();
    books.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Unreachable,
        level: Some(Level::Admin),
        ..Connection::this_mac("Sid's iMac")
    };
    let (view, vcx) = open_with(&mut cx, books);
    let at = tile(vcx, 2).center();
    vcx.simulate_click(at, Modifiers::secondary_key());
    settle(vcx);
    view.read_with(vcx, |v, _| assert!(v.selection().contains(BookId(2))));
    press(vcx, &shortcut("alt-cmd-r"));
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert!(v.reader.is_none());
        assert_eq!(v.state.book.selected, None);
        assert_eq!(
            v.state.notices.message.as_deref(),
            Some("Persuasion is not available offline. It opens when its library is back.")
        );
    });
}
