//! The backup of a guarded write when a stopped write left its `-journal` file beside the
//! device database: the database file holds pages that were not committed, so the backup
//! holds the `-journal` file too, and a restore gives the committed state
//! (`docs/devices/kobo.md`, "The restore of a backup").

use super::*;
use crate::stops::{Fault, plan};
use crate::test_state::{kobo_files, kobo_state};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};

const VOLUME: &str = "file:///mnt/onboard/Books/A - B.kepub.epub";

/// A Kobo with one committed highlight, whose database a stopped write left without it.
fn device_after_a_stopped_write() -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.highlights = vec![KoboHighlight::new("kobo-1", "ch1.xhtml", "Text.", None)];
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = crate::detect(root.path()).remove(0);
    ryn_fixtures::sqlite::write_hot_journal(&device.database(), "DELETE FROM Bookmark;");
    (root, device)
}

fn rating() -> DeviceWrite {
    DeviceWrite {
        books: vec![BookChange {
            content_id: VOLUME.into(),
            rating: Some(4),
            ..BookChange::default()
        }],
        ..DeviceWrite::default()
    }
}

#[test]
fn a_failed_check_after_the_commit_puts_back_the_committed_state() {
    let (root, device) = device_after_a_stopped_write();
    let before = kobo_state(&device);
    plan(&[(Step::CheckAfterCommit, Fault::Fail)]);
    let result = device.write_annotations(&rating(), &root.path().join("backups"), Timestamp(0));
    plan(&[]);
    assert!(
        matches!(result, Err(KoboError::AfterCommit(_))),
        "{result:?}"
    );
    assert_eq!(kobo_state(&device), before);
    let names: Vec<String> = kobo_files(&device).into_keys().collect();
    assert_eq!(names, ["KoboReader.sqlite", "version"]);
}

/// SQLite deletes the file that a super-journal record names after a rollback: the restore
/// refuses such a backup.
#[test]
fn a_backup_whose_journal_names_a_super_journal_is_refused() {
    let (root, device) = device_after_a_stopped_write();
    let backups = root.path().join("backups");
    let report = device
        .write_annotations(&rating(), &backups, Timestamp(0))
        .unwrap();
    let victim = root.path().join("a file of the user");
    fs::write(&victim, b"text").unwrap();
    let journal = report.backup.with_file_name("KoboReader.sqlite-journal");
    ryn_fixtures::sqlite::name_super_journal(&journal, &victim);
    let after = kobo_state(&device);
    let error = device
        .restore_backup(report.backup.parent().unwrap(), &backups, Timestamp(1))
        .unwrap_err();
    assert_eq!(error.to_string(), text!("kobo-damaged-backup"));
    assert!(victim.exists(), "the restore deleted the named file");
    assert_eq!(kobo_state(&device), after);
}
