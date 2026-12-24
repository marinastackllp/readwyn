use super::*;

fn setup(root: &Path) -> (PathBuf, PathBuf) {
    let mount = root.join("Reader");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::write(mount.join("documents/a.mbp"), b"old a").unwrap();
    fs::write(mount.join("documents/b.mbp"), b"old b").unwrap();
    fs::create_dir_all(root.join("app")).unwrap();
    let backup = root.join("app/backups/2026-11-03T09-30-00Z-kindle");
    (mount, backup)
}

fn change(path: &str, old: Option<&str>, new: &str) -> FileChange {
    FileChange {
        path: path.into(),
        temp: temp_of(path),
        old: old.map(|o| o.as_bytes().to_vec()),
        new: new.as_bytes().to_vec(),
    }
}

fn read(mount: &Path, path: &str) -> Vec<u8> {
    fs::read(mount.join(path)).unwrap()
}

#[test]
fn the_temporary_file_is_beside_the_file() {
    assert_eq!(temp_of("documents/a.mbp"), "documents/.a.mbp.partial");
    assert_eq!(
        temp_of("system/collections.json"),
        "system/.collections.json.partial"
    );
    assert_eq!(temp_of("a.txt"), ".a.txt.partial");
}

#[test]
fn a_write_of_several_files_writes_each_after_a_backup_and_removes_its_journal() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    let changes = [
        change("documents/a.mbp", Some("old a"), "new a"),
        change("system/collections.json", None, "new c"),
    ];
    fs::create_dir_all(mount.join("system")).unwrap();
    let mut checked = Vec::new();
    write_files(&mount, &backup, &changes, |i, _| {
        checked.push(i);
        Ok::<(), DeviceError>(())
    })
    .unwrap();
    assert_eq!(checked, [0, 1]);
    assert_eq!(read(&mount, "documents/a.mbp"), b"new a");
    assert_eq!(read(&mount, "system/collections.json"), b"new c");
    assert_eq!(fs::read(backup.join("documents/a.mbp")).unwrap(), b"old a");
    assert!(!backup.join(JOURNAL).exists());
    assert!(!backup.join("system").exists(), "a new file has no backup");
    assert!(!mount.join("documents/.a.mbp.partial").exists());
}

#[test]
fn a_write_that_fails_after_an_earlier_write_puts_the_earlier_file_back() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    fs::create_dir_all(mount.join("system/.collections.json.partial/stuck")).unwrap();
    let changes = [
        change("documents/a.mbp", Some("old a"), "new a"),
        change("system/collections.json", None, "new c"),
    ];
    let result = write_files(&mount, &backup, &changes, |_, _| Ok::<(), DeviceError>(()));
    assert!(result.is_err());
    assert_eq!(read(&mount, "documents/a.mbp"), b"old a");
    assert!(!mount.join("system/collections.json").exists());
    assert!(!mount.join("documents/.a.mbp.partial").exists());
    assert!(!backup.join(JOURNAL).exists(), "the write is undone");
}

#[test]
fn a_check_that_fails_puts_every_written_file_back_and_gives_its_error() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    let changes = [
        change("documents/a.mbp", Some("old a"), "new a"),
        change("documents/b.mbp", Some("old b"), "new b"),
    ];
    let result = write_files(&mount, &backup, &changes, |i, _| {
        if i == 1 {
            Err(DeviceError::Invalid("does not read back".into()))
        } else {
            Ok(())
        }
    });
    assert!(matches!(result, Err(DeviceError::Invalid(m)) if m == "does not read back"));
    assert_eq!(read(&mount, "documents/a.mbp"), b"old a");
    assert_eq!(read(&mount, "documents/b.mbp"), b"old b");
    assert!(!backup.join(JOURNAL).exists());
}

#[test]
fn an_unfinished_journal_puts_the_files_back() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    fs::create_dir_all(mount.join("system")).unwrap();
    let changes = [
        change("documents/a.mbp", Some("old a"), "new a"),
        change("system/collections.json", None, "new c"),
    ];
    begin(&mount, &backup, &changes).unwrap();
    assert!(backup.join(JOURNAL).is_file());
    fs::write(mount.join("documents/a.mbp"), b"new a").unwrap();
    fs::write(mount.join("system/.collections.json.partial"), b"new").unwrap();
    let backups = backup.parent().unwrap();
    recover(backups, &mount).unwrap();
    assert_eq!(read(&mount, "documents/a.mbp"), b"old a");
    assert_eq!(read(&mount, "documents/b.mbp"), b"old b");
    assert!(!mount.join("system/collections.json").exists());
    assert!(!mount.join("system/.collections.json.partial").exists());
    assert!(!backup.join(JOURNAL).exists());
    assert_eq!(fs::read(backup.join("documents/a.mbp")).unwrap(), b"old a");
}

#[test]
fn a_finished_journal_only_goes() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    fs::create_dir_all(mount.join("system")).unwrap();
    let changes = [
        change("documents/a.mbp", Some("old a"), "new a"),
        change("system/collections.json", None, "new c"),
    ];
    begin(&mount, &backup, &changes).unwrap();
    fs::write(mount.join("documents/a.mbp"), b"new a").unwrap();
    fs::write(mount.join("system/collections.json"), b"new c").unwrap();
    recover(backup.parent().unwrap(), &mount).unwrap();
    assert_eq!(read(&mount, "documents/a.mbp"), b"new a");
    assert_eq!(read(&mount, "system/collections.json"), b"new c");
    assert!(!backup.join(JOURNAL).exists());
}

#[test]
fn a_file_that_changed_after_the_write_stays() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    let changes = [
        change("documents/a.mbp", Some("old a"), "new a"),
        change("documents/b.mbp", Some("old b"), "new b"),
    ];
    begin(&mount, &backup, &changes).unwrap();
    fs::write(mount.join("documents/a.mbp"), b"read on the e-reader").unwrap();
    recover(backup.parent().unwrap(), &mount).unwrap();
    assert_eq!(read(&mount, "documents/a.mbp"), b"read on the e-reader");
    assert_eq!(read(&mount, "documents/b.mbp"), b"old b");
    assert!(!backup.join(JOURNAL).exists());
}

#[test]
fn the_journal_of_another_e_reader_stays() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    identity::write_device_id_at(&mount, "6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d").unwrap();
    let changes = [
        change("documents/a.mbp", Some("old a"), "new a"),
        change("documents/b.mbp", Some("old b"), "new b"),
    ];
    begin(&mount, &backup, &changes).unwrap();
    fs::write(mount.join("documents/a.mbp"), b"new a").unwrap();
    let other = root.path().join("Other");
    fs::create_dir_all(other.join("documents")).unwrap();
    fs::write(other.join("documents/a.mbp"), b"new a").unwrap();
    identity::write_device_id_at(&other, "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d").unwrap();
    recover(backup.parent().unwrap(), &other).unwrap();
    assert_eq!(read(&other, "documents/a.mbp"), b"new a");
    assert!(backup.join(JOURNAL).is_file());
    recover(backup.parent().unwrap(), &mount).unwrap();
    assert_eq!(read(&mount, "documents/a.mbp"), b"old a");
    assert!(!backup.join(JOURNAL).exists());
}

#[test]
fn the_journal_of_a_write_that_runs_stays() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    let changes = [
        change("documents/a.mbp", Some("old a"), "new a"),
        change("documents/b.mbp", Some("old b"), "new b"),
    ];
    begin(&mount, &backup, &changes).unwrap();
    fs::write(mount.join("documents/a.mbp"), b"new a").unwrap();
    {
        let _write = crate::facts::begin_write(&mount);
        recover(backup.parent().unwrap(), &mount).unwrap();
        assert_eq!(read(&mount, "documents/a.mbp"), b"new a");
        assert!(backup.join(JOURNAL).is_file());
    }
    recover(backup.parent().unwrap(), &mount).unwrap();
    assert_eq!(read(&mount, "documents/a.mbp"), b"old a");
    assert_eq!(read(&mount, "documents/b.mbp"), b"old b");
    assert!(!backup.join(JOURNAL).exists());
}

#[test]
fn the_tidy_removes_empty_backup_folders_and_keeps_backups() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("backups");
    fs::create_dir_all(backups.join("2026-11-03T09-30-00Z-kindle/documents")).unwrap();
    fs::create_dir_all(backups.join("2026-11-03T09-31-00Z-kindle/documents")).unwrap();
    fs::write(
        backups.join("2026-11-03T09-31-00Z-kindle/documents/a.mbp"),
        b"old a",
    )
    .unwrap();
    tidy_older_than(&backups, std::time::Duration::ZERO);
    assert!(!backups.join("2026-11-03T09-30-00Z-kindle").exists());
    assert!(
        backups
            .join("2026-11-03T09-31-00Z-kindle/documents/a.mbp")
            .is_file()
    );
    fs::remove_dir_all(backups.join("2026-11-03T09-31-00Z-kindle")).unwrap();
    tidy_older_than(&backups, std::time::Duration::ZERO);
    assert!(backups.is_dir());
    assert!(
        fs::read_dir(&backups).unwrap().next().is_none(),
        "an empty backup folder stayed"
    );
}

#[cfg(unix)]
#[test]
fn the_temporary_file_of_a_write_follows_no_link() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    let outside = root.path().join("outside.txt");
    fs::write(&outside, b"a file of the Mac").unwrap();
    std::os::unix::fs::symlink(&outside, mount.join("documents/.a.mbp.partial")).unwrap();
    let changes = [change("documents/a.mbp", Some("old a"), "new a")];
    write_files(&mount, &backup, &changes, |_, _| Ok::<(), DeviceError>(())).unwrap();
    assert_eq!(fs::read(&outside).unwrap(), b"a file of the Mac");
    assert_eq!(read(&mount, "documents/a.mbp"), b"new a");
    assert_eq!(fs::read(backup.join("documents/a.mbp")).unwrap(), b"old a");
    assert!(fs::symlink_metadata(mount.join("documents/.a.mbp.partial")).is_err());
}

#[test]
fn a_path_outside_the_e_reader_is_no_write() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    let changes = [change("../a.mbp", None, "new")];
    let result = write_files(&mount, &backup, &changes, |_, _| Ok::<(), DeviceError>(()));
    assert!(matches!(result, Err(DeviceError::Invalid(_))));
    assert!(!root.path().join("a.mbp").exists());
    assert!(!backup.exists());
}

#[test]
fn the_journal_reads_back_as_it_was_written() {
    let journal = Journal {
        process: 42,
        device: Some("6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d".into()),
        mount: "/Volumes/Kindle".into(),
        files: vec![Entry {
            path: "documents/a.mbp".into(),
            temp: "documents/.a.mbp.partial".into(),
            backup: Some("documents/a.mbp".into()),
            old: Some(digest_of(b"old")),
            new: digest_of(b"new"),
        }],
        removal: None,
        held: BTreeMap::new(),
    };
    assert_eq!(Journal::parse(&journal.to_bytes().unwrap()), Some(journal));
    assert_eq!(digest_of(b""), "0:cbf29ce484222325");
    assert_eq!(digest_of(b"abc"), "3:e71fa2190541574b");
    assert_ne!(digest_of(b"old"), digest_of(b"new"));
}

#[test]
fn the_tidy_keeps_a_young_empty_backup_folder() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("backups");
    fs::create_dir_all(backups.join("2026-11-03T09-30-00Z")).unwrap();
    tidy(&backups);
    assert!(backups.join("2026-11-03T09-30-00Z").is_dir());
}

#[cfg(unix)]
#[test]
fn the_tidy_removes_an_old_folder_with_a_stale_temporary_file_at_once() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("backups");
    let inner = backups.join("2026-11-03T09-30-00Z-kindle/documents/Book.sdr");
    fs::create_dir_all(&inner).unwrap();
    fs::write(inner.join(".Book.mbp.99999999-1.tmp"), b"part").unwrap();
    let day_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(24 * 3600);
    for folder in [
        inner.clone(),
        backups.join("2026-11-03T09-30-00Z-kindle/documents"),
        backups.join("2026-11-03T09-30-00Z-kindle"),
        backups.clone(),
    ] {
        fs::File::open(&folder)
            .unwrap()
            .set_modified(day_ago)
            .unwrap();
    }
    tidy(&backups);
    assert!(
        fs::read_dir(&backups).unwrap().next().is_none(),
        "an old stopped backup stayed"
    );
}

#[test]
fn a_write_whose_backup_does_not_start_leaves_no_backup_folder() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    let backup = root.path().join("app/backups/2026-11-03T09-30-00Z-kindle");
    fs::create_dir_all(&backup).unwrap();
    let changes = [change("../outside.mbp", Some("old"), "new")];
    let written: Result<(), DeviceError> = write_files(&mount, &backup, &changes, |_, _| Ok(()));
    assert!(written.is_err());
    assert!(!backup.exists(), "a backup that did not start stayed");
}

#[test]
fn the_tidy_keeps_the_folder_of_the_backups() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("backups");
    fs::create_dir_all(&backups).unwrap();
    tidy_older_than(&backups, std::time::Duration::ZERO);
    assert!(backups.is_dir());
}

#[test]
fn a_write_to_an_e_reader_that_leaves_goes_back_when_it_returns() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    let away = root.path().join("away");
    let changes = [
        change("documents/c.mbp", None, "new c"),
        change("documents/d.mbp", None, "new d"),
    ];
    let result = write_files(&mount, &backup, &changes, |_, _| {
        fs::rename(&mount, &away).unwrap();
        Err(DeviceError::Invalid("the e-reader left".into()))
    });
    assert!(result.is_err());
    assert!(backup.join(JOURNAL).is_file());
    let backups = backup.parent().unwrap();
    let _ = recover(backups, &mount);
    assert!(backup.join(JOURNAL).is_file());
    fs::rename(&away, &mount).unwrap();
    recover(backups, &mount).unwrap();
    assert!(!mount.join("documents/c.mbp").exists());
    assert!(!backup.exists());
}
