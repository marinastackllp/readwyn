use crate::book_remove_device::{MOUNT, nothing_of_middlemarch};
use crate::common;
use crate::common::book_remove_device::on_the_kobo;

use std::path::PathBuf;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::state::Screen;

pub(crate) fn a_kobo_that_holds(books: &[BookId], sync: Option<SyncPreview>) -> Fake {
    let mut fake = on_the_kobo(middlemarch_on_shelves());
    fake.contents = Some(DeviceContents {
        in_library: books.to_vec(),
        ..Default::default()
    });
    fake.sync = sync;
    fake
}

fn alert_open(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    let state = view.read_with(vcx, |v, _| v.state.book.confirm_send_again.is_some());
    if state {
        assert!(
            vcx.debug_bounds("send-again-alert").is_some(),
            "the alert shows while its state is open"
        );
    }
    state
}

fn ask(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (
    Entity<LibraryWindow>,
    &mut VisualTestContext,
    std::sync::Arc<std::sync::Mutex<Vec<BookId>>>,
) {
    let sent = fake.sent.clone();
    let (view, vcx) = open_page(cx, fake);
    choose_send(&view, vcx);
    (view, vcx, sent)
}

pub(crate) fn choose_send(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    click_on(vcx, "send-to-device-item");
}

#[test]
fn the_menu_item_asks_first_and_sends_nothing() {
    let mut cx = TestAppContext::single();
    let (view, vcx, sent) = ask(
        &mut cx,
        a_kobo_that_holds(&[BookId(1)], Some(nothing_of_middlemarch())),
    );
    assert!(alert_open(&view, vcx), "the alert opens");
    assert!(sent.lock().unwrap().is_empty(), "nothing goes yet");
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), None);
    let dialogs = names_of_role(vcx, Role::Dialog);
    assert!(
        dialogs
            .iter()
            .any(|d| d == "Send “Middlemarch” to Kobo Clara 2E again?"),
        "{dialogs:?}"
    );
    assert!(
        press_to(vcx, "tab", 1, Role::Button, "Sync first, then send"),
        "Tab reaches the default button first: {:?}",
        focused(vcx)
    );
}

#[test]
fn cancel_and_escape_close_the_alert_and_send_nothing() {
    let mut cx = TestAppContext::single();
    let (view, vcx, sent) = ask(&mut cx, a_kobo_that_holds(&[BookId(1)], None));
    assert!(
        press_to(vcx, "tab", 4, Role::Button, "Cancel"),
        "Tab reaches Cancel: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    assert!(!alert_open(&view, vcx), "Cancel closes the alert");

    choose_send(&view, vcx);
    assert!(alert_open(&view, vcx), "the alert opens again");
    press(vcx, "escape");
    assert!(!alert_open(&view, vcx), "Escape closes the alert");
    assert!(sent.lock().unwrap().is_empty());
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
}

#[test]
fn send_without_syncing_sends_the_book_once() {
    let mut cx = TestAppContext::single();
    let fake = a_kobo_that_holds(&[BookId(1)], Some(nothing_of_middlemarch()));
    let syncs = fake.syncs_read.clone();
    let (view, vcx, sent) = ask(&mut cx, fake);
    assert!(
        press_to(vcx, "tab", 4, Role::Button, "Send without syncing"),
        "Tab reaches the button: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    assert!(!alert_open(&view, vcx), "the alert closes");
    assert!(syncs.lock().unwrap().is_empty(), "no sync");
    assert_eq!(*sent.lock().unwrap(), vec![BookId(1)]);
}

#[test]
fn the_default_button_syncs_first_and_then_sends_the_book() {
    let mut cx = TestAppContext::single();
    let fake = a_kobo_that_holds(&[BookId(1)], Some(nothing_of_middlemarch()));
    let syncs = fake.syncs_read.clone();
    let (view, vcx, sent) = ask(&mut cx, fake);
    assert!(press_to(
        vcx,
        "tab",
        1,
        Role::Button,
        "Sync first, then send"
    ));
    press(vcx, "enter");
    assert!(!alert_open(&view, vcx), "the alert closes");
    assert_eq!(*syncs.lock().unwrap(), [PathBuf::from(MOUNT)]);
    assert_eq!(*sent.lock().unwrap(), vec![BookId(1)]);
}

#[test]
fn a_sync_first_that_fails_sends_nothing_and_says_so() {
    let mut cx = TestAppContext::single();
    let (view, vcx, sent) = ask(&mut cx, a_kobo_that_holds(&[BookId(1)], None));
    assert!(press_to(
        vcx,
        "tab",
        1,
        Role::Button,
        "Sync first, then send"
    ));
    press(vcx, "enter");
    assert!(!alert_open(&view, vcx), "the alert closes");
    assert!(
        sent.lock().unwrap().is_empty(),
        "nothing goes to the device"
    );
    let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    let text = format!("{message:?}");
    assert!(
        text.contains("did not complete, so Kobo Clara 2E did not change"),
        "{text}"
    );
}

#[test]
fn a_very_long_title_with_larger_text_keeps_each_button_in_the_window() {
    let mut cx = TestAppContext::single();
    let books = a_kobo_that_holds(&[BookId(1)], Some(nothing_of_middlemarch()));
    let title = "Middlemarch, a Study of Provincial Life ".repeat(8);
    books.details.lock().unwrap()[0].row.title = title.trim().into();
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = LargerText::Percent200;
    let (view, vcx) = open(&mut cx, books, appearance, 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.ask_send_again(false, w, cx));
    assert!(alert_open(&view, vcx), "the alert opens");
    let window = vcx.update(|window, _| window.viewport_size());
    for part in [
        "send-again-alert",
        "alert-send-again-sync-first",
        "alert-send-again-now",
        "alert-cancel",
    ] {
        let at = bounds(vcx, part);
        assert!(
            at.top() >= gpui::px(0.) && at.bottom() <= window.height,
            "{part} at {at:?} in {window:?}"
        );
    }
    let words = bounds(vcx, "alert-words");
    let buttons = bounds(vcx, "alert-send-again-sync-first");
    assert!(f(words.size.height) >= 60., "room to read: {words:?}");
    assert!(words.bottom() <= buttons.top(), "{words:?} {buttons:?}");
}

#[test]
fn a_book_that_is_not_on_the_device_goes_at_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx, sent) = ask(&mut cx, a_kobo_that_holds(&[], None));
    assert!(!alert_open(&view, vcx), "no alert");
    assert_eq!(*sent.lock().unwrap(), vec![BookId(1)]);
}
