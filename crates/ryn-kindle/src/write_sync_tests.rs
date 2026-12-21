//! A sync writes its files to a Kindle as one step (`docs/devices/kindle.md`, "A sync that stops").

use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::Timestamp;
use ryn_device::Membership;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, kindle_mbp, write_kindle};

use crate::KindleDevice;
use crate::write::ProgressChange;

const DUNE: &str = "documents/Dune - Frank Herbert.mobi";
const DUNE_MBP: &str = "documents/Dune - Frank Herbert.mbp";

/// A classic Kindle at `<root>/Kindle` with Dune, opened at the middle of its text.
fn kindle(root: &Path) -> KindleDevice {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![
        vec!["The first paragraph.".into()],
        vec!["Fear is the mind-killer.".into()],
    ];
    let mut book = KindleBook::new(DUNE, spec, 0x0000_ABCD);
    let length = book.html().len() as u32;
    book.mbp = Some(kindle_mbp("Dune", book.uid, length / 2, 1_790_000_000, &[]));
    let mount = root.join("Kindle");
    write_kindle(&mount, &[book]);
    KindleDevice::at(&mount).unwrap()
}

fn favourites() -> Membership {
    Membership {
        collection: "Favourites".into(),
        content_id: DUNE.into(),
    }
}

fn progress(percent: u8) -> ProgressChange {
    ProgressChange {
        path: DUNE.into(),
        percent,
        last_read: None,
    }
}

/// The journals under `backups`, in every backup folder.
fn journals(backups: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(backups) else {
        return Vec::new();
    };
    entries
        .map(|e| e.unwrap().path().join(ryn_device::journal::JOURNAL))
        .filter(|p| p.exists())
        .collect()
}

#[test]
fn a_sync_writes_progress_and_collections_and_leaves_no_journal() {
    let root = tempfile::tempdir().unwrap();
    let device = kindle(root.path());
    let backups = root.path().join("backups");
    let before = fs::read(device.mount.join(DUNE_MBP)).unwrap();
    let report = device
        .write_sync(
            &[progress(80)],
            &[favourites()],
            &[],
            &backups,
            Timestamp(1_795_000_000_000),
        )
        .unwrap();
    assert_eq!((report.progress, report.added, report.removed), (1, 1, 0));
    assert_ne!(fs::read(device.mount.join(DUNE_MBP)).unwrap(), before);
    assert_eq!(fs::read(report.backup.join(DUNE_MBP)).unwrap(), before);
    assert_eq!(device.read_collections().unwrap(), [favourites()]);
    assert!(journals(&backups).is_empty());
}

/// The write of the collections fails after the write of the `.mbp` file: both stay as
/// before the sync, and no temporary file and no journal stay.
#[test]
fn a_sync_whose_collections_write_fails_after_an_mbp_write_leaves_both_as_before() {
    let root = tempfile::tempdir().unwrap();
    let device = kindle(root.path());
    let backups = root.path().join("backups");
    let before = fs::read(device.mount.join(DUNE_MBP)).unwrap();
    // A folder in the place of the temporary file of the collections: their write fails.
    fs::create_dir_all(device.mount.join("system/.collections.json.partial/stuck")).unwrap();
    let result = device.write_sync(
        &[progress(80)],
        &[favourites()],
        &[],
        &backups,
        Timestamp(1_795_000_000_000),
    );
    assert!(result.is_err());
    assert_eq!(fs::read(device.mount.join(DUNE_MBP)).unwrap(), before);
    assert!(!device.mount.join("system/collections.json").exists());
    assert!(
        !device
            .mount
            .join("documents/.Dune - Frank Herbert.mbp.partial")
            .exists()
    );
    assert!(journals(&backups).is_empty());
}

/// A book whose `.mbp` file holds the position already gets no write and no backup: a read
/// of the device that failed in the plan does not make a write of the same values.
#[test]
fn a_book_at_its_position_already_gets_no_write() {
    let root = tempfile::tempdir().unwrap();
    let device = kindle(root.path());
    let backups = root.path().join("backups");
    let first = device
        .write_sync(
            &[progress(80)],
            &[],
            &[],
            &backups,
            Timestamp(1_795_000_000_000),
        )
        .unwrap();
    assert_eq!(first.progress, 1);
    let written = fs::read(device.mount.join(DUNE_MBP)).unwrap();
    let again = device
        .write_sync(
            &[progress(80)],
            &[],
            &[],
            &backups,
            Timestamp(1_795_000_100_000),
        )
        .unwrap();
    assert_eq!(again.progress, 0);
    assert_eq!(fs::read(device.mount.join(DUNE_MBP)).unwrap(), written);
    assert!(!again.backup.exists());
}

/// A sync whose every change is a new file (the first `collections.json` of a classic
/// Kindle) has no old file to back up: its backup folder goes after the write, and the
/// report names no backup.
#[test]
fn a_sync_of_new_files_only_names_no_backup() {
    let root = tempfile::tempdir().unwrap();
    let device = kindle(root.path());
    let backups = root.path().join("backups");
    let report = device
        .write_sync(
            &[],
            &[favourites()],
            &[],
            &backups,
            Timestamp(1_795_000_000_000),
        )
        .unwrap();
    assert_eq!(report.added, 1);
    assert!(device.mount.join("system/collections.json").is_file());
    assert!(!report.backup.exists());
    assert_eq!(report.made_backup(), None);
}
