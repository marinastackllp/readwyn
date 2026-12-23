//! The Sync screen and the device card show only what belongs to the device that is
//! connected: a sync is between a device and a library. Two devices can mount at the same
//! path: every Kindle formats its storage with the label `Kindle` (`docs/devices/kindle.md`), so
//! every Kindle mounts at `/Volumes/Kindle`. After I sync my Kindle and connect the Kindle
//! of my partner, the Sync screen of the same library does not say that her Kindle is "Up
//! to date" with "Applied 7 changes", and it shows none of the counts, the review, the
//! contents, or the record of my Kindle. A late reply of a load, a preview, or an apply of
//! my Kindle changes nothing for her Kindle. The same Kindle keeps its state when only its
//! details change, for example when its first sync gives it its device ID.

use std::path::PathBuf;

use ryn_api::{
    BookId, ChangeCount, DeviceContents, DeviceInfo, DeviceKind, DeviceOptions, KnownDevice,
    LibraryId, LibraryInfo, SyncCounts, SyncDirection, SyncPreview, SyncReport, Timestamp,
};
use ryn_view::library::card::{CardSection, card_sections};
use ryn_view::state::ViewState;
use ryn_view::sync::{
    AppliedSummary, CardFacts, SyncLoaded, SyncPreviewReply, device_well, direction_cards,
};

fn novels() -> LibraryId {
    LibraryId("novels".into())
}

/// Every Kindle has the volume label `Kindle`, so each one mounts here.
fn mount() -> PathBuf {
    PathBuf::from("/Volumes/Kindle")
}

fn kindle(id: &str) -> DeviceInfo {
    DeviceInfo {
        name: "Kindle".into(),
        mount_point: mount(),
        id: Some(id.into()),
        key: Some(format!("kindle:{id}")),
        kind: DeviceKind::Kindle,
        ..Default::default()
    }
}

/// "Novels" is the current library.
fn novels_state() -> ViewState {
    let mut state = ViewState::default();
    state.library.libraries = vec![LibraryInfo {
        id: novels(),
        name: "Novels".into(),
        data_folder: PathBuf::from("/libraries/Novels"),
    }];
    state.library.current = Some(novels());
    state
}

/// Device → Readwyn with the Kindle that shows applied 7 changes; Middlemarch came
/// forward.
fn from_device_summary(state: &ViewState) -> AppliedSummary {
    AppliedSummary {
        direction: SyncDirection::FromDevice,
        changes: 7,
        unticked: 0,
        name: "Kindle".into(),
        device: Some(mount()),
        forward: vec!["Middlemarch".into()],
        device_seq: state.sync.device_seq(),
    }
}

/// 12 changes to bring from the device in 4 books, 2 to send to it in 1 book.
fn counts() -> SyncCounts {
    SyncCounts {
        from_device: ChangeCount {
            changes: 12,
            books: 4,
        },
        to_device: ChangeCount {
            changes: 2,
            books: 1,
        },
    }
}

fn preview() -> SyncPreviewReply {
    SyncPreviewReply {
        preview: SyncPreview {
            id: 3,
            direction: SyncDirection::FromDevice,
            device_name: "Kindle".into(),
            rows: Vec::new(),
            notes: Vec::new(),
            left_out: Vec::new(),
            left_out_rows: Vec::new(),
            unread_highlights: Vec::new(),
            notice: None,
        },
        rows: Vec::new(),
        options: DeviceOptions::default(),
    }
}

/// The server's record of my Kindle, connected at `/Volumes/Kindle`.
fn my_record() -> KnownDevice {
    KnownDevice {
        key: "kindle:mine".into(),
        name: "Sid’s Kindle".into(),
        custom_name: Some("Sid’s Kindle".into()),
        model: None,
        volume: "Kindle".into(),
        art: None,
        first_synced: Timestamp(0),
        last_synced: None,
        books: 5,
        connected: Some(mount()),
    }
}

#[test]
fn the_sync_of_my_kindle_does_not_show_as_the_sync_of_another_kindle() {
    let mut state = novels_state();

    // My Kindle connects, and Device → Readwyn applies 7 changes with "Novels".
    let _ = state
        .sync
        .apply_detected_devices(vec![kindle("mine")], false);
    let summary = from_device_summary(&state);
    let _ = state.apply_sync(&novels(), SyncReport::default(), summary);

    // I eject it. Then the Kindle of my partner connects at the same mount point.
    let _ = state.sync.apply_detected_devices(Vec::new(), false);
    let _ = state
        .sync
        .apply_detected_devices(vec![kindle("partner")], false);
    // Its counts load: 12 changes to bring from it, 2 to send to it.
    state.sync.counts = Some((mount(), counts()));

    // What the Sync screen draws (`LibraryWindow::direction_section`).
    let device = state
        .sync
        .device()
        .expect("the partner's Kindle shows")
        .clone();
    let lacks: Vec<_> = device.unavailable.iter().map(|u| u.feature).collect();
    let library = state.sync_library_name();
    let facts = CardFacts {
        maker: "Kindle",
        known_maker: true,
        kind: device.kind,
        lacks: &lacks,
        library: &library,
        adding: state.sync.device_adding_books(),
        shares_no_book: state.sync.shares_no_book(),
    };
    let [from_device, to_device] = direction_cards(
        state.sync.counts_of(&device.mount_point),
        state.applied_sync(&device.mount_point),
        &facts,
        Timestamp::now(),
    );

    assert!(
        !from_device.done,
        "the card Device → Readwyn of the partner's Kindle says \"Up to date\" with {:?} and \
         the button {:?}: it shows the sync of my own Kindle, though nothing was synced with \
         this Kindle and it has 12 changes to bring",
        from_device.text, from_device.button
    );
    assert!(
        !to_device.next && !to_device.text.contains("Middlemarch"),
        "the card Readwyn → Device of the partner's Kindle comes next with {:?}: it follows \
         the sync of my own Kindle",
        to_device.text
    );
}

#[test]
fn another_kindle_at_the_same_mount_point_shows_none_of_the_state_of_the_kindle_before() {
    let mut state = novels_state();
    let _ = state
        .sync
        .apply_detected_devices(vec![kindle("mine")], true);
    let summary = from_device_summary(&state);
    let _ = state.apply_sync(&novels(), SyncReport::default(), summary);
    state.sync.counts = Some((mount(), counts()));
    state.sync.known = vec![my_record()];
    state.sync.device_contents = Some(DeviceContents {
        in_library: vec![BookId(5)],
        ..Default::default()
    });
    let asked = state
        .sync
        .preview_request(Some(novels()), mount(), SyncDirection::FromDevice, None)
        .expect("a preview of my Kindle");
    state.apply_sync_preview(&asked, preview());
    assert!(
        state.sync.dialog.is_some(),
        "precondition: the review is open"
    );

    // The partner's Kindle takes the place of mine between two checks for devices.
    let _ = state
        .sync
        .apply_detected_devices(vec![kindle("partner")], false);

    assert!(
        state.applied_sync(&mount()).is_none(),
        "the cards of the partner's Kindle show the sync of my Kindle"
    );
    assert_eq!(
        state.sync.counts_of(&mount()),
        None,
        "the Sync screen and the device card count the changes of my Kindle for the \
         partner's Kindle"
    );
    assert!(
        state.sync.dialog.is_none(),
        "the review of my Kindle stays open over the partner's Kindle, and its Apply \
         writes the changes of my Kindle"
    );
    assert!(
        !state.sync.on_device(BookId(5)),
        "book 5 is on the partner's Kindle because it is on mine"
    );
    let partner = state
        .sync
        .device()
        .expect("the partner's Kindle shows")
        .clone();
    assert_eq!(
        state.sync.known_of(&partner),
        None,
        "the partner's Kindle shows the name of my Kindle"
    );
}

#[test]
fn a_late_reply_for_the_kindle_before_changes_nothing_for_the_kindle_after() {
    let mut state = novels_state();
    let _ = state
        .sync
        .apply_detected_devices(vec![kindle("mine")], true);
    let load = state.sync.load_request(Some(novels()));
    let contents = state
        .sync
        .device_contents_request(Some(novels()))
        .expect("my Kindle can answer");
    let asked = state
        .sync
        .preview_request(Some(novels()), mount(), SyncDirection::FromDevice, None)
        .expect("a preview of my Kindle");
    let summary = from_device_summary(&state);

    // I eject my Kindle and connect the partner's before the replies come.
    let _ = state.sync.apply_detected_devices(Vec::new(), false);
    let _ = state
        .sync
        .apply_detected_devices(vec![kindle("partner")], false);

    state.sync.apply_load(
        &load,
        SyncLoaded {
            counts: Some((mount(), counts())),
            options: None,
            recent: Vec::new(),
            known: Vec::new(),
        },
    );
    state.sync.apply_device_contents(
        &contents,
        DeviceContents {
            in_library: vec![BookId(5)],
            ..Default::default()
        },
    );
    state.apply_sync_preview(&asked, preview());
    let _ = state.apply_sync(&novels(), SyncReport::default(), summary);

    assert_eq!(
        state.sync.counts_of(&mount()),
        None,
        "the late counts of my Kindle show for the partner's Kindle"
    );
    assert!(
        !state.sync.on_device(BookId(5)),
        "the late contents of my Kindle show for the partner's Kindle"
    );
    assert!(
        state.sync.dialog.is_none(),
        "the late review of my Kindle opens over the partner's Kindle"
    );
    assert!(
        state.applied_sync(&mount()).is_none(),
        "the late apply with my Kindle marks the cards of the partner's Kindle"
    );
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Applied 7 changes from Kindle."),
        "the late apply still says what it did"
    );
}

#[test]
fn the_same_kindle_keeps_its_sync_when_its_details_change() {
    let mut state = novels_state();
    // A Kindle that never synced has no device ID yet.
    let before = DeviceInfo {
        id: None,
        key: None,
        free_bytes: Some(2_000_000_000),
        capacity_bytes: Some(4_000_000_000),
        ..kindle("mine")
    };
    let _ = state
        .sync
        .apply_detected_devices(vec![before.clone()], true);
    let summary = from_device_summary(&state);
    let _ = state.apply_sync(&novels(), SyncReport::default(), summary);
    state.sync.counts = Some((mount(), counts()));

    // The sync gave it its device ID, and the free space changed.
    let after = DeviceInfo {
        free_bytes: Some(1_900_000_000),
        capacity_bytes: Some(4_000_000_000),
        ..kindle("mine")
    };
    assert!(
        state
            .sync
            .apply_detected_devices(vec![after.clone()], false)
            .changed
    );
    assert!(
        state.applied_sync(&mount()).is_some(),
        "the cards of my Kindle forget its sync because its device ID came"
    );
    assert_eq!(state.sync.counts_of(&mount()), Some(counts()));

    // Readwyn writes to it.
    let _ = state.sync.apply_detected_devices(
        vec![DeviceInfo {
            writing: true,
            ..after
        }],
        false,
    );
    assert!(state.applied_sync(&mount()).is_some());
    assert_eq!(state.sync.counts_of(&mount()), Some(counts()));
}

/// The title of the device card of the library sidebar.
fn card_title(state: &ViewState) -> Option<String> {
    card_sections(state).into_iter().find_map(|s| match s {
        CardSection::Device { title, .. } => Some(title),
        _ => None,
    })
}

#[test]
fn a_kindle_that_never_synced_does_not_take_the_name_of_the_kindle_before() {
    let mut state = novels_state();
    // My Kindle is connected, and the Sync screen loaded the server's record of it: "Sid’s
    // Kindle", syncing since its first sync.
    let _ = state
        .sync
        .apply_detected_devices(vec![kindle("mine")], true);
    state.sync.known = vec![KnownDevice {
        first_synced: Timestamp(1_700_000_000),
        last_synced: Some(Timestamp(1_760_000_000)),
        ..my_record()
    }];
    assert_eq!(card_title(&state).as_deref(), Some("Sid’s Kindle"));

    // The Kindle of my partner, which never synced with Readwyn, takes the place of mine
    // between two checks for devices. It has no device ID yet.
    let never_synced = DeviceInfo {
        id: None,
        key: None,
        ..kindle("partner")
    };
    let _ = state.sync.apply_detected_devices(vec![never_synced], false);
    let partner = state
        .sync
        .device()
        .expect("the partner's Kindle shows")
        .clone();

    // The device box of the Sync screen.
    let known = state.sync.known_of(&partner);
    let well = device_well(
        &partner,
        state.sync.registered(),
        known,
        state.sync.waiting_for_eject(),
    );
    assert!(
        known.is_none() && well.title == "Kindle" && !well.facts.contains("syncing since"),
        "the Sync screen names the partner's Kindle, which never synced, with the record of \
         my Kindle: title {:?}, facts {:?}",
        well.title,
        well.facts
    );
    // The device card of the library sidebar.
    assert_eq!(
        card_title(&state).as_deref(),
        Some("Kindle"),
        "the device card names the partner's Kindle with the record of my Kindle"
    );

    // Her first sync gives her Kindle its device ID, and the known devices load again with
    // her record and mine: her Kindle has its own record.
    let _ = state
        .sync
        .apply_detected_devices(vec![kindle("partner")], false);
    state.sync.known = vec![
        KnownDevice {
            connected: None,
            ..my_record()
        },
        KnownDevice {
            key: "kindle:partner".into(),
            name: "Ana’s Kindle".into(),
            custom_name: Some("Ana’s Kindle".into()),
            ..my_record()
        },
    ];
    let partner = state.sync.device().expect("her Kindle shows").clone();
    assert_eq!(
        state.sync.known_of(&partner).map(|k| k.name.as_str()),
        Some("Ana’s Kindle")
    );
    assert_eq!(card_title(&state).as_deref(), Some("Ana’s Kindle"));
}

#[test]
fn a_kindle_with_another_device_id_does_not_take_the_name_on_the_device_card() {
    let mut state = novels_state();
    let _ = state
        .sync
        .apply_detected_devices(vec![kindle("mine")], true);
    state.sync.known = vec![my_record()];

    // The partner's Kindle, which synced on another Mac, takes the place of mine.
    let _ = state
        .sync
        .apply_detected_devices(vec![kindle("partner")], false);

    assert_eq!(
        card_title(&state).as_deref(),
        Some("Kindle"),
        "the device card names the partner's Kindle with the record of my Kindle"
    );
    assert!(
        state.sync.known.iter().all(|k| k.connected.is_none()),
        "Settings › E-readers and \"Your e-readers\" still say that my Kindle is connected"
    );
}
