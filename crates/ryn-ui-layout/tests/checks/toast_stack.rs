//! The toast stack (`docs/ui/components.md`, "The toast stack"): a held toast shows over
//! the message toast, its change goes when the toast ends, and Undo keeps it from the
//! backend (`LibraryToastStack.dc.html`).

use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

/// What the closures of the held toasts did, in order: "run one", "done one true",
/// "undo one".
type Log = Arc<Mutex<Vec<String>>>;

fn window(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Walden", &["Henry David Thoreau"])),
    ]);
    open(cx, fake, Appearance::default(), 1280., 800.)
}

/// Holds a change named `name` whose run gives `result`, and logs each closure.
fn hold_with(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    log: &Log,
    name: &'static str,
    result: ApiResult<()>,
) -> u64 {
    let (run_log, done_log, undo_log) = (log.clone(), log.clone(), log.clone());
    update(view, vcx, move |v, _, cx| {
        v.hold_change(
            format!("Removed “{name}”."),
            move |_| {
                run_log.lock().unwrap().push(format!("run {name}"));
                result
            },
            move |_, worked, _| {
                done_log
                    .lock()
                    .unwrap()
                    .push(format!("done {name} {worked}"))
            },
            move |_, _| undo_log.lock().unwrap().push(format!("undo {name}")),
            cx,
        )
    })
}

fn hold(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, log: &Log, name: &'static str) {
    hold_with(view, vcx, log, name, Ok(()));
}

fn runs(log: &Log, name: &str) -> usize {
    let wanted = format!("run {name}");
    log.lock().unwrap().iter().filter(|l| **l == wanted).count()
}

fn logged(log: &Log, line: &str) -> bool {
    log.lock().unwrap().iter().any(|l| l == line)
}

fn wait(vcx: &mut VisualTestContext, millis: u64) {
    vcx.executor().advance_clock(Duration::from_millis(millis));
    settle(vcx);
}

fn held_count(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> usize {
    view.read_with(vcx, |v, _| v.state.notices.held.toasts().len())
}

/// A held toast shows over the message toast, 8 px apart. The message toast stays at its
/// spot, and a newer message does not hide the held toast.
#[test]
fn a_held_toast_shows_over_the_message_toast() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = window(&mut cx);
    let log = Log::default();
    update(&view, vcx, |v, _, cx| {
        v.state.notices.info("Added 2 books.");
        cx.notify();
    });
    let alone = bounds(vcx, "toast");
    hold(&view, vcx, &log, "Middlemarch");
    let held = bounds(vcx, "held-toast 0");
    let message = bounds(vcx, "toast");
    assert_eq!(message, alone, "the message toast stays at its spot");
    let gap = f(message.top()) - f(held.bottom());
    assert!(
        (gap - 8.).abs() < 0.5,
        "8 px between the toasts: {held:?} over {message:?}"
    );
    let text = bounds(vcx, "held-toast-text 0");
    assert!(text.right() <= held.right(), "{text:?} in {held:?}");
    assert!(f(held.size.width) <= 640.5, "{held:?}");
    // A newer message: both toasts still show.
    update(&view, vcx, |v, _, cx| {
        v.state.notices.info("Added 1 book.");
        cx.notify();
    });
    assert!(vcx.debug_bounds("held-toast 0").is_some());
    assert!(vcx.debug_bounds("toast").is_some());
    assert!(vcx.debug_bounds("held-toast-undo 0").is_some());
    assert!(vcx.debug_bounds("held-toast-dismiss 0").is_some());
}

/// Without a message, the held toast is at the spot of the message toast: 24 px over the
/// bottom of the window.
#[test]
fn a_held_toast_alone_is_at_the_spot_of_the_toast() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = window(&mut cx);
    let log = Log::default();
    hold(&view, vcx, &log, "Middlemarch");
    let held = bounds(vcx, "held-toast 0");
    assert!((f(held.bottom()) - (800. - 24.)).abs() < 0.5, "{held:?}");
    assert!(vcx.debug_bounds("toast").is_none());
}

/// The change goes 5 seconds after the toast shows, once, and the toast goes.
#[test]
fn the_change_goes_when_the_toast_ends() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = window(&mut cx);
    let log = Log::default();
    hold(&view, vcx, &log, "Middlemarch");
    wait(vcx, 4_900);
    assert_eq!(runs(&log, "Middlemarch"), 0, "{log:?}");
    assert_eq!(held_count(&view, vcx), 1);
    wait(vcx, 5_000);
    assert_eq!(runs(&log, "Middlemarch"), 1, "{log:?}");
    assert!(logged(&log, "done Middlemarch true"), "{log:?}");
    assert_eq!(held_count(&view, vcx), 0);
}

/// Undo before the end: the undo runs, and the change never goes.
#[test]
fn undo_keeps_the_change_from_the_backend() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = window(&mut cx);
    let log = Log::default();
    hold(&view, vcx, &log, "Middlemarch");
    wait(vcx, 2_000);
    click_on(vcx, "held-toast-undo 0");
    assert!(logged(&log, "undo Middlemarch"), "{log:?}");
    assert_eq!(held_count(&view, vcx), 0);
    wait(vcx, 10_000);
    assert_eq!(runs(&log, "Middlemarch"), 0, "{log:?}");
    assert!(
        !log.lock().unwrap().iter().any(|l| l.starts_with("done")),
        "{log:?}"
    );
}

/// Dismiss sends the change at once, once.
#[test]
fn dismiss_sends_the_change_at_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = window(&mut cx);
    let log = Log::default();
    hold(&view, vcx, &log, "Middlemarch");
    click_on(vcx, "held-toast-dismiss 0");
    assert_eq!(runs(&log, "Middlemarch"), 1, "{log:?}");
    assert!(logged(&log, "done Middlemarch true"), "{log:?}");
    assert_eq!(held_count(&view, vcx), 0);
    wait(vcx, 10_000);
    assert_eq!(runs(&log, "Middlemarch"), 1, "{log:?}");
}

/// A change that the backend refuses: `done` runs with false, and the error shows as the
/// error toast of every call.
#[test]
fn a_refused_change_runs_done_with_false_and_shows_the_error() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = window(&mut cx);
    let log = Log::default();
    hold_with(
        &view,
        vcx,
        &log,
        "Middlemarch",
        Err(ApiError::other("The library is read-only.")),
    );
    click_on(vcx, "held-toast-dismiss 0");
    assert!(logged(&log, "done Middlemarch false"), "{log:?}");
    view.read_with(vcx, |v, _| {
        assert_eq!(
            v.state.notices.message.as_deref(),
            Some("The library is read-only.")
        );
        assert!(v.state.notices.is_error);
    });
    assert!(vcx.debug_bounds("toast").is_some());
}

/// A fourth held toast pushes out the oldest: its change goes at once, and three held
/// toasts show.
#[test]
fn a_fourth_held_toast_sends_the_oldest_change() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = window(&mut cx);
    let log = Log::default();
    for name in ["one", "two", "three"] {
        hold(&view, vcx, &log, name);
    }
    assert!(log.lock().unwrap().is_empty(), "{log:?}");
    hold(&view, vcx, &log, "four");
    assert_eq!(runs(&log, "one"), 1, "{log:?}");
    assert_eq!(runs(&log, "two"), 0, "{log:?}");
    assert_eq!(held_count(&view, vcx), 3);
    assert!(vcx.debug_bounds("held-toast 2").is_some());
    let texts: Vec<String> = view.read_with(vcx, |v, _| {
        v.state
            .notices
            .held
            .toasts()
            .iter()
            .map(|t| t.text.clone())
            .collect()
    });
    assert_eq!(
        texts,
        ["Removed “two”.", "Removed “three”.", "Removed “four”."]
    );
    // The oldest is at the top.
    assert!(bounds(vcx, "held-toast 0").bottom() < bounds(vcx, "held-toast 1").top());
}

/// A screen reader hears the held toast with its text and that it can be undone. Undo
/// and Dismiss are tab stops; the toast stays while the focus is in it; Escape ends it as
/// Dismiss does, and the focus goes to the window, not to nothing.
#[test]
fn a_held_toast_speaks_takes_tab_and_ends_with_escape() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = window(&mut cx);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let log = Log::default();
    hold(&view, vcx, &log, "Middlemarch");
    assert!(
        live_status(vcx, "Removed “Middlemarch”. Undo is in the toast.").is_some(),
        "{:?}",
        live_statuses(vcx)
    );
    assert!(
        press_to(vcx, "tab", 150, Role::Button, "Undo"),
        "Tab reaches Undo: {:?}",
        focused(vcx)
    );
    press(vcx, "tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Dismiss".to_owned())));
    // The focus is in the toast: it stays past its 5 seconds.
    wait(vcx, 6_000);
    assert_eq!(runs(&log, "Middlemarch"), 0, "{log:?}");
    assert_eq!(held_count(&view, vcx), 1);
    press(vcx, "escape");
    assert_eq!(runs(&log, "Middlemarch"), 1, "{log:?}");
    assert_eq!(held_count(&view, vcx), 0);
    // The focus leaves the toast for a control of the window (the library gives the main
    // focus to its search field), not for nothing: Orca would say "Readwyn frame".
    let named = focused(vcx);
    assert!(
        matches!(&named, Some((_, name)) if !name.is_empty() && name != "Undo" && name != "Dismiss"),
        "the focus goes to a control of the window: {named:?}"
    );
}

/// The app quits while a toast holds a change: the change goes, once.
#[test]
fn a_held_change_goes_when_the_app_quits() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = window(&mut cx);
    let log = Log::default();
    hold(&view, vcx, &log, "Middlemarch");
    assert_eq!(runs(&log, "Middlemarch"), 0);
    // The app context, not `vcx`: the quit frees the test context of the window.
    cx.quit();
    assert_eq!(runs(&log, "Middlemarch"), 1, "{log:?}");
    assert!(!logged(&log, "done Middlemarch true"), "{log:?}");
}

/// The window closes while a toast holds a change: the change goes, once.
#[test]
fn a_held_change_goes_when_the_window_closes() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = window(&mut cx);
    let log = Log::default();
    hold(&view, vcx, &log, "Middlemarch");
    assert_eq!(runs(&log, "Middlemarch"), 0);
    drop(view);
    vcx.update(|window, _| window.remove_window());
    vcx.run_until_parked();
    assert_eq!(runs(&log, "Middlemarch"), 1, "{log:?}");
}
