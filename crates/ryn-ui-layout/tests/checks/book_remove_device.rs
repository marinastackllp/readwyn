//! The alert of "Remove from device" (`BookRemoveFromDevice.dc.html`): the item of the "…"
//! menu and the button of the Details tab ask first. The default button syncs Device →
//! Readwyn first and removes the copy only after that sync; the danger button removes it
//! at once; Cancel and Escape remove nothing.

use crate::common;

use std::path::PathBuf;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::state::Screen;

const MOUNT: &str = "/Volumes/KOBOeReader";

/// The Kobo Clara 2E is connected, and holds a copy of each book as KEPUB.
fn on_the_kobo(mut books: Fake) -> Fake {
    books.devices = vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from(MOUNT),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }];
    books.device_files = vec![DeviceFile {
        key: "kobo:1".into(),
        device_name: "Kobo Clara 2E".into(),
        mount: MOUNT.into(),
        path: "Readwyn/Middlemarch.kepub.epub".into(),
        format: DeviceFileFormat::Kepub,
        size: 1_900_000,
        sent: Some(Timestamp(1_791_000_000_000)),
    }];
    books
}

/// The calls of `remove_from_device` so far.
fn removals(books: &Fake) -> common::Shared<(BookId, PathBuf)> {
    books.removed_from_device.clone()
}

fn alert_open(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    let state = view.read_with(vcx, |v, _| v.state.book.confirm_device_removal.is_some());
    // The bounds of a frame stay in `debug_bounds` after the element goes: only an open
    // alert can be checked by its bounds.
    if state {
        assert!(
            vcx.debug_bounds("remove-device-alert").is_some(),
            "the alert shows while its state is open"
        );
    }
    state
}

/// The page of Middlemarch with "More actions" open, then a click on "Remove from device".
fn ask_from_the_page_menu(
    cx: &mut TestAppContext,
) -> (
    Entity<LibraryWindow>,
    &mut VisualTestContext,
    common::Shared<(BookId, PathBuf)>,
) {
    let books = on_the_kobo(middlemarch_on_shelves());
    let removed = removals(&books);
    let (view, vcx) = open_page(cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    let item = bounds(vcx, "remove-from-device-item");
    vcx.simulate_click(item.center(), Modifiers::none());
    settle(vcx);
    (view, vcx, removed)
}

/// The item of the menu opens the alert, which names the book and the device, takes the
/// focus, and removes nothing yet.
#[test]
fn the_menu_item_asks_first_and_removes_nothing() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removed) = ask_from_the_page_menu(&mut cx);
    assert!(alert_open(&view, vcx), "the alert opens");
    assert!(removed.lock().unwrap().is_empty(), "nothing goes yet");
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), None);
    let dialogs = names_of_role(vcx, Role::Dialog);
    assert!(
        dialogs
            .iter()
            .any(|d| d == "Remove “Middlemarch” from Kobo Clara 2E?"),
        "{dialogs:?}"
    );
    // The alert has the focus: Tab stays in it, on its three buttons. The first is the
    // default button, under the tag "Experimental".
    assert!(
        press_to(vcx, "tab", 1, Role::Button, "Sync first, then remove"),
        "Tab reaches the default button first: {:?}",
        focused(vcx)
    );
    assert!(
        drawn(vcx, "experimental-tag".into()),
        "the tag Experimental shows"
    );
    assert!(
        press_to(vcx, "tab", 4, Role::Button, "Cancel"),
        "Tab reaches Cancel of the alert: {:?}",
        focused(vcx)
    );
    assert!(alert_open(&view, vcx));
}

#[test]
fn cancel_closes_the_alert_and_removes_nothing() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removed) = ask_from_the_page_menu(&mut cx);
    assert!(
        press_to(vcx, "tab", 4, Role::Button, "Cancel"),
        "Tab reaches Cancel: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    settle(vcx);
    assert!(!alert_open(&view, vcx), "Cancel closes the alert");
    assert!(removed.lock().unwrap().is_empty());
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
}

#[test]
fn escape_closes_the_alert_and_removes_nothing() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removed) = ask_from_the_page_menu(&mut cx);
    press(vcx, "escape");
    settle(vcx);
    assert!(!alert_open(&view, vcx), "Escape closes the alert");
    assert!(removed.lock().unwrap().is_empty());
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
}

#[test]
fn the_danger_button_removes_the_copy_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removed) = ask_from_the_page_menu(&mut cx);
    assert!(
        press_to(vcx, "tab", 4, Role::Button, "Remove without syncing"),
        "Tab reaches the danger button: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    settle(vcx);
    assert!(!alert_open(&view, vcx), "the alert closes");
    assert_eq!(
        *removed.lock().unwrap(),
        vec![(BookId(1), PathBuf::from(MOUNT))]
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
}

/// The menu of a book over the library asks first too: the alert shows over the library,
/// which stays, and Escape closes it.
#[test]
fn the_menu_over_the_library_asks_first_and_the_library_stays() {
    let mut cx = TestAppContext::single();
    let books = on_the_kobo(Fake::new(numbered_books(8)));
    let removed = removals(&books);
    let (view, vcx) = open(&mut cx, books, Appearance::default(), 1280., 800.);
    let at = tile(vcx, 2).center();
    vcx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    vcx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    settle(vcx);
    let item = bounds(vcx, "remove-from-device-item");
    vcx.simulate_click(item.center(), Modifiers::none());
    settle(vcx);
    assert!(alert_open(&view, vcx), "the alert shows over the library");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    assert!(removed.lock().unwrap().is_empty(), "nothing goes yet");

    press(vcx, "escape");
    settle(vcx);
    assert!(!alert_open(&view, vcx), "Escape closes the alert");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    assert!(removed.lock().unwrap().is_empty());
}

/// The page of Middlemarch, whose copy is on the Kobo, with the alert of "Remove from
/// device" open and the focus on its default button "Sync first, then remove". The preview
/// of Device → Readwyn of the Kobo is `sync`.
fn ask_with_the_sync(
    cx: &mut TestAppContext,
    sync: Option<SyncPreview>,
) -> (
    Entity<LibraryWindow>,
    &mut VisualTestContext,
    common::Shared<(BookId, PathBuf)>,
) {
    let mut books = on_the_kobo(middlemarch_on_shelves());
    books.sync = sync;
    let removed = removals(&books);
    let (view, vcx) = open_page(cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    let item = bounds(vcx, "remove-from-device-item");
    vcx.simulate_click(item.center(), Modifiers::none());
    settle(vcx);
    assert!(
        press_to(vcx, "tab", 4, Role::Button, "Sync first, then remove"),
        "Tab reaches the default button: {:?}",
        focused(vcx)
    );
    (view, vcx, removed)
}

/// A preview of Device → Readwyn of the Kobo with no change of Middlemarch: the sync first
/// applies nothing.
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

/// The default button reads the device first, and then removes the copy.
#[test]
fn the_default_button_syncs_first_and_then_removes_the_copy() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removed) = ask_with_the_sync(&mut cx, Some(nothing_of_middlemarch()));
    press(vcx, "enter");
    settle(vcx);
    assert!(!alert_open(&view, vcx), "the alert closes");
    assert_eq!(
        *removed.lock().unwrap(),
        vec![(BookId(1), PathBuf::from(MOUNT))]
    );
}

/// A sync first that does not complete stops the removal: the copy stays, and the message
/// says why.
#[test]
fn a_sync_first_that_fails_removes_nothing_and_says_so() {
    let mut cx = TestAppContext::single();
    // The Fake has no preview: the sync gives an error.
    let (view, vcx, removed) = ask_with_the_sync(&mut cx, None);
    press(vcx, "enter");
    settle(vcx);
    assert!(!alert_open(&view, vcx), "the alert closes");
    assert!(removed.lock().unwrap().is_empty(), "the copy stays");
    let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    let text = format!("{message:?}");
    assert!(
        text.contains("did not complete, so Kobo Clara 2E did not change"),
        "{text}"
    );
}

/// The line under the cover is 17 px high (`.sm` of `Book.dc.html`), not the 20 px of the
/// body text.
#[test]
fn the_line_of_the_device_under_the_cover_is_17_px_high() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page(&mut cx, on_the_kobo(middlemarch_on_shelves()));
    let line = bounds(vcx, "book-on-device");
    assert_eq!(f(line.size.height), 17., "{line:?}");
}
