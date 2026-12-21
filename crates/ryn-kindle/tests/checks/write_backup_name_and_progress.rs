use std::fs;

use ryn_api::Timestamp;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, kindle_mbp, write_kindle};
use ryn_kindle::KindleDevice;
use ryn_kindle::write::ProgressChange;

const DUNE: &str = "documents/Dune - Frank Herbert.mobi";

/// Dune, opened on the Kindle at the middle of its text, without annotations.
fn dune() -> KindleBook {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![
        vec!["The first paragraph.".into()],
        vec!["Fear is the mind-killer.".into()],
    ];
    let mut book = KindleBook::new(DUNE, spec, 0x0000_ABCD);
    let length = book.html().len() as u32;
    book.mbp = Some(kindle_mbp("Dune", book.uid, length / 2, 1_790_000_000, &[]));
    book
}

#[test]
fn mut_the_backup_folder_is_named_by_the_time_of_the_write() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[dune()]);
    let device = KindleDevice::at(&mount).unwrap();
    let backups = root.path().join("backups");
    let before = fs::read(mount.join("documents/Dune - Frank Herbert.mbp")).unwrap();
    let report = device
        .write_progress(
            &[ProgressChange {
                path: DUNE.into(),
                percent: 80,
                last_read: None,
            }],
            &backups,
            // 2026-11-18 11:06:40 UTC.
            Timestamp(1_795_000_000_000),
        )
        .unwrap();
    assert_eq!(report.progress, 1);
    assert_eq!(report.backup, backups.join("2026-11-18T11-06-40Z-kindle"));
    assert_eq!(
        fs::read(report.backup.join("documents/Dune - Frank Herbert.mbp")).unwrap(),
        before
    );
}

/// A book whose header gives a text length of 0 has no unit for a position: its
/// progress does not go to the Kindle, also if the Kindle keeps an `.mbp` file for it.
#[test]
fn mut_a_book_without_text_length_takes_no_progress() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    let mut book = KindleBook::new(
        "documents/Empty - Nobody.mobi",
        BookSpec::new("Empty", "Nobody"),
        5,
    );
    book.mbp = Some(kindle_mbp("Empty", book.uid, 0, 1_790_000_000, &[]));
    write_kindle(&mount, std::slice::from_ref(&book));
    let file = mount.join(&book.path);
    let mut bytes = fs::read(&file).unwrap();
    let record0 = u32::from_be_bytes(bytes[78..82].try_into().unwrap()) as usize;
    bytes[record0 + 4..record0 + 8].copy_from_slice(&0u32.to_be_bytes());
    fs::write(&file, &bytes).unwrap();
    let header = ryn_kindle::header::read_header(&file).expect("a MOBI header");
    assert_eq!(header.text_length, 0);
    // The `.mbp` file itself is of the form that Readwyn writes.
    let mbp_data = fs::read(mount.join("documents/Empty - Nobody.mbp")).unwrap();
    assert!(ryn_kindle::mbp::set_last_read(&mbp_data, 0, 0).is_ok());
    let device = KindleDevice::at(&mount).unwrap();
    let reason = device.progress_target(&book.path).unwrap_err();
    assert!(reason.contains("keeps no position"), "{reason}");
}

/// Two writes in the same second have their own backup folders: the second takes the next
/// second, and the backup of the first stays as it was.
#[test]
fn two_writes_in_one_second_have_their_own_backup_folders() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[dune()]);
    let device = KindleDevice::at(&mount).unwrap();
    let backups = root.path().join("backups");
    let before = fs::read(mount.join("documents/Dune - Frank Herbert.mbp")).unwrap();
    let at = Timestamp(1_795_000_000_000);
    let first = device
        .write_progress(
            &[ProgressChange {
                path: DUNE.into(),
                percent: 80,
                last_read: None,
            }],
            &backups,
            at,
        )
        .unwrap();
    let second = device
        .write_progress(
            &[ProgressChange {
                path: DUNE.into(),
                percent: 90,
                last_read: None,
            }],
            &backups,
            at,
        )
        .unwrap();
    assert_eq!(first.backup, backups.join("2026-11-18T11-06-40Z-kindle"));
    assert_eq!(second.backup, backups.join("2026-11-18T11-06-41Z-kindle"));
    assert_eq!(
        fs::read(first.backup.join("documents/Dune - Frank Herbert.mbp")).unwrap(),
        before
    );
}

/// A sync that changes no file of the Kindle (each book holds its position already) makes
/// no backup, and its report says so.
#[test]
fn a_sync_without_a_change_makes_no_backup() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[dune()]);
    let device = KindleDevice::at(&mount).unwrap();
    let backups = root.path().join("backups");
    let at = Timestamp(1_795_000_000_000);
    let change = [ProgressChange {
        path: DUNE.into(),
        percent: 80,
        last_read: None,
    }];
    let first = device.write_sync(&change, &[], &[], &backups, at).unwrap();
    assert_eq!(first.made_backup(), Some(first.backup.as_path()));
    let again = device.write_sync(&change, &[], &[], &backups, at).unwrap();
    assert_eq!(again.progress, 0);
    assert_eq!(again.made_backup(), None);
    // On the disk: only the backup of the first sync.
    let folders: Vec<_> = fs::read_dir(&backups).unwrap().flatten().collect();
    assert_eq!(folders.len(), 1, "{folders:?}");
}

/// The backups of each Kindle stay apart: the writes of one Kindle keep the newest
/// `KEEP_BACKUPS` backups of that Kindle, and never push out the backup of another Kindle
/// (`docs/storage.md`, "kobo-backups/").
#[test]
fn the_writes_of_one_kindle_keep_the_backups_of_another() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("backups");
    let kindle = |name: &str, id: &str| {
        let mount = root.path().join(name);
        write_kindle(&mount, &[dune()]);
        let device = KindleDevice::at(&mount).unwrap();
        device.write_device_id(id).unwrap();
        device
    };
    let first = kindle("Kindle", "1a2b3c4d-0000-4000-8000-000000000001");
    let second = kindle("Kindle2", "5e6f7a8b-0000-4000-8000-000000000002");
    let at = 1_795_000_000_000;
    let progress = |percent: u8| {
        [ProgressChange {
            path: DUNE.into(),
            percent,
            last_read: None,
        }]
    };
    let kept = second
        .write_progress(&progress(80), &backups, Timestamp(at))
        .unwrap()
        .backup;
    assert!(kept.is_dir());
    let writes = ryn_device::backups::KEEP_BACKUPS as i64 + 2;
    for step in 1..=writes {
        let report = first
            .write_progress(
                &progress(step as u8),
                &backups,
                Timestamp(at + step * 60_000),
            )
            .unwrap();
        assert!(report.backup.is_dir());
    }
    assert!(kept.is_dir(), "the backup of the other Kindle went");
    let names: Vec<String> = fs::read_dir(&backups)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names.len(),
        ryn_device::backups::KEEP_BACKUPS + 1,
        "{names:?}"
    );
    assert_eq!(
        kept.file_name().unwrap().to_string_lossy(),
        "2026-11-18T11-06-40Z-kindle.5e6f7a8b"
    );
}
