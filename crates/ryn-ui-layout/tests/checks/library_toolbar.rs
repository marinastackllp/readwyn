//! The toolbar of the library and its row of controls: the line after an add beside the
//! controls (`LibraryAdded.dc.html`), a click on a control over the open Filter panel
//! (`docs/ui/components.md`, "The panels of the toolbar"), and the arrow of "Add books"
//! with its menu (`LibraryAddMenu.dc.html`).

use crate::common;

use common::*;
use gpui::TestAppContext;
use ryn_api::*;
use ryn_ui::window::Menu;
use ryn_view::state::{Layout, Screen};

/// After an add, Filter, Sort, and the view buttons stay, and the line "Sorted by date
/// added, newest first" stands 10 px left of Filter, on its line (owner, 2026-12-02).
#[test]
fn after_an_add_the_line_stands_beside_the_controls_that_stay() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, two_books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state
            .show_added(vec![BookId(2)], "Added 1 book to Home library.".into());
        v.refresh(cx);
    });
    assert!(view.read_with(vcx, |v, _| v.state.just_added().is_some()));
    let line = bounds(vcx, "added-line");
    let filter = bounds(vcx, "filter-button");
    let sort = bounds(vcx, "sort-button");
    let grid = bounds(vcx, "layout-grid");
    assert_eq!(f(filter.left() - line.right()), 10., "{line:?} {filter:?}");
    assert_eq!(f(sort.left() - filter.right()), 10., "{filter:?} {sort:?}");
    assert!(grid.left() > sort.right(), "{sort:?} {grid:?}");
    // The line is centred on the row of the buttons.
    assert!(
        (f(line.center().y) - f(filter.center().y)).abs() <= 0.5,
        "{line:?} beside {filter:?}"
    );
}

/// With the Filter panel open, one click on Sort closes the panel and opens the Sort menu
/// (owner, 2026-12-02).
#[test]
fn a_click_on_sort_over_the_filter_panel_opens_the_sort_menu() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, two_books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    assert!(vcx.debug_bounds("filter-menu").is_some());
    click_on(vcx, "sort-button");
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), Some(Menu::Sort));
}

/// With the Filter panel open, one click on List closes the panel and shows the list.
#[test]
fn a_click_on_a_view_over_the_filter_panel_closes_it_and_changes_the_view() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, two_books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    click_on(vcx, "layout-list");
    let (menu, layout) = view.read_with(vcx, |v, _| (v.desk.menu, v.state.library.layout));
    assert_eq!(menu, None);
    assert_eq!(layout, Layout::List);
}

/// A click on Filter while its panel is open only closes the panel, and a click on the
/// books under the panel's backdrop does nothing else.
#[test]
fn a_click_on_filter_over_its_open_panel_closes_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, two_books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    click_on(vcx, "filter-button");
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), None);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    click_on(vcx, "tile 1");
    let (menu, screen) = view.read_with(vcx, |v, _| (v.desk.menu, v.state.screen));
    assert_eq!(menu, None);
    assert_eq!(screen, Screen::Library, "the book did not open");
}

/// "Add books" has a small arrow, 1 px to its right, as high as the button and square
/// (`.split`, `.btn-ic`). The arrow opens a menu under it, at its right edge, with
/// "Choose files…" and "Import from calibre…" (owner, 2026-12-02).
#[test]
fn the_arrow_of_add_books_opens_the_menu_of_the_ways_to_add_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, two_books(), Appearance::default(), 1280., 800.);
    let add = bounds(vcx, "add-books");
    let arrow = bounds(vcx, "add-books-more");
    assert_eq!(f(arrow.left() - add.right()), 1., "{add:?} {arrow:?}");
    assert_eq!((f(arrow.size.width), f(arrow.size.height)), (32., 32.));
    assert_eq!(f(arrow.top()), f(add.top()));
    click_on(vcx, "add-books-more");
    assert_eq!(
        view.read_with(vcx, |v, _| v.desk.menu),
        Some(Menu::AddBooks)
    );
    let menu = bounds(vcx, "add-books-menu");
    assert_eq!(f(menu.top()), f(arrow.top()) + 38., "{menu:?}");
    assert_eq!(f(menu.right()), f(arrow.right()), "{menu:?}");
    // 220 px, or the width of its widest item: the text of these tests is wider than Geist.
    assert!(f(menu.size.width) >= 220., "{menu:?}");
    let files = bounds(vcx, "add-choose-files");
    let import = bounds(vcx, "add-import-calibre");
    assert!(files.bottom() <= import.top(), "{files:?} above {import:?}");
    assert!(vcx.debug_bounds("import-sheet").is_none());
    click_on(vcx, "add-import-calibre");
    assert!(
        vcx.debug_bounds("import-sheet").is_some(),
        "the sheet Import from calibre opens"
    );
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), None);
}
