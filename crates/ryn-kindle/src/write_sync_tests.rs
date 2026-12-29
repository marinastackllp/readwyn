use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::Timestamp;
use ryn_device::Membership;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, kindle_mbp, write_kindle};

use crate::KindleDevice;
use crate::collections::{FILE, path_item};
use crate::write::ProgressChange;

const DUNE: &str = "documents/Dune - Frank Herbert.mobi";
const DUNE_MBP: &str = "documents/Dune - Frank Herbert.mbp";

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

fn journals(backups: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(backups) else {
        return Vec::new();
    };
    entries
        .map(|e| e.unwrap().path().join(ryn_device::journal::JOURNAL))
        .filter(|p| p.exists())
        .collect()
}

fn mbp_position(device: &KindleDevice) -> u32 {
    let mbp = fs::read(device.mount.join(DUNE_MBP)).unwrap();
    crate::mbp::read(&mbp).unwrap().last_read.unwrap()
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

#[test]
fn a_sync_whose_collections_write_fails_after_an_mbp_write_leaves_both_as_before() {
    let root = tempfile::tempdir().unwrap();
    let device = kindle(root.path());
    let backups = root.path().join("backups");
    let before = fs::read(device.mount.join(DUNE_MBP)).unwrap();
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

#[test]
fn a_write_that_the_kindle_does_not_hold_is_an_error() {
    let root = tempfile::tempdir().unwrap();
    let device = kindle(root.path());
    let (position, read_at) = (mbp_position(&device), 1_790_000_000);
    let check = |position: u32, read_at: u32| {
        device.check_position(DUNE_MBP, DUNE, super::Place { position, read_at })
    };
    check(position, read_at).unwrap();
    assert!(check(position + 1, read_at).is_err());
    assert!(check(position, read_at + 1).is_err());

    let shelf = [favourites()];
    assert!(device.check_collections(&shelf, &[]).is_err());
    device.check_collections(&[], &shelf).unwrap();
    let backups = root.path().join("backups");
    let now = Timestamp(1_795_000_000_000);
    // The file cannot hold both, so the check after the write puts the old state back.
    assert!(
        device
            .write_sync(&[], &shelf, &shelf, &backups, now)
            .is_err()
    );
    assert!(!device.mount.join(FILE).exists());
    device
        .write_collections(&shelf, &[], &backups, now)
        .unwrap();
    device.check_collections(&shelf, &[]).unwrap();
    assert!(device.check_collections(&[], &shelf).is_err());
}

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

#[test]
fn a_change_of_the_last_read_date_alone_goes_to_the_kindle() {
    let root = tempfile::tempdir().unwrap();
    let device = kindle(root.path());
    let backups = root.path().join("backups");
    let write = |read_at: i64| {
        let change = ProgressChange {
            last_read: Some(Timestamp(read_at)),
            ..progress(80)
        };
        let now = Timestamp(1_795_000_200_000);
        device
            .write_sync(&[change], &[], &[], &backups, now)
            .unwrap()
    };
    let last_read = || device.list_books()[0].last_read;
    write(1_795_000_000_000);
    let place = device.book_state(DUNE).last_read;
    assert_eq!(write(1_795_000_100_500).progress, 1);
    assert_eq!(last_read(), Some(Timestamp(1_795_000_100_000)));
    assert_eq!(device.book_state(DUNE).last_read, place);
    assert_eq!(write(1_795_000_100_700).progress, 0);
}

#[test]
fn a_removal_takes_the_book_out_of_the_collection_of_each_language() {
    let root = tempfile::tempdir().unwrap();
    let device = kindle(root.path());
    let dune = path_item(DUNE);
    fs::write(
        device.mount.join(FILE),
        format!(
            r##"{{"Favourites@de-DE":{{"items":[],"lastAccess":1}},
                "Favourites@en-US":{{"items":["{dune}","#B00EMMA^EBOK"],"lastAccess":2}},
                "Favourites@fr-FR":{{"items":["{dune}"],"lastAccess":3}}}}"##
        ),
    )
    .unwrap();
    device
        .write_collections(
            &[],
            &[favourites()],
            &root.path().join("backups"),
            Timestamp(1_795_000_000_000),
        )
        .unwrap();
    let json: serde_json::Value =
        serde_json::from_slice(&fs::read(device.mount.join(FILE)).unwrap()).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "Favourites@de-DE": {"items": [], "lastAccess": 1},
            "Favourites@en-US": {"items": ["#B00EMMA^EBOK"], "lastAccess": 2},
            "Favourites@fr-FR": {"items": [], "lastAccess": 3},
        })
    );
}

#[test]
fn a_book_with_two_copies_of_one_asin_goes_to_a_collection() {
    let root = tempfile::tempdir().unwrap();
    let device = kindle(root.path());
    let mut mobi = fs::read(device.mount.join(DUNE)).unwrap();
    let record = |kind: u32, data: &[u8]| {
        let length = data.len() as u32 + 8;
        [&kind.to_be_bytes(), &length.to_be_bytes(), data].concat()
    };
    for (old, new) in [
        (record(503, b"Dune"), record(113, b"u1-0")),
        (
            record(100, b"Frank Herbert"),
            record(501, b"EBOK\0\0\0\0\0\0\0\0\0"),
        ),
    ] {
        let at = mobi.windows(old.len()).position(|b| b == old).unwrap();
        mobi[at..at + new.len()].copy_from_slice(&new);
    }
    fs::write(device.mount.join(DUNE), &mobi).unwrap();
    fs::write(device.mount.join("documents/Dune.mobi"), &mobi).unwrap();
    device
        .write_collections(
            &[favourites()],
            &[],
            &root.path().join("backups"),
            Timestamp(1_795_000_000_000),
        )
        .unwrap();
    let json = fs::read_to_string(device.mount.join(FILE)).unwrap();
    assert!(json.contains(r##"["#u1-0^EBOK"]"##), "{json}");
    assert!(device.read_collections().unwrap().contains(&favourites()));
}
