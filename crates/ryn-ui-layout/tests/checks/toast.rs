//! The toast at the foot of the window: a long message wraps inside it.
//!
//! The toast after a send: its check, Eject, Escape, and the focus.

use crate::common;

use std::sync::{Arc, Mutex};

use common::*;
use gpui::TestAppContext;
use gpui::accesskit::Role;
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::Screen;

fn toast(message: &str) -> (gpui::Bounds<gpui::Pixels>, gpui::Bounds<gpui::Pixels>) {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let message = message.to_owned();
    update(&view, vcx, move |v, _, cx| {
        v.state.notices.message = Some(message);
        v.state.notices.is_error = true;
        cx.notify();
    });
    (bounds(vcx, "toast"), bounds(vcx, "toast-text"))
}

#[test]
fn a_long_message_wraps_inside_the_toast() {
    let (toast, text) = toast(
        "Could not import /Users/someone/Library/Mobile Documents/com~apple~CloudDocs/Books/Some Very Long Folder Name/A Very Long Book File Name.epub: the file is not a valid EPUB container",
    );
    assert!(f(toast.size.width) <= 640.5, "{toast:?}");
    assert!(text.right() <= toast.right(), "{text:?} in {toast:?}");
    assert!(text.bottom() <= toast.bottom(), "{text:?} in {toast:?}");
    // At least two lines of text and the padding.
    assert!(f(toast.size.height) >= 2. * 20. + 20., "{toast:?}");
}

#[test]
fn a_short_message_keeps_the_toast_one_line_high_and_as_wide_as_the_text() {
    let (toast, text) = toast("Added 2 books. 1 already in the library.");
    assert!(f(toast.size.height) < 2. * 20. + 20., "{toast:?}");
    assert!(f(toast.size.width) < 600., "{toast:?}");
    assert!(text.right() <= toast.right());
}

/// A backend with a Kobo that takes a book, and whose eject does not end: a write still
/// runs, and the backend gives up after its wait.
struct BusyKobo {
    ejects: Arc<Mutex<usize>>,
}

impl ryn_api::PartialBackend for BusyKobo {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home library")])
    }
    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        Ok(vec![row(1, "Walden", &["Henry David Thoreau"])])
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets::default())
    }
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("This Mac"))
    }
    fn book(&self, _: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        if book == BookId(1) {
            Ok(detail(row(1, "Walden", &["Henry David Thoreau"])))
        } else {
            Err(ApiError::other("no book"))
        }
    }
    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        Ok(vec![kobo_with_id()])
    }
    fn sync_counts(&self, _: &LibraryId, _: &std::path::Path) -> ApiResult<SyncCounts> {
        let count = |changes| ChangeCount { changes, books: 1 };
        Ok(SyncCounts {
            from_device: count(0),
            to_device: count(1),
        })
    }
    fn device_books(&self, _: &LibraryId) -> ApiResult<DeviceContents> {
        Ok(DeviceContents::default())
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn eject_device(&self, _: &std::path::Path) -> ApiResult<()> {
        *self.ejects.lock().unwrap() += 1;
        Err(ApiError::other(STILL_WRITING))
    }
    fn send_to_device(&self, _: &LibraryId, books: &[BookId]) -> ApiResult<SendReport> {
        Ok(SendReport {
            copied: books.to_vec(),
            ..Default::default()
        })
    }
}

const STILL_WRITING: &str = "The device is still busy. Try again in a moment.";

/// Return on "Eject device" of the toast removes the button at once. The focus goes back to
/// the control that had it before the toast as the eject starts, and the toast says the end
/// of the eject: otherwise the focus falls to the window ("Readwyn frame"), and it does not
/// come back if the eject does not end.
#[test]
fn eject_of_the_toast_gives_the_focus_back_as_it_starts() {
    let mut cx = TestAppContext::single();
    let ejects = Arc::new(Mutex::new(0));
    let backend: Arc<dyn Backend> = Arc::new(BusyKobo {
        ejects: ejects.clone(),
    });
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (view, vcx) = cx.add_window_view(move |window, cx| LibraryWindow::new(backend, window, cx));
    vcx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(800.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    assert!(
        press_to(vcx, "tab", 120, Role::Button, "Continue reading Walden"),
        "Tab reaches Continue reading Walden: {:?} in {:?}",
        focused(vcx),
        names_of_role(vcx, Role::Button)
    );
    update(&view, vcx, |v, _, cx| v.send_to_device(cx));
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Eject device".to_owned())),
        "Eject device of the toast has the focus"
    );
    press(vcx, "enter");
    assert_eq!(*ejects.lock().unwrap(), 1);
    let now = focused(vcx);
    assert!(
        now.as_ref().is_some_and(
            |(role, said)| *role == Role::Button && said.starts_with("Continue reading Walden")
        ),
        "the focus goes back to Continue reading Walden: {now:?}"
    );
    let alerts = names_of_role(vcx, Role::Alert);
    assert!(
        alerts.iter().any(|a| a.contains(STILL_WRITING)),
        "the toast says that the eject did not end: {alerts:?}"
    );
}

// "Eject device" in the toast after a send (BookSentEject.dc.html).
/// After "Send to device", the toast offers "Eject device" with the focus on it. Return
/// ejects; the toast then says that the device can be unplugged, with Dismiss only, and the
/// focus goes back to where it was before the toast.
#[test]
fn the_toast_after_a_send_offers_eject_with_the_focus() {
    let mut cx = TestAppContext::single();
    let backend = Devices::new(vec![kobo_with_id()]);
    let ejected = backend.ejected.clone();
    let (view, vcx) = open_devices(&mut cx, backend);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    let before = vcx.update(|window, cx| window.focused(cx));
    update(&view, vcx, |v, _, cx| v.send_to_device(cx));
    settle(vcx);
    let toast = find_node(vcx, Role::Status, "Copied to the device");
    assert!(toast.is_some(), "the toast of the send");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Eject device".to_owned())),
        "Eject device of the toast has the focus"
    );
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(*ejected.lock().unwrap(), 1);
    assert!(find_node(vcx, Role::Status, "Ejected Kobo Clara 2E").is_some());
    assert!(find_node(vcx, Role::Button, "Eject device").is_none());
    assert!(find_node(vcx, Role::Button, "Dismiss").is_some());
    let after = vcx.update(|window, cx| window.focused(cx));
    assert_eq!(after, before, "the focus goes back where it was");
}

/// Escape on the toast that offers "Eject device" closes it and gives the focus back.
#[test]
fn escape_on_the_toast_of_a_send_closes_it() {
    let mut cx = TestAppContext::single();
    let backend = Devices::new(vec![kobo_with_id()]);
    let ejected = backend.ejected.clone();
    let (view, vcx) = open_devices(&mut cx, backend);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    let before = vcx.update(|window, cx| window.focused(cx));
    update(&view, vcx, |v, _, cx| v.send_to_device(cx));
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Eject device".to_owned()))
    );
    press(vcx, "tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Dismiss".to_owned())));
    press(vcx, "escape");
    assert!(find_node(vcx, Role::Status, "Copied to the device").is_none());
    assert_eq!(*ejected.lock().unwrap(), 0);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
    let after = vcx.update(|window, cx| window.focused(cx));
    assert_eq!(after, before, "the focus goes back where it was");
}

/// Opens the window, ends a send with `report`, and returns the bounds of the check of
/// the toast, if the toast draws one, and of the text of the toast.
fn toast_after_send(
    report: SendReport,
) -> (
    Option<gpui::Bounds<gpui::Pixels>>,
    gpui::Bounds<gpui::Pixels>,
) {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, move |v, _, cx| {
        v.sent_to_device(report);
        cx.notify();
    });
    (vcx.debug_bounds("toast-check"), bounds(vcx, "toast-text"))
}

#[test]
fn the_toast_of_a_send_that_copied_the_book_has_the_check_before_its_text() {
    let (check, text) = toast_after_send(SendReport {
        copied: vec![BookId(1)],
        ..Default::default()
    });
    let check = check.expect("the toast of a copied book draws the check");
    assert!(check.right() <= text.left(), "{check:?} before {text:?}");
    assert!(
        check.top() >= text.top() - gpui::px(4.) && check.bottom() <= text.bottom() + gpui::px(4.),
        "{check:?} on the line of {text:?}"
    );
}

#[test]
fn the_toast_of_a_send_that_copied_nothing_has_no_check() {
    let (check, _) = toast_after_send(SendReport::default());
    assert!(check.is_none(), "{check:?}");
    let (check, _) = toast_after_send(SendReport {
        copied: vec![BookId(1)],
        skipped: vec![(BookId(2), "not an EPUB".into())],
        ..Default::default()
    });
    assert!(check.is_none(), "{check:?}");
}
