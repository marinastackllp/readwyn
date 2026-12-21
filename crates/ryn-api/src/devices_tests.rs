use super::*;

fn kindle_backup(device: Option<&str>) -> DeviceBackup {
    DeviceBackup {
        name: format!(
            "2026-10-03T20-19-47Z-kindle{}",
            device.map(|d| format!(".{d}")).unwrap_or_default()
        ),
        kind: DeviceKind::Kindle,
        device: device.map(str::to_owned),
        time: "2026-10-03T20-19-47Z".into(),
        files: vec!["system/collections.json".into()],
    }
}

/// The time of a backup comes from its name, `2026-10-03T20-19-47Z…`, in UTC.
#[test]
fn a_backup_gives_the_time_of_its_name() {
    let at = Timestamp::parse_rfc3339("2026-10-03T20:19:47Z");
    assert!(at.is_some());
    assert_eq!(kindle_backup(Some("1a2b3c4d")).at(), at);
    assert_eq!(backup_time("2026-10-03T20-19-47Z.1a2b3c4d"), at);
    assert_eq!(backup_time("2026-10-03T20-19-47Z"), at);
    assert_eq!(backup_time("2026-10-03"), None);
    assert_eq!(backup_time("staging-2026-10-03T20-19-47Z"), None);
}

/// A backup that names a device is of the e-reader of its kind whose ID starts with those
/// 8 hexadecimal digits, in any case (`docs/storage.md`, "kobo-backups/"). A backup that
/// names no device is of no e-reader that this rule finds.
#[test]
fn a_backup_is_of_the_e_reader_whose_id_starts_with_its_device() {
    let id = "1A2B3C4D-5E6F-4000-8000-000000000001";
    assert_eq!(backup_device(id).as_deref(), Some("1a2b3c4d"));
    assert_eq!(
        backup_device("1a2b-3c"),
        None,
        "an ID of fewer digits names no device"
    );
    let backup = kindle_backup(Some("1a2b3c4d"));
    assert!(backup.is_of(DeviceKind::Kindle, id));
    assert!(!backup.is_of(DeviceKind::Kobo, id), "another kind");
    assert!(
        !backup.is_of(DeviceKind::Kindle, "9a2b3c4d"),
        "another e-reader"
    );
    assert!(!kindle_backup(None).is_of(DeviceKind::Kindle, id));
}

#[test]
fn the_kind_of_a_device_comes_from_its_key() {
    assert_eq!(DeviceKind::of_key("kindle:6f1d"), DeviceKind::Kindle);
    assert_eq!(DeviceKind::of_key("kobo:6f1d"), DeviceKind::Kobo);

    assert_eq!(DeviceKind::Kindle.maker(), "Kindle");
    assert_eq!(
        DeviceFileFormat::of_path("documents/Emma - Austen.mobi"),
        DeviceFileFormat::Mobi
    );
    assert_eq!(DeviceFileFormat::Mobi.label(), "MOBI");
}

/// An Android Tolino has the key `tolino:<id>` (`docs/devices/kobo.md`, "The Android
/// Tolinos"). It travels to another Mac by its own name.
#[test]
fn an_android_tolino_has_its_own_key_and_name() {
    assert_eq!(DeviceKind::of_key("tolino:6f1d"), DeviceKind::AndroidTolino);
    assert_eq!(DeviceKind::AndroidTolino.maker(), "Tolino");
    assert_eq!(
        serde_json::to_string(&DeviceKind::AndroidTolino).unwrap(),
        "\"android-tolino\""
    );
}

/// A device without progress carries none; on an Android Tolino, Readwyn → Device carries
/// nothing and Device → Readwyn carries the highlights and the notes.
#[test]
fn a_direction_carries_only_what_the_device_has() {
    use DeviceFeature as F;
    let lacks = [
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
    assert!(direction_carries(SyncDirection::ToDevice, &lacks).is_empty());
    assert_eq!(
        direction_carries(SyncDirection::FromDevice, &lacks),
        ["highlights", "notes"]
    );
    assert_eq!(
        direction_carries(SyncDirection::FromDevice, &[])[0],
        "progress"
    );
}

#[test]
fn counts_add_up_both_directions() {
    let counts = SyncCounts {
        from_device: ChangeCount {
            changes: 8,
            books: 3,
        },
        to_device: ChangeCount {
            changes: 5,
            books: 4,
        },
    };
    assert_eq!(counts.total(), 13);
    assert_eq!(counts.of(SyncDirection::ToDevice).books, 4);
}

#[test]
fn a_sync_record_names_its_direction_or_its_service() {
    let mut record = SyncRecord {
        at: Timestamp(0),
        peer: "kobo:x".into(),
        name: "Kobo Clara 2E".into(),
        direction: Some(SyncDirection::ToDevice),
        changes: 11,
        unticked: 0,
        left_out: 0,
    };
    assert_eq!(record.title(), "Readwyn → Device");
    record.direction = Some(SyncDirection::FromDevice);
    assert_eq!(record.title(), "Device → Readwyn");
    record.direction = None;
    record.name = "Goodreads".into();
    assert_eq!(record.title(), "Readwyn ⇄ Goodreads");
}

#[test]
fn the_format_of_a_device_file_comes_from_its_name() {
    assert_eq!(
        DeviceFileFormat::of_path("Books/A - B.kepub.epub"),
        DeviceFileFormat::Kepub
    );
    assert_eq!(
        DeviceFileFormat::of_path("Books/A.EPUB"),
        DeviceFileFormat::Epub
    );
    assert_eq!(
        DeviceFileFormat::of_path("Books/A.pdf"),
        DeviceFileFormat::Other
    );
    assert_eq!(DeviceFileFormat::Kepub.label(), "KEPUB");
    assert_eq!(
        DeviceFileFormat::of_path("Books/Mira Okafor - The Lantern Keeper.cbz"),
        DeviceFileFormat::Cbz
    );
    assert_eq!(DeviceFileFormat::Cbz.label(), "CBZ");
}

#[test]
fn the_connect_action_shows_sync_by_default() {
    assert_eq!(OnDeviceConnect::default(), OnDeviceConnect::ShowSync);
    assert_eq!(
        serde_json::to_string(&OnDeviceConnect::Stay).unwrap(),
        "\"stay\""
    );
}
