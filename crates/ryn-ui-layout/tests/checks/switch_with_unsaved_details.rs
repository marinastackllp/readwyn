//! A switch of the library while "Edit details" (of one book or of many books) has changes
//! that the library does not have. The sheet closed, and the typed changes were lost without
//! a word. Now the window asks "Discard N changes?" first and keeps its library, and the user
//! switches again after the answer.

use crate::common;

use std::path::PathBuf;
use std::sync::Arc;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

use crate::import_over_a_sheet::{import_into, two_libraries};
use crate::quit_with_unsaved_details::{TYPED, asks_first, click, type_description};

/// "Edit details" of a book of the first of two libraries over `fake`.
fn sheet_over(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 1200.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    (view, vcx)
}

fn shown(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> String {
    view.read_with(vcx, |v, _| v.state.library.current.clone().unwrap().0)
}

/// The window keeps the library, the sheet, and the typed description, and asks.
fn asks_and_stays(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    assert_eq!(shown(view, vcx), "home", "the library switched");
    asks_first(view, vcx);
}

/// ⌘2. "Keep editing" keeps the text, and after "Discard changes" the key switches.
#[test]
fn the_key_of_another_library_asks_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_over(&mut cx, two_libraries());
    type_description(&view, vcx);
    press(vcx, &shortcut("cmd-1"));
    assert!(
        !view.read_with(vcx, |v, _| v.discard_open()),
        "the key of the library that shows does nothing"
    );
    press(vcx, &shortcut("cmd-2"));
    settle(vcx);
    asks_and_stays(&view, vcx);
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        assert!(!v.discard_open());
        let form = v.edit_form().expect("the sheet stays");
        assert_eq!(form.values.description, TYPED);
    });
    press(vcx, &shortcut("cmd-2"));
    settle(vcx);
    asks_and_stays(&view, vcx);
    click(vcx, "discard-changes");
    press(vcx, &shortcut("cmd-2"));
    settle(vcx);
    assert_eq!(shown(&view, vcx), "work");
}

/// A sheet without a change closes with the switch, as before.
#[test]
fn the_key_of_another_library_closes_an_unchanged_sheet() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_over(&mut cx, two_libraries());
    press(vcx, &shortcut("cmd-2"));
    settle(vcx);
    assert_eq!(shown(&view, vcx), "work");
    assert!(!view.read_with(vcx, |v, _| v.edit_open()));
}

/// The sheet of many books, with a tag that is typed and not yet in its list.
#[test]
fn the_key_of_another_library_asks_for_many_books_too() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        two_libraries(),
        Appearance::default(),
        1280.,
        1200.,
    );
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    press(vcx, &shortcut("cmd-e"));
    click(vcx, "many-well Tags");
    vcx.simulate_input("Victorian");
    settle(vcx);
    press(vcx, &shortcut("cmd-2"));
    settle(vcx);
    assert_eq!(shown(&view, vcx), "home", "the library switched");
    bounds(vcx, "many-discard-alert");
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        let form = v.many_form().expect("the sheet stays");
        assert_eq!(form.tags.names, ["Victorian"]);
    });
}

/// "Open" of Settings › Libraries.
#[test]
fn open_of_settings_asks_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_over(&mut cx, two_libraries());
    type_description(&view, vcx);
    vcx.update(|_, cx| {
        let work = LibraryId("work".into());
        ryn_ui::shared::publish(ryn_ui::shared::Change::OpenLibrary(work), cx)
    });
    settle(vcx);
    asks_and_stays(&view, vcx);
}

/// Settings › Other devices while the app shows `connection`, over the sheet of many books
/// with a typed tag. `step` changes the server to `next`: the change waits, and goes on after
/// "Discard changes".
fn a_change_of_the_server_asks_first(
    connection: Connection,
    next: Connection,
    step: fn(&Entity<SettingsWindow>, &mut VisualTestContext),
) {
    let mut cx = TestAppContext::single();
    let mut fake = two_libraries();
    fake.connection = connection.clone();
    // The two windows of the app show the connection of one server.
    let next_connection = fake.next_connection.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 1200.);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    press(vcx, &shortcut("cmd-e"));
    click(vcx, "many-well Tags");
    vcx.simulate_input("Victorian");
    settle(vcx);
    let mut fake = two_libraries();
    fake.connection = connection;
    fake.next_connection = next_connection.clone();
    let backend = Arc::new(fake);
    let settings = vcx
        .cx
        .add_window(move |window, cx| SettingsWindow::new(backend, Tab::Devices, window, cx));
    let settings_view = settings.root(&mut vcx.cx).expect("the Settings window");
    let mut settings = VisualTestContext::from_window(settings.into(), &vcx.cx);
    settings.simulate_resize(size(px(780.), px(1000.)));
    settings.update(|window, _| window.set_a11y_forced(true));
    settle(&mut settings);
    *next_connection.lock().unwrap() = Some(next.clone());

    step(&settings_view, &mut settings);
    settle(vcx);
    let shown =
        |vcx: &mut VisualTestContext| view.read_with(vcx, |v, _| v.state.server.connection.clone());
    view.read_with(vcx, |v, _| {
        let form = v.many_form().expect("the sheet stays");
        assert_eq!(form.tags.names, ["Victorian"]);
    });
    assert_ne!(shown(vcx), next, "the server changed");
    bounds(vcx, "many-discard-alert");
    assert!(
        vcx.update(|window, _| window.is_window_active()),
        "the library window came to the front"
    );
    click(vcx, "many-discard");
    step(&settings_view, &mut settings);
    settle(vcx);
    assert_eq!(shown(vcx), next);
}

/// "Connect" of Settings › Other devices.
#[test]
fn a_connection_to_another_device_asks_first() {
    a_change_of_the_server_asks_first(
        Connection::this_mac("This Mac"),
        waiting_for_code(LinkState::Connected),
        |settings, vcx| {
            settings.update(vcx, |v, cx| v.type_address("127.0.0.1:7410", cx));
            settle(vcx);
            press_button(vcx, "Connect");
            settle(vcx);
        },
    );
}

/// "Pair" with the code of the other device. The typed code stays while the window asks.
#[test]
fn a_pairing_with_a_code_asks_first() {
    a_change_of_the_server_asks_first(
        waiting_for_code(LinkState::NeedsPairing),
        waiting_for_code(LinkState::Connected),
        |settings, vcx| {
            if settings.read_with(vcx, |v, cx| v.typed_pairing_code(cx).is_empty()) {
                settings.update(vcx, |v, cx| v.type_pairing_code("731054", cx));
            }
            settle(vcx);
            press_button(vcx, "Pair");
            settle(vcx);
        },
    );
}

/// "Disconnect…" and its alert: the libraries of this device show again.
#[test]
fn a_disconnect_from_another_device_asks_first() {
    let connected = Connection {
        level: Some(Level::Admin),
        ..waiting_for_code(LinkState::Connected)
    };
    a_change_of_the_server_asks_first(connected, Connection::this_mac("This Mac"), |_, vcx| {
        press_button(vcx, "Disconnect");
        settle(vcx);
        click(vcx, "confirm-go");
        settle(vcx);
    });
}

/// An import from calibre into another library: its sheet stays open under the question.
#[test]
fn an_import_into_another_library_asks_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_over(&mut cx, two_libraries());
    type_description(&view, vcx);
    import_into(&view, vcx, 1);
    asks_and_stays(&view, vcx);
    let jobs = view.read_with(vcx, |v, _| v.state.library.extras.jobs.len());
    assert_eq!(jobs, 0, "the import waits for the answer");
    click(vcx, "discard-changes");
    let start = bounds(vcx, "import-start");
    vcx.simulate_click(start.center(), Modifiers::none());
    settle(vcx);
    assert_eq!(shown(&view, vcx), "work");
}

/// The library "work" has the book file that the user opens on the desktop.
#[test]
fn a_book_file_of_another_library_asks_first() {
    let mut cx = TestAppContext::single();
    let fake = two_libraries();
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::InLibrary {
        library: LibraryId("work".into()),
        book: BookId(2),
    }));
    let (view, vcx) = sheet_over(&mut cx, fake);
    type_description(&view, vcx);
    open_the_file(&view, vcx);
    asks_and_stays(&view, vcx);
}

/// No library has the book file, which covers the sheet, and the user adds it to the library
/// "work".
#[test]
fn the_add_of_a_book_file_to_another_library_asks_first() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, Vec::new());
    let book = reader_book("Frankenstein", &chapter, 1);
    let mut fake = two_libraries();
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FileId(7),
        copy: PathBuf::from("/cache/opened-files/1/Frankenstein.epub"),
        content: FileContent::Book(book.clone()),
    }))));
    fake.reader = Some((book, chapter));
    *fake.add_answer.lock().unwrap() = Some(Ok(AddReport {
        added: vec![BookId(2)],
        ..AddReport::default()
    }));
    let added = fake.added.clone();
    let (view, vcx) = sheet_over(&mut cx, fake);
    type_description(&view, vcx);
    open_the_file(&view, vcx);
    update_reader(&view, vcx, |_, _, cx| cx.notify());
    vcx.update(|window, _| window.set_a11y_forced(true));
    click(vcx, "reader-add-arrow");
    update_reader(&view, vcx, |_, _, cx| cx.notify());
    let nodes = tree(vcx);
    let work = nodes.iter().find(|(_, node)| {
        matches!(node.role(), Role::MenuItem | Role::MenuItemRadio)
            && name(&nodes, node).starts_with("Work library")
    });
    a11y_press(vcx, *work.expect("Work library in the menu").0);
    settle(vcx);
    asks_and_stays(&view, vcx);
    assert!(added.lock().unwrap().is_empty(), "the add waits");
}

fn open_the_file(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.open_book_files(vec![PathBuf::from("/Downloads/Frankenstein.epub")], cx)
    });
    settle(vcx);
}
