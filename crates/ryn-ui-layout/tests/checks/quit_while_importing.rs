//! The alert of a quit while an import from calibre runs in the app
//! (`QuitWhileImporting.dc.html`). Quit and the close of the library window ended the
//! process in the middle of the import, and the next start removed the new library. Now
//! both ask first: "Keep importing" and Escape close the alert, and "Stop and Quit" stops
//! the import before the app quits.

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use ryn_api::{Job, JobId, JobKind, JobState};
use ryn_ui::LibraryWindow;

/// The library over `fake`, and the jobs of its server.
pub fn open_with_jobs(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Shared<Job>) {
    let jobs = fake.jobs.clone();
    let (view, vcx) = open_with(cx, fake);
    // A quit waits for the jobs: the wait takes each task that waits already.
    vcx.executor().set_block_on_ticks(1000..=1000);
    (view, vcx, jobs)
}

/// [`open_with_jobs`] with the shelf of Victorian books.
pub fn open_shelf(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Shared<Job>) {
    open_with_jobs(cx, victorian_shelf())
}

/// An import into the first library of `view` in the state `state`.
pub fn import(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, state: JobState) -> Job {
    Job {
        id: JobId(1),
        kind: JobKind::Import,
        library: view.read_with(vcx, |v, _| v.state.library.libraries[0].id.clone()),
        state,
        done: 412,
        total: 1206,
        percent: 34,
        current: Some("Middlemarch".into()),
        step: None,
        seconds_left: Some(600),
        message: None,
        warnings: vec![],
        problem_books: 0,
        device: None,
    }
}

/// An import into the first library of the window runs in the app, and the window shows it.
pub fn importing(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, jobs: &Shared<Job>) {
    let job = import(view, vcx, JobState::Running);
    *jobs.lock().unwrap() = vec![job.clone()];
    update(view, vcx, |v, _, cx| {
        v.state.library.extras.jobs = vec![job];
        cx.notify();
    });
}

pub fn alert_open(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    let open = view.read_with(vcx, |v, _| !v.state.quit.asked.is_empty());
    // The bounds of a frame stay in `debug_bounds` after the element goes: only an open
    // alert can be checked by its bounds.
    if open {
        assert!(
            vcx.debug_bounds("quit-alert").is_some(),
            "the alert shows while its state is open"
        );
    }
    open
}

/// Quit while the import runs shows the alert, in focus, as a dialog with its title; the
/// app does not quit.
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

/// Escape closes the alert, and the import goes on.
#[test]
fn escape_keeps_the_import() {
    let mut cx = TestAppContext::single();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    importing(&view, vcx, &jobs);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    assert!(alert_open(&view, vcx));
    press(vcx, "escape");
    settle(vcx);
    assert!(!alert_open(&view, vcx));
    assert!(!view.read_with(vcx, |v, _| v.state.quit.stopping));
}

/// The close of the window by the system asks as Quit does, and goes on at once without an
/// import.
#[test]
fn the_close_of_the_window_asks_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    assert!(update(&view, vcx, |v, w, cx| v.close_may_go_on(w, cx)));
    importing(&view, vcx, &jobs);
    assert!(!update(&view, vcx, |v, w, cx| v.close_may_go_on(w, cx)));
    assert!(alert_open(&view, vcx));
}

/// "Stop and Quit" closes the alert and stops the import; a second Quit waits for the stop
/// in place of a second alert.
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
