use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::failure::already_said;
use ryn_view::state::Screen;

fn toast(message: &str) -> (gpui::Bounds<gpui::Pixels>, gpui::Bounds<gpui::Pixels>) {
    toast_in(message, 1280., 800.)
}

fn toast_in(
    message: &str,
    width: f32,
    height: f32,
) -> (gpui::Bounds<gpui::Pixels>, gpui::Bounds<gpui::Pixels>) {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), width, height);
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
    assert!(f(toast.size.height) >= 2. * 20. + 20., "{toast:?}");
}

/// 1280 × 800 with Larger text at 200 % leaves the content 640 × 400 with the rail.
#[test]
fn a_long_message_keeps_a_margin_at_each_side_of_a_narrow_window() {
    const RAIL: f32 = 56.;
    let longest_of_a_failed_step = "Die Änderungen der Synchronisierung konnten nicht geladen werden. Der Datenträger ist schreibgeschützt, daher kann Readwyn nichts darauf speichern. Hebe den Schreibschutz des Datenträgers auf und versuche es dann erneut.";
    for message in [
        "The download stopped: the disk is full. Make space on the disk. 3 of 12 books are in Home library.",
        longest_of_a_failed_step,
    ] {
        let (toast, text) = toast_in(message, 640., 400.);
        assert!(f(toast.left()) >= RAIL + 16., "{toast:?} beside the rail");
        assert!(f(toast.right()) <= 640. - 16., "{toast:?}");
        assert!(
            f(toast.top()) >= 0. && f(toast.bottom()) <= 400.,
            "{toast:?}"
        );
        assert!(text.bottom() <= toast.bottom(), "{text:?} in {toast:?}");
    }
}

#[test]
fn a_short_message_keeps_the_toast_one_line_high_and_as_wide_as_the_text() {
    let (toast, text) = toast("Added 2 books. 1 already in the library.");
    assert!(f(toast.size.height) < 2. * 20. + 20., "{toast:?}");
    assert!(f(toast.size.width) < 600., "{toast:?}");
    assert!(text.right() <= toast.right());
}

struct BusyKobo {
    ejects: Arc<Mutex<usize>>,
}

impl ryn_api::PartialBackend for BusyKobo {
    fn services(&self) -> ryn_api::ApiResult<Vec<ryn_api::ServiceInfo>> {
        Ok(Vec::new())
    }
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
    update(&view, vcx, |v, window, cx| v.eject_device(window, cx));
    assert_eq!(*ejects.lock().unwrap(), 2, "a failed eject starts again");
}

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
fn the_toast_of_a_send_has_the_check_before_its_text_if_each_book_was_copied() {
    let copied = SendReport {
        copied: vec![BookId(1)],
        ..Default::default()
    };
    let (check, text) = toast_after_send(copied.clone());
    let check = check.expect("the toast of a copied book draws the check");
    assert!(check.right() <= text.left(), "{check:?} before {text:?}");
    assert!(
        check.top() >= text.top() - px(4.) && check.bottom() <= text.bottom() + px(4.),
        "{check:?} on the line of {text:?}"
    );

    let (nothing, _) = toast_after_send(SendReport::default());
    assert!(nothing.is_none(), "no book was copied: {nothing:?}");
    let (part, _) = toast_after_send(SendReport {
        skipped: vec![(BookId(2), "not an EPUB".into())],
        ..copied
    });
    assert!(part.is_none(), "a book was skipped: {part:?}");
}

fn a_library_that_takes_books() -> Fake {
    let fake = two_books();
    *fake.add_answer.lock().unwrap() = Some(Ok(AddReport {
        added: vec![BookId(1)],
        ..AddReport::default()
    }));
    fake
}

fn add_a_book(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.add_files(LibraryId("home".into()), vec!["/books/a.epub".into()], cx)
    });
    assert!(message(view, vcx).is_some(), "the toast of the add");
}

fn message(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| v.state.notices.message.clone())
}

fn wait(vcx: &mut VisualTestContext, seconds: u64) {
    vcx.executor().advance_clock(Duration::from_secs(seconds));
    settle(vcx);
}

fn text_of_the_field(vcx: &mut VisualTestContext) -> Option<String> {
    press(vcx, &shortcut("cmd-a"));
    press(vcx, &shortcut("cmd-c"));
    vcx.read_from_clipboard().and_then(|item| item.text())
}

#[test]
fn a_toast_goes_by_itself_after_a_click_dismissed_the_one_before() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, a_library_that_takes_books());
    let sort = view.read_with(vcx, |v, _| v.state.library.query.sort);
    assert_ne!(sort, SortKey::DateAdded);
    add_a_book(&view, vcx);
    let dismiss = bounds(vcx, "toast-dismiss").center();
    vcx.simulate_mouse_move(dismiss, None, Modifiers::none());
    settle(vcx);
    wait(vcx, 6);
    assert!(
        message(&view, vcx).is_some(),
        "the toast stays under the pointer"
    );
    vcx.simulate_click(dismiss, Modifiers::none());
    settle(vcx);
    assert_eq!(message(&view, vcx), None);
    vcx.simulate_mouse_move(point(px(2.), px(2.)), None, Modifiers::none());
    settle(vcx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    add_a_book(&view, vcx);
    wait(vcx, 6);
    assert_eq!(message(&view, vcx), None, "the toast goes by itself");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.library.query.sort),
        sort,
        "the sort of the user is back"
    );
}

#[test]
fn a_click_on_the_toast_leaves_the_focus_where_it_was() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, a_library_that_takes_books());
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.focus_review(window, cx));
    for (part, typed) in [("toast-dismiss", "calm"), ("toast-text", "clear")] {
        update(&view, vcx, |v, _, cx| {
            v.state.notices.info("Added 1 book to Home library.");
            cx.notify();
        });
        click_on(vcx, part);
        assert_eq!(message(&view, vcx), None, "{part}");
        type_text(vcx, typed);
        assert_eq!(text_of_the_field(vcx).as_deref(), Some(typed), "{part}");
    }
    press(vcx, &shortcut("cmd-f"));
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::Library,
        "the keys of the window work"
    );
}

#[test]
fn return_on_dismiss_leaves_the_keys_of_the_window_working() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, a_library_that_takes_books());
    add_a_book(&view, vcx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    assert!(tab_to_named(vcx, "Dismiss", 150), "{:?}", focused(vcx));
    press(vcx, "enter");
    assert_eq!(message(&view, vcx), None);
    press(vcx, &shortcut("cmd-f"));
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

#[test]
fn return_on_undo_leaves_the_keys_of_the_window_working() {
    let mut cx = TestAppContext::single();
    let noted = anchored("tea", 5, 19, HighlightColor::Pink);
    let (view, vcx) = open_with(&mut cx, annotated_middlemarch(vec![noted]));
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, window, cx| {
        v.delete_annotation_in(0, window, cx)
    });
    assert!(tab_to_named(vcx, "Undo", 150), "{:?}", focused(vcx));
    press(vcx, "enter");
    assert_eq!(message(&view, vcx), None);
    press(vcx, &shortcut("cmd-f"));
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

#[test]
fn the_end_of_a_send_leaves_the_focus_in_the_field_that_the_user_types_in() {
    let mut cx = TestAppContext::single();
    let backend = Devices::new(vec![kobo_with_id()]);
    let ejected = backend.ejected.clone();
    let (view, vcx) = open_devices(&mut cx, backend);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.focus_review(window, cx));
    vcx.simulate_input("a");
    update(&view, vcx, |v, _, cx| v.send_to_device(cx));
    assert!(
        find_node(vcx, Role::Button, "Eject device").is_some(),
        "the toast offers the eject"
    );
    press(vcx, "space");
    vcx.simulate_input("b");
    settle(vcx);
    assert_eq!(*ejected.lock().unwrap(), 0, "Space ejects nothing");
    assert_eq!(text_of_the_field(vcx).as_deref(), Some("a b"));
}

#[test]
fn a_click_on_eject_device_leaves_the_focus_in_the_field_that_the_user_types_in() {
    let mut cx = TestAppContext::single();
    let backend = Devices::new(vec![kobo_with_id()]);
    let ejected = backend.ejected.clone();
    let (view, vcx) = open_devices(&mut cx, backend);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.focus_review(window, cx));
    vcx.simulate_input("a");
    update(&view, vcx, |v, _, cx| v.send_to_device(cx));
    click_on(vcx, "toast-eject");
    assert_eq!(*ejected.lock().unwrap(), 1);
    vcx.simulate_input("b");
    assert_eq!(text_of_the_field(vcx).as_deref(), Some("ab"));
}

#[test]
fn the_end_of_a_send_leaves_the_focus_in_an_open_sheet() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_devices(&mut cx, Devices::new(vec![kobo_with_id()]));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    assert!(tab_to_named(vcx, "Cancel", 80), "{:?}", focused(vcx));
    update(&view, vcx, |v, _, cx| v.send_to_device(cx));
    assert!(vcx.debug_bounds("toast-eject").is_some());
    assert_eq!(focused(vcx), Some((Role::Button, "Cancel".to_owned())));
}

#[test]
fn add_books_counts_a_chosen_file_that_is_no_book_as_skipped() {
    let mut cx = TestAppContext::single();
    let fake = a_library_that_takes_books();
    let added = fake.added.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.add_files(
            LibraryId("home".into()),
            vec!["/books/a.epub".into(), "/books/notes.docx".into()],
            cx,
        )
    });
    assert_eq!(
        message(&view, vcx).as_deref(),
        Some("Added 1 book to Home library. 1 file skipped.")
    );
    assert_eq!(
        *added.lock().unwrap(),
        [(LibraryId("home".into()), vec!["/books/a.epub".into()])]
    );
}

fn shown(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> String {
    let toast = view.read_with(vcx, |v, _| v.state.toast());
    toast.map(|t| t.text).unwrap_or_default()
}

#[test]
fn a_new_send_shows_its_line_over_the_error_of_the_send_before() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_devices(&mut cx, Devices::new(vec![kobo_with_id()]));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    let copying = Some(ryn_text::text!("book-copying-to-device"));
    let full = || Err::<(), _>(ApiError::other("The device is full."));
    update(&view, vcx, |v, _, _| {
        v.state
            .begin_call(Some(app_step(ryn_text::text!("import-adding-books"))));
        v.state.begin_add(&LibraryId("home".into()));
    });
    redraw(vcx);
    for another_send in [false, true] {
        update(&view, vcx, |v, _, _| {
            if another_send {
                v.state.begin_call(copying.map(app_step));
            }
            v.state.begin_call(copying.map(app_step));
            let _ = v
                .state
                .finish_call(copying.map(app_step), already_said, full());
        });
        redraw(vcx);
        assert_eq!(shown(&view, vcx), "The device is full.");
        let during = update(&view, vcx, |v, _, cx| {
            v.send_to_device(cx);
            v.state.toast()
        });
        let during = during.map(|t| t.text);
        assert_eq!(during.as_deref(), Some("Copying to the device…"));
        assert_ne!(shown(&view, vcx), "The device is full.", "{another_send}");
        update(&view, vcx, |v, _, cx| v.dismiss_message(cx));
    }
    update(&view, vcx, |v, _, _| {
        v.state.end_call(copying.map(app_step))
    });
    redraw(vcx);
    assert_eq!(shown(&view, vcx), "Adding books…");
}

#[test]
fn an_eject_after_a_send_shows_its_line_while_add_books_runs() {
    let mut cx = TestAppContext::single();
    let backend = Devices::new(vec![kobo_with_id()]);
    let ejected = backend.ejected.clone();
    let (view, vcx) = open_devices(&mut cx, backend);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    let adding = Some(ryn_text::text!("import-adding-books"));
    update(&view, vcx, |v, _, _| {
        v.state.begin_call(adding.map(app_step));
        v.state.begin_add(&LibraryId("home".into()));
    });
    redraw(vcx);
    update(&view, vcx, |v, _, cx| v.send_to_device(cx));
    assert!(shown(&view, vcx).starts_with("Copied to the device."));
    // `update` lets the eject end before the frame that shows its line.
    let during = view.update_in(vcx, |v, window, cx| {
        v.eject_device(window, cx);
        v.state.toast()
    });
    settle(vcx);
    let during = during.map(|t| t.text);
    assert_eq!(during.as_deref(), Some("Ejecting the device…"));
    assert_eq!(*ejected.lock().unwrap(), 1);
    assert!(shown(&view, vcx).starts_with("Ejected "));
    wait(vcx, 6);
    assert_eq!(shown(&view, vcx), "Adding books…");
    update(&view, vcx, |v, _, cx| {
        v.state.end_add();
        v.state.end_call(adding.map(app_step));
        v.refresh(cx);
    });
    assert_eq!(shown(&view, vcx), "");
}

fn a_slow_call(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, seconds: u64) {
    let line = Some(ryn_text::text!("book-counting-words"));
    update(view, vcx, |v, _, cx| {
        v.state.begin_call(line.map(app_step));
        cx.notify();
    });
    assert_eq!(shown(view, vcx), "Counting words…");
    wait(vcx, seconds);
    update(view, vcx, |v, _, cx| {
        v.state.end_call(line.map(app_step));
        v.refresh(cx);
    });
}

fn shows_its_full_time_after_a_busy_line(
    fake: fn() -> Fake,
    screen: Screen,
    act: fn(&mut LibraryWindow, &mut gpui::Window, &mut gpui::Context<LibraryWindow>),
    (words, undo): (&str, &'static str),
) {
    for slow in [4, 12] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_with(&mut cx, fake());
        update(&view, vcx, |v, _, cx| v.go(screen, cx));
        update(&view, vcx, act);
        assert_eq!(shown(&view, vcx), words);
        a_slow_call(&view, vcx, slow);
        wait(vcx, 4);
        assert_eq!(shown(&view, vcx), words, "4 s after a line of {slow} s");
        assert!(vcx.debug_bounds(undo).is_some(), "{words} offers Undo");
        wait(vcx, 2);
        assert_eq!(shown(&view, vcx), "", "6 s after a line of {slow} s");
    }
}

#[test]
fn the_toast_of_a_delete_shows_for_its_full_time_after_a_busy_line_hid_it() {
    shows_its_full_time_after_a_busy_line(
        || annotated_middlemarch(vec![anchored("tea", 5, 19, HighlightColor::Pink)]),
        Screen::Notebook,
        |v, window, cx| v.delete_annotation_in(0, window, cx),
        ("Highlight deleted.", "undo-delete"),
    );
}

#[test]
fn the_toast_of_not_duplicates_shows_for_its_full_time_after_a_busy_line_hid_it() {
    shows_its_full_time_after_a_busy_line(
        crate::common::health::panel,
        Screen::Health,
        |v, _, cx| v.mark_not_duplicates(0, cx),
        ("Marked as not duplicates.", "undo-not-duplicates"),
    );
}

#[test]
fn a_toast_with_undo_shows_for_its_full_time_after_a_slow_call_of_the_window() {
    let mut cx = TestAppContext::single();
    let mut fake = crate::common::health::small_cover();
    fake.taller_cover = Some(CoverImage {
        bytes: Vec::new(),
        extension: "jpg".into(),
        width: 800,
        height: 1200,
        origin: CoverOrigin::Fetched("google".into()),
        replaces: None,
    });
    let slow = fake.on_taller_cover.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    update(&view, vcx, |v, _, cx| v.mark_not_duplicates(0, cx));
    let executor = vcx.executor();
    *slow.lock().unwrap() = Some(Box::new(move || {
        executor.advance_clock(Duration::from_secs(12));
        executor.run_until_parked();
    }));
    view.update_in(vcx, |v, window, cx| {
        let from = ryn_view::health::EditFrom::FetchCover;
        v.edit_from_health(BookId(1), from, window, cx)
    });
    assert_eq!(shown(&view, vcx), "Fetching a cover…");
    settle(vcx);
    assert!(slow.lock().unwrap().is_none(), "the call took its 12 s");
    wait(vcx, 4);
    assert_eq!(shown(&view, vcx), "Marked as not duplicates.");
    assert!(vcx.debug_bounds("undo-not-duplicates").is_some());
    wait(vcx, 2);
    assert_eq!(shown(&view, vcx), "");
}

/// The toast is the last in the order of Tab. If the screen changed, Tab goes on from the place of
/// the control that had the focus.
pub fn shift_tab_to(vcx: &mut VisualTestContext, button: &str) {
    assert!(
        press_to(vcx, "shift-tab", 40, Role::Button, button),
        "{:?}",
        focused(vcx)
    );
}

#[test]
fn a_busy_line_over_a_toast_hides_its_undo_from_the_pointer_the_keys_and_the_screen_reader() {
    let mut cx = TestAppContext::single();
    let fake = crate::common::health::panel();
    let undone = fake.undone_not_duplicates.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    update(&view, vcx, |v, _, cx| v.mark_not_duplicates(0, cx));
    shift_tab_to(vcx, "Undo");
    let place = bounds(vcx, "undo-not-duplicates").center();
    count_words_starts(&view, vcx);

    assert!(vcx.debug_bounds("undo-not-duplicates").is_none());
    assert!(find_node(vcx, Role::Button, "Undo").is_none());
    assert_ne!(focused(vcx), Some((Role::Button, "Undo".to_owned())));
    press(vcx, "enter");
    press(vcx, &shortcut("cmd-f"));
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::Library,
        "the keys of the window work"
    );
    vcx.simulate_click(place, Modifiers::none());
    settle(vcx);
    for _ in 0..2 {
        press(vcx, "shift-tab");
        assert_ne!(focused(vcx), Some((Role::Button, "Undo".to_owned())));
    }
    assert!(undone.lock().unwrap().is_empty());

    count_words_ends(&view, vcx);
    assert!(find_node(vcx, Role::Button, "Undo").is_some());
}

pub fn count_words_starts(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.state
            .begin_call(Some(app_step(ryn_text::text!("book-counting-words"))));
        cx.notify();
    });
    settle(vcx);
}

pub fn count_words_ends(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.state
            .end_call(Some(app_step(ryn_text::text!("book-counting-words"))));
        v.refresh(cx);
    });
    settle(vcx);
}

pub type Pressed = Box<dyn Fn() -> usize>;

pub fn a_focused_button_of_a_toast<'a>(
    cx: &'a mut TestAppContext,
    button: &str,
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext, Pressed) {
    if button == "Undo" {
        let fake = crate::common::health::panel();
        let undone = fake.undone_not_duplicates.clone();
        let (view, vcx) = open_with(cx, fake);
        update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
        update(&view, vcx, |v, _, cx| v.mark_not_duplicates(0, cx));
        shift_tab_to(vcx, "Undo");
        (view, vcx, Box::new(move || undone.lock().unwrap().len()))
    } else {
        let backend = Devices::new(vec![kobo_with_id()]);
        let ejected = backend.ejected.clone();
        let (view, vcx) = open_devices(cx, backend);
        update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        update(&view, vcx, |v, _, cx| v.send_to_device(cx));
        settle(vcx);
        (view, vcx, Box::new(move || *ejected.lock().unwrap()))
    }
}

fn comes_back_to(button: &str, slow: u64) {
    let on_button = Some((Role::Button, button.to_owned()));
    let mut cx = TestAppContext::single();
    let (view, vcx, pressed) = a_focused_button_of_a_toast(&mut cx, button);
    let text = shown(&view, vcx);
    wait(vcx, 7);
    assert_eq!(focused(vcx), on_button, "before the line");

    count_words_starts(&view, vcx);
    press(vcx, "enter");
    press(vcx, "space");
    assert_eq!(pressed(), 0, "a key reaches the hidden button");
    wait(vcx, slow);
    count_words_ends(&view, vcx);
    assert_eq!(focused(vcx), on_button, "after the line");
    for _ in 0..3 {
        wait(vcx, 6);
    }
    assert_eq!(shown(&view, vcx), text, "18 s later");
    press(vcx, "enter");
    assert_eq!(pressed(), 1, "Return presses the button");
}

#[test]
fn the_focus_comes_back_to_undo_after_a_short_busy_line_and_the_toast_stays() {
    comes_back_to("Undo", 1);
}

#[test]
fn the_focus_comes_back_to_undo_after_a_long_busy_line_and_the_toast_stays() {
    comes_back_to("Undo", 12);
}

#[test]
fn the_focus_comes_back_to_eject_after_a_short_busy_line_and_the_toast_stays() {
    comes_back_to("Eject device", 1);
}

#[test]
fn the_focus_comes_back_to_eject_after_a_long_busy_line_and_the_toast_stays() {
    comes_back_to("Eject device", 12);
}

fn stays_where_the_user_moved_it(button: &str, key: &str) {
    let mut cx = TestAppContext::single();
    let (view, vcx, pressed) = a_focused_button_of_a_toast(&mut cx, button);
    let text = shown(&view, vcx);
    count_words_starts(&view, vcx);
    press(vcx, key);
    let moved = focused(vcx);
    assert!(moved.is_some(), "a control has the focus");
    count_words_ends(&view, vcx);
    assert_eq!(shown(&view, vcx), text);
    assert_eq!(focused(vcx), moved);
    wait(vcx, 6);
    assert_eq!(shown(&view, vcx), "", "the toast goes by itself");
    assert_eq!(pressed(), 0);
}

#[test]
fn the_focus_does_not_come_back_to_undo_after_the_user_pressed_tab() {
    stays_where_the_user_moved_it("Undo", "tab");
}

#[test]
fn the_focus_does_not_come_back_to_undo_after_the_user_went_to_the_search() {
    stays_where_the_user_moved_it("Undo", &shortcut("cmd-f"));
}

#[test]
fn the_focus_does_not_come_back_to_eject_after_the_user_pressed_tab() {
    stays_where_the_user_moved_it("Eject device", "tab");
}

#[test]
fn the_focus_does_not_come_back_to_eject_after_the_user_went_to_the_search() {
    stays_where_the_user_moved_it("Eject device", &shortcut("cmd-f"));
}

fn the_toast_has_its_focus_again(sheet_before: bool) -> bool {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_devices(&mut cx, Devices::new(vec![kobo_with_id()]));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.send_to_device(cx));
    if sheet_before {
        update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
        shift_tab_to(vcx, "Dismiss");
    }
    let before = focused(vcx);
    count_words_starts(&view, vcx);
    if !sheet_before {
        update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    }
    count_words_ends(&view, vcx);
    assert!(view.read_with(vcx, |v, _| v.edit_open()));
    focused(vcx) == before
}

#[test]
fn the_focus_comes_back_to_a_toast_over_a_sheet() {
    assert!(the_toast_has_its_focus_again(true));
}

#[test]
fn a_sheet_that_opens_under_a_busy_line_keeps_the_focus() {
    assert!(!the_toast_has_its_focus_again(false));
}

fn toast_over_the_story(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut fake = crate::common::health::panel();
    fake.review = Some(herbert_review());
    let chapter = chapter(PROSE, 4, Vec::new());
    fake.reader = Some((reader_book("Middlemarch", &chapter, 1), chapter));
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::InLibrary {
        library: LibraryId("home".into()),
        book: BookId(1),
    }));
    let (view, vcx) = open_with(cx, fake);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    update(&view, vcx, |v, _, cx| v.mark_not_duplicates(0, cx));
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    (view, vcx)
}

fn card(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<usize> {
    view.read_with(vcx, |v, _| v.state.stats.story.as_ref().map(|s| s.index))
}

fn right_turns_the_card_of_the_story(button: &str) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = toast_over_the_story(&mut cx);
    shift_tab_to(vcx, button);
    count_words_starts(&view, vcx);
    press(vcx, "right");
    assert_eq!(card(&view, vcx), Some(1), "during the line");
    count_words_ends(&view, vcx);
    assert_eq!(focused(vcx), Some((Role::Button, button.to_owned())));
    press(vcx, "right");
    assert_eq!(card(&view, vcx), Some(2), "after the line");
    press(vcx, "escape");
    assert_eq!(card(&view, vcx), None, "Escape after the line");
}

#[test]
fn right_turns_the_card_of_the_story_while_a_busy_line_hides_the_focused_undo() {
    right_turns_the_card_of_the_story("Undo");
}

#[test]
fn right_turns_the_card_of_the_story_while_a_busy_line_hides_the_focused_dismiss() {
    right_turns_the_card_of_the_story("Dismiss");
}

fn escape_closes_the_story(button: &str) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = toast_over_the_story(&mut cx);
    shift_tab_to(vcx, button);
    count_words_starts(&view, vcx);
    press(vcx, "escape");
    assert_eq!(card(&view, vcx), None);
}

#[test]
fn escape_closes_the_story_while_a_busy_line_hides_the_focused_undo() {
    escape_closes_the_story("Undo");
}

#[test]
fn escape_closes_the_story_while_a_busy_line_hides_the_focused_dismiss() {
    escape_closes_the_story("Dismiss");
}

#[test]
fn right_turns_the_card_of_the_story_while_a_file_of_the_file_manager_opens() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = toast_over_the_story(&mut cx);
    shift_tab_to(vcx, "Undo");
    vcx.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.open_book_files(vec!["/Downloads/Middlemarch.epub".into()], cx)
        });
        window.draw(cx).clear();
        window.draw(cx).clear();
        assert!(view.read(cx).state.toast().is_some_and(|toast| toast.busy));
        window.dispatch_keystroke(gpui::Keystroke::parse("right").unwrap(), cx);
    });
    assert_eq!(card(&view, vcx), Some(1));
}

#[test]
fn return_on_undo_and_on_dismiss_leaves_the_keys_of_the_story_working() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = toast_over_the_story(&mut cx);
    shift_tab_to(vcx, "Undo");
    press(vcx, "enter");
    press(vcx, "right");
    assert_eq!(card(&view, vcx), Some(1), "after Undo");
    update(&view, vcx, |v, _, cx| v.mark_not_duplicates(0, cx));
    shift_tab_to(vcx, "Dismiss");
    press(vcx, "enter");
    press(vcx, "right");
    assert_eq!(card(&view, vcx), Some(2), "after Dismiss");
}

#[test]
fn return_on_undo_of_a_held_change_leaves_the_keys_of_the_story_working() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = toast_over_the_story(&mut cx);
    update(&view, vcx, |v, _, cx| v.dismiss_message(cx));
    update(&view, vcx, |v, _, cx| {
        v.hold_change("Held".into(), |_| Ok(()), |_, _, _| {}, |_, _| {}, cx);
    });
    shift_tab_to(vcx, "Undo");
    press(vcx, "enter");
    press(vcx, "right");
    assert_eq!(card(&view, vcx), Some(1));
}

pub fn toast_over_the_3d_library(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut fake = crate::common::library3d::fake();
    let panel = crate::common::health::panel();
    fake.health = panel.health;
    fake.details = panel.details;
    let (view, vcx) = open_with(cx, fake);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    update(&view, vcx, |v, _, cx| v.mark_not_duplicates(0, cx));
    update(&view, vcx, |v, window, cx| v.enter_library_3d(window, cx));
    (view, vcx)
}

#[test]
fn the_3d_library_has_the_focus_while_a_busy_line_hides_the_focused_undo() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = toast_over_the_3d_library(&mut cx);
    let before = focused(vcx);
    assert!(before.is_some(), "the scene has the focus");
    shift_tab_to(vcx, "Undo");
    count_words_starts(&view, vcx);
    assert_eq!(focused(vcx), before, "during the line");
    count_words_ends(&view, vcx);
    assert_eq!(focused(vcx), Some((Role::Button, "Undo".to_owned())));
}

#[test]
fn the_focus_does_not_come_back_to_undo_in_a_story_that_opened_under_the_busy_line() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = toast_over_the_story(&mut cx);
    press(vcx, "escape");
    shift_tab_to(vcx, "Undo");
    count_words_starts(&view, vcx);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    count_words_ends(&view, vcx);
    assert!(vcx.debug_bounds("undo-not-duplicates").is_some());
    assert_ne!(focused(vcx), Some((Role::Button, "Undo".to_owned())));
}

fn a_book_whose_send_offers_eject(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Pressed) {
    let (view, vcx, ejected) = a_focused_button_of_a_toast(cx, "Eject device");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Eject device".to_owned()))
    );
    (view, vcx, ejected)
}

fn the_remove_alert_has_the_focus(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    assert!(view.read_with(vcx, |v, _| v.state.book.confirm_remove));
    assert!(vcx.debug_bounds("toast-eject").is_some());
    assert_eq!(focused(vcx), Some((Role::Button, "Remove book".to_owned())));
}

#[test]
fn return_in_the_remove_alert_under_the_toast_of_a_send_removes_the_book_and_ejects_nothing() {
    let mut cx = TestAppContext::single();
    let (view, vcx, ejected) = a_book_whose_send_offers_eject(&mut cx);
    press_button(vcx, "More actions");
    assert!(key_to(vcx, "up", "Remove from library", 10));
    press(vcx, "enter");
    the_remove_alert_has_the_focus(&view, vcx);
    press(vcx, "enter");
    assert!(!view.read_with(vcx, |v, _| v.state.book.confirm_remove));
    assert_eq!(ejected(), 0);
}

#[test]
fn the_remove_alert_that_a_screen_reader_opens_under_the_toast_of_a_send_has_the_focus() {
    let mut cx = TestAppContext::single();
    let (view, vcx, ejected) = a_book_whose_send_offers_eject(&mut cx);
    press_button(vcx, "More actions");
    let nodes = tree(vcx);
    let (remove, _) = find_with_id(&nodes, Role::MenuItem, "Remove from library").unwrap();
    a11y_press(vcx, remove);
    the_remove_alert_has_the_focus(&view, vcx);
    press_button(vcx, "Remove book");
    assert!(!view.read_with(vcx, |v, _| v.state.book.confirm_remove));
    assert_eq!(ejected(), 0);
}

#[test]
fn an_alert_takes_the_focus_from_a_toast_over_it_and_gives_it_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx, ejected) = a_book_whose_send_offers_eject(&mut cx);
    let before = focused(vcx);
    update(&view, vcx, |v, _, cx| {
        v.state.book.ask_removal();
        cx.notify();
    });
    the_remove_alert_has_the_focus(&view, vcx);
    press(vcx, "escape");
    assert!(!view.read_with(vcx, |v, _| v.state.book.confirm_remove));
    assert_eq!(focused(vcx), before);
    assert_eq!(ejected(), 0);
}
