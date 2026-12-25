use crate::common;

use common::*;
use gpui::{TestAppContext, VisualTestContext};
use ryn_ui::menus;
use ryn_view::settings::state::Tab;

fn full_screen(vcx: &mut VisualTestContext) -> bool {
    vcx.update(|window, _| window.is_fullscreen())
}

fn zoom_is_on(vcx: &mut VisualTestContext) -> bool {
    vcx.cx.update(|cx| cx.is_action_available(&menus::Zoom))
}

fn in_the_library(cx: &mut TestAppContext) -> &mut VisualTestContext {
    let (_view, vcx) = open_with(cx, victorian_shelf());
    vcx.update(|window, _| window.activate_window());
    settle(vcx);
    vcx
}

#[test]
fn the_key_of_full_screen_works_with_no_book_open() {
    let mut cx = TestAppContext::single();
    let vcx = in_the_library(&mut cx);
    press(vcx, menus::FULL_SCREEN_KEY);
    assert!(full_screen(vcx), "the library fills the screen");
    press(vcx, menus::FULL_SCREEN_KEY);
    assert!(!full_screen(vcx), "the window comes back");
}

#[test]
fn the_key_of_full_screen_leaves_settings_at_its_size() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, victorian_shelf(), Tab::Reading);
    vcx.update(|window, _| window.activate_window());
    settle(vcx);
    press(vcx, menus::FULL_SCREEN_KEY);
    assert!(!full_screen(vcx), "Settings has a fixed size");
}

#[test]
fn minimize_and_zoom_act_on_the_library_window() {
    let mut cx = TestAppContext::single();
    let vcx = in_the_library(&mut cx);
    assert!(zoom_is_on(vcx));
    vcx.dispatch_action(menus::Minimize);
    vcx.dispatch_action(menus::Zoom);
    assert_eq!((vcx.minimize_count(), vcx.zoom_count()), (1, 1));
}

#[test]
fn zoom_acts_on_the_library_window_with_no_focused_element() {
    let mut cx = TestAppContext::single();
    let vcx = in_the_library(&mut cx);
    click_on(vcx, "nav-health");
    assert!(zoom_is_on(vcx));
    vcx.dispatch_action(menus::Zoom);
    assert_eq!(vcx.zoom_count(), 1);
}

#[test]
fn zoom_is_off_for_settings() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, victorian_shelf(), Tab::Reading);
    vcx.update(|window, _| window.activate_window());
    settle(vcx);
    assert!(!zoom_is_on(vcx), "Settings has a fixed size");
    vcx.dispatch_action(menus::Zoom);
    assert_eq!(vcx.zoom_count(), 0);
}

#[test]
fn minimize_and_zoom_act_on_the_window_of_a_book() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 4, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (_view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.activate_window());
    settle(vcx);
    assert!(zoom_is_on(vcx));
    vcx.dispatch_action(menus::Minimize);
    vcx.dispatch_action(menus::Zoom);
    assert_eq!((vcx.minimize_count(), vcx.zoom_count()), (1, 1));
}
