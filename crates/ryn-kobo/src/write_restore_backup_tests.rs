//! The restore of a Kobo backup: the database of the backup goes back on the Kobo through a
//! temporary file, a sync, and a rename, the database that it replaces goes to a new
//! backup, and a fault at any step leaves the old or the new state
//! (`docs/devices/kobo.md`, "The restore of a backup").

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

use super::*;
use crate::stops::{Fault, plan};
use crate::test_state::{change_in_wal, kobo_files, kobo_state};
use ryn_fixtures::kobo::{KoboBook, KoboLayout, write_device_at};

const ID: &str = "6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d";
const VOLUME: &str = "file:///mnt/onboard/Books/A - B.kepub.epub";
const NOW: Timestamp = Timestamp(1_790_000_100_000);
const LATER: Timestamp = Timestamp(1_790_000_200_000);

/// A Kobo with an ID and one book, with a change of the Kobo in the `-wal` file of its
/// database, after a write that rated the book: the backup of the write holds the state
/// before it. Gives the state before the write and the backup folder.
fn device_after_a_write() -> (tempfile::TempDir, KoboDevice, Vec<String>, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.chapters = vec![("OEBPS/ch1.xhtml".into(), Some("One".into()))];
    write_device_at(
        &root.path().join("KOBOeReader"),
        &[book],
        &KoboLayout::owners_libra_colour(),
    );
    let device = crate::detect(root.path()).remove(0);
    device.write_device_id(ID).unwrap();
    change_in_wal(
        &device,
        "UPDATE content SET ___PercentRead = 42, ReadStatus = 1 WHERE ContentType = 6",
    );
    let before = kobo_state(&device);
    let write = DeviceWrite {
        books: vec![BookChange {
            content_id: VOLUME.into(),
            rating: Some(4),
            ..BookChange::default()
        }],
        ..DeviceWrite::default()
    };
    let report = device
        .write_annotations(&write, &backups(&root), NOW)
        .unwrap();
    assert_ne!(kobo_state(&device), before);
    let folder = report.backup.parent().unwrap().to_owned();
    (root, device, before, folder)
}

fn backups(root: &tempfile::TempDir) -> PathBuf {
    root.path().join("kobo-backups")
}

fn backup_names(root: &tempfile::TempDir) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(backups(root))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Makes the files of `.kobo` the files `files`.
fn put_files(device: &KoboDevice, files: &BTreeMap<String, Vec<u8>>) {
    let folder = device.mount.join(".kobo");
    for name in kobo_files(device).into_keys() {
        if !files.contains_key(&name) {
            fs::remove_file(folder.join(name)).unwrap();
        }
    }
    for (name, bytes) in files {
        fs::write(folder.join(name), bytes).unwrap();
    }
}

#[test]
fn the_backups_of_a_kobo_with_an_id_end_with_the_start_of_its_id() {
    let (root, _device, _before, folder) = device_after_a_write();
    let name = folder.file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.ends_with(".6f1d2c3a"), "{name}");
    assert_eq!(backup_names(&root), [name]);
}

#[test]
fn a_restore_puts_the_database_of_a_backup_back_and_its_new_backup_undoes_it() {
    let (root, device, before, folder) = device_after_a_write();
    let after = kobo_state(&device);

    let undo = device
        .restore_backup(&folder, &backups(&root), LATER)
        .unwrap();
    // The state of the backup comes back with the change of the Kobo that its `-wal`
    // file held, and the Kobo finds no `-wal`, `-shm`, or `-journal` file.
    assert_eq!(kobo_state(&device), before);
    let names: Vec<String> = kobo_files(&device).into_keys().collect();
    assert_eq!(names, ["KoboReader.sqlite", "version"]);
    assert!(
        undo.file_name()
            .unwrap()
            .to_string_lossy()
            .ends_with(".6f1d2c3a"),
        "{undo:?}"
    );

    device
        .restore_backup(&undo, &backups(&root), Timestamp(LATER.0 + 60_000))
        .unwrap();
    assert_eq!(kobo_state(&device), after);
}

#[test]
fn each_fault_of_a_restore_leaves_the_old_or_the_new_state() {
    let (root, device, before, folder) = device_after_a_write();
    let after = kobo_state(&device);
    let files = kobo_files(&device);
    for step in [
        Step::RestoreCopied,
        Step::RestoreFolded,
        Step::RestoreRenamed,
    ] {
        for fault in [Fault::Fail, Fault::Stop] {
            // Each case starts from the files after the write.
            put_files(&device, &files);
            plan(&[(step, fault)]);
            let result = catch_unwind(AssertUnwindSafe(|| {
                device.restore_backup(&folder, &backups(&root), LATER)
            }));
            plan(&[]);
            assert!(
                !matches!(result, Ok(Ok(_))),
                "{step:?} {fault:?}: the restore did not stop"
            );
            let state = kobo_state(&device);
            assert!(
                state == before || state == after,
                "{step:?} {fault:?}: a state between the backup and the write"
            );
        }
    }
}

/// Highlights that the Kobo made after the backup: the database grows by many pages.
const MANY_HIGHLIGHTS: &str = "INSERT INTO Bookmark (BookmarkID, VolumeID, ContentID,
        StartContainerPath, StartContainerChildIndex, StartOffset, EndContainerPath,
        EndContainerChildIndex, EndOffset, Text, DateCreated, ChapterProgress, Hidden)
    WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 2000)
    SELECT 'later-' || i, 'file:///mnt/onboard/Books/A - B.kepub.epub',
        '/mnt/onboard/Books/A - B.kepub.epub!!OEBPS/ch1.xhtml', 'span#kobo\\.1\\.1', -99, 0,
        'span#kobo\\.1\\.1', -99, 4, 'Text of the highlight ' || i,
        '2026-10-03T11:15:15.102', 0.5, 'false' FROM n;";

/// Restores the backup `folder` with a fault at each step of the restore, each time from
/// the files that `device` has now. The Kobo must then read the state `before` of the
/// backup or the state that it has now, whole.
fn assert_each_fault_keeps_a_whole_state(
    root: &tempfile::TempDir,
    device: &KoboDevice,
    before: &[String],
    folder: &Path,
) {
    let now = kobo_state(device);
    assert_ne!(now, before);
    let files = kobo_files(device);
    for step in [
        Step::RestoreCopied,
        Step::RestoreFolded,
        Step::RestoreRenamed,
    ] {
        for fault in [Fault::Fail, Fault::Stop] {
            put_files(device, &files);
            plan(&[(step, fault)]);
            let result = catch_unwind(AssertUnwindSafe(|| {
                device.restore_backup(folder, &backups(root), LATER)
            }));
            plan(&[]);
            assert!(
                !matches!(result, Ok(Ok(_))),
                "{step:?} {fault:?}: the restore did not stop"
            );
            let state = catch_unwind(AssertUnwindSafe(|| kobo_state(device)))
                .unwrap_or_else(|_| panic!("{step:?} {fault:?}: the database is damaged"));
            assert!(
                state == before || state == now,
                "{step:?} {fault:?}: a mix of the backup and the database of the Kobo"
            );
        }
    }
    put_files(device, &files);
    device
        .restore_backup(folder, &backups(root), LATER)
        .unwrap();
    assert_eq!(kobo_state(device), before);
    let names: Vec<String> = kobo_files(device).into_keys().collect();
    assert_eq!(names, ["KoboReader.sqlite", "version"]);
}

/// The Kobo changed its database after the backup and left USB mode without a clean close:
/// its `-wal` file holds pages of the newer database.
#[test]
fn each_fault_of_a_restore_keeps_the_newer_wal_file_away_from_the_backup() {
    let (root, device, before, folder) = device_after_a_write();
    change_in_wal(&device, MANY_HIGHLIGHTS);
    // An open and a close put the highlights into the database file.
    let conn = Connection::open(device.database()).unwrap();
    conn.query_row("SELECT count(*) FROM Bookmark", [], |r| r.get::<_, i64>(0))
        .unwrap();
    drop(conn);
    change_in_wal(
        &device,
        "UPDATE content SET ___PercentRead = 60 WHERE ContentType = 6;
         UPDATE Bookmark SET Text = Text || ' changed';",
    );
    assert_each_fault_keeps_a_whole_state(&root, &device, &before, &folder);
}

/// The Kobo stopped in a transaction after the backup: its `-journal` file holds pages of
/// the newer database, and SQLite rolls the database back with it at the next open.
#[test]
fn each_fault_of_a_restore_keeps_the_newer_journal_away_from_the_backup() {
    let (root, device, before, folder) = device_after_a_write();
    let scratch = tempfile::tempdir().unwrap();
    let copy = scratch.path().join("KoboReader.sqlite");
    fs::copy(device.database(), &copy).unwrap();
    let conn = Connection::open(&copy).unwrap();
    conn.query_row("PRAGMA journal_mode = DELETE", [], |r| {
        r.get::<_, String>(0)
    })
    .unwrap();
    conn.execute_batch(MANY_HIGHLIGHTS).unwrap();
    // A small cache writes pages of the open transaction to the database file.
    conn.pragma_update(None, "cache_size", 5).unwrap();
    conn.execute_batch("BEGIN IMMEDIATE; UPDATE Bookmark SET Text = Text || ' changed';")
        .unwrap();
    fs::copy(&copy, device.database()).unwrap();
    fs::copy(
        scratch.path().join("KoboReader.sqlite-journal"),
        device.database().with_extension("sqlite-journal"),
    )
    .unwrap();
    drop(conn);
    assert_each_fault_keeps_a_whole_state(&root, &device, &before, &folder);
}

/// A restore replaces a damaged database: a `-wal` file that SQLite cannot put into it goes,
/// and the new backup keeps both files.
#[test]
fn a_restore_replaces_a_damaged_database_with_a_wal_file() {
    let (root, device, before, folder) = device_after_a_write();
    let wal = device.database().with_extension("sqlite-wal");
    fs::write(device.database(), b"not a database".repeat(1000)).unwrap();
    fs::write(&wal, b"not a wal file").unwrap();

    let undo = device
        .restore_backup(&folder, &backups(&root), LATER)
        .unwrap();
    assert_eq!(kobo_state(&device), before);
    assert!(!wal.exists());
    assert_eq!(
        fs::read(undo.join("KoboReader.sqlite")).unwrap(),
        b"not a database".repeat(1000)
    );
    assert_eq!(
        fs::read(undo.join("KoboReader.sqlite-wal")).unwrap(),
        b"not a wal file"
    );
}

/// Another program reads the database of the Kobo, so the changes of its `-wal` file cannot
/// go into it: the restore fails, and the Kobo keeps its database with these changes.
#[test]
fn a_restore_of_a_database_that_another_program_holds_changes_nothing() {
    let (root, device, _before, folder) = device_after_a_write();
    change_in_wal(
        &device,
        "UPDATE content SET ___PercentRead = 60 WHERE ContentType = 6",
    );
    let now = kobo_state(&device);
    let other = Connection::open(device.database()).unwrap();
    other
        .execute_batch("BEGIN; SELECT count(*) FROM content;")
        .unwrap();

    device
        .restore_backup(&folder, &backups(&root), LATER)
        .unwrap_err();
    assert_eq!(kobo_state(&device), now);
    drop(other);
    assert_eq!(kobo_state(&device), now);
}

#[test]
fn a_restore_refuses_a_damaged_backup_and_writes_nothing() {
    let (root, device, _before, _folder) = device_after_a_write();
    let files = kobo_files(&device);
    let names = backup_names(&root);
    let bad = backups(&root).join("2026-09-01T10-00-00Z.6f1d2c3a");
    fs::create_dir_all(&bad).unwrap();
    fs::write(bad.join("KoboReader.sqlite"), b"not a database").unwrap();

    let error = device
        .restore_backup(&bad, &backups(&root), LATER)
        .unwrap_err();
    assert!(error.to_string().contains("damaged"), "{error}");
    assert_eq!(kobo_files(&device), files);
    let mut with_bad = names.clone();
    with_bad.push("2026-09-01T10-00-00Z.6f1d2c3a".into());
    with_bad.sort();
    assert_eq!(backup_names(&root), with_bad);
}
