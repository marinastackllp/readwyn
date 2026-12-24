use crate::common;

use std::path::PathBuf;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::{Menu, MenuSpot};
use ryn_view::state::Screen;

const MOUNT: &str = "/Volumes/KOBOeReader";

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
        other_program: false,
    }];
    books
}

fn removals(books: &Fake) -> common::Shared<(BookId, PathBuf)> {
    books.removed_from_device.clone()
}

fn alert_open(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    let state = view.read_with(vcx, |v, _| v.state.book.confirm_device_removal.is_some());
    if state {
        assert!(
            vcx.debug_bounds("remove-device-alert").is_some(),
            "the alert shows while its state is open"
        );
    }
    state
}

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

fn ask_from_a_right_click(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    book: BookId,
    item: &'static str,
) {
    let at = MenuSpot::Pointer(400, 300);
    update(view, vcx, |v, _, cx| v.open_book_menu(book, at, cx));
    let item = bounds(vcx, item);
    vcx.simulate_click(item.center(), Modifiers::none());
    settle(vcx);
}

const ALERTS: [(&str, &str); 2] = [
    (
        "remove-from-device-item",
        "Remove “Persuasion” from Kobo Clara 2E?",
    ),
    ("remove-item", "Remove “Persuasion” from Home library?"),
];

#[test]
fn an_alert_of_a_right_click_stays_when_the_list_leaves_its_book_out() {
    for (item, title) in ALERTS {
        let mut cx = TestAppContext::single();
        let mut books = on_the_kobo(two_books());
        books.rows.retain(|row| row.id != BookId(2));
        let (view, vcx) = open_with(&mut cx, books);
        ask_from_a_right_click(&view, vcx, BookId(2), item);
        assert_eq!(names_of_role(vcx, Role::Dialog), [title]);
        update(&view, vcx, |v, _, cx| v.refresh(cx));
        assert_eq!(names_of_role(vcx, Role::Dialog), [title]);
    }
}

#[test]
fn an_alert_of_a_book_that_is_gone_does_not_open_for_the_next_book() {
    for (item, title) in ALERTS {
        let mut cx = TestAppContext::single();
        let books = on_the_kobo(two_books());
        let details = books.details.clone();
        let (view, vcx) = open_with(&mut cx, books);
        ask_from_a_right_click(&view, vcx, BookId(2), item);
        assert_eq!(names_of_role(vcx, Role::Dialog), [title]);
        details.lock().unwrap().retain(|d| d.row.id != BookId(2));
        update(&view, vcx, |v, _, cx| v.refresh(cx));
        assert_eq!(names_of_role(vcx, Role::Dialog), [""; 0], "{item}");

        let at = MenuSpot::Pointer(400, 300);
        update(&view, vcx, |v, _, cx| v.open_book_menu(BookId(1), at, cx));
        assert!(
            find_node(vcx, Role::Menu, "").is_some(),
            "the menu of the next book shows"
        );
        assert_eq!(names_of_role(vcx, Role::Dialog), [""; 0], "{item}");
    }
}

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
        placed_highlights: 0,
        notice: None,
    }
}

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

#[test]
fn a_sync_first_that_fails_removes_nothing_and_says_so() {
    let mut cx = TestAppContext::single();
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

#[test]
fn the_line_of_the_device_under_the_cover_is_17_px_high() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page(&mut cx, on_the_kobo(middlemarch_on_shelves()));
    let line = bounds(vcx, "book-on-device");
    assert_eq!(f(line.size.height), 17., "{line:?}");
}
