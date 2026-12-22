//! A quit that the system asks for: on macOS, Quit of the Dock menu, a logout, and a
//! restart of the Mac. It asks as Quit (⌘Q) does while an import from calibre runs in the
//! app (`quit_while_importing.rs`): without the question, the app ended in the middle of
//! the import, and the next start removed the new library.

use crate::common;

use std::time::Duration;

use common::*;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use ryn_api::{Job, JobState};
use ryn_ui::LibraryWindow;

use crate::quit_while_importing::{alert_open, import, importing, open_shelf};

/// Without an import, the system ends the app at once.
#[test]
fn a_quit_by_the_system_goes_on_without_an_import() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_shelf(&mut cx);
    assert!(vcx.simulate_system_quit(), "the app refused the quit");
    settle(vcx);
    assert!(!alert_open(&view, vcx));
}

/// While the import runs, the app keeps running and shows the alert. After "Keep
/// importing", the next quit asks again.
#[test]
fn a_quit_by_the_system_asks_first_while_an_import_runs() {
    let mut cx = TestAppContext::single();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    importing(&view, vcx, &jobs);
    for _ in 0..2 {
        assert!(
            !vcx.simulate_system_quit(),
            "the system ended the app in the middle of the import, without the question"
        );
        settle(vcx);
        assert!(alert_open(&view, vcx), "the quit did not ask");
        press(vcx, "escape");
        settle(vcx);
        assert!(!alert_open(&view, vcx));
    }
}

/// While "Stop and Quit" waits for the end of the import, a quit by the system waits too.
#[test]
fn a_quit_by_the_system_waits_for_stop_and_quit() {
    let mut cx = TestAppContext::single();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    importing(&view, vcx, &jobs);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    let quit = bounds(vcx, "quit-alert-quit");
    vcx.simulate_click(quit.center(), Modifiers::none());
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.state.quit.stopping));
    assert!(
        !vcx.simulate_system_quit(),
        "the system ended the app before the end of the import"
    );
    settle(vcx);
    assert!(!alert_open(&view, vcx), "a second alert");
}

/// The app is hidden for a while: the watch of the jobs waits, and the window keeps the
/// jobs that it had (`ryn_ui::presence`).
fn hide(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, server: &Shared<Job>) {
    vcx.update(|_, cx| ryn_ui::presence::set_shown(false, cx));
    // A run that started before the app hid ends.
    vcx.executor().advance_clock(Duration::from_secs(3));
    vcx.run_until_parked();
    let before = view.read_with(vcx, |v, _| v.state.library.extras.jobs.clone());
    let running = before.iter().any(|job| job.state == JobState::Running);
    let now = if running {
        JobState::Done
    } else {
        JobState::Running
    };
    *server.lock().unwrap() = vec![import(view, vcx, now)];
    vcx.executor().advance_clock(Duration::from_secs(60));
    vcx.run_until_parked();
    let after = view.read_with(vcx, |v, _| v.state.library.extras.jobs.clone());
    assert_eq!(after, before, "the jobs of a hidden window");
}

/// The import ended while other windows covered the app: a logout goes on. The window had
/// still the running import, and the question for it stopped the logout.
#[test]
fn a_quit_by_the_system_goes_on_after_an_import_that_ended_while_hidden() {
    let mut cx = TestAppContext::single();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    importing(&view, vcx, &jobs);
    hide(&view, vcx, &jobs);
    assert!(
        vcx.simulate_system_quit(),
        "the app refused the quit for an import that has ended"
    );
    settle(vcx);
    assert!(!alert_open(&view, vcx));
}

/// An import that started while the app was hidden, for example from `readwyn-cli`: the
/// quit asks.
#[test]
fn a_quit_by_the_system_asks_for_an_import_that_started_while_hidden() {
    let mut cx = TestAppContext::single();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    hide(&view, vcx, &jobs);
    assert!(
        !vcx.simulate_system_quit(),
        "the system ended the app in the middle of the import"
    );
    settle(vcx);
    assert!(alert_open(&view, vcx), "the quit did not ask");
}
