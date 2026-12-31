use crate::common;
use crate::common::quit_while_importing::*;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use ryn_api::Job;
use ryn_ui::LibraryWindow;

pub fn open_shelf(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Shared<Job>) {
    open_with_jobs(cx, victorian_shelf())
}

pub fn alert_open(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    let open = view.read_with(vcx, |v, _| !v.state.quit.asked.is_empty());
    if open {
        assert!(
            vcx.debug_bounds("quit-alert").is_some(),
            "the alert shows while its state is open"
        );
    }
    open
}

#[test]
fn a_quit_while_an_import_runs_asks_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    importing(&view, vcx, &jobs);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    assert!(alert_open(&view, vcx), "the quit did not ask");
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::Dialog)
            .iter()
            .any(|(_, n)| n.starts_with("Stop the import from calibre and quit?")),
        "the dialog"
    );
    assert_eq!(
        focused(vcx).map(|(role, _)| role),
        Some(Role::Button),
        "a button of the alert has the focus"
    );
    let keep = bounds(vcx, "quit-alert-keep");
    let quit = bounds(vcx, "quit-alert-quit");
    assert!(keep.top() < quit.top(), "Keep importing comes first");
}

#[test]
fn escape_keeps_the_import() {
    let mut cx = TestAppContext::single();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    importing(&view, vcx, &jobs);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    assert!(alert_open(&view, vcx));
    press(vcx, "escape");
    assert!(!alert_open(&view, vcx));
    assert!(!view.read_with(vcx, |v, _| v.state.quit.stopping));
}

#[test]
fn the_close_of_the_window_asks_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    assert!(update(&view, vcx, |v, w, cx| v.close_may_go_on(w, cx)));
    importing(&view, vcx, &jobs);
    assert!(!update(&view, vcx, |v, w, cx| v.close_may_go_on(w, cx)));
    assert!(alert_open(&view, vcx));
}

#[test]
fn stop_and_quit_stops_the_import() {
    let mut cx = TestAppContext::single();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    importing(&view, vcx, &jobs);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    let quit = bounds(vcx, "quit-alert-quit");
    vcx.simulate_click(quit.center(), Modifiers::none());
    settle(vcx);
    assert!(!alert_open(&view, vcx));
    assert!(view.read_with(vcx, |v, _| v.state.quit.stopping));
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    assert!(!alert_open(&view, vcx), "a second alert");
}
