use crate::common;

use common::*;
use gpui::accesskit::{Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::long_tasks::LongTask;
use ryn_view::settings::state::Tab;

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

fn with_kobo(cx: &mut TestAppContext) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_settings(cx, middlemarch(), Tab::Ereaders);
    view.update_in(vcx, |v, _, cx| {
        v.state.ereaders = vec![known_kobo()];
        cx.notify();
    });
    settle(vcx);
    (view, vcx)
}

#[test]
fn the_row_of_an_e_reader_is_said_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = with_kobo(&mut cx);
    for name in ["Kobo Libra Colour", "Bedside Kobo"] {
        view.update_in(vcx, |v, _, cx| {
            v.state.ereaders[0].name = name.into();
            cx.notify();
        });
        settle(vcx);
        let nodes = tree(vcx);
        assert_eq!(times_said(&nodes, "21 books"), 1, "{name}");
        let rename = description_of(&nodes, Role::Button, &format!("Rename {name}…"));
        let row = format!("{name}. 21 books synced, syncing since");
        assert!(rename.starts_with(&row), "{rename:?}");
    }
}

#[test]
fn each_default_of_the_e_readers_says_its_hint_and_that_it_is_a_default() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Ereaders);
    let nodes = tree(vcx);
    for (option, hint) in [
        (
            "Convert EPUB to KEPUB when sending",
            "Same text, with Kobo’s page numbers",
        ),
        (
            "Merge highlights, notes and words",
            "Off replaces them, so each book on the target ends up exactly like the source.",
        ),
        (
            "Keep finished books",
            "On keeps the books that are 100% read in the library finished",
        ),
    ] {
        let node = labeled(&nodes, Role::CheckBox, option).expect(option);
        assert_eq!(node.toggled(), Some(Toggled::True), "{option}");
        let said = node.description().unwrap_or_default();
        assert!(said.starts_with(hint), "{option}: {said:?}");
        for words in [
            "The default for every e-reader",
            "“Options for this device”",
        ] {
            assert!(said.contains(words), "{option}: {said:?}");
        }
    }
}

#[test]
fn each_row_of_a_page_is_a_group_with_its_name_and_its_second_line() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Ereaders);
    let nodes = tree(vcx);
    let line = |role, row: &str| {
        let group = labeled(&nodes, role, row).expect(row);
        group.description().map(str::to_owned)
    };
    let syncing = line(Role::Group, "Syncing");
    assert_eq!(
        syncing.as_deref(),
        Some("Defaults; each review can change them")
    );
    let sending = line(Role::Group, "Sending books");
    assert_eq!(
        sending.as_deref(),
        Some(
            "The default for every e-reader. “Options for this device” on the Sync page of an \
             e-reader changes it for that e-reader."
        )
    );
    assert_eq!(line(Role::RadioGroup, "When an e-reader connects"), None);
}

#[test]
fn the_buttons_of_an_e_reader_say_its_name() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = with_kobo(&mut cx);
    let buttons = names_of(&tree(vcx), Role::Button);
    for wanted in ["Rename Kobo Libra Colour…", "Forget Kobo Libra Colour…"] {
        assert!(
            buttons.iter().any(|b| b == wanted),
            "no {wanted} in {buttons:?}"
        );
    }
}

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
    assert_eq!(
        description_of(&nodes, Role::RadioButton, stay),
        "2 of 2. The sidebar still shows the device and its changes."
    );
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

#[test]
fn escape_in_the_name_of_an_e_reader_gives_the_focus_to_its_rename_button() {
    let rename = "Rename Kobo Libra Colour…";
    let mut cx = TestAppContext::single();
    let (_view, vcx) = with_kobo(&mut cx);
    press_button(vcx, rename);
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::TextInput));
    press(vcx, "escape");
    assert_eq!(focused(vcx), Some((Role::Button, rename.to_owned())));
}

#[test]
fn send_kindle_books_as_is_a_choice_of_books_or_personal_documents() {
    let mut cx = TestAppContext::single();
    let backend = middlemarch();
    let stored = backend.stored_device_options.clone();
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Ereaders);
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

    let (choice, _) =
        find_with_id(&nodes, Role::RadioButton, "Personal documents").expect("the choice");
    a11y_press(vcx, choice);
    assert_eq!(
        radios(&tree(vcx), "Send Kindle books as"),
        [
            ("Books".to_owned(), Some(Toggled::False)),
            ("Personal documents".to_owned(), Some(Toggled::True)),
        ]
    );
    assert_eq!(
        stored.lock().unwrap().map(|o| o.kindle_content_type),
        Some(KindleContentType::Pdoc)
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
    let width = 5. + 6. + 9. * 0.6 * 12.5;
    assert!((f(mark.size.width) - width).abs() < 1., "{mark:?}");
    let nodes = tree(vcx);
    let connected = read_texts(&nodes, "Connected");
    assert_eq!(connected, ["Connected"], "at the head of the backups");
    assert!(read_texts(&nodes, "\u{25CF}").is_empty());
    let rename = description_of(&nodes, Role::Button, "Rename Kobo Clara 2E…");
    assert!(rename.contains("connected"), "{rename:?}");
}

fn with_backups(cx: &mut TestAppContext) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    with_backups_of(cx, middlemarch())
}

fn with_backups_of(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_settings(cx, fake, Tab::Ereaders);
    vcx.simulate_resize(size(px(880.), px(1600.)));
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

fn button_named(vcx: &mut VisualTestContext, name: &str) -> bool {
    names_of(&tree(vcx), Role::Button).iter().any(|n| n == name)
}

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

#[test]
fn a_quit_knows_that_a_restore_runs() {
    let mut cx = TestAppContext::single();
    let mut fake = middlemarch();
    fake.devices = vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: MOUNT.into(),
        model: Some("Kobo Clara 2E".into()),
        id: Some(CLARA_ID.into()),
        key: Some(format!("kobo:{CLARA_ID}")),
        ..Default::default()
    }];
    let (tasks, seen) = (fake.long_tasks.clone(), fake.tasks_seen.clone());
    let (_view, vcx) = with_backups_of(&mut cx, fake);
    *tasks.lock().unwrap() = Some(vcx.update(|_, cx| ryn_ui::shared::long_tasks(cx)));
    click_on(vcx, "backup-restore-0-0");
    assert!(press_to(
        vcx,
        "tab",
        2,
        Role::Button,
        "Restore without syncing"
    ));
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(*seen.lock().unwrap(), [LongTask::RestoreBackup]);
}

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
