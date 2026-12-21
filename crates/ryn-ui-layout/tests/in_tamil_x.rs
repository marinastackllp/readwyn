//! The selection bar and the toolbar of the library in Tamil: the faults X1 to X3 of the
//! fourth review (`docs/ui/text.md`, "The check of the screens in each language"). A Tamil
//! text is longer than English: each screen changes its layout, not the text. The language
//! of a process is set once, before its first text, so these tests have a binary of their
//! own. Each test sets Tamil at its start: the call is a no-op after the first.
//!
//! The text of these tests is 0.6 em a letter, and each letter and vowel sign of Tamil
//! counts: a Tamil text is wider here than with a real face.

mod common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext, px};
use ryn_api::*;
use ryn_text::text;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;

fn in_tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
    assert_eq!(
        text!("stats-screen-stats"),
        "புள்ளிவிவரங்கள்",
        "the process is in Tamil"
    );
}

/// The width of `text` at `size` px in the text system of the tests.
fn width_of(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

/// A library of `books` books, `width` px wide, with two of them selected: the selection
/// bar shows.
fn selected(
    cx: &mut TestAppContext,
    books: u64,
    width: f32,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_tamil();
    let (view, vcx) = open(
        cx,
        Fake::new(numbered_books(books)),
        Appearance::default(),
        width,
        800.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(2));
        v.state.selection.toggle(BookId(3));
        cx.notify();
    });
    settle(vcx);
    (view, vcx)
}

/// X1: the bar wraps to two rows, and each of its menus opens 8 px over the top of the
/// whole bar (`.selbar .menu{bottom:calc(100% + 8px)}`, `EpubMergeBar.dc.html`): a menu
/// never covers the first row of the bar.
#[test]
fn the_menus_of_a_bar_on_two_rows_open_over_the_whole_bar() {
    for (menu, selector) in [
        (Menu::SelectionMore, "selection-more-menu"),
        (Menu::SelectionShelves, "selection-shelves-menu"),
        (Menu::SelectionStatus, "selection-status-menu"),
    ] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = selected(&mut cx, 4, 1280.);
        let bar = bounds(vcx, "selection-bar");
        assert!(f(bar.size.height) > 60., "the bar has two rows: {bar:?}");
        update(&view, vcx, |v, _, cx| v.toggle_menu(menu, cx));
        settle(vcx);
        let open = bounds(vcx, selector);
        assert!(
            (f(open.bottom()) - (f(bar.top()) - 8.)).abs() < 0.5,
            "{selector} {open:?} ends 8 px over the bar {bar:?}"
        );
    }
}

/// X2: at the end of the books, the last row ends 8 px over the selection bar, also when
/// the bar takes two rows.
#[test]
fn the_last_books_scroll_clear_of_a_bar_on_two_rows() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = selected(&mut cx, 40, 1280.);
    let bar = bounds(vcx, "selection-bar");
    assert!(f(bar.size.height) > 60., "the bar has two rows: {bar:?}");
    // Past the last line: the list scrolls back to its end.
    update(&view, vcx, |v, _, cx| {
        v.scroll_books_to(gpui::ListOffset {
            item_ix: 40,
            offset_in_item: px(0.),
        });
        cx.notify();
    });
    settle(vcx);
    let last = tile(vcx, 40);
    assert!(
        f(last.bottom()) <= f(bar.top()) - 8. + 0.5,
        "the last book {last:?} ends 8 px over the bar {bar:?}"
    );
}

/// X3: in a narrow window, the search field of the library holds its whole placeholder
/// (`library-narrow`, 960 px). "Add books" drops its label to its icon first, and keeps its
/// name for a screen reader. The test window draws no window controls
/// (`window_controls_drawn`), and its letters are narrower than Noto Sans Tamil in
/// "Add books": 860 px here leave the room that 960 px leave in the VM.
#[test]
fn the_search_field_of_a_narrow_window_holds_its_placeholder() {
    let mut cx = TestAppContext::single();
    in_tamil();
    let (_view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(4)),
        Appearance::default(),
        860.,
        640.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let field = bounds(vcx, "library-search");
    // The padding, the icon and its gap, the gap and the width of ⌘K, and the edges
    // (`ui::field`, `ui::kbd`).
    let kbd = width_of(&ryn_ui::keys::label("⌘K"), 11.) + 2. * 5. + 2.;
    let least =
        width_of(text!("window-search-placeholder"), 13.5) + 10. + 14. + 8. + 8. + kbd + 8. + 2.;
    assert!(
        f(field.size.width) >= least - 0.5,
        "{field:?} holds its placeholder: {least} px"
    );
    let nodes = tree(vcx);
    assert!(
        names_of(&nodes, Role::Button).contains(&text!("library-add-books").to_owned()),
        "{:?}",
        names_of(&nodes, Role::Button)
    );
}
