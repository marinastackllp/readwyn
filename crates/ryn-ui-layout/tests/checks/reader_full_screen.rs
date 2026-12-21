//! Full screen of the reader (`docs/reading/reader.md`, "Full screen",
//! `ReaderFullScreen.dc.html`): the bars hide, the pages grow, a bar comes back at its edge
//! of the screen, and Escape or the close of the book gives the window back.

use crate::common;

use common::*;
use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, point, px};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::reader::full_screen::{GROUND_BOTTOM, GROUND_TOP, HIDE_AFTER, POINTER_REST};
use ryn_view::reader::geometry::{FOOTER_HEIGHT, TOOLBAR_HEIGHT};

const WIDTH: f32 = 1280.;
const HEIGHT: f32 = 800.;

fn open_book(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    open_reader(cx, middlemarch(), book, chapter, WIDTH, HEIGHT)
}

fn window_full(vcx: &mut VisualTestContext) -> bool {
    vcx.update(|window, _| window.is_fullscreen())
}

/// True if `b` lies in the window, between its top and its bottom.
fn in_window(b: Bounds<Pixels>) -> bool {
    f(b.top()) >= 0. && f(b.bottom()) <= HEIGHT
}

fn move_to(vcx: &mut VisualTestContext, y: f32) {
    vcx.simulate_mouse_move(point(px(WIDTH / 2.), px(y)), None, Modifiers::none());
    settle(vcx);
}

fn enter(vcx: &mut VisualTestContext) {
    click_on(vcx, "reader-full-screen");
    settle(vcx);
    assert!(window_full(vcx), "the window is full screen");
}

#[test]
fn the_button_hides_the_bars_and_the_pages_grow() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    let before = bounds(vcx, "reader-spread");
    assert!(in_window(bounds(vcx, "reader-close")));
    enter(vcx);
    assert!(read_reader(&view, vcx, |r| r.full_screen.on()));
    // The bars wait outside the window: the keyboard still reaches them.
    assert!(!in_window(bounds(vcx, "reader-close")), "the top bar hides");
    assert!(
        !in_window(bounds(vcx, "reader-percent")),
        "the footer hides"
    );
    let after = bounds(vcx, "reader-spread");
    assert_eq!(
        f(after.top()),
        GROUND_TOP,
        "the sheet starts under the ground"
    );
    let grown = (TOOLBAR_HEIGHT + FOOTER_HEIGHT) - (GROUND_TOP + GROUND_BOTTOM);
    assert_eq!(
        f(after.size.height),
        f(before.size.height) + grown,
        "the sheet takes the room of the bars"
    );
}

#[test]
fn the_top_edge_shows_the_top_bar_and_it_hides_after_the_pointer_leaves() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_book(&mut cx);
    enter(vcx);
    move_to(vcx, 400.);
    move_to(vcx, 1.);
    let close = bounds(vcx, "reader-close");
    assert!(
        in_window(close) && f(close.top()) < TOOLBAR_HEIGHT,
        "{close:?}"
    );
    assert!(
        !in_window(bounds(vcx, "reader-percent")),
        "the footer stays hidden"
    );
    // Over the bar, it stays.
    move_to(vcx, 30.);
    vcx.executor().advance_clock(HIDE_AFTER * 2);
    settle(vcx);
    assert!(
        in_window(bounds(vcx, "reader-close")),
        "the bar stays under the pointer"
    );
    // Away from it, it hides.
    move_to(vcx, 400.);
    vcx.executor().advance_clock(HIDE_AFTER);
    settle(vcx);
    assert!(!in_window(bounds(vcx, "reader-close")), "the bar hides");
}

#[test]
fn the_bottom_edge_shows_the_footer() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_book(&mut cx);
    enter(vcx);
    move_to(vcx, HEIGHT - 1.);
    let percent = bounds(vcx, "reader-percent");
    assert!(in_window(percent), "{percent:?}");
    assert!(
        !in_window(bounds(vcx, "reader-close")),
        "the top bar stays hidden"
    );
}

#[test]
fn a_panel_of_the_top_bar_keeps_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    enter(vcx);
    move_to(vcx, 1.);
    click_on(vcx, "reader-settings");
    move_to(vcx, 400.);
    vcx.executor().advance_clock(HIDE_AFTER * 3);
    settle(vcx);
    assert!(
        in_window(bounds(vcx, "reader-close")),
        "the bar stays while the Text panel is open"
    );
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx)
    });
    settle(vcx);
    vcx.executor().advance_clock(HIDE_AFTER);
    settle(vcx);
    assert!(
        !in_window(bounds(vcx, "reader-close")),
        "the bar hides after the panel"
    );
}

#[test]
fn find_shows_the_top_bar() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    enter(vcx);
    update_reader(&view, vcx, |r, w, cx| r.open_find(w, cx));
    settle(vcx);
    assert!(in_window(bounds(vcx, "find-field")), "the find bar shows");
}

#[test]
fn the_pointer_hides_while_it_rests_over_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    enter(vcx);
    move_to(vcx, 400.);
    assert!(!read_reader(&view, vcx, |r| r
        .full_screen
        .state
        .pointer_hidden()));
    vcx.executor().advance_clock(POINTER_REST);
    settle(vcx);
    assert!(read_reader(&view, vcx, |r| r
        .full_screen
        .state
        .pointer_hidden()));
    move_to(vcx, 410.);
    assert!(!read_reader(&view, vcx, |r| r
        .full_screen
        .state
        .pointer_hidden()));
}

#[test]
fn escape_on_the_page_leaves_full_screen_and_keeps_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    enter(vcx);
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    assert!(!window_full(vcx), "the window leaves full screen");
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_some()),
        "the book stays open"
    );
    assert!(in_window(bounds(vcx, "reader-close")), "the bars come back");
    assert!(in_window(bounds(vcx, "reader-percent")));
}

#[test]
fn the_button_in_the_top_bar_leaves_full_screen() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    enter(vcx);
    move_to(vcx, 1.);
    click_on(vcx, "reader-full-screen");
    settle(vcx);
    assert!(!window_full(vcx));
    assert!(!read_reader(&view, vcx, |r| r.full_screen.on()));
}

#[test]
fn closing_the_book_leaves_full_screen_and_the_next_book_has_its_bars() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    enter(vcx);
    move_to(vcx, 1.);
    click_on(vcx, "reader-close");
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_none()),
        "the book closes"
    );
    assert!(!window_full(vcx), "the window leaves full screen");
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    settle(vcx);
    assert!(!read_reader(&view, vcx, |r| r.full_screen.on()));
    assert!(
        in_window(bounds(vcx, "reader-close")),
        "the next book has its bars"
    );
}

#[test]
fn full_screen_of_the_system_while_reading_hides_the_bars() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx);
    // The green button of macOS, or the command of its menu View.
    vcx.update(|window, _| window.toggle_fullscreen());
    settle(vcx);
    assert!(read_reader(&view, vcx, |r| r.full_screen.on()));
    assert!(!in_window(bounds(vcx, "reader-close")));
    // The system leaves full screen: the bars come back.
    vcx.update(|window, _| window.toggle_fullscreen());
    settle(vcx);
    assert!(!read_reader(&view, vcx, |r| r.full_screen.on()));
    assert!(in_window(bounds(vcx, "reader-close")));
}

#[test]
fn a_window_that_was_full_screen_keeps_the_bars_of_a_new_book() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut fake = middlemarch();
    fake.reader = Some((book, chapter));
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), WIDTH, HEIGHT);
    vcx.update(|window, _| window.toggle_fullscreen());
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    settle(vcx);
    assert!(!read_reader(&view, vcx, |r| r.full_screen.on()));
    assert!(in_window(bounds(vcx, "reader-close")), "the bars show");
    // The button hides them; Escape shows them again and the window stays full screen.
    click_on(vcx, "reader-full-screen");
    settle(vcx);
    assert!(read_reader(&view, vcx, |r| r.full_screen.on()));
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    assert!(window_full(vcx), "the window stays full screen");
    assert!(in_window(bounds(vcx, "reader-close")));
}
