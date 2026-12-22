//! The window controls of Linux (`ryn_ui::chrome`): at the right end of the top bar of
//! each window, 24 px circles 8 px apart. The tests draw the chrome of Linux with
//! `chrome::simulate`; without it, as on macOS, no control shows.

use crate::common;

use std::sync::Arc;

use common::*;
use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::chrome;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;
use ryn_view::state::Screen;

fn simulate(cx: &mut TestAppContext) {
    cx.update(chrome::simulate);
}

fn middle_y(b: Bounds<Pixels>) -> f32 {
    f(b.origin.y) + f(b.size.height) / 2.
}

/// The three controls: 24 px circles, 8 px apart, in the order minimize, maximize,
/// close, their middle at `y` (half a pixel higher in a toolbar with a line under
/// it). Returns the controls.
fn three_controls(vcx: &mut VisualTestContext, y: f32) -> [Bounds<Pixels>; 3] {
    let min = bounds(vcx, "window-minimize");
    let max = bounds(vcx, "window-maximize");
    let close = bounds(vcx, "window-close");
    for b in [min, max, close] {
        assert_eq!((f(b.size.width), f(b.size.height)), (24., 24.), "{b:?}");
        assert!((middle_y(b) - y).abs() <= 0.5, "{b:?}");
    }
    assert_eq!(f(max.left() - min.right()), 8.);
    assert_eq!(f(close.left() - max.right()), 8.);
    [min, max, close]
}

#[test]
fn without_client_decorations_no_control_shows() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(&mut cx, middlemarch(), Appearance::default(), 1280., 800.);
    // Windows has no decorations of the system for this window: the app always draws
    // its caption buttons (`Chrome::windows`).
    let shows = cfg!(windows);
    assert_eq!(vcx.debug_bounds("window-controls").is_some(), shows);
    assert_eq!(vcx.debug_bounds("window-close").is_some(), shows);
}

#[test]
fn the_library_toolbar_ends_with_the_controls_8_px_after_its_last_item() {
    let mut cx = TestAppContext::single();
    simulate(&mut cx);
    let (_view, vcx) = open(&mut cx, middlemarch(), Appearance::default(), 1280., 800.);
    let [min, _, close] = three_controls(vcx, 26.);
    assert_eq!(f(close.right()), 1280. - 24.);
    // The gap of the toolbar (10 px) and the margin of the controls (8 px), after the
    // arrow of "Add books" (`LibraryAddMenu.dc.html`).
    let add = bounds(vcx, "add-books-more");
    assert_eq!(f(min.left() - add.right()), 18., "{add:?} {min:?}");
}

#[test]
fn every_screen_of_the_library_window_has_the_controls() {
    let mut cx = TestAppContext::single();
    simulate(&mut cx);
    let (view, vcx) = open(&mut cx, middlemarch(), Appearance::default(), 1280., 800.);
    for screen in [Screen::Notebook, Screen::Sync, Screen::Stats] {
        update(&view, vcx, |v, _, cx| v.go(screen, cx));
        let [_, _, close] = three_controls(vcx, 26.);
        assert_eq!(f(close.right()), 1280. - 24., "{screen:?}");
    }
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    let [_, _, close] = three_controls(vcx, 26.);
    assert_eq!(f(close.right()), 1280. - 24., "the book screen");
}

#[test]
fn the_reader_top_bar_ends_with_the_controls() {
    let mut cx = TestAppContext::single();
    simulate(&mut cx);
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (_view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    let [min, _, close] = three_controls(vcx, 26.);
    // The bar is 16 px in at the right (`.rtb`).
    assert_eq!(f(close.right()), 1280. - 16.);
    // The gap of the bar (4 px) and the margin of the controls (8 px).
    // The full-screen button ends the buttons of the bar (`Reader.dc.html`).
    let full = bounds(vcx, "reader-full-screen");
    assert_eq!(f(min.left() - full.right()), 12., "{full:?} {min:?}");
    // Without the controls of macOS at its start, the back button starts 20 px in.
    if cfg!(target_os = "linux") {
        assert_eq!(f(bounds(vcx, "reader-close").left()), 20.);
    }
}

#[test]
fn the_settings_window_has_the_controls_at_the_right_of_its_title_row() {
    let mut cx = TestAppContext::single();
    simulate(&mut cx);
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(middlemarch());
    let (_view, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(backend, Tab::Appearance, window, cx)
    });
    vcx.simulate_resize(size(px(780.), px(600.)));
    settle(vcx);
    // The title row is 40 px; the controls are 8 px down, 16 px in from the right.
    let [_, _, close] = three_controls(vcx, 20.);
    assert_eq!(f(close.right()), 780. - 16.);
}

#[test]
fn close_closes_the_settings_window() {
    let mut cx = TestAppContext::single();
    simulate(&mut cx);
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(middlemarch());
    let (_view, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(backend, Tab::Appearance, window, cx)
    });
    vcx.simulate_resize(size(px(780.), px(600.)));
    settle(vcx);
    let close = bounds(vcx, "window-close");
    vcx.simulate_click(close.center(), gpui::Modifiers::none());
    vcx.run_until_parked();
    assert!(cx.windows().is_empty(), "the window closed");
}

/// The window controls push the find bar off the middle of the window. The result list
/// stands under the bar, not in the middle of the window (`ReaderFind.dc.html`).
#[test]
fn the_result_list_stands_under_the_find_bar_beside_the_controls() {
    let mut cx = TestAppContext::single();
    simulate(&mut cx);
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, w, cx| r.open_find(w, cx));
    update_reader(&view, vcx, |r, _, cx| {
        let find = r.model.find.as_mut().expect("the find bar is open");
        find.query = "heart".into();
        find.matches = vec![ryn_api::BookMatch {
            chapter: 0,
            start: 0,
            end: 5,
        }];
        find.current = Some(0);
        find.list_open = true;
        cx.notify();
    });
    settle(vcx);
    let field = bounds(vcx, "find-field");
    let done = bounds(vcx, "find-done");
    let list = bounds(vcx, "find-list");
    let bar = (f(field.left()) + f(done.right())) / 2.;
    assert!(
        bar < 620.,
        "the controls push the bar: {field:?} … {done:?}"
    );
    assert!(
        (f(list.center().x) - bar).abs() <= 1.,
        "{list:?} under {field:?} … {done:?}"
    );
}
