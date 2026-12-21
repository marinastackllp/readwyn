//! A backup of the Kobo database is a file of the Mac: a fault of its folder is the fault of
//! the Mac, not of the e-reader (`docs/storage.md`, "Faults of the computer").

use super::*;
use ryn_api::fault::Fault;
use ryn_fixtures::kobo::{KoboBook, write_device};

fn device(root: &Path) -> KoboDevice {
    write_device(
        &root.join("KOBOeReader"),
        &[KoboBook::new("Books/A - B.kepub.epub", "B", "A")],
    );
    crate::detect(root).remove(0)
}

#[test]
fn a_backup_in_an_app_folder_that_is_gone_gives_the_fault_of_the_mac() {
    let root = tempfile::tempdir().unwrap();
    let device = device(root.path());
    // The app folder is gone: `kobo-backups` and the folder above it are missing.
    let backups = root.path().join("gone/kobo-backups");
    let error = device
        .backup(&backups, Timestamp(1_790_000_100_000))
        .unwrap_err();
    assert_eq!(error.to_string(), Fault::FolderGone.message());
    assert_eq!(
        error.fault(),
        None,
        "a fault of the Mac is no fault of the e-reader"
    );
    assert!(
        !root.path().join("gone").exists(),
        "the app folder is never made again"
    );
}

#[test]
fn a_copy_into_a_folder_of_the_mac_that_is_gone_gives_the_fault_of_the_mac() {
    let root = tempfile::tempdir().unwrap();
    let from = root.path().join("KoboReader.sqlite");
    fs::write(&from, b"the database").unwrap();
    let error = copy_durably(&from, &root.path().join("gone/KoboReader.sqlite")).unwrap_err();
    assert_eq!(error.to_string(), Fault::FolderGone.message());
    assert_eq!(error.fault(), None);
}

/// A reader whose read fails: it stands for a database that the Kobo does not read.
struct Unread;

impl std::io::Read for Unread {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("the Kobo does not read"))
    }
}

#[test]
fn a_read_error_of_the_kobo_in_a_copy_stays_an_error_of_the_e_reader() {
    let root = tempfile::tempdir().unwrap();
    let from = root.path().join("KoboReader.sqlite");
    let to = root.path().join("backup/KoboReader.sqlite");
    fs::create_dir(root.path().join("backup")).unwrap();
    let error = copy_durably_from(Unread, &from, &to, MAX_BACKUP_FILE).unwrap_err();
    assert!(
        matches!(&error, KoboError::Io { path, .. } if path == &from),
        "{error:?}"
    );
    assert!(!to.exists());
}
