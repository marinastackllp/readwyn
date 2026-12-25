use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::{Job, LanguageSetting};
use ryn_ui::LibraryWindow;
use ryn_view::settings::state::Tab;

use crate::quit_while_importing::{alert_open, importing, open_shelf};

struct Opened<'a> {
    view: Entity<LibraryWindow>,
    library: &'a mut VisualTestContext,
    settings: &'a mut VisualTestContext,
    jobs: Shared<Job>,
    restarts: Shared<()>,
}

/// The language of the user waits for a restart.
pub fn language_settings(cx: TestAppContext) -> &'static mut VisualTestContext {
    let cx = Box::leak(Box::new(cx));
    let (window, settings) = open_settings(cx, victorian_shelf(), Tab::Language);
    window.update(settings, |v, cx| {
        let counter = v.state.languages.load();
        let german = LanguageSetting {
            chosen: Some("de".into()),
            ..LanguageSetting::default()
        };
        v.state.languages.apply_load(counter, (german, vec![]));
        cx.notify();
    });
    settle(settings);
    settings
}

fn open_both(cx: &mut TestAppContext) -> Opened<'_> {
    let settings_cx = cx.clone();
    let (view, library, jobs) = open_shelf(cx);
    let restarts = count_restarts(library);
    let settings = language_settings(settings_cx);
    Opened {
        view,
        library,
        settings,
        jobs,
        restarts,
    }
}

fn count(restarts: &Shared<()>) -> usize {
    restarts.lock().unwrap().len()
}

#[test]
fn a_restart_while_an_import_runs_asks_first() {
    let mut cx = TestAppContext::single();
    let o = open_both(&mut cx);
    importing(&o.view, o.library, &o.jobs);
    press_button(o.settings, "Restart now");
    assert_eq!(
        count(&o.restarts),
        0,
        "the app ended in the middle of the import"
    );
    settle(o.library);
    assert!(alert_open(&o.view, o.library), "the restart did not ask");
    let in_front = o.library.update(|window, _| window.is_window_active());
    assert!(in_front, "the window with the question is in front");

    click_on(o.library, "quit-alert-keep");
    assert!(!alert_open(&o.view, o.library));
    assert_eq!(count(&o.restarts), 0);
}

#[test]
fn stop_and_quit_after_a_restart_starts_the_app_again() {
    let mut cx = TestAppContext::single();
    let o = open_both(&mut cx);
    importing(&o.view, o.library, &o.jobs);
    press_button(o.settings, "Restart now");
    settle(o.library);
    assert!(alert_open(&o.view, o.library), "the restart did not ask");
    assert_eq!(count(&o.restarts), 0);
    click_on(o.library, "quit-alert-quit");
    assert!(!alert_open(&o.view, o.library));
    assert_eq!(count(&o.restarts), 1, "the app did not start again");
}

#[test]
fn a_quit_after_a_kept_restart_does_not_start_the_app_again() {
    let mut cx = TestAppContext::single();
    let o = open_both(&mut cx);
    importing(&o.view, o.library, &o.jobs);
    press_button(o.settings, "Restart now");
    settle(o.library);
    assert!(alert_open(&o.view, o.library), "the restart did not ask");
    click_on(o.library, "quit-alert-keep");
    o.library.dispatch_action(ryn_ui::Quit);
    settle(o.library);
    assert!(alert_open(&o.view, o.library), "the quit did not ask");
    click_on(o.library, "quit-alert-quit");
    assert!(o.view.read_with(o.library, |v, _| v.state.quit.stopping));
    assert_eq!(count(&o.restarts), 0, "the app started again after a quit");
}

#[test]
fn a_restart_without_an_import_goes_on() {
    let mut cx = TestAppContext::single();
    let o = open_both(&mut cx);
    press_button(o.settings, "Restart now");
    assert_eq!(count(&o.restarts), 1);
    settle(o.library);
    assert!(!alert_open(&o.view, o.library));
}

#[test]
fn a_quit_in_settings_while_an_import_runs_shows_the_question_in_front() {
    let mut cx = TestAppContext::single();
    let o = open_both(&mut cx);
    importing(&o.view, o.library, &o.jobs);
    o.settings.update(|window, _| window.activate_window());
    settle(o.settings);
    let in_front = |vcx: &mut VisualTestContext| vcx.update(|window, _| window.is_window_active());
    assert!(in_front(o.settings), "Settings is in front");

    o.settings.dispatch_action(ryn_ui::Quit);
    settle(o.library);
    assert!(alert_open(&o.view, o.library), "the quit did not ask");
    assert!(
        in_front(o.library),
        "the window with the question is in front"
    );
}
