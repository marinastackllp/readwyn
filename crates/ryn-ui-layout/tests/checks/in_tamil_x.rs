use crate::common::*;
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

fn width_of(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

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

#[test]
fn the_menus_of_a_bar_on_two_rows_open_over_the_whole_bar() {
    ryn_test_rules::own_process!();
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

#[test]
fn the_last_books_scroll_clear_of_a_bar_on_two_rows() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = selected(&mut cx, 40, 1280.);
    let bar = bounds(vcx, "selection-bar");
    assert!(f(bar.size.height) > 60., "the bar has two rows: {bar:?}");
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

/// 860 px here leave the room of 960 px in the VM: this window draws no window controls, and its
/// letters in "Add books" are narrower than Noto Sans Tamil. On Windows, it draws the controls.
#[test]
fn the_search_field_of_a_narrow_window_holds_its_placeholder() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    in_tamil();
    let (_view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(4)),
        Appearance::default(),
        if cfg!(windows) { 960. } else { 860. },
        640.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let field = bounds(vcx, "library-search");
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

#[test]
fn the_toolbar_of_a_narrow_window_settles_on_one_form() {
    ryn_test_rules::own_process!();
    in_tamil();
    let mut faults = Vec::new();
    for width in (560..=1000).step_by(20) {
        let mut cx = TestAppContext::single();
        cx.update(ryn_ui::chrome::simulate);
        let (_view, vcx) = open(
            &mut cx,
            Fake::new(numbered_books(1)),
            Appearance::default(),
            width as f32,
            400.,
        );
        let mut forms = Vec::new();
        for _ in 0..7 {
            settle(vcx);
            forms.push((
                f(bounds(vcx, "library-search").size.width),
                f(bounds(vcx, "add-books").size.width),
            ));
        }
        let last = &forms[4..];
        if last.iter().any(|form| *form != last[0]) {
            faults.push(format!("{width}: the forms {last:?}"));
        }
        let close = bounds(vcx, "window-close");
        if f(close.right()) > width as f32 {
            faults.push(format!("{width}: {close:?} is outside the window"));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
