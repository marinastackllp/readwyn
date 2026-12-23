//! Settings › E-readers: the defaults of a sync (`SettingsDevices.dc.html`). The option
//! "Merge highlights, notes and words" has the note that the Sync screen gives it.
//!
//! The keyboard and a screen reader on the rows of the e-readers, their buttons, and the
//! sync defaults.

use crate::common;

use std::collections::HashMap;
use std::sync::Arc;

use common::*;
use gpui::accesskit::{Node, NodeId, Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::{Editing, Tab};

fn open_ereaders(cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(Fake::new(vec![]));
    let (_view, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Ereaders, window, cx));
    vcx.simulate_resize(size(px(880.), px(1100.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    vcx
}

/// The check boxes of the page, each with its description: a check box says its title and
/// its note, and the drawn texts of its row are hidden from a screen reader
/// (`docs/ui/accessibility.md`, "The robots").
fn check_boxes(vcx: &mut VisualTestContext) -> Vec<(String, String)> {
    let nodes: HashMap<NodeId, Node> = vcx
        .update(|window, _| window.a11y_nodes())
        .into_iter()
        .collect();
    nodes
        .values()
        .filter(|n| n.role() == Role::CheckBox)
        .map(|n| {
            (
                n.label().unwrap_or_default().to_owned(),
                n.description().unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

/// The note under "Merge highlights, notes and words" says what the option does when it is
/// off, with the words of the Sync screen.
#[test]
fn the_merge_option_says_what_off_does() {
    let mut cx = TestAppContext::single();
    let vcx = open_ereaders(&mut cx);
    let boxes = check_boxes(vcx);
    assert!(
        boxes
            .iter()
            .any(|(title, _)| title == "Keep finished books"),
        "the page shows the options of a sync: {boxes:?}"
    );
    assert!(
        boxes
            .iter()
            .any(|(title, note)| title == "Merge highlights, notes and words"
                && note.starts_with("Off replaces them")),
        "the note under Merge highlights, notes and words: {boxes:?}"
    );
}

fn known_kobo() -> ryn_api::devices::KnownDevice {
    ryn_api::devices::KnownDevice {
        key: "kobo:1".into(),
        name: "Kobo Libra Colour".into(),
        custom_name: None,
        model: Some("Kobo Libra Colour".into()),
        volume: "KOBOeReader".into(),
        art: None,
        first_synced: Timestamp(1_790_000_000_000),
        last_synced: None,
        books: 21,
        connected: None,
    }
}

/// The settings window on E-readers with one Kobo.
fn with_kobo(cx: &mut TestAppContext) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_settings(cx, middlemarch(), Tab::Ereaders);
    view.update_in(vcx, |v, _, cx| {
        v.state.ereaders = vec![known_kobo()];
        cx.notify();
    });
    settle(vcx);
    (view, vcx)
}

/// The line of an e-reader is the description of its Rename button only, not also a text of
/// the panel.
#[test]
fn the_row_of_an_e_reader_is_said_once() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = with_kobo(&mut cx);
    let nodes = tree(vcx);
    assert_eq!(times_said(&nodes, "21 books"), 1);
    assert!(read_texts(&nodes, "21 books").is_empty());
    let rename = description_of(&nodes, Role::Button, "Rename Kobo Libra Colour…");
    assert!(
        rename.starts_with("Kobo Libra Colour. 21 books synced, syncing since"),
        "{rename:?}"
    );
}

/// "Keep finished books" and "Merge…" say the same hint as the same options of the Sync
/// page, and that they are defaults that "Options for this device" changes for one
/// e-reader.
#[test]
fn the_sync_defaults_say_the_hint_of_the_sync_page_and_that_they_are_defaults() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Ereaders);
    let nodes = tree(vcx);
    let keep = description_of(&nodes, Role::CheckBox, "Keep finished books");
    // The same On and Off sentence as the option of the Sync page.
    assert!(
        keep.starts_with(&ryn_view::sync::keep_finished_spoken(ryn_text::text!(
            "sync-device"
        ))) && keep.contains("Options for this device"),
        "{keep:?}"
    );
    let merge = description_of(&nodes, Role::CheckBox, "Merge highlights, notes and words");
    assert!(
        merge.starts_with("Off replaces them") && merge.contains("Options for this device"),
        "{merge:?}"
    );
}

/// The name of a group is spoken when the focus goes into the group, so the reader learns
/// that the check boxes of "Syncing" are defaults.
#[test]
fn each_row_of_a_page_is_a_group_with_its_name_and_its_second_line() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Ereaders);
    let nodes = tree(vcx);
    let syncing = labeled(&nodes, Role::Group, "Syncing").expect("the group Syncing");
    assert_eq!(
        syncing.description(),
        Some("Defaults; each review can change them")
    );
    assert!(labeled(&nodes, Role::Group, "Sending books").is_some());
    assert!(labeled(&nodes, Role::RadioGroup, "When an e-reader connects").is_some());
}

/// An option says its text as its name and its second line as its description, with a pause
/// between them, and the choice of the pages has a group name.
#[test]
fn an_option_says_its_text_as_its_name_and_its_second_line_as_its_description() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Ereaders);
    let nodes = tree(vcx);
    let keep = labeled(&nodes, Role::CheckBox, "Keep finished books")
        .expect("the check box Keep finished books");
    assert!(
        keep.description().is_some_and(|d| d.contains("100% read")),
        "{:?}",
        keep.description()
    );
    assert_eq!(keep.toggled(), Some(Toggled::True));
    let stay =
        labeled(&nodes, Role::RadioButton, "Stay where I am").expect("the choice Stay where I am");
    assert_eq!(
        stay.description(),
        Some("2 of 2. The sidebar still shows the device and its changes.")
    );

    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    let pages: Vec<String> = radios(&nodes, "Pages")
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    assert_eq!(
        pages,
        ["Two pages when the window is wide", "Always one page"],
        "the choice Pages"
    );
}

/// "Rename…" and "Forget…" say the e-reader that they act on: Tab never reaches the name of
/// the e-reader.
#[test]
fn the_buttons_of_an_e_reader_say_its_name() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Ereaders);
    view.update_in(vcx, |v, _, cx| {
        v.state.ereaders = vec![ryn_api::devices::KnownDevice {
            key: "kobo:1".into(),
            name: "Kobo Libra Colour".into(),
            custom_name: None,
            model: Some("Kobo Libra Colour".into()),
            volume: "KOBOeReader".into(),
            art: None,
            first_synced: Timestamp(1_790_000_000_000),
            last_synced: None,
            books: 21,
            connected: None,
        }];
        cx.notify();
    });
    settle(vcx);
    let buttons = names_of(&tree(vcx), Role::Button);
    for wanted in ["Rename Kobo Libra Colour…", "Forget Kobo Libra Colour…"] {
        assert!(
            buttons.iter().any(|b| b == wanted),
            "no {wanted} in {buttons:?}"
        );
    }
}

/// "Sending books" says that its check box is a default, as "Syncing" does, so that the
/// reader does not look for a setting of one e-reader.
#[test]
fn sending_books_says_that_its_check_box_is_a_default() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Ereaders);
    let nodes = tree(vcx);
    let row = labeled(&nodes, Role::Group, "Sending books").expect("the row Sending books");
    assert!(
        row.description()
            .is_some_and(|d| d.contains("default") && d.contains("Options for this device")),
        "{:?}",
        row.description()
    );
}

/// DELETE
#[test]
fn the_answers_of_when_an_e_reader_connects_are_one_tab_stop() {
    let show = "Show Sync with the changes counted";
    let stay = "Stay where I am";
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Ereaders);
    let nodes = tree(vcx);
    for wanted in [show, stay] {
        let item = labeled(&nodes, Role::RadioButton, wanted).expect(wanted);
        assert_eq!(item.size_of_set(), Some(2), "{wanted}");
    }
    let start =
        tab_to_one_of(vcx, Role::RadioButton, &[show, stay]).expect("Tab reaches the answers");
    assert_eq!(start, show, "the chosen answer is the tab stop");
    press(vcx, "tab");
    let next = focused(vcx);
    assert!(
        next.as_ref()
            .is_none_or(|(r, n)| *r != Role::RadioButton || n != stay),
        "Tab leaves the group: {next:?}"
    );
}

/// Escape in the edit of the name of an e-reader gives the focus to the Rename button of
/// the row, as Return does, not to the window.
#[test]
fn escape_in_the_name_of_an_e_reader_gives_the_focus_to_its_rename_button() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = with_kobo(&mut cx);
    view.update_in(vcx, |v, window, cx| {
        v.edit_name(
            Editing::Ereader("kobo:1".into()),
            "Kobo Libra Colour",
            window,
            cx,
        )
    });
    settle(vcx);
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::TextInput));
    press(vcx, "escape");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Rename Kobo Libra Colour…".to_owned()))
    );
}

/// The row of an e-reader is one text with its name and its line, not a loose text of the
/// name apart from its line.
#[test]
fn the_row_of_an_e_reader_is_one_text_with_its_name() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = with_kobo(&mut cx);
    let nodes = tree(vcx);
    // The row is said once, as the description of its Rename button, and no loose text
    // repeats it.
    let read = read_texts(&nodes, "21 books");
    assert!(read.is_empty(), "{read:?}");
    let row = description_of(&nodes, Role::Button, "Rename Kobo Libra Colour…");
    assert!(
        row.starts_with("Kobo Libra Colour. 21 books synced, syncing since"),
        "{row:?}"
    );
}

/// The check box of Sending books says that it is a default: Orca does not say the
/// description of the row.
#[test]
fn the_kepub_check_box_says_that_it_is_a_default() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Ereaders);
    let nodes = tree(vcx);
    let kepub = description_of(&nodes, Role::CheckBox, "Convert EPUB to KEPUB when sending");
    assert!(
        kepub.starts_with("Same text,") && kepub.contains("The default for every e-reader"),
        "{kepub:?}"
    );
}

fn known_kobo_named(name: &str) -> ryn_api::devices::KnownDevice {
    ryn_api::devices::KnownDevice {
        key: "kobo:1".into(),
        name: name.into(),
        custom_name: None,
        model: Some("Kobo Libra Colour".into()),
        volume: "KOBOeReader".into(),
        art: None,
        first_synced: Timestamp(1_790_000_000_000),
        last_synced: None,
        books: 21,
        connected: None,
    }
}

/// The settings window on E-readers with one Kobo of the name `name`.
fn with_kobo_named<'a>(
    cx: &'a mut TestAppContext,
    name: &str,
) -> (Entity<SettingsWindow>, &'a mut VisualTestContext) {
    let (view, vcx) = open_settings(cx, middlemarch(), Tab::Ereaders);
    let name = name.to_owned();
    view.update_in(vcx, |v, _, cx| {
        v.state.ereaders = vec![known_kobo_named(&name)];
        cx.notify();
    });
    settle(vcx);
    (view, vcx)
}

/// Tab into "Your e-readers" says the row in words: the Rename button says the row as its
/// description. The row has no label of its own, or Orca says it twice.
#[test]
fn the_rename_button_of_an_e_reader_says_its_row() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = with_kobo_named(&mut cx, "Kobo Libra Colour");
    let nodes = tree(vcx);
    let description = button_description(&nodes, "Rename Kobo Libra Colour…");
    assert!(
        description.starts_with("Kobo Libra Colour. 21 books synced, syncing since"),
        "{description:?}"
    );
    let labels = read_texts(&nodes, "21 books");
    assert!(labels.is_empty(), "no label repeats the row: {labels:?}");
}

/// After a rename, the Rename button says the new name and its row ("Bedside Kobo. 21
/// books").
#[test]
fn the_rename_button_of_an_e_reader_says_its_row_after_a_rename() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = with_kobo_named(&mut cx, "Kobo Libra Colour");
    view.update_in(vcx, |v, _, cx| {
        v.state.ereaders = vec![known_kobo_named("Bedside Kobo")];
        cx.notify();
    });
    settle(vcx);
    let nodes = tree(vcx);
    let description = button_description(&nodes, "Rename Bedside Kobo…");
    assert!(
        description.starts_with("Bedside Kobo. 21 books"),
        "{description:?}"
    );
}

/// "Send Kindle books as" is a choice of one, "Books" by default. Each choice says where the
/// Kindle lists the book, what it shows as the cover over MTP, and that the choice is a
/// default (`SettingsDevices.dc.html`).
#[test]
fn send_kindle_books_as_is_a_choice_of_books_or_personal_documents() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Ereaders);
    let nodes = tree(vcx);
    assert_eq!(
        radios(&nodes, "Send Kindle books as"),
        [
            ("Books".to_owned(), Some(Toggled::True)),
            ("Personal documents".to_owned(), Some(Toggled::False)),
        ]
    );
    let books = labeled(&nodes, Role::RadioButton, "Books").expect("the choice Books");
    assert_eq!(
        books.description(),
        Some(
            "1 of 2. The Kindle lists them under Books. The Kindle shows the cover in the \
             book file. The default for every e-reader. \
             “Options for this device” on the Sync page of an e-reader changes it for that \
             e-reader."
        )
    );
    let documents = labeled(&nodes, Role::RadioButton, "Personal documents")
        .expect("the choice Personal documents");
    assert!(
        documents.description().is_some_and(|d| d.starts_with(
            "2 of 2. The Kindle lists them under Documents. The Kindle shows the cover in \
             the book file."
        )),
        "{:?}",
        documents.description()
    );

    view.update_in(vcx, |v, _, cx| {
        v.state.device_options.kindle_content_type = KindleContentType::Pdoc;
        cx.notify();
    });
    settle(vcx);
    assert_eq!(
        radios(&tree(vcx), "Send Kindle books as"),
        [
            ("Books".to_owned(), Some(Toggled::False)),
            ("Personal documents".to_owned(), Some(Toggled::True)),
        ]
    );
}

const CLARA_ID: &str = "1a2b3c4d-0000-4000-8000-000000000001";

fn clara_backup(time: &str) -> DeviceBackup {
    DeviceBackup {
        name: format!("{time}.1a2b3c4d"),
        kind: DeviceKind::Kobo,
        device: Some("1a2b3c4d".into()),
        time: time.into(),
        files: vec!["KoboReader.sqlite".into()],
    }
}

/// The dot before "Connected" is drawn, 5 px on each system (`SettingsDevices.dc.html`), in
/// the row of the e-reader and at the head of its backups. A screen reader hears the word
/// and no sign.
#[test]
fn the_dot_before_connected_is_drawn_and_not_spoken() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = with_backups(&mut cx);
    view.update_in(vcx, |v, _, cx| {
        v.state.ereaders[0].connected = Some("/kobo".into());
        // The last row drawn is the row of the connected one.
        v.state.ereaders.reverse();
        cx.notify();
    });
    settle(vcx);
    let name = bounds(vcx, "ereader-name");
    assert_eq!(
        f(name.size.height),
        20.,
        "the mark keeps the height of the line"
    );
    let (mark, dot) = (bounds(vcx, "ereader-connected"), bounds(vcx, "live-dot"));
    assert_eq!((f(dot.size.width), f(dot.size.height)), (5., 5.));
    assert_eq!(f(dot.center().y), f(mark.center().y), "{dot:?} in {mark:?}");
    // The dot, the gap of 6 px, and the nine letters of 0.6 em at 12.5 px.
    let width = 5. + 6. + 9. * 0.6 * 12.5;
    assert!((f(mark.size.width) - width).abs() < 1., "{mark:?}");
    let nodes = tree(vcx);
    let connected = read_texts(&nodes, "Connected");
    assert_eq!(connected, ["Connected"], "at the head of the backups");
    assert!(read_texts(&nodes, "\u{25CF}").is_empty());
    let rename = description_of(&nodes, Role::Button, "Rename Kobo Clara 2E…");
    assert!(rename.contains("connected"), "{rename:?}");
}

/// Settings › E-readers with the backups of `SettingsDevicesBackups.dc.html`: four of the
/// connected Kobo Clara 2E, and one of the Kindle 4, which is not connected. The times are
/// at noon UTC, so the day is the same in each time zone of the test computer.
fn with_backups(cx: &mut TestAppContext) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_settings(cx, middlemarch(), Tab::Ereaders);
    vcx.simulate_resize(size(px(880.), px(1600.)));
    // The library window shows a library: the sync first can run into it.
    vcx.update(|_, cx| {
        ryn_ui::shared::publish(
            ryn_ui::shared::Change::CurrentLibrary(Some(LibraryId("home".into()))),
            cx,
        )
    });
    view.update_in(vcx, |v, _, cx| {
        v.state.ereaders = vec![
            ryn_api::devices::KnownDevice {
                key: format!("kobo:{CLARA_ID}"),
                name: "Kobo Clara 2E".into(),
                ..known_kobo()
            },
            ryn_api::devices::KnownDevice {
                key: "kindle:9f8e7d6c".into(),
                name: "Kindle 4".into(),
                ..known_kobo()
            },
        ];
        v.state.connected_ereaders = vec![DeviceInfo {
            name: "KOBOeReader".into(),
            mount_point: "/Volumes/KOBOeReader".into(),
            model: Some("Kobo Clara 2E".into()),
            id: Some(CLARA_ID.into()),
            key: Some(format!("kobo:{CLARA_ID}")),
            ..Default::default()
        }];
        v.state.backups.apply_list(Ok(vec![
            clara_backup("2025-11-30T12-00-00Z"),
            clara_backup("2025-11-29T12-00-00Z"),
            clara_backup("2025-11-28T12-00-00Z"),
            clara_backup("2025-11-27T12-00-00Z"),
            DeviceBackup {
                name: "2025-11-26T12-00-00Z-kindle.9f8e7d6c".into(),
                kind: DeviceKind::Kindle,
                device: Some("9f8e7d6c".into()),
                time: "2025-11-26T12-00-00Z".into(),
                files: vec!["system/collections.json".into()],
            },
        ]));
        cx.notify();
    });
    settle(vcx);
    (view, vcx)
}

/// The buttons of the backups, by name, with their description and whether they are
/// dimmed.
fn restore_buttons(vcx: &mut VisualTestContext) -> Vec<(String, String, bool)> {
    let mut buttons: Vec<(String, String, bool)> = tree(vcx)
        .values()
        .filter(|n| {
            n.role() == Role::Button
                && n.label()
                    .is_some_and(|l| l.starts_with("Restore the backup of"))
        })
        .map(|n| {
            (
                n.label().unwrap_or_default().to_owned(),
                n.description().unwrap_or_default().to_owned(),
                n.is_disabled(),
            )
        })
        .collect();
    buttons.sort();
    buttons
}

/// Whether the alert of a restore is open. The last frame draws it while it is open. A
/// frame keeps the bounds of an element that it no longer draws, so the state tells that it
/// closed.
fn restore_open(view: &Entity<SettingsWindow>, vcx: &mut VisualTestContext) -> bool {
    let open = view.read_with(vcx, |v, _| v.state.backups.asking());
    if open {
        assert!(
            drawn(vcx, "restore-alert".into()),
            "the alert shows while its state is open"
        );
    }
    open
}

/// Whether a button has the name `name`.
fn button_named(vcx: &mut VisualTestContext, name: &str) -> bool {
    names_of(&tree(vcx), Role::Button).iter().any(|n| n == name)
}

/// `SettingsDevicesBackups.dc.html`: "Restore…" of each backup names the backup and the
/// e-reader. The newest three backups of the Clara show before "Show all 4 backups". The
/// button of the Kindle, which is not connected, is dimmed and says why.
#[test]
fn each_backup_has_a_restore_button_that_names_it() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = with_backups(&mut cx);
    let buttons = restore_buttons(vcx);
    assert_eq!(buttons.len(), 4, "{buttons:?}");
    let clara: Vec<_> = buttons
        .iter()
        .filter(|(name, ..)| name.ends_with(" on Kobo Clara 2E…"))
        .collect();
    assert_eq!(clara.len(), 3, "{buttons:?}");
    assert!(clara.iter().all(|(_, _, dimmed)| !dimmed), "{clara:?}");
    let kindle = buttons
        .iter()
        .find(|(name, ..)| name.ends_with(" on Kindle 4…"))
        .expect("the button of the Kindle");
    assert_eq!(kindle.1, "Connect Kindle 4 to restore this backup.");
    assert!(kindle.2, "the button of the Kindle is dimmed");
    assert!(button_named(vcx, "Show all 4 backups"));

    click_on(vcx, "backups-show-all-0");
    assert_eq!(restore_buttons(vcx).len(), 5);
}

/// `SettingsDevicesRestore.dc.html`: "Restore…" opens the alert with the sync first as its
/// default button, under the tag "Experimental". Escape closes it, and Cancel too.
#[test]
fn restore_asks_first_with_the_sync_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = with_backups(&mut cx);
    click_on(vcx, "backup-restore-0-0");
    assert!(restore_open(&view, vcx), "the alert shows");
    assert!(drawn(vcx, "experimental-tag".into()));
    for name in [
        "Sync first, then restore",
        "Restore without syncing",
        "Cancel",
    ] {
        assert!(button_named(vcx, name), "{name}");
    }
    assert!(
        press_to(vcx, "tab", 1, Role::Button, "Sync first, then restore"),
        "Tab reaches the default button first: {:?}",
        focused(vcx)
    );
    press(vcx, "escape");
    assert!(!restore_open(&view, vcx), "Escape closes the alert");
    assert_eq!(
        focused(vcx),
        Some((Role::Window, "Settings".to_owned())),
        "the focus goes back to the window"
    );

    click_on(vcx, "backup-restore-0-0");
    assert!(restore_open(&view, vcx));
    click_on(vcx, "restore-cancel");
    assert!(!restore_open(&view, vcx), "Cancel closes the alert");
}

/// `SettingsDevicesRestoreNoLibrary.dc.html`: without a library in the library window, no
/// sync can run first. The alert has "Restore" and Cancel, and no tag.
#[test]
fn restore_without_an_open_library_offers_no_sync() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = with_backups(&mut cx);
    vcx.update(|_, cx| ryn_ui::shared::publish(ryn_ui::shared::Change::CurrentLibrary(None), cx));
    click_on(vcx, "backup-restore-0-0");
    assert!(restore_open(&view, vcx), "the alert shows");
    assert!(!drawn(vcx, "experimental-tag".into()));
    assert!(button_named(vcx, "Restore"));
    assert!(!button_named(vcx, "Sync first, then restore"));
}
