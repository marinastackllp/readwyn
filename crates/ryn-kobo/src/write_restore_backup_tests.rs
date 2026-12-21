//! The restore of a Kobo backup: the database of the backup goes back on the Kobo through a
//! temporary file, a sync, and a rename, the database that it replaces goes to a new
//! backup, and a fault at any step leaves the old or the new state
//! (`docs/devices/kobo.md`, "The restore of a backup").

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
    for step in [Step::RestoreCopied, Step::RestoreRenamed] {
        for fault in [Fault::Fail, Fault::Stop] {
            // Each case starts from the files after the write.
            for (name, bytes) in &files {
                fs::write(device.mount.join(".kobo").join(name), bytes).unwrap();
            }
            for name in kobo_files(&device).into_keys() {
                if !files.contains_key(&name) {
                    fs::remove_file(device.mount.join(".kobo").join(name)).unwrap();
                }
            }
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
