//! The error of a file of this computer in a step of an e-reader ([`mac_error`]): the fault of
//! the computer, never a fault of the e-reader (`docs/storage.md`, "Faults of the computer").

use super::*;
use ryn_api::fault::Fault;

#[test]
fn a_missing_folder_of_the_mac_is_a_folder_that_is_gone_not_an_e_reader_that_left() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app/kobo-backups/2026-12-22T20-00-00Z");
    let error = mac_error(&path)(io::Error::from(io::ErrorKind::NotFound));
    assert_eq!(error.to_string(), Fault::FolderGone.message());
    assert_eq!(
        error.fault(),
        None,
        "a fault of the Mac is no fault of the e-reader"
    );
}

#[test]
fn a_missing_permission_of_the_mac_is_no_read_only_e_reader() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("kobo-backups");
    let error = mac_error(&path)(io::Error::from(io::ErrorKind::PermissionDenied));
    assert_eq!(error.to_string(), Fault::NoAccess.message());
    assert_eq!(error.fault(), None);
}

#[test]
fn an_error_without_a_fault_in_a_folder_that_is_gone_gives_the_folder_that_is_gone() {
    let root = tempfile::tempdir().unwrap();
    // An error that names no fault (the sync of an open file of a folder that went away):
    // the probe of the folder of the file finds the fault.
    let path = root.path().join("gone/.KoboReader.sqlite.1-1.tmp");
    let error = mac_error(&path)(io::Error::other("a failed sync"));
    assert_eq!(error.to_string(), Fault::FolderGone.message());
}

#[test]
fn an_error_without_a_fault_in_a_folder_that_works_keeps_its_words() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("KoboReader.sqlite");
    let error = mac_error(&path)(io::Error::other("a failed sync"));
    assert!(error.to_string().contains("a failed sync"), "{error}");
    assert_eq!(error.fault(), None);
}

#[test]
fn the_fault_of_a_mac_path_is_the_fault_that_mac_error_gives() {
    let root = tempfile::tempdir().unwrap();
    let gone = root
        .path()
        .join("cache/Device copies/1-a/KOBOeReader/Books");
    let eio = io::Error::other("a failed sync");
    assert_eq!(mac_fault(&gone, &eio), Some(Fault::FolderGone));
    assert_eq!(
        mac_fault(&gone, &io::Error::from(io::ErrorKind::NotFound)),
        Some(Fault::FolderGone)
    );
    let there = root.path().join("KoboReader.sqlite");
    assert_eq!(mac_fault(&there, &eio), None);
    // A probe leaves no file.
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
}

/// A disk error that the system names (EIO) stays a disk error, also where the disk lost the
/// folder of the path: the probe of the folder is for an error that names no cause.
#[cfg(unix)]
#[test]
fn a_disk_error_that_the_system_names_stays_a_disk_error() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app/kobo-backups/journal");
    // EIO is 5 on Linux and on macOS.
    let error = mac_error(&path)(io::Error::from_raw_os_error(5));
    assert_eq!(error.to_string(), Fault::DiskError.message());
}
