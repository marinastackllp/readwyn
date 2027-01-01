use crate::common;

use std::time::Duration;

use common::*;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use ryn_api::{Job, JobState};
use ryn_ui::LibraryWindow;

use crate::book_page_end_of_app::{Computer, type_review};
use crate::common::quit_while_importing::{import, importing};
use crate::quit_while_importing::{alert_open, open_shelf};

#[test]
fn a_quit_by_the_system_goes_on_without_an_import() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_shelf(&mut cx);
    assert!(vcx.simulate_system_quit(), "the app refused the quit");
    settle(vcx);
    assert!(!alert_open(&view, vcx));
}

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
        assert!(!alert_open(&view, vcx));
    }
}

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

fn hide(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, server: &Shared<Job>) {
    vcx.update(|_, cx| ryn_ui::presence::set_shown(false, cx));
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

#[test]
fn a_quit_by_the_system_that_a_refused_change_stops_keeps_a_typed_text_on_the_disk() {
    for ticks in [1000, 0] {
        let computer = Computer::new();
        *computer.review_fails.lock().unwrap() = true;
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        type_review(&view, vcx, "Calm");
        assert_eq!(computer.waiting(), []);
        *computer.saves_fail.lock().unwrap() = true;
        vcx.executor().set_block_on_ticks(ticks..=ticks);
        // Not `update`: it lets the call run.
        view.update_in(vcx, |v, _, cx| v.set_rating(Some(4), cx));
        assert!(!vcx.simulate_system_quit(), "the change is lost");
        settle(vcx);
        // The system ends the app now, without the end of the app.
        let on_disk = computer.waiting();
        assert_eq!(on_disk, [Some("Calm".to_owned())], "ticks: {ticks}");
    }
}
