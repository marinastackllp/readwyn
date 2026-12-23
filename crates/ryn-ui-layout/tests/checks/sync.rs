//! The Sync screen and its review sheet: the direction cards sit side by side when the
//! page has room and stack when it has not, and the hints of a change stay in the
//! content column of the sheet.
//!
//! The keyboard and a screen reader on the Sync screen: the first control names the device,
//! each button says what it acts on, and the news of a sync is live.

use crate::common;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use common::*;
use gpui::accesskit::{Node, NodeId, Role};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::Screen;
use ryn_view::sync::direction_title;

#[test]
fn the_direction_cards_sit_side_by_side_when_the_page_has_room() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        kobo_counts_fake(),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.go(Screen::Sync, cx));
    let from = bounds(vcx, "sync-from-device-card");
    let to = bounds(vcx, "sync-to-device-card");
    let page = bounds(vcx, "sync-page");
    assert_eq!(from.top(), to.top());
    assert!(to.left() >= from.right() + gpui::px(16.), "{from:?} {to:?}");
    assert!(to.right() <= page.right(), "{to:?} in {page:?}");
}

/// `Sync.dc.html`: the page is 920 px wide with its margins of 28 px, so the cards take
/// 864 px.
#[test]
fn the_direction_cards_take_864_px_of_a_wide_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        kobo_counts_fake(),
        Appearance::default(),
        1600.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.go(Screen::Sync, cx));
    let from = bounds(vcx, "sync-from-device-card");
    let to = bounds(vcx, "sync-to-device-card");
    assert_eq!(f(to.right() - from.left()), 864., "{from:?} {to:?}");
}

#[test]
fn the_direction_cards_stack_on_a_narrow_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        kobo_counts_fake(),
        Appearance::default(),
        820.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.go(Screen::Sync, cx));
    let from = bounds(vcx, "sync-from-device-card");
    let to = bounds(vcx, "sync-to-device-card");
    let page = bounds(vcx, "sync-page");
    assert!(to.top() >= from.bottom(), "{from:?} {to:?}");
    assert!(from.right() <= page.right() && to.right() <= page.right());
    assert!(f(from.size.width) >= 300.);
}

#[test]
fn the_hint_of_progress_that_moves_back_stays_in_the_content_column() {
    let mut cx = TestAppContext::single();
    let mut fake = kobo_counts_fake();
    fake.sync = Some(SyncPreview {
        id: 1,
        direction: SyncDirection::ToDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: vec![SyncRow {
            id: 1,
            book: BookId(1),
            book_title: "Middlemarch".into(),
            item: SyncItem::Field {
                field: SyncField::Progress,
                from: Some("22% · ~p. 196".into()),
                to: "18%".into(),
            },
            target_newer: false,
            target_modified: None,
            moves_back: true,
            device_ahead: true,
        }],
        notes: vec![],
        left_out: vec![],
        left_out_rows: vec![LeftOutRow {
            kind: LeftOutKind::Book,
            device_path: None,
            book: Some(BookId(2)),
            book_title: "Silas Marner".into(),
            text: None,
            reason: "Not on the device. Send it from its book page first.".into(),
        }],
        unread_highlights: Vec::new(),
        notice: None,
    });
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, window, cx| {
        v.go(Screen::Sync, cx);
        v.preview_sync(
            PathBuf::from("/Volumes/KOBOeReader"),
            SyncDirection::ToDevice,
            window,
            cx,
        )
    });
    let sheet = bounds(vcx, "sync-sheet");
    let content = bounds(vcx, "sync-content 1");
    assert!(f(sheet.size.width) <= 720.5, "{sheet:?}");
    assert!(content.right() <= sheet.right(), "{content:?} in {sheet:?}");
    assert!(f(content.size.height) > 20., "{content:?}");
    let left_out = bounds(vcx, "sync-left-out");
    assert!(left_out.top() >= content.bottom());
    // Progress that moves the device back starts unticked.
    view.update(vcx, |v, _| {
        let dialog = v.state.sync.dialog.as_ref().unwrap();
        assert!(!dialog.is_checked(1));
    });
}

/// Without a device, the card says how to connect one, and its text wraps inside the
/// dashed edge of the card at every width.
#[test]
fn the_text_without_a_device_wraps_inside_its_card() {
    // The padding of the card and its dashed edge.
    const INSET: f32 = 24. + 1.5;
    for width in [960., 1216., 1600.] {
        let mut cx = TestAppContext::single();
        let mut fake = kobo_counts_fake();
        fake.devices = Vec::new();
        let (view, vcx) = open(&mut cx, fake, Appearance::default(), width, 800.);
        update(&view, vcx, |v, _, cx| v.go(Screen::Sync, cx));
        let card = bounds(vcx, "sync-no-device");
        let text = bounds(vcx, "sync-no-device-text");
        assert!(
            f(text.right()) <= f(card.right()) - INSET,
            "at {width} px: {text:?} in {card:?}"
        );
        // The column of the text takes the rest of the card, so the text wraps at the
        // padding of the card whatever its width: real faces measure narrower than the
        // faces of these tests, and the text must not size the column.
        assert!(
            (f(card.right()) - INSET - f(text.right())).abs() < 1.,
            "at {width} px: the column ends at {:?}, the card at {:?}",
            text.right(),
            card.right()
        );
    }
}

// "Rename…" on the Sync page (SyncRename.dc.html).
/// The device box has "Rename Kobo Clara 2E…". Return opens the field "Name of the device"
/// with the focus; Return saves, the focus goes back to Rename, which says the new name,
/// and the rename is the call of Settings › E-readers.
#[test]
fn rename_on_the_sync_page_renames_the_device() {
    let mut cx = TestAppContext::single();
    let backend = Devices::new(vec![kobo_with_id()]);
    let renamed = backend.renamed.clone();
    let (view, vcx) = open_devices(&mut cx, backend);
    update(&view, vcx, |v, window, cx| {
        v.open_place(Screen::Sync, window, cx)
    });
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Eject device".to_owned()))
    );
    // Rename… is the first control of the page after the toolbar. On Windows the caption
    // buttons of the toolbar come between them.
    let most = 3 + window_controls_drawn(vcx);
    assert!(
        press_to(vcx, "tab", most, Role::Button, "Rename Kobo Clara 2E…"),
        "Tab from Eject device reaches Rename: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    let field = focused_node(vcx).expect("the focus");
    assert_eq!(field.role(), Role::TextInput);
    assert_eq!(field.label(), Some("Name of the device"));
    assert!(find_node(vcx, Role::Button, "Rename").is_none());
    assert!(find_node(vcx, Role::Button, "Save").is_some());
    assert!(find_node(vcx, Role::Button, "Cancel").is_some());
    // The whole name is selected: typing replaces it.
    vcx.simulate_input("Bedside Kobo");
    settle(vcx);
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(
        renamed.lock().unwrap().as_slice(),
        [("kobo:1".to_owned(), Some("Bedside Kobo".to_owned()))]
    );
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Rename Bedside Kobo…".to_owned()))
    );
    assert!(find_node(vcx, Role::Button, "More for Bedside Kobo").is_some());
}

/// Escape in the field keeps the old name, and gives the focus back to Rename.
#[test]
fn escape_in_the_name_of_the_device_keeps_the_old_name() {
    let mut cx = TestAppContext::single();
    let backend = Devices::new(vec![kobo_with_id()]);
    let renamed = backend.renamed.clone();
    let (view, vcx) = open_devices(&mut cx, backend);
    update(&view, vcx, |v, window, cx| {
        v.open_place(Screen::Sync, window, cx)
    });
    let most = 3 + window_controls_drawn(vcx);
    assert!(press_to(
        vcx,
        "tab",
        most,
        Role::Button,
        "Rename Kobo Clara 2E…"
    ));
    press(vcx, "enter");
    vcx.simulate_input("Other");
    settle(vcx);
    press(vcx, "escape");
    assert!(renamed.lock().unwrap().is_empty());
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Rename Kobo Clara 2E…".to_owned()))
    );
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Sync);
}

/// A device without a record of the libraries has no Rename.
#[test]
fn a_device_without_a_record_has_no_rename() {
    let mut cx = TestAppContext::single();
    let backend = Devices::new(vec![kobo_with_id()]);
    backend.known.lock().unwrap().clear();
    let (view, vcx) = open_devices(&mut cx, backend);
    update(&view, vcx, |v, window, cx| {
        v.open_place(Screen::Sync, window, cx)
    });
    assert!(
        find_node(vcx, Role::Button, "Rename").is_none(),
        "{:?}",
        names_of_role(vcx, Role::Button)
    );
}

// The texts of the Sync boards (Sync.dc.html, SyncNoDevice.dc.html).
/// Without a device: the box says that a sync only reads the device, and "Your devices"
/// counts the books synced.
#[test]
fn the_sync_page_without_a_device_says_the_books_synced() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_devices(&mut cx, Devices::new(Vec::new()));
    update(&view, vcx, |v, window, cx| {
        v.open_place(Screen::Sync, window, cx)
    });
    let no_device = find_node(vcx, Role::Group, "No device connected").expect("the box");
    assert_eq!(
        no_device.description(),
        Some(
            "Connect your Kobo or Kindle with a USB cable. On a Kobo, tap Connect on its \
             screen. A sync only reads the device until you review it."
        )
    );
    let nodes = tree(vcx);
    let line = nodes
        .values()
        .map(|n| name(&nodes, n))
        .find(|said| said.starts_with("31 books synced · syncing since 14\u{a0}Mar\u{a0}2024"));
    assert!(line.is_some(), "the line of Kobo Clara 2E in Your devices");
    // The drawing of the e-reader (`SyncNoDevice.dc.html`), not the icon of 20 px.
    let reader = bounds(vcx, "small-reader");
    assert_eq!(
        (f(reader.size.width), f(reader.size.height)),
        (18.5, 25.5),
        "{reader:?}"
    );
}

/// The ids of the nodes in the node `id`, not the node itself, and not the nodes in a node
/// of the role `skip`.
fn inside_but_role(nodes: &HashMap<NodeId, Node>, id: NodeId, skip: Role) -> Vec<NodeId> {
    let mut found = Vec::new();
    let mut open: Vec<NodeId> = nodes
        .get(&id)
        .map(|n| n.children().to_vec())
        .unwrap_or_default();
    while let Some(at) = open.pop() {
        let Some(node) = nodes.get(&at) else {
            continue;
        };
        found.push(at);
        if node.role() != skip {
            open.extend(node.children().iter().copied());
        }
    }
    found
}

/// The group "Options for this device" holds only its switches. Otherwise Orca reads the
/// drawn title and hint of every switch as the focus enters the group, and the focused
/// switch says its own again.
#[test]
fn the_options_of_the_device_hold_only_their_switches() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sync_from_library(&mut cx, sync_fake_with_highlight());
    let nodes = tree(vcx);
    let (group, _) = find_with_id(&nodes, Role::Group, "Options for this device")
        .unwrap_or_else(|| panic!("no group in {:?}", names_of(&nodes, Role::Group)));
    let loose: Vec<String> = inside_but_role(&nodes, group, Role::Switch)
        .into_iter()
        .filter_map(|at| nodes.get(&at))
        .filter(|n| n.role() != Role::Switch)
        .filter_map(|n| n.label().or(n.value()))
        .map(str::to_owned)
        .collect();
    assert!(loose.is_empty(), "the group reads {loose:?}");
    assert!(!names_of(&nodes, Role::Switch).is_empty(), "the switches");
}

/// The merge option says what On and Off do, in the words of the library and of the device,
/// on the Sync screen and in the review, not only what Off does in the words "target" and
/// "source".
#[test]
fn the_merge_option_says_what_on_and_off_do() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sync_from_library(&mut cx, sync_fake_with_highlight());
    let nodes = tree(vcx);
    let (_, switch) = find_with_id(&nodes, Role::Switch, "Merge highlights")
        .unwrap_or_else(|| panic!("no switch in {:?}", names_of(&nodes, Role::Switch)));
    let said = switch.description().unwrap_or_default();
    assert!(said.starts_with("On keeps"), "{said:?}");
    assert!(!said.contains("target"), "{said:?}");
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(PathBuf::from(MOUNT), SyncDirection::FromDevice, window, cx)
    });
    let nodes = tree(vcx);
    let (_, check) = find_with_id(&nodes, Role::CheckBox, "Merge highlights")
        .unwrap_or_else(|| panic!("no check box in {:?}", names_of(&nodes, Role::CheckBox)));
    let said = check.description().unwrap_or_default();
    assert!(said.contains("only the library has"), "{said:?}");
    assert!(!said.contains("source"), "{said:?}");
}

/// "Eject device" says the date of the first sync as a sync that happened: "syncing since 2
/// Dec\u{a0}2026" sounds like a sync that still runs.
#[test]
fn eject_device_says_the_first_sync_as_a_sync_that_happened() {
    let mut cx = TestAppContext::single();
    let mut fake = sync_fake_with_highlight();
    fake.contents = Some(DeviceContents {
        registered: Some(RegisteredDevice {
            key: "kobo:1".into(),
            model: Some("Kobo Clara 2E".into()),
            volume: "KOBOeReader".into(),
            first_seen: Timestamp::parse_rfc3339("2026-12-02T10:00:00Z").expect("a time"),
        }),
        ..contents()
    });
    let (_view, vcx) = open_sync_from_library(&mut cx, fake);
    let nodes = tree(vcx);
    let (_, eject) = find_with_id(&nodes, Role::Button, "Eject device")
        .unwrap_or_else(|| panic!("no Eject device in {:?}", names_of(&nodes, Role::Button)));
    let said = eject.description().unwrap_or_default();
    assert!(said.contains("synced with Readwyn since"), "{said:?}");
    assert!(!said.contains("syncing since"), "{said:?}");
}

/// The card is a tab stop only while it holds the focus of a sync: Tab on the Sync screen
/// goes from the controls before the cards to the button of the first card.
#[test]
fn a_card_that_holds_no_focus_is_no_tab_stop() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library_with_kobo(&mut cx, sync_fake_two_books());
    update(&view, vcx, |v, window, cx| {
        v.go(ryn_view::state::Screen::Sync, cx);
        v.load_device_contents(cx);
        v.focus_sync_screen(window);
    });
    let card = ryn_view::sync::direction_title(SyncDirection::FromDevice).to_owned();
    for _ in 0..12 {
        press(vcx, "tab");
        let now = focused_described(vcx);
        assert!(
            !now.as_ref()
                .is_some_and(|(role, name, _)| *role == Role::Group && *name == card),
            "Tab stopped on the card {now:?}"
        );
        if now
            .as_ref()
            .is_some_and(|(role, name, _)| *role == Role::Button && name.starts_with("Review"))
        {
            return;
        }
    }
    panic!("Tab did not reach the button of a card");
}

/// An Android Tolino shows both direction cards, the list "Not available on this Tolino",
/// and no options of the device: neither option acts on it (`SyncAndroidTolino.dc.html`).
#[test]
fn an_android_tolino_shows_its_cards_and_no_options() {
    use DeviceFeature as F;
    let mut cx = TestAppContext::single();
    let mut fake = kobo_counts_fake();
    let lacks = [
        F::Model,
        F::Progress,
        F::Status,
        F::Rating,
        F::TimeSpent,
        F::HighlightColors,
        F::HighlightDeletions,
        F::HighlightsToDevice,
        F::MyWords,
        F::Collections,
    ];
    fake.devices = vec![DeviceInfo {
        name: "tolino".into(),
        model: Some("Tolino".into()),
        firmware: Some("16.2.2".into()),
        key: Some("tolino:1".into()),
        kind: DeviceKind::AndroidTolino,
        unavailable: lacks
            .into_iter()
            .map(|feature| UnavailableFeature {
                feature,
                reason: "A Tolino keeps it inside the device.".into(),
            })
            .collect(),
        ..kobo()
    }];
    let count = |changes, books| ChangeCount { changes, books };
    fake.counts = Some(SyncCounts {
        from_device: count(2, 1),
        to_device: count(0, 0),
    });
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 1800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Sync, cx));
    let from = bounds(vcx, "sync-from-device-card");
    let to = bounds(vcx, "sync-to-device-card");
    assert_eq!(from.top(), to.top());
    let unavailable = bounds(vcx, "sync-unavailable");
    assert!(
        unavailable.top() >= from.bottom(),
        "{from:?} {unavailable:?}"
    );
    let nodes = tree(vcx);
    assert!(
        find_with_id(&nodes, Role::Group, "Options for this device").is_none(),
        "no options: {:?}",
        names_of(&nodes, Role::Group)
    );
}

fn libra_kobo_with_free(free: u64) -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from(MOUNT),
        model: Some("Kobo Libra Colour".into()),
        firmware: Some("4.45".into()),
        id: Some("1".into()),
        key: Some("kobo:1".into()),
        free_bytes: Some(free),
        capacity_bytes: Some(32_000_000_000),
        book_count: Some(22),
        ..Default::default()
    }
}

/// A Kobo with a book that the library does not have, 8 changes from the device and 5 to
/// it, and Goodreads as a reading service.
fn goodreads_sync_fake() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.devices = vec![libra_kobo_with_free(28_800_000_000)];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![DeviceBookInfo {
            title: "Silas Marner".into(),
            author: Some("George Eliot".into()),
            path: "Silas Marner.epub".into(),
            on_card: false,
            percent_read: None,
            in_device_database: true,
            size: None,
        }],
        registered: None,
        not_yet_added: 0,
    });
    let count = |changes, books| ChangeCount { changes, books };
    fake.counts = Some(SyncCounts {
        from_device: count(8, 3),
        to_device: count(5, 4),
    });
    fake.services = vec![ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected: false,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::Configured,
    }];
    fake
}

/// The names and the ids of the nodes whose name is one of `words`, in order: for the
/// sections under the books that only the device has, the group "Options for this device"
/// and its title, and the reading services.
fn ids_named(vcx: &mut VisualTestContext, words: &[&str]) -> Vec<(String, NodeId)> {
    let nodes = tree(vcx);
    let mut found: Vec<(String, NodeId)> = nodes
        .iter()
        .map(|(id, n)| (name(&nodes, n), *id))
        .filter(|(said, _)| words.contains(&said.as_str()))
        .collect();
    found.sort();
    found
}

/// The Sync screen with the focus on "Show" of the books that only the device has.
fn focus_show(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(
        cx,
        goodreads_sync_fake(),
        Appearance::default(),
        1280.,
        800.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, window, cx| {
        v.go(Screen::Sync, cx);
        v.load_device_contents(cx);
        v.focus_sync_screen(window);
    });
    for _ in 0..12 {
        if focused_with_id(vcx)
            .is_some_and(|(_, role, said)| role == Role::Button && said == "Show")
        {
            return (view, vcx);
        }
        press(vcx, "tab");
    }
    panic!("Tab did not reach Show: {:?}", focused_with_id(vcx));
}

/// The check for devices every two seconds can find other details of the same Kobo (its
/// free space). The same device keeps its contents while they load again. Otherwise the
/// books that only the Kobo has leave the Sync screen until the next load of the contents
/// comes back, and with them goes "Show", which had the focus: Orca says "Readwyn frame",
/// the next Tab goes to the first control of the window, not to "Options for this device",
/// and the nodes of the sections under it change too.
#[test]
fn a_change_of_the_details_of_the_device_keeps_the_focus_and_the_sections() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = focus_show(&mut cx);
    let (show, _, _) = focused_with_id(vcx).expect("Show has the focus");
    let stable = [
        "Options for this device",
        "Reading services",
        "Goodreads",
        "Not connected",
    ];
    let before = ids_named(vcx, &stable);
    assert!(
        before
            .iter()
            .any(|(said, _)| said == "Options for this device"),
        "{before:?}"
    );

    // The check for devices: the same Kobo with less free space. The frame before the
    // contents load again.
    view.update_in(vcx, |v, _, cx| {
        let applied = v
            .state
            .sync
            .apply_detected_devices(vec![libra_kobo_with_free(28_700_000_000)], false);
        assert!(applied.changed);
        cx.notify();
    });
    settle(vcx);
    let now = focused_with_id(vcx);
    assert_eq!(
        now.as_ref()
            .map(|(id, role, said)| (*id, *role, said.as_str())),
        Some((show, Role::Button, "Show")),
        "the focus left Show as the device was checked: {now:?}"
    );
    assert_eq!(
        ids_named(vcx, &stable),
        before,
        "the sections under the books that only the device has changed their nodes"
    );

    // The contents load again, as after each change of the list of devices.
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    let now = focused_with_id(vcx);
    assert_eq!(
        now.as_ref()
            .map(|(id, role, said)| (*id, *role, said.as_str())),
        Some((show, Role::Button, "Show")),
        "the focus left Show as the contents loaded again: {now:?}"
    );
    assert_eq!(ids_named(vcx, &stable), before);

    // Tab goes from Show into the options of the device.
    press(vcx, "tab");
    let next = focused_with_id(vcx);
    assert!(
        next.as_ref()
            .is_some_and(|(_, role, said)| *role == Role::Switch
                && said == "Convert EPUB to KEPUB when sending"),
        "Tab from Show went to {next:?}"
    );
}

/// "Keep finished books" says what On and Off do, on the Sync screen and in the review, as
/// Merge just before it does.
#[test]
fn keep_finished_books_says_what_on_and_off_do() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sync_focused(&mut cx);
    let check = |said: Option<String>| {
        let said = said.unwrap_or_default();
        assert!(said.starts_with("On "), "{said:?}");
        assert!(said.contains("Off "), "{said:?}");
        assert!(said.contains("Kobo"), "{said:?}");
    };
    check(description_of_named(
        vcx,
        Role::Switch,
        "Keep finished books",
    ));
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(PathBuf::from(MOUNT), SyncDirection::FromDevice, window, cx)
    });
    check(description_of_named(
        vcx,
        Role::CheckBox,
        "Keep finished books",
    ));
}

/// After "Show", the books that only the device has are a list, one Tab stop after "Hide",
/// and the arrow keys move through it. As loose texts, Tab goes on to "Options for this
/// device", and a screen reader hears only "expanded" and "Hide".
#[test]
fn the_books_only_on_the_device_are_a_list_after_hide() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sync_focused(&mut cx);
    assert!(
        press_to(vcx, "tab", 12, Role::Button, "Show"),
        "Tab reaches Show: {:?}",
        focused_full(vcx)
    );
    press(vcx, "enter");
    assert!(
        focused_full(vcx).is_some_and(|(_, role, said, _)| role == Role::Button && said == "Hide"),
        "{:?}",
        focused_full(vcx)
    );
    press(vcx, "tab");
    let first = focused_full(vcx);
    let Some((first_id, role, said, _)) = first.clone() else {
        panic!("no focus after Hide");
    };
    assert_eq!(role, Role::ListItem, "Tab from Hide went to {first:?}");
    assert_eq!(
        said,
        "Sunrise on the Reaping, by Suzanne Collins. KEPUB, 2.0 MB, not opened"
    );
    let nodes = tree(vcx);
    let in_list = nodes.iter().any(|(id, n)| {
        let mut inside = HashSet::new();
        collect_subtree(&nodes, *id, &mut inside);
        n.role() == Role::List
            && n.label()
                .is_some_and(|l| l == "Books that are not in this library")
            && inside.contains(&first_id)
    });
    assert!(in_list, "the book is not in the list of the books");
    press(vcx, "down");
    assert!(
        focused_full(vcx).is_some_and(|(_, role, said, _)| role == Role::ListItem
            && said.starts_with("Meditations, by Marcus Aurelius")),
        "↓ goes to the next book: {:?}",
        focused_full(vcx)
    );
    press(vcx, "down");
    assert!(
        focused_full(vcx).is_some_and(|(_, _, said, _)| said.starts_with("Meditations")),
        "↓ on the last book stays: {:?}",
        focused_full(vcx)
    );
    press(vcx, "home");
    assert_eq!(focused_full(vcx).map(|(id, _, _, _)| id), Some(first_id));
    // The list is one Tab stop: Tab goes on to the options of the device.
    press(vcx, "tab");
    assert!(
        focused_full(vcx).is_some_and(|(_, role, said, _)| role == Role::Switch
            && said == "Convert EPUB to KEPUB when sending"),
        "Tab from the list went to {:?}",
        focused_full(vcx)
    );
}

/// The parent of each node.
fn parents(nodes: &HashMap<NodeId, Node>) -> HashMap<NodeId, NodeId> {
    let mut up = HashMap::new();
    for (id, node) in nodes {
        for child in node.children() {
            up.insert(*child, *id);
        }
    }
    up
}

/// The name of the nearest group with a name around the node `id`.
fn group_of(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Option<String> {
    let up = parents(nodes);
    let mut at = id;
    while let Some(parent) = up.get(&at) {
        if let Some(node) = nodes.get(parent)
            && node.role() == Role::Group
            && let Some(label) = node.label()
        {
            return Some(label.to_owned());
        }
        at = *parent;
    }
    None
}

/// The ids of the nodes in the node `id`, not the node itself, and not the nodes in a node
/// that `skip` takes.
fn inside_but(
    nodes: &HashMap<NodeId, Node>,
    id: NodeId,
    skip: &dyn Fn(&Node) -> bool,
) -> Vec<NodeId> {
    let mut found = Vec::new();
    let mut open: Vec<NodeId> = nodes
        .get(&id)
        .map(|n| n.children().to_vec())
        .unwrap_or_default();
    while let Some(at) = open.pop() {
        let Some(node) = nodes.get(&at) else {
            continue;
        };
        if skip(node) {
            continue;
        }
        found.push(at);
        open.extend(node.children().iter().copied());
    }
    found
}

/// The words of the labels in the node `id`, outside its buttons.
fn loose_labels(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Vec<String> {
    inside_but(nodes, id, &|n| n.role() == Role::Button)
        .into_iter()
        .filter_map(|at| nodes.get(&at))
        .filter(|n| n.role() == Role::Label)
        .map(|n| name(nodes, n))
        .collect()
}

/// The node of the live status with the name of the screen.
fn screen_status(vcx: &mut VisualTestContext, screen: &str) -> Option<NodeId> {
    tree(vcx)
        .into_iter()
        .find(|(_, n)| n.role() == Role::Status && n.live().is_some() && n.label() == Some(screen))
        .map(|(id, _)| id)
}

/// "Eject device" is the first control of the screen, and it says the device and its
/// connection, so that a control in the Tab order names the Kobo.
#[test]
fn the_eject_button_names_the_device_and_its_connection() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sync(&mut cx, sync_fake());
    let nodes = tree(vcx);
    let (_, eject) = find_with_id(&nodes, Role::Button, "Eject device")
        .unwrap_or_else(|| panic!("no Eject device in {:?}", names_of(&nodes, Role::Button)));
    let said = eject.description().unwrap_or_default();
    assert!(
        said.contains("Kobo Clara 2E") && said.contains("Connected over USB"),
        "Eject device says {said:?}"
    );
}

/// Each card is a group with the name of its direction, and its button says the state and
/// the text of its card, so that the two buttons "Review" say their direction.
#[test]
fn each_review_button_is_in_the_group_of_its_direction_and_says_its_changes() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sync(&mut cx, sync_fake());
    let nodes = tree(vcx);
    let buttons = names_of(&nodes, Role::Button);
    let (from_id, from) = find_with_id(&nodes, Role::Button, "Review 8 changes")
        .unwrap_or_else(|| panic!("no Review 8 changes in {buttons:?}"));
    let (to_id, to) = find_with_id(&nodes, Role::Button, "Review 5 changes")
        .unwrap_or_else(|| panic!("no Review 5 changes in {buttons:?}"));
    assert_eq!(
        group_of(&nodes, from_id).as_deref(),
        Some(direction_title(SyncDirection::FromDevice))
    );
    assert_eq!(
        group_of(&nodes, to_id).as_deref(),
        Some(direction_title(SyncDirection::ToDevice))
    );
    let from_said = from.description().unwrap_or_default();
    let to_said = to.description().unwrap_or_default();
    assert!(
        from_said.starts_with("8 changes in 3 books. "),
        "{from_said:?}"
    );
    assert!(to_said.starts_with("5 changes in 4 books. "), "{to_said:?}");
}

/// A Kobo without a book of the library: each card says that no book is on both sides, and
/// "Open library" under them leads to the covers that send (`SyncNoneShared.dc.html`).
#[test]
fn a_device_that_shares_no_book_offers_the_library() {
    let mut cx = TestAppContext::single();
    let mut fake = sync_fake();
    fake.counts = Some(SyncCounts::default());
    fake.contents.as_mut().expect("the contents").in_library = vec![];
    fake.facets.total = 1;
    let (view, vcx) = open_sync(&mut cx, fake);
    let nodes = tree(vcx);
    let said: Vec<&str> = nodes
        .values()
        .filter(|n| n.role() == Role::Button && name(&nodes, n) == "Review")
        .filter_map(|n| n.description())
        .collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(
        said.iter()
            .all(|words| words.starts_with("No book is on both sides yet. ")),
        "{said:?}"
    );
    let notice = bounds(vcx, "sync-first-send");
    assert!(notice.top() >= bounds(vcx, "sync-from-device-card").bottom());
    assert!(
        press_to(vcx, "tab", 30, Role::Button, "Open library"),
        "{:?}",
        names_of(&nodes, Role::Button)
    );
    press(vcx, "enter");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

/// The contents of the device did not load: the cards do not say that no book is shared.
#[test]
fn a_device_that_is_not_read_does_not_say_that_no_book_is_shared() {
    let mut cx = TestAppContext::single();
    let mut fake = sync_fake();
    fake.counts = Some(SyncCounts::default());
    fake.contents = None;
    let (_view, vcx) = open_sync(&mut cx, fake);
    assert!(find_node(vcx, Role::Button, "Open library").is_none());
    let nodes = tree(vcx);
    assert!(
        nodes
            .values()
            .filter_map(|n| n.description())
            .all(|words| !words.contains("No book is on both sides")),
    );
}

/// "Show" says the books that only the device has, and whether their list is open.
#[test]
fn show_says_the_books_that_it_shows_and_whether_they_show() {
    let mut cx = TestAppContext::single();
    let mut fake = sync_fake();
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![DeviceBookInfo {
            title: "Silas Marner".into(),
            author: Some("George Eliot".into()),
            path: "Silas Marner.epub".into(),
            on_card: false,
            percent_read: None,
            in_device_database: true,
            size: None,
        }],
        registered: None,
        not_yet_added: 0,
    });
    let (_view, vcx) = open_sync(&mut cx, fake);
    let nodes = tree(vcx);
    let show = nodes
        .values()
        .find(|n| n.role() == Role::Button && name(&nodes, n) == "Show")
        .unwrap_or_else(|| panic!("no Show in {:?}", names_of(&nodes, Role::Button)));
    assert_eq!(
        show.description(),
        Some("1 book on Kobo Clara 2E is not in this library")
    );
    assert_eq!(show.is_expanded(), Some(false));
}

/// Each switch of "Options for this device" says its own row, and its second line as its
/// description. A switch that says the title of the row under it ("Reading services" for
/// the last) makes the reader turn off the wrong switch, for example the KEPUB switch as
/// "Keep finished books".
#[test]
fn each_switch_of_the_device_says_its_own_row_and_what_it_does() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sync(&mut cx, sync_fake());
    let nodes = tree(vcx);
    let switches: Vec<&Node> = nodes
        .values()
        .filter(|n| n.role() == Role::Switch)
        .collect();
    let rows = ryn_view::sync::device_option_rows(&kobo(), Some(DeviceOptions::default()));
    assert_eq!(
        switches.len(),
        rows.len(),
        "{:?}",
        names_of(&nodes, Role::Switch)
    );
    for row in rows {
        let switch = switches
            .iter()
            .find(|n| name(&nodes, n) == row.title)
            .unwrap_or_else(|| {
                panic!(
                    "no switch {:?} in {:?}",
                    row.title,
                    names_of(&nodes, Role::Switch)
                )
            });
        // The merge option and Keep finished books say what On and Off do; KEPUB and the
        // content type of a Kindle say their drawn hint.
        let maker = ryn_view::sync::maker_of(&kobo());
        let said = match row.option {
            ryn_view::sync::DeviceOption::Merge => ryn_view::sync::merge_spoken(None, &maker),
            ryn_view::sync::DeviceOption::KeepFinished => {
                ryn_view::sync::keep_finished_spoken(&maker)
            }
            ryn_view::sync::DeviceOption::Kepub
            | ryn_view::sync::DeviceOption::KindlePersonalDocuments => row.hint.to_owned(),
        };
        assert_eq!(switch.description(), Some(said.as_str()), "{}", row.title);
    }
}

/// A Kindle has the switch "Send books as personal documents" and no KEPUB switch: the
/// switch says its drawn hint (`SyncKindle.dc.html`).
#[test]
fn a_kindle_has_the_switch_of_personal_documents_and_no_kepub_switch() {
    let mut cx = TestAppContext::single();
    let mut fake = sync_fake();
    fake.devices = vec![DeviceInfo {
        kind: ryn_api::DeviceKind::Kindle,
        name: "Kindle".into(),
        model: Some("Kindle".into()),
        key: Some("kindle:1".into()),
        ..kobo()
    }];
    let (_view, vcx) = open_sync(&mut cx, fake);
    let nodes = tree(vcx);
    let mut switches = names_of(&nodes, Role::Switch);
    switches.sort();
    assert_eq!(
        switches,
        [
            "Keep finished books",
            "Merge highlights, notes and words",
            "Send books as personal documents",
        ],
    );
    let personal = labeled(&nodes, Role::Switch, "Send books as personal documents")
        .expect("the switch of personal documents");
    assert_eq!(
        personal.description(),
        Some("The Kindle lists them under Documents, not Books.")
    );
    assert_eq!(personal.toggled(), Some(gpui::accesskit::Toggled::False));
}

/// After "Eject device", the button goes with the device, and the box without a device
/// takes the focus and says so. The focus does not fall to the window.
#[test]
fn after_an_eject_the_box_without_a_device_has_the_focus() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sync(&mut cx, sync_fake());
    assert!(
        tab_until(vcx, 40, |role, name| role == Role::Button
            && name.starts_with("Eject device")),
        "Tab reaches Eject device"
    );
    update(&view, vcx, |v, window, cx| {
        v.ejected("Kobo Clara 2E", Vec::new(), window, cx)
    });
    let node = focused_node(vcx).expect("a node has the focus");
    assert_eq!(node.role(), Role::Group);
    assert_eq!(node.label(), Some("No device connected"));
    assert!(
        node.description().is_some_and(|d| d.contains("USB")),
        "{:?}",
        node.description()
    );
}

/// The button of a direction card says its text and its count once: no loose label of the
/// card holds them. Otherwise Orca reads the text, then the fragment "in 4 books" after the
/// full stop, as the focus enters the card, and the button says the same text and count
/// again.
#[test]
fn a_direction_card_says_its_text_and_its_count_once_with_its_button() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sync(&mut cx, sync_fake());
    let nodes = tree(vcx);
    let from = direction_title(SyncDirection::FromDevice);
    let (card, _) = find_with_id(&nodes, Role::Group, from)
        .unwrap_or_else(|| panic!("no group {from:?} in {:?}", names_of(&nodes, Role::Group)));
    let loose = loose_labels(&nodes, card);
    assert!(
        loose
            .iter()
            .all(|l| !l.contains("in 3 books") && !l.contains("8 changes") && !l.contains("Bring")),
        "the card reads {loose:?} beside its button"
    );
    let (_, button) = find_with_id(&nodes, Role::Button, "Review 8 changes").unwrap_or_else(|| {
        panic!(
            "no Review 8 changes in {:?}",
            names_of(&nodes, Role::Button)
        )
    });
    let said = button.description().unwrap_or_default();
    assert!(
        said.starts_with("8 changes in 3 books. Bring"),
        "the button says {said:?}"
    );
}

/// After an eject, the box without a device says its text once, as its description, and no
/// label in it repeats the text.
#[test]
fn after_an_eject_the_box_without_a_device_says_its_text_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sync(&mut cx, sync_fake());
    update(&view, vcx, |v, window, cx| {
        v.ejected("Kobo Clara 2E", Vec::new(), window, cx)
    });
    let nodes = tree(vcx);
    let (group, node) = find_with_id(&nodes, Role::Group, "No device connected")
        .unwrap_or_else(|| panic!("no box in {:?}", names_of(&nodes, Role::Group)));
    assert!(
        node.description().is_some_and(|d| d.contains("USB")),
        "{:?}",
        node.description()
    );
    let loose = loose_labels(&nodes, group);
    assert!(
        loose.iter().all(|l| !l.contains("USB")),
        "the box reads {loose:?} beside its description"
    );
}

/// As the Sync screen opens, "Eject device", its first control, takes the focus and says
/// the device. With the focus in the sidebar, a screen reader says nothing of the screen.
/// The rail and the sidebar call `LibraryWindow::focus_sync_screen` after `go`
/// (`crates/ryn-ui/src/window/sidebar.rs`).
#[test]
fn the_sync_screen_gives_its_focus_to_eject_device_as_it_opens() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library_with_review(&mut cx);
    update(&view, vcx, |v, window, cx| {
        v.go(Screen::Sync, cx);
        v.focus_sync_screen(window);
    });
    let node = focused_node(vcx).expect("a node has the focus");
    assert_eq!(node.role(), Role::Button);
    let nodes = tree(vcx);
    assert!(
        name(&nodes, &node).starts_with("Eject device"),
        "the focus is on {:?}",
        name(&nodes, &node)
    );
    assert!(
        node.description()
            .is_some_and(|d| d.contains("Kobo Clara 2E")),
        "{:?}",
        node.description()
    );
}

/// The same when both directions are up to date: "Review changes" shows the Sync screen
/// alone, and the focus goes to "Eject device", not left on the sidebar.
#[test]
fn review_changes_with_nothing_to_review_gives_the_focus_to_eject_device() {
    let mut cx = TestAppContext::single();
    let mut fake = sync_fake();
    let none = ChangeCount {
        changes: 0,
        books: 0,
    };
    fake.counts = Some(SyncCounts {
        from_device: none,
        to_device: none,
    });
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    update(&view, vcx, |v, window, cx| {
        v.review_device_changes(window, cx)
    });
    let shown = view.read_with(vcx, |v, _| v.state.sync.dialog.is_some());
    assert!(!shown, "no review opens");
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(role, name)| *role == Role::Button && name.starts_with("Eject device")),
        "the focus is on {now:?}"
    );
}

/// The status with the name of the screen keeps its id when a sheet, an alert, or a toast
/// comes or goes before it in the window. A screen reader says each new node of a live
/// region, so a new id each time makes Orca say "Sync" up to five times in a row. This test
/// needs a key on the status of `LibraryWindow::render_screen_status`
/// (`crates/ryn-ui/src/window/toast.rs`).
#[test]
fn the_name_of_the_screen_keeps_its_node_when_a_sheet_or_a_toast_shows() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sync(&mut cx, sync_fake());
    let first = screen_status(vcx, "Sync").expect("the screen says its name");
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(PathBuf::from(MOUNT), SyncDirection::FromDevice, window, cx)
    });
    assert_eq!(
        screen_status(vcx, "Sync"),
        Some(first),
        "with the review open"
    );
    update(&view, vcx, |v, window, cx| v.close_sync(window, cx));
    update(&view, vcx, |v, window, cx| {
        v.ejected("Kobo Clara 2E", vec![kobo()], window, cx)
    });
    assert_eq!(screen_status(vcx, "Sync"), Some(first), "with a toast");
}

/// The hint of "Send to device" sends the reader to "Options for this device" on the Sync
/// screen, but that title is drawn and no tab stop. Each switch of the device is in the
/// group "Options for this device", which a screen reader says as the focus enters it.
#[test]
fn each_switch_of_the_device_is_in_the_group_options_for_this_device() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.devices = vec![kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    });
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Sync, cx);
        v.load_device_contents(cx);
    });
    settle(vcx);
    let nodes = tree(vcx);
    let switches: Vec<NodeId> = nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::Switch)
        .map(|(id, _)| *id)
        .collect();
    assert!(!switches.is_empty(), "the switches of the device");
    for switch in switches {
        assert_eq!(
            group_of(&nodes, switch).as_deref(),
            Some("Options for this device"),
            "{:?}",
            nodes.get(&switch).and_then(|n| n.label())
        );
    }
}

/// Escape on a screen of a place shows the Library, with the focus on its books. Without
/// it, the reader goes back to the Library from the Sync screen with eleven Shift+Tab.
#[test]
fn escape_on_the_sync_screen_shows_the_library() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books_with_review(&mut cx);
    press_place(&view, vcx, "Sync");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Sync);
    press(vcx, "escape");
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(_, n)| n.contains("Middlemarch") || n.contains("Persuasion")),
        "the books have the focus: {now:?}"
    );
}

/// An MTP Kindle that another program holds (`SyncMtpHeld.dc.html`): the panel says why and
/// gives the steps, the direction cards do not show, and "Try again" finds the Kindle again.
/// When the other program lets go, the Kindle syncs.
#[test]
fn a_kindle_that_another_program_holds_shows_the_steps_and_try_again_finds_it() {
    let mut cx = TestAppContext::single();
    let kindle = |blocked: Option<DeviceBlocked>| DeviceInfo {
        name: "Kindle".into(),
        mount_point: PathBuf::from("/data/MTP devices/0000000000000001/Kindle"),
        model: Some("Kindle".into()),
        art: Some("kindle".into()),
        connection: DeviceConnection::Mtp,
        free_bytes: Some(12_400_000_000),
        kind: DeviceKind::Kindle,
        blocked,
        ..Default::default()
    };
    let devices = Devices::new(vec![kindle(Some(DeviceBlocked {
        reason: DeviceBlockReason::HeldByAnotherProgram,
        message: "Another program uses the Kindle. Unmount it, then try again.".into(),
    }))]);
    let connected = devices.connected.clone();
    let (view, vcx) = open_devices(&mut cx, devices);
    update(&view, vcx, |v, window, cx| {
        v.open_place(Screen::Sync, window, cx)
    });
    let panel = bounds(vcx, "sync-blocked");
    let page = bounds(vcx, "sync-page");
    assert!(panel.right() <= page.right(), "{panel:?} in {page:?}");
    assert!(vcx.debug_bounds("sync-from-device-card").is_none());
    let nodes = tree(vcx);
    let said: Vec<String> = nodes.values().map(|n| name(&nodes, n)).collect();
    assert!(
        said.iter()
            .any(|s| s.contains("Another program uses the Kindle")),
        "{said:?}"
    );
    assert!(find_with_id(&nodes, Role::Button, "Try again").is_some());

    *connected.lock().unwrap() = vec![kindle(None)];
    click_on(vcx, "device-try-again");
    // The check for devices ends on the background executor, after the frame of the click.
    settle(vcx);
    // The test frames keep the debug bounds of earlier frames, so the tree for screen
    // readers tells that the panel went.
    let nodes = tree(vcx);
    let said: Vec<String> = nodes.values().map(|n| name(&nodes, n)).collect();
    assert!(
        !said
            .iter()
            .any(|s| s.contains("Another program uses the Kindle")),
        "{said:?}"
    );
    assert!(find_with_id(&nodes, Role::Button, "Try again").is_none());
    bounds(vcx, "sync-from-device-card");
}
