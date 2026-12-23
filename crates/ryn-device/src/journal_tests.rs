use super::*;

/// An e-reader at `<root>/Reader` with `documents/a.mbp` and `documents/b.mbp`, and the
/// backup folder of a write at `<root>/app/backups/2026-11-03T09-30-00Z-kindle`. The app
/// folder `<root>/app` exists.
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

/// A write whose second file fails after the first file is written leaves both files as
/// before: the first gets its old content back, and the new second file never stays.
#[test]
fn a_write_that_fails_after_an_earlier_write_puts_the_earlier_file_back() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    // A folder in the place of the temporary file of the second write: the write fails.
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

/// A read back that fails puts every file of the write back, also the file that it read.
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

/// A write that stopped after its first file (a kill, a power loss): the next recovery
/// puts that file back from its backup and removes the temporary file and the journal.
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
    // The first write went through; the second one stopped with its temporary file.
    fs::write(mount.join("documents/a.mbp"), b"new a").unwrap();
    fs::write(mount.join("system/.collections.json.partial"), b"new").unwrap();
    let backups = backup.parent().unwrap();
    recover(backups, &mount).unwrap();
    assert_eq!(read(&mount, "documents/a.mbp"), b"old a");
    assert_eq!(read(&mount, "documents/b.mbp"), b"old b");
    assert!(!mount.join("system/collections.json").exists());
    assert!(!mount.join("system/.collections.json.partial").exists());
    assert!(!backup.join(JOURNAL).exists());
    // The backup stays: it is the backup of the write.
    assert_eq!(fs::read(backup.join("documents/a.mbp")).unwrap(), b"old a");
}

/// A write that stopped after its last file, before its journal went: the files stay as
/// after the write, and only the journal goes.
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

/// A file that holds neither the old nor the new content changed after the write (the
/// e-reader wrote it): it stays. A file that the write did not reach stays too.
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

/// The journal of another e-reader stays for that e-reader.
#[test]
fn the_journal_of_another_e_reader_stays() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    identity::write_device_id_at(&mount, "6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d").unwrap();
    // The write stopped after its first file: the second one is still old.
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

/// The journal of a write that runs in this process stays: the write is not done yet.
#[test]
fn the_journal_of_a_write_that_runs_stays() {
    let root = tempfile::tempdir().unwrap();
    let (mount, backup) = setup(root.path());
    // The write is at its first file: the second one is still old.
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

/// A stop in the middle of a backup leaves an empty folder or a temporary file of a dead
/// process: the tidy of the start removes both, and keeps each backup with a file.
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
    // The empty backup folder goes; the folder of the backups stays for the next backup.
    assert!(backups.is_dir());
    assert!(
        fs::read_dir(&backups).unwrap().next().is_none(),
        "an empty backup folder stayed"
    );
}

/// The temporary file of a write follows no symbolic link that a crafted volume put in
/// its place: the link goes, and the file of the Mac stays (`docs/security.md`).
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

/// An empty backup folder that is young can be the backup that another copy of the app
/// starts now: the tidy of the start keeps it, and `backup_root` with it.
#[test]
fn the_tidy_keeps_a_young_empty_backup_folder() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("backups");
    fs::create_dir_all(backups.join("2026-11-03T09-30-00Z")).unwrap();
    tidy(&backups);
    assert!(backups.join("2026-11-03T09-30-00Z").is_dir());
}

/// An old backup folder that holds only the temporary file of a stopped process goes at one
/// start: the age of a folder is read before the tidy removes what is in it.
#[cfg(unix)]
#[test]
fn the_tidy_removes_an_old_folder_with_a_stale_temporary_file_at_once() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("backups");
    let inner = backups.join("2026-11-03T09-30-00Z-kindle/documents/Book.sdr");
    fs::create_dir_all(&inner).unwrap();
    // A process ID above the limit of Linux and macOS: the process no longer runs.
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

/// A write whose backup does not start (here a path outside the e-reader) writes nothing,
/// and its new backup folder goes: a folder without the whole backup would count as one of
/// the backups that the prune keeps.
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

/// The folder of the backups stays, also if it is empty and old: another copy of the app
/// can start a backup in it at this time.
#[test]
fn the_tidy_keeps_the_folder_of_the_backups() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("backups");
    fs::create_dir_all(&backups).unwrap();
    tidy_older_than(&backups, std::time::Duration::ZERO);
    assert!(backups.is_dir());
}
