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

pub fn right_click(vcx: &mut VisualTestContext, at: Point<Pixels>) {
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
    assert!(f(menu.size.width) >= 260., "{menu:?}");
    assert_at_pointer(menu, at, 1280., 800.);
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
        for book in [5, 6, 8] {
            let Some(shown) = vcx.debug_bounds(Box::leak(format!("tile {book}").into_boxed_str()))
            else {
                continue;
            };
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
    let other = tile(vcx, 5).center();
    right_click(vcx, other);
    assert_eq!(menu_of(&view, vcx), None);
    view.read_with(vcx, |v, _| assert_eq!(v.selection().len(), 2));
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

    right_click(vcx, at);
    let menu = bounds(vcx, "library-book-menu");
    let outside = point(menu.right() + px(200.), menu.top() + px(20.));
    vcx.simulate_click(outside, Modifiers::none());
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.desk.menu, None);
        assert_eq!(v.state.screen, Screen::Library);
    });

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
    for _ in 0..4 {
        settle(vcx);
        if focused(vcx).is_some_and(|(role, _)| role == Role::MenuItem) {
            break;
        }
    }
    assert_eq!(menu_of(&view, vcx), Some(Menu::More));
    let menu = bounds(vcx, "more-menu");
    let first = tile(vcx, 1);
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
        finished_libraries: Vec::new(),
    }
}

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
        other_program: false,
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
        min_words: 0,
    }
}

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
    // The menu asks for the audiobook state when it opens: apply the state of the test after that
    // reply.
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

#[test]
fn escape_in_the_menu_of_a_book_gives_the_focus_back_to_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    assert!(tab_to(vcx, "Middlemarch", 60));
    press(vcx, "shift-f10");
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

fn focus_on(vcx: &mut VisualTestContext, start: &str) -> bool {
    focused(vcx).is_some_and(|(r, n)| r == Role::Button && n.starts_with(start))
}

fn open_menu_of_button(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, book: &str) {
    assert!(
        press_to(vcx, "tab", 80, Role::Button, book),
        "Tab reaches {book}: {:?}",
        focused(vcx)
    );
    open_menu_of_focus(view, vcx);
}

fn open_menu_of_second_tile(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    first: &str,
) {
    assert!(press_to(vcx, "tab", 80, Role::Button, first));
    press(vcx, "right");
    settle(vcx);
    open_menu_of_focus(view, vcx);
}

fn open_menu_of_focus(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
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
        unreadable: false,
        last_synced: None,
        developer_key: Default::default(),
    }
}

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
        finished_libraries: Vec::new(),
    }
}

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

fn finished_books(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<String> {
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Stats);
    let mut books: Vec<String> = names_of_role(vcx, Role::Button)
        .into_iter()
        .filter(|n| n.contains(", finished"))
        .map(|n| n.split(',').next().unwrap_or_default().to_owned())
        .collect();
    books.sort();
    books
}

#[test]
fn a_book_that_is_removed_over_stats_leaves_books_finished_at_once_and_undo_brings_it_back() {
    let mut cx = TestAppContext::single();
    let books = reading_on_goodreads();
    let next = books.next_stats.clone();
    let mut middlemarch = finished_in("home", 1, "Middlemarch", 9);
    middlemarch.pages = Some(880);
    let others = [
        finished_in("home", 2, "Persuasion", 3),
        finished_in("kids", 1, "Heidi", 2),
    ];
    let stats = october_with([vec![middlemarch], others.to_vec()].concat());
    let (view, vcx) = open_stats(&mut cx, books, stats);
    let remove = |vcx: &mut VisualTestContext| {
        open_menu_of_button(&view, vcx, "Middlemarch, finished");
        choose(vcx, "Remove from library");
        assert!(press_to(vcx, "tab", 6, Role::Button, "Remove book"));
        press(vcx, "enter");
        settle(vcx);
    };
    let figures = |vcx: &mut VisualTestContext| {
        let stats = view.read_with(vcx, |v, _| v.state.stats_without_removed());
        let figures = ryn_view::stats::figures(&stats.expect("the figures"));
        [figures[0].value.clone(), figures[1].value.clone()]
    };
    let all = ["Heidi", "Middlemarch", "Persuasion"];
    assert_eq!(finished_books(&view, vcx), all);
    assert_eq!(figures(vcx), ["3", "880"]);
    remove(vcx);
    assert_eq!(finished_books(&view, vcx), ["Heidi", "Persuasion"]);
    assert_eq!(figures(vcx), ["2", "0"]);
    assert!(
        focus_on(vcx, "Persuasion, finished"),
        "the tile at its place takes the focus: {:?}",
        focused(vcx)
    );
    click_on(vcx, "held-toast-undo 0");
    assert_eq!(finished_books(&view, vcx), all);
    assert_eq!(figures(vcx), ["3", "880"]);
    remove(vcx);
    let mut counted = october_with(others.to_vec());
    counted.seconds = 3600;
    *next.lock().unwrap() = Some(counted);
    click_on(vcx, "held-toast-dismiss 0");
    assert_eq!(finished_books(&view, vcx), ["Heidi", "Persuasion"]);
    let seconds = view.read_with(vcx, |v, _| v.state.stats.stats.clone().map(|s| s.seconds));
    assert_eq!(seconds, Some(3600), "Stats counts again after the removal");
}

#[test]
fn the_removal_of_the_only_finished_book_gives_the_focus_to_the_period() {
    let mut cx = TestAppContext::single();
    let stats = october_with(vec![finished_in("home", 1, "Middlemarch", 9)]);
    let (view, vcx) = open_stats(&mut cx, reading_on_goodreads(), stats);
    open_menu_of_button(&view, vcx, "Middlemarch, finished");
    choose(vcx, "Remove from library");
    assert!(press_to(vcx, "tab", 6, Role::Button, "Remove book"));
    press(vcx, "enter");
    settle(vcx);
    assert!(finished_books(&view, vcx).is_empty());
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Tab));
}

#[test]
fn down_reaches_the_send_progress_item_that_is_off_and_says_its_reason() {
    let mut cx = TestAppContext::single();
    let mut books = reading_on_goodreads();
    books.details.lock().unwrap()[0].service_progress[0].currently_reading = false;
    books.services = vec![goodreads()];
    let (view, vcx) = open_with(&mut cx, books);
    update(&view, vcx, |v, _, cx| {
        v.state.sync.services = vec![goodreads()];
        cx.notify();
    });
    open_menu_of_button(&view, vcx, "Middlemarch");
    choose(vcx, "Send progress to Goodreads");
    let item = focused_node(vcx).expect("the item keeps the focus after Return");
    assert_eq!(
        item.label(),
        Some("Send progress to Goodreads, Sync the status with Goodreads first")
    );
    assert!(item.is_disabled());
    let nodes = tree(vcx);
    let loose: Vec<String> = with_role(&nodes, Role::Label)
        .into_iter()
        .map(|(_, words)| words)
        .filter(|words| words.contains("Goodreads"))
        .collect();
    assert_eq!(loose, Vec::<String>::new());
    assert_eq!(menu_of(&view, vcx), Some(Menu::More));
}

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

#[test]
fn the_menu_of_a_tile_opens_only_there_if_another_tile_has_the_same_book_id() {
    // Two open menus make the window draw without an end.
    ryn_test_rules::cpu::within(Duration::from_secs(60), "the menu of a tile", || {
        for library in ["work", "home"] {
            opens_one_menu_beside_a_tile_of(library);
        }
    });
}

fn opens_one_menu_beside_a_tile_of(library_of_the_first: &str) {
    let mut cx = TestAppContext::single();
    let mut books = reading_on_goodreads();
    books.libraries.push(library("work", "Work"));
    let stats = october_with(vec![
        finished_in(library_of_the_first, 1, "Adam Bede", 12),
        finished_in("home", 1, "Middlemarch", 9),
    ]);
    let (view, vcx) = open_stats(&mut cx, books, stats);
    open_menu_of_second_tile(&view, vcx, "Adam Bede, finished");
    let tile = bounds(vcx, "stats-tile 1");
    let menu = bounds(vcx, "more-menu");
    assert!(
        (f(menu.left()) - f(tile.right()) - 8.).abs() <= 1.,
        "{menu:?} at {tile:?}"
    );
    let remove = bounds(vcx, "remove-item").center();
    vcx.simulate_click(remove, Modifiers::none());
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.state.book.confirm_remove),
        "a click on an item of the menu does its action, with the first tile of {library_of_the_first}"
    );
}

#[test]
fn the_menu_over_stats_stays_at_its_book_when_a_new_count_moves_the_tiles() {
    let mut cx = TestAppContext::single();
    let books = reading_on_goodreads();
    let next = books.next_stats.clone();
    let (view, vcx) = open_stats(&mut cx, books, october_home());
    open_menu_of_second_tile(&view, vcx, "Middlemarch, finished");
    *next.lock().unwrap() = Some(october_with(vec![
        finished_in("home", 3, "Emma", 12),
        finished_in("home", 1, "Middlemarch", 9),
        finished_in("home", 2, "Persuasion", 3),
    ]));
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    let tile = bounds(vcx, "stats-tile 2");
    let menu = bounds(vcx, "more-menu");
    assert!(
        (f(menu.left()) - f(tile.right()) - 8.).abs() <= 1.,
        "{menu:?} at {tile:?}"
    );
}

fn node(vcx: &mut VisualTestContext, role: Role, label: &str) -> Option<Node> {
    tree(vcx)
        .into_values()
        .find(|n| n.role() == role && n.label() == Some(label))
}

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
        finished_libraries: Vec::new(),
    }
}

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

fn open_submenu(vcx: &mut VisualTestContext) -> Option<String> {
    tree(vcx).into_values().find_map(|n| {
        let label = n.label()?;
        ["Status", "Your rating", "Shelves"]
            .into_iter()
            .find(|name| n.role() == Role::Menu && label.starts_with(&format!("{name} of ")))
            .map(str::to_owned)
    })
}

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

fn move_and_wait(vcx: &mut VisualTestContext, at: Point<Pixels>, ms: u64) {
    vcx.simulate_mouse_move(at, None, Modifiers::none());
    settle(vcx);
    vcx.executor().advance_clock(Duration::from_millis(ms));
    settle(vcx);
}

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
    let kept = view.read_with(vcx, |v, _| v.more_submenu_bounds());
    assert_eq!(kept, Some(submenu));
    assert!(
        !focused(vcx).is_some_and(|(role, _)| role == Role::MenuItemRadio),
        "the focus stays in the menu: {:?}",
        focused(vcx)
    );

    // Each step is longer than the rest that opens a submenu.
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

    let rating = bounds(vcx, "more-rating");
    move_and_wait(vcx, rating.center(), 400);
    assert_eq!(open_submenu(vcx).as_deref(), Some("Your rating"));

    move_and_wait(vcx, point(px(20.), px(780.)), 400);
    assert_eq!(open_submenu(vcx).as_deref(), Some("Your rating"));
}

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

fn two_readable_books() -> Fake {
    let chapter = chapter(PROSE, 4, vec![]);
    let mut books = two_books_on_shelves();
    books.reader = Some((reader_book("Persuasion", &chapter, 3), chapter));
    books.stats = Some(october_two_finished());
    books
}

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

fn as_guest(mut books: Fake) -> Fake {
    books.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        level: Some(Level::Guest),
        ..Connection::this_mac("Sid's iMac")
    };
    books
}

#[test]
fn the_menu_key_of_a_guest_opens_no_more_actions() {
    for layout in [Layout::Grid, Layout::List] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_with(&mut cx, as_guest(two_readable_books()));
        update(&view, vcx, |v, _, cx| v.set_layout(layout, cx));
        assert!(tab_to(vcx, "Middlemarch", 60), "{layout:?}: Tab reaches it");
        press(vcx, "shift-f10");
        settle(vcx);
        let items = item_labels(vcx);
        assert!(items.is_empty(), "{layout:?}: {items:?}");
        assert_eq!(menu_of(&view, vcx), None, "{layout:?}");
    }
}

#[test]
fn the_menu_key_of_a_guest_leaves_no_unseen_menu_on_the_page_or_the_search() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, as_guest(two_readable_books()));
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    vcx.simulate_input("Middle");
    settle(vcx);
    press(vcx, "shift-f10");
    settle(vcx);
    assert_eq!(menu_of(&view, vcx), None, "the search");

    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, as_guest(two_readable_books()));
    tab_into_middlemarch(vcx);
    view.read_with(vcx, |v, _| assert_eq!(v.state.screen, Screen::Book));
    press(vcx, "shift-f10");
    settle(vcx);
    assert_eq!(menu_of(&view, vcx), None, "the page");
}

fn unreachable(mut books: Fake) -> Fake {
    books.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Unreachable,
        level: Some(Level::Admin),
        ..Connection::this_mac("Sid's iMac")
    };
    books
}

#[test]
fn the_narrow_sidebar_says_why_sync_is_off_while_the_other_device_is_away() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = open(
        &mut cx,
        unreachable(two_readable_books()),
        Appearance::default(),
        760.,
        700.,
    );
    let sync = bounds(vcx, "rail-sync").center();
    vcx.simulate_mouse_move(sync, None, Modifiers::none());
    vcx.executor().advance_clock(Duration::from_secs(1));
    settle(vcx);
    assert!(drawn(vcx, "tooltip Sync needs Sid's iMac".into()));
}

#[test]
fn the_menu_key_names_a_book_that_is_not_available_offline() {
    for screen in [Screen::Library, Screen::Stats] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_with(&mut cx, unreachable(two_readable_books()));
        update(&view, vcx, |v, _, cx| v.go(screen, cx));
        settle(vcx);
        assert!(
            move_to(vcx, "tab", 80, |role, n| role == Role::Button
                && n.starts_with("Middlemarch")),
            "{screen:?}: Tab reaches Middlemarch: {:?}",
            focused(vcx)
        );
        press(vcx, "shift-f10");
        settle(vcx);
        view.read_with(vcx, |v, _| {
            assert_eq!(v.desk.menu, None, "{screen:?}");
            assert_eq!(
                v.state.notices.message.as_deref(),
                Some("Middlemarch is not available offline. It opens when its library is back."),
                "{screen:?}"
            );
        });
    }
}

#[test]
fn a_book_menu_without_its_details_closes() {
    for (key, removed) in [(true, false), (false, false), (true, true), (false, true)] {
        let mut cx = TestAppContext::single();
        let books = two_readable_books();
        let (fails, details) = (books.book_fails.clone(), books.details.clone());
        let (view, vcx) = open_with(&mut cx, books);
        if removed {
            details.lock().unwrap().clear();
        } else {
            *fails.lock().unwrap() = true;
        }
        if key {
            assert!(tab_to(vcx, "Middlemarch", 60), "Tab reaches the book");
            press(vcx, "shift-f10");
        } else {
            let at = tile(vcx, 2).center();
            right_click(vcx, at);
        }
        settle(vcx);
        view.read_with(vcx, |v, _| {
            assert_eq!(
                v.state.notices.message.as_deref(),
                (!removed).then_some("The other computer is offline."),
                "key {key}, removed {removed}"
            );
            assert_eq!(v.desk.menu, None, "key {key}, removed {removed}");
        });
    }
}

fn edited_book(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<BookId> {
    settle(vcx);
    settle(vcx);
    view.read_with(vcx, |v, _| {
        v.edit_open().then_some(v.state.book.selected).flatten()
    })
}

#[test]
fn the_key_of_edit_details_edits_the_one_selected_book() {
    for right in [false, true] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_with(&mut cx, Fake::new(numbered_books(8)));
        let at = tile(vcx, 2).center();
        if right {
            assert!(tab_to(vcx, "Book 1", 60), "Tab reaches the books");
            right_click(vcx, at);
            press(vcx, "escape");
            settle(vcx);
            assert!(tab_to(vcx, "Book 2", 60), "the books: {:?}", focused(vcx));
        } else {
            vcx.simulate_click(at, Modifiers::secondary_key());
            settle(vcx);
        }
        press(vcx, "right");
        view.read_with(vcx, |v, _| {
            assert_eq!(v.desk.cursor_shown, Some(BookId(3)), "right click {right}");
            assert!(v.selection().contains(BookId(2)), "right click {right}");
        });
        press(vcx, &shortcut("cmd-e"));
        assert_eq!(
            edited_book(&view, vcx),
            Some(BookId(2)),
            "right click {right}"
        );
    }
}

#[test]
fn the_key_of_edit_details_edits_the_book_of_the_open_menu() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(numbered_books(8)));
    let at = tile(vcx, 2).center();
    vcx.simulate_click(at, Modifiers::secondary_key());
    settle(vcx);
    press(vcx, "right");
    press(vcx, "shift-f10");
    settle(vcx);
    assert_eq!(menu_of(&view, vcx), Some(Menu::More));
    press(vcx, &shortcut("cmd-e"));
    assert_eq!(edited_book(&view, vcx), Some(BookId(3)));
}
