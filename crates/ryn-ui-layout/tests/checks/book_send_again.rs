//! The alert of "Send to device again" (`BookSendAgain.dc.html`): the item of the "…" menu
//! of a book on the device asks first. The default button syncs Device → Readwyn first and
//! sends only after that sync; "Send without syncing" sends at once; Cancel and Escape send
//! nothing.

use crate::common;

use std::path::PathBuf;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::state::Screen;

const MOUNT: &str = "/Volumes/KOBOeReader";

/// The Kobo Clara 2E is connected, and holds Middlemarch. Its preview of Device → Readwyn
/// is `sync`.
fn on_the_kobo(sync: Option<SyncPreview>) -> Fake {
    let mut books = middlemarch_on_shelves();
    books.devices = vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from(MOUNT),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }];
    books.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        ..Default::default()
    });
    books.sync = sync;
    books
}

/// A preview of Device → Readwyn of the Kobo with no change of Middlemarch.
fn nothing_of_middlemarch() -> SyncPreview {
    SyncPreview {
        id: 1,
        direction: SyncDirection::FromDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: Vec::new(),
        notes: Vec::new(),
        left_out: Vec::new(),
        left_out_rows: Vec::new(),
        unread_highlights: Vec::new(),
        notice: None,
    }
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

/// The page of Middlemarch with "More actions" open, then a click on "Send to device
/// again".
fn ask(
    cx: &mut TestAppContext,
    sync: Option<SyncPreview>,
) -> (
    Entity<LibraryWindow>,
    &mut VisualTestContext,
    std::sync::Arc<std::sync::Mutex<Vec<BookId>>>,
) {
    let books = on_the_kobo(sync);
    let sent = books.sent.clone();
    let (view, vcx) = open_page(cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    let item = bounds(vcx, "send-to-device-item");
    vcx.simulate_click(item.center(), Modifiers::none());
    settle(vcx);
    (view, vcx, sent)
}

/// The item of the menu opens the alert, which names the book and the device, takes the
/// focus, and sends nothing yet. Its first button is the default button.
#[test]
fn the_menu_item_asks_first_and_sends_nothing() {
    let mut cx = TestAppContext::single();
    let (view, vcx, sent) = ask(&mut cx, Some(nothing_of_middlemarch()));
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
fn escape_closes_the_alert_and_sends_nothing() {
    let mut cx = TestAppContext::single();
    let (view, vcx, sent) = ask(&mut cx, Some(nothing_of_middlemarch()));
    press(vcx, "escape");
    settle(vcx);
    assert!(!alert_open(&view, vcx), "Escape closes the alert");
    assert!(sent.lock().unwrap().is_empty());
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
}

#[test]
fn cancel_closes_the_alert_and_sends_nothing() {
    let mut cx = TestAppContext::single();
    let (view, vcx, sent) = ask(&mut cx, Some(nothing_of_middlemarch()));
    assert!(
        press_to(vcx, "tab", 4, Role::Button, "Cancel"),
        "Tab reaches Cancel: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    settle(vcx);
    assert!(!alert_open(&view, vcx), "Cancel closes the alert");
    assert!(sent.lock().unwrap().is_empty());
}

#[test]
fn send_without_syncing_sends_the_book_once() {
    let mut cx = TestAppContext::single();
    // Without a preview, a sync gives an error: this button reads nothing from the device.
    let (view, vcx, sent) = ask(&mut cx, None);
    assert!(
        press_to(vcx, "tab", 4, Role::Button, "Send without syncing"),
        "Tab reaches the button: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    settle(vcx);
    assert!(!alert_open(&view, vcx), "the alert closes");
    assert_eq!(*sent.lock().unwrap(), vec![BookId(1)]);
}

#[test]
fn the_default_button_syncs_first_and_then_sends_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx, sent) = ask(&mut cx, Some(nothing_of_middlemarch()));
    assert!(press_to(
        vcx,
        "tab",
        1,
        Role::Button,
        "Sync first, then send"
    ));
    press(vcx, "enter");
    settle(vcx);
    assert!(!alert_open(&view, vcx), "the alert closes");
    assert_eq!(*sent.lock().unwrap(), vec![BookId(1)]);
}

/// A sync first that does not complete stops the send, and the message says why.
#[test]
fn a_sync_first_that_fails_sends_nothing_and_says_so() {
    let mut cx = TestAppContext::single();
    let (view, vcx, sent) = ask(&mut cx, None);
    assert!(press_to(
        vcx,
        "tab",
        1,
        Role::Button,
        "Sync first, then send"
    ));
    press(vcx, "enter");
    settle(vcx);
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

/// A book that is not on the device goes at once, without the alert.
#[test]
fn a_book_that_is_not_on_the_device_goes_at_once() {
    let mut cx = TestAppContext::single();
    let mut books = on_the_kobo(None);
    books.contents = Some(DeviceContents::default());
    let sent = books.sent.clone();
    let (view, vcx) = open_page(&mut cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    let item = bounds(vcx, "send-to-device-item");
    vcx.simulate_click(item.center(), Modifiers::none());
    settle(vcx);
    assert!(!alert_open(&view, vcx), "no alert");
    assert_eq!(*sent.lock().unwrap(), vec![BookId(1)]);
}
