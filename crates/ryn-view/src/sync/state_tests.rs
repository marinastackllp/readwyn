use super::*;
use ryn_api::{ChangeCount, DeviceKind};

fn device(mount: &str) -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: mount.into(),
        ..Default::default()
    }
}

fn library() -> LibraryId {
    LibraryId("main".to_owned())
}

/// M41: "Disconnect…" of a reading service on the Sync screen asks first, with the alert of
/// Settings › Reading services (`SyncDisconnectService.dc.html`). Cancel keeps the account.
#[test]
fn a_disconnect_of_a_service_on_the_sync_screen_asks_as_settings_does() {
    let goodreads = ServiceInfo {
        id: "goodreads".to_owned(),
        name: "Goodreads".to_owned(),
        connected: true,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::Configured,
    };
    let mut sync = SyncState {
        services: vec![goodreads.clone()],
        ..Default::default()
    };
    assert_eq!(sync.disconnect_alert_text(), None);

    sync.ask_disconnect(&goodreads);
    let shown = sync.disconnect_alert_text();
    assert_eq!(
        shown,
        Some((
            "Disconnect Goodreads?".to_owned(),
            "Readwyn stops syncing with Goodreads. Your books and their reading data stay."
                .to_owned(),
            "Disconnect",
        ))
    );
    // The same alert as "Disconnect…" of Settings › Reading services.
    let settings = crate::settings::state::confirm_text(
        &crate::settings::state::Confirm::DisconnectService {
            id: "goodreads".to_owned(),
            name: "Goodreads".to_owned(),
        },
        &ryn_api::Connection::default(),
        &ryn_api::OfflineBooks::default(),
    );
    assert_eq!(shown, Some(settings));

    // Cancel keeps the account: nothing to disconnect.
    sync.cancel_disconnect();
    assert_eq!(sync.disconnect_alert_text(), None);
    assert_eq!(sync.confirm_disconnect(), None);

    // "Disconnect" of the alert disconnects the service, once.
    sync.ask_disconnect(&goodreads);
    assert_eq!(sync.confirm_disconnect().as_deref(), Some("goodreads"));
    assert_eq!(sync.disconnect_alert_text(), None);
    assert_eq!(sync.confirm_disconnect(), None);
}

/// M40: before its first sync or send, a device has no key, and "Options for this device"
/// changes the defaults of Settings › E-readers. The section says so
/// (`SyncAccess.dc.html`).
#[test]
fn the_options_of_a_device_before_its_first_sync_say_that_they_are_the_defaults() {
    let mut sync = SyncState::default();
    // No device: the Sync screen shows no options.
    assert_eq!(sync.options_note(), None);

    sync.devices = vec![device("/Volumes/KOBOeReader")];
    assert_eq!(
        sync.options_note(),
        Some(
            "Until the first sync or send of this device, these switches change the defaults \
             of Settings › E-readers, for every e-reader without options of its own."
        )
    );
    // A click on a switch changes the defaults.
    sync.apply_options_of(None, DeviceOptions::default());
    let request = sync.device_options_request(DeviceOption::Merge);
    assert_eq!(request.map(|r| r.key), Some(None));

    // After the first sync, the device has a key and options of its own.
    sync.devices[0].key = Some("kobo:1".into());
    assert_eq!(sync.options_note(), None);
}

fn counts() -> SyncCounts {
    SyncCounts {
        from_device: ChangeCount {
            changes: 1,
            books: 1,
        },
        to_device: ChangeCount {
            changes: 2,
            books: 1,
        },
    }
}

fn dialog(device_path: Option<&str>) -> SyncDialog {
    let mut dialog = SyncDialog::new(SyncPreview {
        id: 9,
        direction: SyncDirection::ToDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: Vec::new(),
        notes: Vec::new(),
        left_out: Vec::new(),
        left_out_rows: Vec::new(),
        unread_highlights: Vec::new(),
        notice: None,
    });
    dialog.device = device_path.map(PathBuf::from);
    dialog
}

fn summary(device: Option<&str>) -> AppliedSummary {
    AppliedSummary {
        direction: SyncDirection::ToDevice,
        changes: 7,
        unticked: 1,
        name: "Kobo Clara 2E".to_owned(),
        device: device.map(PathBuf::from),
        forward: vec!["Piranesi".to_owned()],
        device_seq: 0,
    }
}

#[test]
fn a_new_device_counts_as_connected_only_after_the_first_check() {
    let mut sync = SyncState::default();
    let applied = sync.apply_detected_devices(vec![device("/Volumes/A")], true);
    assert!(applied.changed);
    assert!(!applied.connected);

    let both = vec![device("/Volumes/A"), device("/Volumes/B")];
    let applied = sync.apply_detected_devices(both.clone(), false);
    assert!(applied.changed);
    assert!(applied.connected);

    let applied = sync.apply_detected_devices(both, false);
    assert!(!applied.changed);
    assert!(!applied.connected);
}

#[test]
fn the_unplug_alert_stays_only_while_the_first_device_writes() {
    let writing = DeviceInfo {
        writing: true,
        ..device("/Volumes/A")
    };
    let mut sync = SyncState {
        devices: vec![writing.clone()],
        eject_alert: true,
        ..Default::default()
    };
    assert!(
        !sync
            .apply_detected_devices(vec![writing], false)
            .alert_closed
    );
    assert!(sync.eject_alert);

    assert!(sync.apply_detected_devices(Vec::new(), false).alert_closed);
    assert!(!sync.eject_alert);
}

#[test]
fn the_contents_of_the_device_go_without_a_library_or_access() {
    let mut sync = SyncState {
        devices: vec![device("/Volumes/A")],
        device_contents: Some(DeviceContents::default()),
        ..Default::default()
    };
    assert_eq!(
        sync.device_contents_request(Some(library()))
            .map(|r| r.library),
        Some(library())
    );
    assert!(sync.device_contents.is_some());

    assert_eq!(sync.device_contents_request(None), None);
    assert!(sync.device_contents.is_none());

    sync.device_contents = Some(DeviceContents::default());
    sync.devices[0].needs_access = true;
    assert_eq!(sync.device_contents_request(Some(library())), None);
    assert!(sync.device_contents.is_none());
}

#[test]
fn the_contents_of_a_device_that_went_stay_out() {
    let mut sync = SyncState::default();
    let asked = DeviceContentsRequest {
        library: library(),
        seq: sync.contents_asked.last(),
    };
    sync.apply_device_contents(&asked, DeviceContents::default());
    assert!(sync.device_contents.is_none());

    sync.devices = vec![device("/Volumes/A")];
    sync.apply_device_contents(&asked, DeviceContents::default());
    assert!(sync.device_contents.is_some());
}

#[test]
fn a_load_of_the_contents_that_the_eject_stops_shows_no_error() {
    let mut sync = SyncState {
        devices: vec![device("/Volumes/A")],
        ..Default::default()
    };
    let asked = sync.device_contents_request(Some(library())).unwrap();
    let gone = ApiError::new(ErrorKind::NotConnected, "No device is connected.");
    let broken = ApiError::new(ErrorKind::Io, "The device does not read.");
    assert!(!sync.shows_contents_error(&asked, &gone));
    assert!(sync.shows_contents_error(&asked, &broken));

    let later = sync.device_contents_request(Some(library())).unwrap();
    assert!(!sync.shows_contents_error(&asked, &broken));
    sync.devices.clear();
    assert!(!sync.shows_contents_error(&later, &broken));
}

#[test]
fn the_reply_of_a_load_that_the_eject_stops_gives_no_toast() {
    let mut state = ViewState::default();
    state.sync.devices = vec![device("/Volumes/A")];
    let asked = state.sync.device_contents_request(Some(library())).unwrap();
    let gone = ApiError::new(ErrorKind::NotConnected, "No device is connected.");
    state.apply_device_contents_reply(&asked, Err(gone));
    assert_eq!(state.notices.message, None);
    assert_eq!(state.notices.given, 0);

    let broken = ApiError::new(ErrorKind::Io, "The device does not read.");
    state.apply_device_contents_reply(&asked, Err(broken));
    assert_eq!(
        state.notices.message.as_deref(),
        Some("The device does not read.")
    );
    assert!(state.notices.is_error);
}

#[test]
fn the_load_asks_for_counts_only_of_a_device_with_access() {
    let mut sync = SyncState {
        devices: vec![DeviceInfo {
            key: Some("kobo:1".into()),
            ..device("/Volumes/A")
        }],
        ..Default::default()
    };
    let request = sync.load_request(Some(library()));
    assert_eq!(request.mount, Some(PathBuf::from("/Volumes/A")));
    assert_eq!(request.key.as_deref(), Some("kobo:1"));

    sync.devices[0].needs_access = true;
    let request = sync.load_request(Some(library()));
    assert_eq!(request.mount, None);
    assert_eq!(request.key.as_deref(), Some("kobo:1"));
}

#[test]
fn the_counts_of_a_device_that_is_gone_stay_out_of_the_load() {
    let mut sync = SyncState {
        devices: vec![device("/Volumes/A")],
        ..Default::default()
    };
    let asked = sync.load_request(Some(library()));
    sync.apply_load(
        &asked,
        SyncLoaded {
            counts: Some((PathBuf::from("/Volumes/B"), counts())),
            options: None,
            recent: Vec::new(),
            known: Vec::new(),
        },
    );
    assert!(sync.counts.is_none());

    sync.apply_load(
        &asked,
        SyncLoaded {
            counts: Some((PathBuf::from("/Volumes/A"), counts())),
            options: None,
            recent: Vec::new(),
            known: Vec::new(),
        },
    );
    assert_eq!(sync.counts_of(Path::new("/Volumes/A")), Some(counts()));
}

#[test]
fn the_review_options_replace_the_options_of_the_device_in_a_preview() {
    let mut sync = SyncState {
        devices: vec![device("/Volumes/A")],
        ..Default::default()
    };
    assert!(sync.apply_options_of(None, DeviceOptions::default()));
    let plain = sync
        .preview_request(
            Some(library()),
            PathBuf::from("/Volumes/A"),
            SyncDirection::ToDevice,
            None,
        )
        .unwrap();
    assert_eq!(plain.options, Some(DeviceOptions::default()));
    assert_eq!(
        plain.options_over(DeviceOptions::default()),
        DeviceOptions::default()
    );

    let reviewed = sync
        .preview_request(
            Some(library()),
            PathBuf::from("/Volumes/A"),
            SyncDirection::ToDevice,
            Some((true, false)),
        )
        .unwrap();
    let options = reviewed.options_over(DeviceOptions::default());
    assert!(options.skip_finished_when_reopened);
    assert!(!options.merge);

    assert!(
        sync.preview_request(
            None,
            PathBuf::from("/Volumes/A"),
            SyncDirection::ToDevice,
            None
        )
        .is_none()
    );
}

#[test]
fn the_apply_closes_the_review_also_without_a_library() {
    let mut sync = SyncState {
        dialog: Some(dialog(Some("/Volumes/A"))),
        ..Default::default()
    };
    assert!(sync.apply_sync_request(None).is_none());
    assert!(sync.dialog.is_none());

    sync.dialog = Some(dialog(Some("/Volumes/A")));
    let (request, summary) = sync.apply_sync_request(Some(library())).unwrap();
    assert_eq!(request.preview, 9);
    assert_eq!(summary.name, "Kobo Clara 2E");
    assert_eq!(summary.device, Some(PathBuf::from("/Volumes/A")));
    assert!(sync.dialog.is_none());
}

#[test]
fn an_applied_sync_gives_a_toast_and_marks_the_direction_card() {
    let mut view = ViewState::default();
    view.sync.devices = vec![DeviceInfo {
        kind: DeviceKind::Kindle,
        ..device("/Volumes/A")
    }];
    let report = SyncReport {
        backup: Some("/backups/a".into()),
        ..Default::default()
    };
    view.apply_sync(&library(), report, summary(Some("/Volumes/A")));
    assert_eq!(
        view.notices.message.as_deref(),
        Some("Applied 7 changes to Kobo Clara 2E. The Kindle’s files are backed up.")
    );
    let last = view.sync.last.as_ref().unwrap();
    assert_eq!(last.library, library());
    assert_eq!(last.device, PathBuf::from("/Volumes/A"));
    assert_eq!(last.changes, 7);
    assert_eq!(last.unticked, 1);
    assert_eq!(last.forward, ["Piranesi"]);
}

#[test]
fn an_applied_sync_without_a_device_marks_no_direction_card() {
    let mut view = ViewState::default();
    view.apply_sync(&library(), SyncReport::default(), summary(None));
    assert_eq!(
        view.notices.message.as_deref(),
        Some("Applied 7 changes to Kobo Clara 2E.")
    );
    assert!(view.sync.last.is_none());
}

#[test]
fn an_applied_sync_shows_the_list_again_and_counts_the_device_again() {
    let mut view = ViewState::default();
    let follow = view.apply_sync(&library(), SyncReport::default(), summary(None));
    assert_eq!(
        follow,
        SyncApplied {
            refresh: true,
            load_device_contents: true,
            load_words: false,
        }
    );
}

/// My Words that show load again after a sync, so that "All books" of My Words counts the
/// words that the sync brought.
#[test]
fn an_applied_sync_loads_my_words_again_if_they_show() {
    let mut view = ViewState::default();
    view.notebook.words = Some(ryn_api::MyWords::default());
    let follow = view.apply_sync(&library(), SyncReport::default(), summary(None));
    assert!(follow.load_words);
}

/// A change of the review: `id` of the book `book`.
fn change(id: u32, book: u64, title: &str, item: ryn_api::SyncItem) -> SyncRow {
    SyncRow {
        id,
        book: BookId(book),
        book_title: title.into(),
        item,
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

fn progress(id: u32, book: u64, title: &str) -> SyncRow {
    change(
        id,
        book,
        title,
        ryn_api::SyncItem::Field {
            field: ryn_api::SyncField::Progress,
            from: Some("18%".into()),
            to: "22%".into(),
        },
    )
}

/// A review of two books: Middlemarch with two changes, and Silas Marner with a word that
/// only the target has (merging keeps it).
fn review_of_two_books() -> SyncDialog {
    let mut dialog = dialog(Some("/Volumes/A"));
    dialog.preview.rows = vec![
        progress(1, 1, "Middlemarch"),
        progress(2, 1, "Middlemarch"),
        change(
            3,
            2,
            "Silas Marner",
            ryn_api::SyncItem::TargetOnlyWord {
                word: "miser".into(),
            },
        ),
    ];
    dialog.merge = true;
    dialog
}

/// The lines of the review are one Tab stop: each book, then its changes, in order. A Tab
/// stop for each change put Apply 250 Tabs away.
#[test]
fn the_lines_of_the_review_are_each_book_then_its_changes() {
    let dialog = review_of_two_books();
    assert_eq!(
        dialog.lines(),
        [
            ReviewLine::Book(BookId(1)),
            ReviewLine::Change(1),
            ReviewLine::Change(2),
            ReviewLine::Book(BookId(2)),
            ReviewLine::Change(3),
        ]
    );
    assert_eq!(dialog.cursor_line(), Some(0));
    assert!(dialog.line_checkable(ReviewLine::Book(BookId(1))));
    assert!(dialog.line_checkable(ReviewLine::Change(2)));
    assert!(!dialog.line_checkable(ReviewLine::Book(BookId(2))));
    assert!(!dialog.line_checkable(ReviewLine::Change(3)));
}

#[test]
fn the_arrow_keys_move_the_cursor_of_the_review_and_stop_at_the_ends() {
    let mut review = review_of_two_books();
    assert!(review.cursor_key("up"));
    assert_eq!(review.cursor_line(), Some(0));
    assert!(review.cursor_key("down"));
    assert!(review.cursor_key("down"));
    assert_eq!(review.cursor_line(), Some(2));
    assert!(review.cursor_key("end"));
    assert_eq!(review.cursor_line(), Some(4));
    assert!(review.cursor_key("down"));
    assert_eq!(review.cursor_line(), Some(4));
    assert!(review.cursor_key("home"));
    assert_eq!(review.cursor_line(), Some(0));
    assert!(!review.cursor_key("right"));
    assert!(!review.cursor_key("space"));

    let mut empty = dialog(None);
    assert_eq!(empty.cursor_line(), None);
    assert!(!empty.cursor_key("down"));
}

/// Page Down goes to the next book, and Page Up to the head of the book of the cursor, else
/// of the book before, so that the reader does not go through 245 changes one arrow press
/// at a time.
#[test]
fn page_down_and_page_up_move_the_cursor_from_book_to_book() {
    let mut review = review_of_two_books();
    assert!(review.cursor_key("pagedown"));
    assert_eq!(review.cursor_line(), Some(3), "the head of Silas Marner");
    assert!(review.cursor_key("pagedown"));
    assert_eq!(
        review.cursor_line(),
        Some(4),
        "no book after: the last line"
    );
    assert!(review.cursor_key("pageup"));
    assert_eq!(review.cursor_line(), Some(3), "the head of its own book");
    assert!(review.cursor_key("pageup"));
    assert_eq!(review.cursor_line(), Some(0));
    assert!(review.cursor_key("pageup"));
    assert_eq!(review.cursor_line(), Some(0));
    review.press_line(2);
    assert!(review.cursor_key("pageup"));
    assert_eq!(
        review.cursor_line(),
        Some(0),
        "from a change of Middlemarch"
    );
}

#[test]
fn a_press_on_a_line_ticks_it_and_takes_the_cursor() {
    let mut dialog = review_of_two_books();
    dialog.press_line(2);
    assert_eq!(dialog.cursor_line(), Some(2));
    assert!(!dialog.is_checked(2));
    assert_eq!(dialog.selected_count(), 1);

    dialog.press_line(0);
    assert_eq!(dialog.cursor_line(), Some(0));
    assert_eq!(dialog.selected_count(), 2, "the book ticks all its changes");
    dialog.press_line(0);
    assert_eq!(dialog.selected_count(), 0);

    // A line without a checkbox only takes the cursor.
    let before = dialog.unchecked.clone();
    dialog.press_line(4);
    assert_eq!(dialog.cursor_line(), Some(4));
    assert_eq!(dialog.unchecked, before);

    dialog.press_line(9);
    assert_eq!(dialog.cursor_line(), Some(4));
}

#[test]
fn the_button_of_a_service_follows_its_connection() {
    let mut sync = SyncState {
        services: vec![ServiceInfo {
            id: "readwise".to_owned(),
            name: "Readwise".to_owned(),
            connected: true,
            last_synced: None,
            developer_key: ryn_api::DeveloperKeyState::NotNeeded,
        }],
        ..Default::default()
    };
    assert_eq!(
        sync.service_request("readwise".to_owned(), Some(library())),
        Some(ServiceRequest::Sync {
            library: library(),
            service: "readwise".to_owned()
        })
    );
    assert_eq!(sync.service_request("readwise".to_owned(), None), None);

    assert_eq!(
        sync.service_request("other".to_owned(), None),
        Some(ServiceRequest::BeginConnect {
            service: "other".to_owned()
        })
    );

    sync.connecting = Some("other".to_owned());
    assert_eq!(
        sync.service_request("other".to_owned(), None),
        Some(ServiceRequest::FinishConnect {
            service: "other".to_owned()
        })
    );
}

#[test]
fn a_service_sync_counts_the_books_and_names_the_first_error() {
    let mut view = ViewState::default();
    let follow = view.apply_service_sync(ServiceSyncReport {
        pushed: vec![BookId(1), BookId(2)],
        pulled: vec![BookId(3)],
        errors: vec!["No network.".to_owned(), "Again.".to_owned()],
        ..ServiceSyncReport::default()
    });
    assert_eq!(follow, ServiceSynced { refresh: true });
    assert_eq!(
        view.notices.message.as_deref(),
        Some("Sent 2 books, received 1 books. 2 books were not synced. The first: No network.")
    );
}

#[test]
fn a_connection_shows_its_steps_in_the_toast() {
    let mut view = ViewState::default();
    view.apply_connect_begun("readwise".to_owned());
    assert_eq!(view.sync.connecting.as_deref(), Some("readwise"));
    assert_eq!(
        view.notices.message.as_deref(),
        Some("Allow access in the browser, then click Finish connecting.")
    );

    assert_eq!(
        view.apply_connect_finished(),
        ConnectFinished {
            reload_libraries: true
        }
    );
    assert_eq!(view.sync.connecting, None);
    assert_eq!(view.notices.message.as_deref(), Some("Connected."));

    view.apply_service_disconnected(Vec::new());
    assert_eq!(view.notices.message.as_deref(), Some("Disconnected."));
}

#[test]
fn a_connected_device_goes_to_sync_only_if_the_setting_asks_and_sync_is_not_open() {
    let mut view = ViewState::default();
    assert!(view.shows_sync_on_connect(OnDeviceConnect::ShowSync));
    assert!(!view.shows_sync_on_connect(OnDeviceConnect::Stay));

    view.screen = Screen::Sync;
    assert!(!view.shows_sync_on_connect(OnDeviceConnect::ShowSync));
}

#[test]
fn the_eject_alert_asks_first_only_while_the_device_is_written() {
    let mut sync = SyncState {
        devices: vec![device("/Volumes/A")],
        ..Default::default()
    };
    assert!(!sync.start_eject());
    assert!(!sync.eject_alert);

    sync.devices[0].writing = true;
    assert!(sync.start_eject());
    assert!(sync.eject_alert);
}

#[test]
fn an_eject_names_the_model_and_changes_the_devices() {
    let mut view = ViewState::default();
    assert_eq!(view.sync.eject_request(), None);

    view.sync.devices = vec![DeviceInfo {
        model: Some("Kobo Clara 2E".into()),
        ..device("/Volumes/A")
    }];
    let request = view.sync.eject_request().unwrap();
    assert_eq!(request.mount, PathBuf::from("/Volumes/A"));
    assert_eq!(request.name, "Kobo Clara 2E");

    assert!(view.apply_ejected(&request.name, Vec::new()));
    assert_eq!(
        view.notices.message.as_deref(),
        Some("Ejected Kobo Clara 2E. You can unplug it.")
    );
    assert!(view.sync.devices.is_empty());
}

#[test]
fn an_option_toggle_changes_only_its_option() {
    let mut sync = SyncState {
        devices: vec![DeviceInfo {
            key: Some("kobo:1".into()),
            ..device("/Volumes/A")
        }],
        ..Default::default()
    };
    let base = DeviceOptions::default();
    assert!(sync.apply_options_of(Some("kobo:1"), base));
    let toggle = |option| {
        sync.device_options_request(option)
            .expect("the options of the device show")
    };

    let request = toggle(DeviceOption::Kepub);
    assert_eq!(request.key.as_deref(), Some("kobo:1"));
    assert_eq!(request.options.convert_to_kepub, !base.convert_to_kepub);
    assert_eq!(request.options.merge, base.merge);

    let request = toggle(DeviceOption::Merge);
    assert_eq!(request.options.merge, !base.merge);

    let request = toggle(DeviceOption::KeepFinished);
    assert_eq!(
        request.options.skip_finished_when_reopened,
        !base.skip_finished_when_reopened
    );

    let request = toggle(DeviceOption::KindlePersonalDocuments);
    assert_eq!(
        request.options.kindle_content_type,
        ryn_api::KindleContentType::Pdoc
    );
    assert_eq!(request.options.merge, base.merge);
    assert!(sync.apply_options_of(Some("kobo:1"), request.options));
    let request = sync
        .device_options_request(DeviceOption::KindlePersonalDocuments)
        .expect("the options of the device show");
    assert_eq!(
        request.options.kindle_content_type,
        ryn_api::KindleContentType::Ebok
    );
}

#[test]
fn new_device_options_load_the_sync_screen_again() {
    let mut sync = SyncState::default();
    let options = DeviceOptions {
        merge: !sync.device_options.merge,
        ..sync.device_options
    };
    let asked = DeviceOptionsRequest { key: None, options };
    assert_eq!(
        sync.apply_device_options(&asked, options),
        DeviceOptionsApplied { load_sync: true }
    );
    assert_eq!(sync.device_options, options);
}

fn known(mount: Option<&str>) -> KnownDevice {
    KnownDevice {
        key: "kobo:1".into(),
        name: "Clara".into(),
        custom_name: None,
        model: Some("Kobo Clara 2E".into()),
        volume: "KOBOeReader".into(),
        art: None,
        first_synced: Timestamp(0),
        last_synced: None,
        books: 3,
        connected: mount.map(PathBuf::from),
    }
}

#[test]
fn the_records_of_a_device_come_from_the_contents_and_the_known_devices() {
    let with_key = |mount: &str, key: &str| DeviceInfo {
        key: Some(key.into()),
        ..device(mount)
    };
    let mut sync = SyncState {
        devices: vec![with_key("/Volumes/A", "kobo:1")],
        known: vec![known(Some("/Volumes/A"))],
        ..Default::default()
    };
    assert_eq!(sync.registered(), None);
    // The record of a device is the record with its key. A device without a device ID has
    // none, also at the mount point of a record.
    assert_eq!(sync.known_of(&sync.devices[0]), Some(&sync.known[0]));
    assert_eq!(sync.known_of(&with_key("/Volumes/C", "kobo:2")), None);
    assert_eq!(sync.known_of(&device("/Volumes/A")), None);

    let registered = RegisteredDevice {
        key: "kobo:1".into(),
        model: Some("Kobo Clara 2E".into()),
        volume: "KOBOeReader".into(),
        first_seen: Timestamp(0),
    };
    sync.device_contents = Some(DeviceContents {
        registered: Some(registered.clone()),
        ..Default::default()
    });
    assert_eq!(sync.registered(), Some(&registered));
    // The record of the library names only the device with its key.
    sync.devices = vec![device("/Volumes/A")];
    assert_eq!(sync.registered(), None);
}

#[test]
fn a_service_row_is_connecting_only_for_its_own_service() {
    let mut sync = SyncState {
        connecting: Some("other".to_owned()),
        ..Default::default()
    };
    let service = ServiceInfo {
        id: "readwise".to_owned(),
        name: "Readwise".to_owned(),
        connected: false,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::NotNeeded,
    };
    assert_eq!(
        sync.service_row(&service, Timestamp(0), 0).label,
        "Connect Readwise"
    );
    sync.connecting = Some("readwise".to_owned());
    assert_eq!(
        sync.service_row(&service, Timestamp(0), 0).label,
        "Finish connecting Readwise"
    );
}

#[test]
fn the_maker_of_the_review_comes_from_its_connected_device() {
    let mut sync = SyncState::default();
    assert_eq!(sync.dialog_maker(), "device");

    let mut kindle = device("/Volumes/K");
    kindle.kind = DeviceKind::Kindle;
    let mut kobo = device("/Volumes/A");
    kobo.model = Some("Kobo Clara 2E".into());
    sync.devices = vec![kindle, kobo];
    sync.dialog = Some(dialog(Some("/Volumes/A")));
    assert_eq!(sync.dialog_maker(), "Kobo");
    sync.dialog = Some(dialog(Some("/Volumes/K")));
    assert_eq!(sync.dialog_maker(), "Kindle");
    // A device that went, or a review without a device.
    sync.dialog = Some(dialog(Some("/Volumes/Z")));
    assert_eq!(sync.dialog_maker(), "device");
    sync.dialog = Some(dialog(None));
    assert_eq!(sync.dialog_maker(), "device");
}

#[test]
fn the_other_tab_of_the_review_asks_for_a_preview_with_the_options_of_the_device() {
    let shown = DeviceOptions {
        skip_finished_when_reopened: true,
        convert_to_kepub: true,
        merge: false,
        kindle_content_type: ryn_api::KindleContentType::Ebok,
    };
    let mut sync = SyncState {
        devices: vec![device("/Volumes/A")],
        ..Default::default()
    };
    assert!(sync.apply_options_of(None, shown));
    assert_eq!(
        sync.direction_preview_request(Some(library()), SyncDirection::FromDevice),
        None
    );

    let mut review = dialog(Some("/Volumes/A"));
    review.merge = true;
    review.keep_finished = false;
    sync.dialog = Some(review);
    // The tab that shows asks for nothing.
    assert_eq!(
        sync.direction_preview_request(Some(library()), SyncDirection::ToDevice),
        None
    );
    assert_eq!(
        sync.direction_preview_request(None, SyncDirection::FromDevice),
        None
    );
    assert_eq!(
        sync.direction_preview_request(Some(library()), SyncDirection::FromDevice),
        Some(SyncPreviewRequest {
            library: library(),
            device: PathBuf::from("/Volumes/A"),
            direction: SyncDirection::FromDevice,
            options: Some(shown),
            key: None,
            review: None,
            device_seq: 0,
            seq: 0,
        })
    );

    sync.dialog = Some(dialog(None));
    assert_eq!(
        sync.direction_preview_request(Some(library()), SyncDirection::FromDevice),
        None
    );
}

#[test]
fn keep_finished_in_the_review_asks_again_with_the_merge_option_of_the_review() {
    let mut sync = SyncState {
        devices: vec![device("/Volumes/A")],
        ..Default::default()
    };
    assert!(sync.apply_options_of(None, DeviceOptions::default()));
    assert_eq!(sync.keep_finished_preview_request(Some(library())), None);

    let mut review = dialog(Some("/Volumes/A"));
    review.merge = false;
    review.keep_finished = false;
    sync.dialog = Some(review);
    let request = sync.keep_finished_preview_request(Some(library())).unwrap();
    assert_eq!(request.device, PathBuf::from("/Volumes/A"));
    assert_eq!(request.direction, SyncDirection::ToDevice);
    let Some(device_options) = request.options else {
        panic!("the options of the device show");
    };
    let options = request.options_over(device_options);
    assert!(options.skip_finished_when_reopened);
    assert!(!options.merge);
    assert_eq!(
        options.convert_to_kepub,
        DeviceOptions::default().convert_to_kepub
    );
    assert_eq!(sync.keep_finished_preview_request(None), None);

    sync.dialog = Some(dialog(None));
    assert_eq!(sync.keep_finished_preview_request(Some(library())), None);
}

#[test]
fn the_device_adds_books_while_a_file_is_not_in_its_database() {
    let mut sync = SyncState::default();
    assert!(!sync.device_adding_books());
    assert_eq!(sync.waiting_for_eject(), 0);
    // A book of this library that went to the device before the eject.
    sync.device_contents = Some(DeviceContents {
        not_yet_added: 2,
        ..Default::default()
    });
    assert!(sync.device_adding_books());
    assert_eq!(sync.waiting_for_eject(), 2);
    // A file of another library that the device has not added yet.
    sync.device_contents = Some(DeviceContents {
        not_in_library: vec![ryn_api::DeviceBookInfo {
            title: "Pride and Prejudice".into(),
            author: Some("Jane Austen".into()),
            path: "Austen, Jane - Pride and Prejudice.kepub.epub".into(),
            on_card: false,
            percent_read: None,
            in_device_database: false,
            size: None,
        }],
        ..Default::default()
    });
    assert!(sync.device_adding_books());
    assert_eq!(sync.waiting_for_eject(), 0);
}

#[test]
fn the_sync_screen_names_the_open_library() {
    let mut view = ViewState::default();
    assert_eq!(view.sync_library_name(), "this library");
    view.library.libraries = vec![ryn_api::LibraryInfo {
        id: ryn_api::LibraryId("a".into()),
        name: "Calibre Library".into(),
        data_folder: "/tmp/a".into(),
    }];
    view.library.current = Some(ryn_api::LibraryId("a".into()));
    assert_eq!(view.sync_library_name(), "Calibre Library");
}

/// A preview of a device whose options the Sync screen has not loaded (it just connected)
/// does not take the options that the screen holds: the action reads the options of its
/// key first.
#[test]
fn a_preview_before_the_options_of_the_device_load_reads_them_first() {
    let mut sync = SyncState::default();
    assert!(sync.apply_options_of(None, DeviceOptions::default()));
    sync.set_devices(vec![DeviceInfo {
        key: Some("kobo:1".into()),
        ..device("/Volumes/A")
    }]);
    let Some(request) = sync.preview_request(
        Some(library()),
        PathBuf::from("/Volumes/A"),
        SyncDirection::ToDevice,
        None,
    ) else {
        panic!("a library shows");
    };
    assert_eq!(request.options, None);
    assert_eq!(request.key.as_deref(), Some("kobo:1"));
}

fn android_tolino(mount: &str) -> DeviceInfo {
    DeviceInfo {
        name: "tolino".into(),
        mount_point: mount.into(),
        model: Some("Tolino".into()),
        firmware: Some("16.2.2".into()),
        kind: DeviceKind::AndroidTolino,
        ..Default::default()
    }
}

/// An Android Tolino is the device of the Sync screen, the send, and "Remove from device"
/// (`docs/devices/kobo.md`, "The Android Tolinos").
#[test]
fn an_android_tolino_is_the_device_of_the_sync() {
    let mut sync = SyncState::default();
    let applied = sync.apply_detected_devices(vec![android_tolino("/Volumes/tolino")], false);
    assert!(applied.connected);
    assert_eq!(
        sync.device().map(|d| d.mount_point.clone()),
        Some(PathBuf::from("/Volumes/tolino"))
    );
    assert_eq!(
        sync.load_request(Some(library())).mount,
        Some(PathBuf::from("/Volumes/tolino"))
    );
    assert!(
        sync.preview_request(
            Some(library()),
            "/Volumes/tolino".into(),
            SyncDirection::FromDevice,
            None
        )
        .is_some()
    );
    assert_eq!(
        sync.eject_request(),
        Some(EjectRequest {
            mount: "/Volumes/tolino".into(),
            name: "Tolino".into(),
        })
    );
}

#[test]
fn the_button_of_a_service_without_a_developer_key_opens_settings() {
    let mut sync = SyncState {
        services: vec![ServiceInfo {
            id: "goodreads".to_owned(),
            name: "Goodreads".to_owned(),
            connected: false,
            last_synced: None,
            developer_key: ryn_api::DeveloperKeyState::Missing,
        }],
        ..Default::default()
    };
    assert_eq!(
        sync.service_request("goodreads".to_owned(), None),
        Some(ServiceRequest::AddKey)
    );
    sync.services[0].developer_key = ryn_api::DeveloperKeyState::Saved;
    assert_eq!(
        sync.service_request("goodreads".to_owned(), None),
        Some(ServiceRequest::BeginConnect {
            service: "goodreads".to_owned()
        })
    );
}
