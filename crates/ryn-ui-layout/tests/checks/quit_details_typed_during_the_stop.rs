use crate::common;

use common::*;
use gpui::{
    Entity, InputEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent,
    TestAppContext, VisualTestContext,
};
use ryn_api::{BookId, Job};
use ryn_ui::LibraryWindow;

use crate::quit_while_importing::{alert_open, importing, open_shelf};
use crate::quit_with_unsaved_details::click;
use crate::restart_while_importing::language_settings;

type View = Entity<LibraryWindow>;

/// The event goes to the window, and no task runs after it: the stop of the import does not end.
fn send(vcx: &mut VisualTestContext, event: impl InputEvent) {
    vcx.update(|window, cx| window.dispatch_event(event.to_platform_input(), cx));
}

fn click_during_the_stop(vcx: &mut VisualTestContext, element: &'static str) {
    let position = bounds(vcx, element).center();
    let (button, modifiers) = (MouseButton::Left, Modifiers::none());
    send(
        vcx,
        MouseDownEvent {
            position,
            modifiers,
            button,
            click_count: 1,
            first_mouse: false,
        },
    );
    send(
        vcx,
        MouseUpEvent {
            position,
            modifiers,
            button,
            click_count: 1,
        },
    );
}

fn press_during_the_stop(vcx: &mut VisualTestContext, key: &str) {
    let key = Keystroke::parse(key).unwrap();
    vcx.update(|window, cx| window.dispatch_keystroke(key, cx));
}

fn type_during_the_stop(vcx: &mut VisualTestContext, text: &str) {
    for letter in text.chars() {
        press_during_the_stop(vcx, &letter.to_string());
    }
}

/// The stop of the import runs when the test lets the tasks run.
fn stop_and_quit(view: &View, vcx: &mut VisualTestContext) {
    assert!(alert_open(view, vcx), "the quit did not ask");
    click_during_the_stop(vcx, "quit-alert-quit");
    assert!(stops(view, vcx), "the stop did not start");
}

fn stops(view: &View, vcx: &mut VisualTestContext) -> bool {
    view.read_with(vcx, |v, _| v.state.quit.stopping)
}

fn quit(vcx: &mut VisualTestContext) {
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
}

fn quit_during_an_import(view: &View, vcx: &mut VisualTestContext, jobs: &Shared<Job>) {
    importing(view, vcx, jobs);
    update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    quit(vcx);
    stop_and_quit(view, vcx);
}

fn typed_title(view: &View, vcx: &mut VisualTestContext) -> String {
    view.read_with(vcx, |v, _| {
        v.edit_form().expect("the sheet").values.title.clone()
    })
}

#[test]
fn a_quit_asks_about_details_that_the_user_typed_while_the_import_stopped() {
    let mut cx = TestAppContext::single();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    quit_during_an_import(&view, vcx, &jobs);
    press_during_the_stop(vcx, &shortcut("cmd-e"));
    type_during_the_stop(vcx, "typed");
    let typed = typed_title(&view, vcx);
    assert!(typed.contains("typed"), "{typed}");
    assert!(stops(&view, vcx), "the stop ended before the user typed");

    settle(vcx);
    assert_eq!(vcx.cx.quits(), 0, "the app ended without a question");
    bounds(vcx, "discard-alert");
    press(vcx, "escape");
    assert_eq!(typed_title(&view, vcx), typed);

    quit(vcx);
    assert_eq!(vcx.cx.quits(), 0, "a later quit asks again");
    click(vcx, "discard-changes");
    quit(vcx);
    assert_eq!(vcx.cx.quits(), 1, "nothing is unsaved now");
}

/// Draws no frame: the next change or key does.
fn select_both(view: &View, vcx: &mut VisualTestContext) {
    view.update(vcx, |v, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
}

#[test]
fn a_restart_asks_about_details_of_many_books_typed_while_the_import_stopped() {
    let mut cx = TestAppContext::single();
    let settings_cx = cx.clone();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    let restarts = count_restarts(vcx);
    let settings = language_settings(settings_cx);
    select_both(&view, vcx);
    importing(&view, vcx, &jobs);
    press(vcx, &shortcut("cmd-e"));
    press_button(settings, "Restart now");
    stop_and_quit(&view, vcx);
    click_during_the_stop(vcx, "many-well Tags");
    type_during_the_stop(vcx, "t");
    assert!(stops(&view, vcx), "the stop ended before the user typed");

    settle(vcx);
    assert_eq!(restarts.lock().unwrap().len(), 0, "the app ended");
    bounds(vcx, "many-discard-alert");
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        let form = v.many_form().expect("the sheet stays");
        assert_eq!(form.tags.names, ["t"]);
    });
    assert!(!stops(&view, vcx), "a later restart asks again");
}

#[test]
fn a_restart_asks_about_details_of_many_books_until_the_user_discards_them() {
    let mut cx = TestAppContext::single();
    let settings_cx = cx.clone();
    let (view, vcx, _jobs) = open_shelf(&mut cx);
    let restarts = count_restarts(vcx);
    let settings = language_settings(settings_cx);
    select_both(&view, vcx);
    press(vcx, &shortcut("cmd-e"));
    click_on(vcx, "many-well Tags");
    type_text(vcx, "tea");
    press_button(settings, "Restart now");
    assert_eq!(restarts.lock().unwrap().len(), 0, "the app ended");
    click(vcx, "many-discard");
    press_button(settings, "Restart now");
    assert_eq!(restarts.lock().unwrap().len(), 1);
}

#[test]
fn a_sheet_without_a_change_does_not_hold_the_quit_after_the_stop() {
    let mut cx = TestAppContext::single();
    let (view, vcx, jobs) = open_shelf(&mut cx);
    quit_during_an_import(&view, vcx, &jobs);
    press_during_the_stop(vcx, &shortcut("cmd-e"));
    assert!(view.read_with(vcx, |v, _| v.edit_open()));
    settle(vcx);
    assert_eq!(vcx.cx.quits(), 1);
}
