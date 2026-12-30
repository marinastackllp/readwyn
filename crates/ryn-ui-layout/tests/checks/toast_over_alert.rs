use crate::common;
use crate::toast::{
    Pressed, a_focused_button_of_a_toast, count_words_ends, count_words_starts, shift_tab_to,
    toast_over_the_3d_library,
};

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Focusable, TestAppContext, VisualTestContext};
use ryn_api::BookId;
use ryn_ui::LibraryWindow;
use ryn_view::state::Screen;

fn button(name: &str) -> Option<(Role, String)> {
    Some((Role::Button, name.to_owned()))
}

fn asks(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    view.read_with(vcx, |v, _| v.state.book.confirm_remove)
}

/// Not a button of it: the next Return would press that one.
fn the_dialog_has_the_focus(vcx: &mut VisualTestContext) {
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Dialog));
}

fn the_dialog_has_the_focus_and_tab_goes_to(
    vcx: &mut VisualTestContext,
    control: Option<(Role, String)>,
) {
    the_dialog_has_the_focus(vcx);
    press(vcx, "tab");
    assert_eq!(focused(vcx), control);
}

fn return_on_dismiss_gives_the_focus_back(
    vcx: &mut VisualTestContext,
    key: &str,
) -> Option<(Role, String)> {
    let mut last = None;
    for _ in 0..8 {
        let now = focused(vcx);
        if now == button("Dismiss") {
            break;
        }
        if now != button("Eject device") && now != button("Undo") {
            last = now;
        }
        press(vcx, key);
    }
    assert_eq!(focused(vcx), button("Dismiss"));
    press(vcx, "enter");
    assert!(last.is_some());
    the_dialog_has_the_focus_and_tab_goes_to(vcx, last.clone());
    last
}

fn remove_alert_under_a_toast(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Pressed) {
    let (view, vcx, ejected) = a_focused_button_of_a_toast(cx, "Eject device");
    update(&view, vcx, |v, _, cx| {
        v.state.book.ask_removal();
        cx.notify();
    });
    assert_eq!(focused(vcx), button("Remove book"));
    (view, vcx, ejected)
}

#[test]
fn return_on_dismiss_over_an_alert_gives_the_focus_back_to_the_alert() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = remove_alert_under_a_toast(&mut cx);
    shift_tab_to(vcx, "Dismiss");
    press(vcx, "enter");
    assert!(vcx.debug_bounds("toast").is_none());
    the_dialog_has_the_focus(vcx);
    press(vcx, "enter");
    assert!(asks(&view, vcx));
    the_dialog_has_the_focus_and_tab_goes_to(vcx, button("Remove book"));
    press(vcx, "escape");
    assert!(!asks(&view, vcx));
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
    let after = focused(vcx);
    assert!(after.is_some(), "a control has the focus after the alert");
    press(vcx, "escape");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

#[test]
fn the_button_of_the_alert_that_had_the_focus_last_gets_it_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = remove_alert_under_a_toast(&mut cx);
    let last = return_on_dismiss_gives_the_focus_back(vcx, "tab");
    assert_ne!(last, button("Remove book"));
    assert!(asks(&view, vcx));
}

#[test]
fn a_busy_line_over_an_alert_gives_the_focus_to_the_alert_and_then_back_to_the_toast() {
    let mut cx = TestAppContext::single();
    let (view, vcx, ejected) = remove_alert_under_a_toast(&mut cx);
    shift_tab_to(vcx, "Eject device");
    count_words_starts(&view, vcx);
    the_dialog_has_the_focus(vcx);
    count_words_ends(&view, vcx);
    assert_eq!(focused(vcx), button("Eject device"));
    count_words_starts(&view, vcx);
    press(vcx, "escape");
    assert!(!asks(&view, vcx));
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
    assert_eq!(ejected(), 0);
}

#[test]
fn the_focus_stays_in_the_alert_after_a_busy_line_if_the_user_pressed_tab() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = remove_alert_under_a_toast(&mut cx);
    shift_tab_to(vcx, "Dismiss");
    count_words_starts(&view, vcx);
    press(vcx, "tab");
    press(vcx, "tab");
    let moved = focused(vcx);
    assert_ne!(moved, button("Remove book"));
    count_words_ends(&view, vcx);
    assert_eq!(focused(vcx), moved);
}

#[test]
fn return_on_dismiss_over_the_edit_sheet_gives_the_focus_back_to_the_sheet() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = a_focused_button_of_a_toast(&mut cx, "Eject device");
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    return_on_dismiss_gives_the_focus_back(vcx, "shift-tab");
    press(vcx, "escape");
    assert!(!view.read_with(vcx, |v, _| v.edit_open()));
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
}

fn hold(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.dismiss_message(cx);
        v.hold_change("Held".into(), |_| Ok(()), |_, _, _| {}, |_, _| {}, cx);
    });
}

#[test]
fn return_on_undo_of_a_held_change_over_an_alert_gives_the_focus_back_to_the_alert() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = remove_alert_under_a_toast(&mut cx);
    hold(&view, vcx);
    shift_tab_to(vcx, "Undo");
    press(vcx, "enter");
    the_dialog_has_the_focus_and_tab_goes_to(vcx, button("Remove book"));
    assert!(asks(&view, vcx));
}

#[test]
fn a_held_change_that_ends_with_the_focus_gives_it_back_to_the_alert() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = remove_alert_under_a_toast(&mut cx);
    hold(&view, vcx);
    shift_tab_to(vcx, "Undo");
    for _ in 0..8 {
        update(&view, vcx, |v, _, cx| {
            v.hold_change("Next".into(), |_| Ok(()), |_, _, _| {}, |_, _| {}, cx);
        });
    }
    the_dialog_has_the_focus_and_tab_goes_to(vcx, button("Remove book"));
}

#[test]
fn return_on_dismiss_over_the_introduction_in_the_3d_library_gives_the_focus_back_to_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = toast_over_the_3d_library(&mut cx);
    vcx.dispatch_action(ryn_ui::menus::ShowIntroduction);
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.intro.is_some()));
    return_on_dismiss_gives_the_focus_back(vcx, "tab");
}

#[test]
fn return_on_dismiss_goes_to_the_window_if_the_books_of_the_send_do_not_show() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_devices(&mut cx, Devices::new(vec![kobo_with_id()]));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    assert!(tab_to(vcx, "Middlemarch", 40), "{:?}", focused(vcx));
    update(&view, vcx, |v, _, cx| v.send_to_device(cx));
    settle(vcx);
    assert_eq!(focused(vcx), button("Eject device"));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    assert!(tab_to(vcx, "Dismiss", 80), "{:?}", focused(vcx));
    press(vcx, "enter");
    let window_has_it = view.update_in(vcx, |v, window, cx| v.focus_handle(cx).is_focused(window));
    assert!(window_has_it, "{:?}", focused(vcx));
}

fn eject_alert_over_the_remove_alert(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Pressed) {
    let (view, vcx, ejected) = remove_alert_under_a_toast(cx);
    update(&view, vcx, |v, _, cx| {
        v.state.sync.devices[0].writing = true;
        cx.notify();
    });
    shift_tab_to(vcx, "Eject device");
    press(vcx, "enter");
    assert!(view.read_with(vcx, |v, _| v.state.sync.eject_alert));
    (view, vcx, ejected)
}

fn the_shortcut_opens_the_search(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    press(vcx, &shortcut("cmd-f"));
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::TextInput));
}

#[test]
fn the_keys_work_if_the_alert_closes_while_the_eject_runs() {
    let mut cx = TestAppContext::single();
    let (view, vcx, ejected) = eject_alert_over_the_remove_alert(&mut cx);
    assert!(press_to(vcx, "tab", 3, Role::Button, "Stop and eject"));
    // `press` lets the eject end before the next key.
    let ejects = vcx.update(|window, cx| {
        for key in ["enter", "tab", "escape"] {
            window.dispatch_keystroke(gpui::Keystroke::parse(key).unwrap(), cx);
            window.draw(cx).clear();
            window.draw(cx).clear();
        }
        view.read(cx).state.sync.ejects()
    });
    assert!(ejects);
    assert!(!asks(&view, vcx));
    settle(vcx);
    assert_eq!(ejected(), 1);
    the_shortcut_opens_the_search(&view, vcx);
}

#[test]
fn wait_in_the_eject_alert_gives_the_focus_back_to_the_alert_under_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx, ejected) = eject_alert_over_the_remove_alert(&mut cx);
    press(vcx, "escape");
    assert!(!view.read_with(vcx, |v, _| v.state.sync.eject_alert));
    assert!(asks(&view, vcx));
    the_dialog_has_the_focus_and_tab_goes_to(vcx, button("Remove book"));
    press(vcx, "escape");
    assert!(!asks(&view, vcx));
    assert_eq!(ejected(), 0);
    the_shortcut_opens_the_search(&view, vcx);
}

#[test]
fn a_message_in_place_of_the_focused_button_gives_the_focus_back_to_the_alert_in_one_move() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = remove_alert_under_a_toast(&mut cx);
    shift_tab_to(vcx, "Eject device");
    vcx.update(|window, _| window.a11y_take_focus_moves());
    update(&view, vcx, |v, _, cx| {
        v.state.notices.error("Another message".to_owned());
        cx.notify();
    });
    settle(vcx);
    assert!(vcx.debug_bounds("toast-eject").is_none());
    the_dialog_has_the_focus(vcx);
    let moves = vcx.update(|window, _| window.a11y_take_focus_moves());
    assert_eq!(moves.len(), 1);
    press(vcx, "escape");
    assert!(!asks(&view, vcx));
    the_shortcut_opens_the_search(&view, vcx);
}

#[test]
fn tab_goes_back_to_the_control_of_the_alert_after_the_button_of_the_toast_went() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = remove_alert_under_a_toast(&mut cx);
    let mut inside = focused(vcx);
    for _ in 0..6 {
        press(vcx, "tab");
        if focused(vcx) == button("Eject device") {
            break;
        }
        inside = focused(vcx);
    }
    assert_eq!(focused(vcx), button("Eject device"));
    update(&view, vcx, |v, _, cx| {
        v.state.notices.error("Another message".to_owned());
        cx.notify();
    });
    settle(vcx);
    the_dialog_has_the_focus_and_tab_goes_to(vcx, inside);
}

fn the_eject_alert_gives_the_focus_back(answer: &str, ejects: usize) {
    let mut cx = TestAppContext::single();
    let backend = Devices::new(vec![kobo_with_id()]);
    let ejected = backend.ejected.clone();
    let (view, vcx) = open_devices(&mut cx, backend);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    for _ in 0..3 {
        press(vcx, "tab");
    }
    let before = focused(vcx);
    assert_eq!(before.as_ref().map(|(role, _)| *role), Some(Role::Button));
    update(&view, vcx, |v, _, cx| v.send_to_device(cx));
    update(&view, vcx, |v, _, cx| {
        v.state.sync.devices[0].writing = true;
        cx.notify();
    });
    assert_eq!(focused(vcx), button("Eject device"));
    press(vcx, "enter");
    assert!(press_to(vcx, "tab", 3, Role::Button, answer));
    press(vcx, "enter");
    assert_eq!(focused(vcx), before);
    assert_eq!(*ejected.lock().unwrap(), ejects);
}

#[test]
fn wait_in_the_eject_alert_of_the_toast_gives_the_focus_back_to_the_page() {
    the_eject_alert_gives_the_focus_back("Wait", 0);
}

#[test]
fn stop_and_eject_in_the_eject_alert_of_the_toast_gives_the_focus_back_to_the_page() {
    the_eject_alert_gives_the_focus_back("Stop and eject", 1);
}

#[test]
fn an_eject_from_the_sidebar_leaves_the_focus_in_an_alert_that_opened_meanwhile() {
    let mut cx = TestAppContext::single();
    let backend = Devices::new(vec![kobo_with_id()]);
    let ejected = backend.ejected.clone();
    let (view, vcx) = open_devices(&mut cx, backend);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    assert!(press_to(vcx, "tab", 60, Role::Button, "Eject"));
    vcx.update(|window, cx| {
        window.dispatch_keystroke(gpui::Keystroke::parse("enter").unwrap(), cx);
        view.update(cx, |v, cx| {
            v.state.book.ask_removal();
            cx.notify();
        });
        window.draw(cx).clear();
        assert!(view.read(cx).state.sync.ejects());
    });
    settle(vcx);
    assert_eq!(*ejected.lock().unwrap(), 1);
    assert!(asks(&view, vcx));
    assert_eq!(focused(vcx), button("Remove book"));
}
