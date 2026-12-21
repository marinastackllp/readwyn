use super::*;

/// A backup of `name` in `backups` that holds a file.
fn backup(backups: &Path, name: &str) {
    fs::create_dir_all(backups.join(name)).unwrap();
    fs::write(backups.join(name).join("KoboReader.sqlite"), b"db").unwrap();
}

#[test]
fn a_backup_name_gives_its_time_its_kind_and_its_device() {
    assert_eq!(
        parse_backup_name("2026-10-03T20-19-47Z-kindle.1a2b3c4d"),
        Some(BackupName {
            time: "2026-10-03T20-19-47Z",
            kind: "-kindle",
            device: Some("1a2b3c4d"),
        })
    );
    assert_eq!(
        parse_backup_name("2026-10-03T20-19-47Z"),
        Some(BackupName {
            time: "2026-10-03T20-19-47Z",
            kind: "",
            device: None,
        })
    );
    assert_eq!(
        parse_backup_name("2026-10-03T20-19-47Z.1a2b3c4d").map(|n| (n.kind, n.device)),
        Some(("", Some("1a2b3c4d")))
    );
    // Not a device: not 8 lowercase hexadecimal digits.
    assert_eq!(
        parse_backup_name("2026-10-03T20-19-47Z-kindle.1A2B3C4D").map(|n| n.device),
        Some(None)
    );
    assert_eq!(parse_backup_name("2026-10-03 20-19-47Z"), None);
    assert_eq!(parse_backup_name("notes"), None);
    assert_eq!(parse_backup_name("2026-10-03T20-19-4é"), None);
}

#[test]
fn the_suffix_of_a_device_holds_the_start_of_its_id() {
    assert_eq!(
        device_suffix("-kindle", Some("1A2B3C4D-0000-4000-8000-000000000001")),
        "-kindle.1a2b3c4d"
    );
    assert_eq!(device_suffix("", Some("1a2b3c4d-0000")), ".1a2b3c4d");
    assert_eq!(device_suffix("-kindle", None), "-kindle");
    assert_eq!(device_suffix("-kindle", Some("1a2b")), "-kindle");
}

/// The prune keeps the newest `KEEP_BACKUPS` of each device of the kind: the backups of
/// another device, of no known device, and of another kind stay.
#[test]
fn the_prune_keeps_the_newest_backups_of_each_device() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("kobo-backups");
    for minute in 0..KEEP_BACKUPS + 3 {
        backup(&backups, &format!("2026-10-01T10-{minute:02}-00Z.1a2b3c4d"));
    }
    for minute in 0..3 {
        backup(&backups, &format!("2026-09-01T10-{minute:02}-00Z.5e6f7a8b"));
        backup(&backups, &format!("2026-09-01T10-{minute:02}-00Z"));
        backup(
            &backups,
            &format!("2026-09-01T10-{minute:02}-00Z-kindle.1a2b3c4d"),
        );
    }
    let keep = backups.join(format!(
        "2026-10-01T10-{:02}-00Z.1a2b3c4d",
        KEEP_BACKUPS + 2
    ));
    prune_backups(&backups, &device_suffix("", Some("1a2b3c4d")), &keep).unwrap();
    let mut names: Vec<String> = fs::read_dir(&backups)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let of = |suffix: &str| {
        names
            .iter()
            .filter(|n| {
                parse_backup_name(n)
                    .is_some_and(|p| format!("{}.{}", p.kind, p.device.unwrap_or("")) == suffix)
            })
            .count()
    };
    assert_eq!(of(".1a2b3c4d"), KEEP_BACKUPS, "{names:?}");
    assert_eq!(of(".5e6f7a8b"), 3, "{names:?}");
    assert_eq!(of("-kindle.1a2b3c4d"), 3, "{names:?}");
    assert_eq!(names.iter().filter(|n| n.len() == 20).count(), 3);
    assert!(!names.contains(&"2026-10-01T10-00-00Z.1a2b3c4d".to_owned()));
    assert!(keep.is_dir());
}

/// A prune without a device in its suffix (a writer that does not know the device) prunes
/// each device of the kind too: the backups of no known device count as one device.
#[test]
fn a_prune_without_a_device_keeps_the_backups_of_each_device() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("kobo-backups");
    for minute in 0..KEEP_BACKUPS + 2 {
        backup(&backups, &format!("2026-10-01T10-{minute:02}-00Z-kindle"));
    }
    backup(&backups, "2026-09-01T10-00-00Z-kindle.5e6f7a8b");
    let keep = backups.join(format!("2026-10-01T10-{:02}-00Z-kindle", KEEP_BACKUPS + 1));
    prune_backups(&backups, "-kindle", &keep).unwrap();
    assert!(
        backups
            .join("2026-09-01T10-00-00Z-kindle.5e6f7a8b")
            .is_dir()
    );
    assert!(!backups.join("2026-10-01T10-00-00Z-kindle").exists());
    assert!(!backups.join("2026-10-01T10-01-00Z-kindle").exists());
    assert!(backups.join("2026-10-01T10-02-00Z-kindle").is_dir());
}
