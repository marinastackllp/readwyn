use super::*;

/// A prune removes the oldest backups and answers that the removal reached the disk; a
/// folder without backups is no error.
#[test]
fn a_prune_answers_after_it_synced_its_removals() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("kobo-backups");
    for day in 1..=(KEEP_BACKUPS + 2) {
        let name = format!("2026-10-{day:02}T00-00-00Z");
        fs::create_dir_all(backups.join(&name)).unwrap();
        fs::write(backups.join(&name).join("KoboReader.sqlite"), b"db").unwrap();
    }
    let keep = backups.join(format!("2026-10-{:02}T00-00-00Z", KEEP_BACKUPS + 2));
    prune_backups(&backups, "", &keep).unwrap();
    assert!(!backups.join("2026-10-01T00-00-00Z").exists());
    assert!(!backups.join("2026-10-02T00-00-00Z").exists());
    assert!(backups.join("2026-10-03T00-00-00Z").is_dir());
    assert!(keep.is_dir());
    prune_backups(&root.path().join("missing"), "", &keep).unwrap();
}

/// A backup folder without a file is no backup: the prune does not count it, so it never
/// pushes a whole backup out (a stop after the folder of a backup was made leaves one).
#[test]
fn an_empty_backup_folder_does_not_count() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("kobo-backups");
    for day in 1..=KEEP_BACKUPS {
        let name = format!("2026-10-{day:02}T00-00-00Z");
        fs::create_dir_all(backups.join(&name)).unwrap();
        fs::write(backups.join(&name).join("KoboReader.sqlite"), b"db").unwrap();
    }
    let empty = backups.join("2026-10-28T00-00-00Z");
    fs::create_dir_all(&empty).unwrap();
    let keep = backups.join("2026-10-29T00-00-00Z");
    fs::create_dir_all(&keep).unwrap();
    fs::write(keep.join("KoboReader.sqlite"), b"db").unwrap();
    prune_backups(&backups, "", &keep).unwrap();
    // 21 whole backups: the oldest goes, and the 20 newest whole backups stay.
    assert!(!backups.join("2026-10-01T00-00-00Z").exists());
    assert!(backups.join("2026-10-02T00-00-00Z").is_dir());
    assert!(keep.is_dir());
}

/// A backup folder that holds only an empty folder (a stop after the folders of a sidecar
/// were made, before its file) is no backup either.
#[test]
fn a_backup_folder_with_only_an_empty_folder_does_not_count() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("kobo-backups");
    for day in 1..=KEEP_BACKUPS {
        let name = format!("2026-10-{day:02}T00-00-00Z-kindle");
        fs::create_dir_all(backups.join(&name).join("documents")).unwrap();
        fs::write(backups.join(&name).join("documents/a.mbp"), b"old").unwrap();
    }
    fs::create_dir_all(backups.join("2026-10-28T00-00-00Z-kindle/documents/Book.sdr")).unwrap();
    let keep = backups.join("2026-10-29T00-00-00Z-kindle");
    fs::create_dir_all(keep.join("documents")).unwrap();
    fs::write(keep.join("documents/a.mbp"), b"old").unwrap();
    prune_backups(&backups, "-kindle", &keep).unwrap();
    assert!(!backups.join("2026-10-01T00-00-00Z-kindle").exists());
    assert!(backups.join("2026-10-02T00-00-00Z-kindle").is_dir());
}

/// The files of a backup go into a staging folder, which the prune does not count, and one
/// rename gives it its time name; a second backup in the same second takes the next second.
#[test]
fn a_staged_backup_takes_its_time_name_in_one_rename() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("kobo-backups");
    let at = ryn_api::Timestamp(1_795_000_000_000);
    let first = new_staging_folder(&backups).unwrap();
    assert!(
        first
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with('.')
    );
    fs::write(first.join("KoboReader.sqlite"), b"db").unwrap();
    let second = new_staging_folder(&backups).unwrap();
    fs::write(second.join("KoboReader.sqlite"), b"db").unwrap();
    let a = publish_backup(&backups, &first, at, "").unwrap();
    let b = publish_backup(&backups, &second, at, "").unwrap();
    assert_eq!(a, backups.join("2026-11-18T11-06-40Z"));
    assert_eq!(b, backups.join("2026-11-18T11-06-41Z"));
    assert!(!first.exists() && !second.exists());
    assert_eq!(fs::read(a.join("KoboReader.sqlite")).unwrap(), b"db");
}
