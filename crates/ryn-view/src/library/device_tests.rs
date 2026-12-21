use std::path::PathBuf;

use ryn_api::{BookId, DeviceContents, DeviceInfo, KnownDevice, Timestamp};

use super::*;

fn device(model: Option<&str>) -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: "/Volumes/KOBOeReader".into(),
        model: model.map(str::to_owned),
        ..Default::default()
    }
}

fn known(name: &str, connected: Option<&str>) -> KnownDevice {
    KnownDevice {
        key: format!("kobo:{name}"),
        name: name.into(),
        custom_name: None,
        model: None,
        volume: "KOBOeReader".into(),
        art: None,
        first_synced: Timestamp(0),
        last_synced: None,
        books: 0,
        connected: connected.map(PathBuf::from),
    }
}

#[test]
fn the_known_device_is_the_one_with_the_key_of_the_device() {
    let sync = SyncState {
        known: vec![
            known("Away", None),
            known("Other", Some("/Volumes/Other")),
            known("Here", Some("/Volumes/KOBOeReader")),
        ],
        ..Default::default()
    };
    let with_key = |key: &str| DeviceInfo {
        key: Some(key.into()),
        ..device(None)
    };
    let name = |device: &DeviceInfo| sync.known_of(device).map(|k| k.name.as_str());
    assert_eq!(name(&with_key("kobo:Here")), Some("Here"));
    // A known device that is not connected is still the record of its device.
    assert_eq!(name(&with_key("kobo:Away")), Some("Away"));
    assert_eq!(name(&with_key("kobo:Gone")), None);
    // A device without a device ID has no record, also at the mount point of one.
    assert_eq!(name(&device(None)), None);
}

#[test]
fn the_filter_names_the_first_device_by_its_model_else_its_volume() {
    let mut sync = SyncState::default();
    assert_eq!(sync.first_device_name(), None);
    assert_eq!(sync.only_on_device_chip(), "On the device");

    sync.devices = vec![device(None)];
    assert_eq!(sync.first_device_name().as_deref(), Some("KOBOeReader"));
    assert_eq!(sync.only_on_device_chip(), "On KOBOeReader");

    sync.devices = vec![device(Some("Kobo Libra 2")), device(None)];
    assert_eq!(sync.first_device_name().as_deref(), Some("Kobo Libra 2"));
    assert_eq!(sync.only_on_device_chip(), "On Kobo Libra 2");
}

#[test]
fn the_library_names_a_renamed_device_by_the_name_of_rename() {
    // M39: the mark, the switch and the chip of the filter, and the eject button name the
    // device as the Sync screen, the device card, and "Your e-readers" do.
    let renamed = KnownDevice {
        key: "kobo:abc".into(),
        name: "Anna’s Kobo".into(),
        custom_name: Some("Anna’s Kobo".into()),
        model: Some("Kobo Clara 2E".into()),
        ..known("x", Some("/Volumes/KOBOeReader"))
    };
    let sync = SyncState {
        devices: vec![DeviceInfo {
            key: Some("kobo:abc".into()),
            ..device(Some("Kobo Clara 2E"))
        }],
        device_contents: Some(contents(&[1])),
        known: vec![renamed],
        ..Default::default()
    };
    assert_eq!(sync.first_device_name().as_deref(), Some("Anna’s Kobo"));
    assert_eq!(
        sync.device_marks().map(|m| m.on_label).as_deref(),
        Some("On Anna’s Kobo")
    );
    assert_eq!(sync.only_on_device_chip(), "On Anna’s Kobo");
    assert_eq!(
        sync.only_on_device_row().map(|(line, _)| line).as_deref(),
        Some("Only books on Anna’s Kobo")
    );
    assert_eq!(sync.eject_label().as_deref(), Some("Eject Anna’s Kobo"));
    assert_eq!(
        sync.eject_request().map(|r| r.name).as_deref(),
        Some("Anna’s Kobo")
    );
    // The send button and the column of the list name the maker only.
    let marks = sync.device_marks().expect("marks");
    assert_eq!(marks.send_label, "Send to Kobo");
    assert_eq!(marks.column, "On Kobo");
}

#[test]
fn the_switch_of_the_filter_shows_only_with_the_contents_of_a_device() {
    let mut sync = SyncState {
        devices: vec![device(Some("Kobo Libra 2"))],
        ..Default::default()
    };
    assert_eq!(sync.only_on_device_row(), None);

    sync.device_contents = Some(DeviceContents {
        in_library: vec![BookId(1), BookId(4)],
        not_in_library: Vec::new(),
        registered: None,
        not_yet_added: 0,
    });
    assert_eq!(
        sync.only_on_device_row(),
        Some(("Only books on Kobo Libra 2".to_owned(), 2))
    );

    sync.devices.clear();
    assert_eq!(sync.only_on_device_row(), None);
}

fn contents(books: &[u64]) -> DeviceContents {
    DeviceContents {
        in_library: books.iter().map(|&b| BookId(b)).collect(),
        not_in_library: Vec::new(),
        registered: None,
        not_yet_added: 0,
    }
}

#[test]
fn the_books_show_the_device_only_after_its_contents_load() {
    let mut sync = SyncState {
        devices: vec![device(Some("Kobo Clara 2E"))],
        ..Default::default()
    };
    // Before the contents load, the library cannot tell which books are on the device.
    assert_eq!(sync.device_marks(), None);

    sync.device_contents = Some(contents(&[1, 4]));
    assert_eq!(
        sync.device_marks(),
        Some(DeviceMarks {
            on_label: "On Kobo Clara 2E".into(),
            send_label: "Send to Kobo".into(),
            column: "On Kobo".into(),
        })
    );
    assert!(sync.on_device(BookId(4)));
    assert!(!sync.on_device(BookId(2)));

    sync.devices.clear();
    assert_eq!(sync.device_marks(), None);
}

#[test]
fn the_marks_name_a_kindle_and_a_device_without_a_model() {
    let kindle = DeviceInfo {
        kind: ryn_api::DeviceKind::Kindle,
        name: "Kindle".into(),
        mount_point: "/Volumes/Kindle".into(),
        ..Default::default()
    };
    let sync = SyncState {
        devices: vec![kindle],
        device_contents: Some(contents(&[])),
        ..Default::default()
    };
    let marks = sync.device_marks().expect("marks");
    assert_eq!(marks.on_label, "On Kindle");
    assert_eq!(marks.send_label, "Send to Kindle");
    assert_eq!(marks.column, "On Kindle");

    let sync = SyncState {
        devices: vec![device(None)],
        device_contents: Some(contents(&[])),
        ..Default::default()
    };
    let marks = sync.device_marks().expect("marks");
    assert_eq!(marks.on_label, "On KOBOeReader");
    assert_eq!(marks.send_label, "Send to device");
    assert_eq!(marks.column, "On the device");
}

#[test]
fn a_device_that_needs_access_marks_no_book() {
    let sync = SyncState {
        devices: vec![DeviceInfo {
            needs_access: true,
            blocked: None,
            ..device(Some("Kobo Clara 2E"))
        }],
        device_contents: Some(contents(&[1])),
        ..Default::default()
    };
    assert_eq!(sync.device_marks(), None);
}

#[test]
fn the_eject_button_names_the_device_that_it_ejects() {
    let mut sync = SyncState::default();
    assert_eq!(sync.eject_label(), None);

    sync.devices = vec![device(Some("Kobo Clara 2E"))];
    assert_eq!(sync.eject_label().as_deref(), Some("Eject Kobo Clara 2E"));

    // An Android Tolino adds the books that it got only after an eject.
    sync.devices = vec![DeviceInfo {
        kind: ryn_api::DeviceKind::AndroidTolino,
        ..device(None)
    }];
    assert_eq!(sync.eject_label().as_deref(), Some("Eject KOBOeReader"));
}

#[test]
fn a_book_of_the_library_goes_to_the_device_that_shows_its_marks() {
    let mut state = crate::state::ViewState::default();
    assert_eq!(state.send_target(BookId(2)), None);

    state.library.current = Some(ryn_api::LibraryId("home".into()));
    // No device: nothing to send to.
    assert_eq!(state.send_target(BookId(2)), None);

    state.sync.devices = vec![device(Some("Kobo Clara 2E"))];
    state.sync.device_contents = Some(contents(&[1]));
    assert_eq!(
        state.send_target(BookId(2)),
        Some(crate::book::BookTarget {
            library: ryn_api::LibraryId("home".into()),
            book: BookId(2),
        })
    );
}
