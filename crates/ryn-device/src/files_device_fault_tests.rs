//! A read or a write that failed on an e-reader names the fault that a probe of the
//! e-reader finds: an e-reader that is still there did not leave (`docs/storage.md`,
//! "Faults of the computer").

use super::*;
use ryn_api::fault::Fault;

/// The files that a sync changes: the database of a Kobo and the collections of a Kindle.
const SYNCED_FILES: [&str; 2] = [".kobo/KoboReader.sqlite", "system/collections.json"];

#[test]
fn an_e_reader_whose_mount_is_gone_left() {
    let dir = tempfile::tempdir().unwrap();
    let mount = dir.path().join("KOBOeReader");
    for fault in [Fault::DiskError, Fault::DeviceGone, Fault::DeviceReadOnly] {
        assert_eq!(
            device_fault(&mount, fault, &SYNCED_FILES),
            Fault::DeviceGone
        );
    }
}

#[test]
fn an_e_reader_that_is_still_there_did_not_leave() {
    let dir = tempfile::tempdir().unwrap();
    let mount = dir.path().join("KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    fs::write(mount.join(".kobo/KoboReader.sqlite"), b"db").unwrap();
    // A read error of the system gives "the e-reader left": the e-reader is there, so a
    // read or a write of one file failed.
    assert_eq!(
        device_fault(&mount, Fault::DeviceGone, &SYNCED_FILES),
        Fault::DiskError
    );
    assert_eq!(
        device_fault(&mount, Fault::DiskError, &SYNCED_FILES),
        Fault::DiskError
    );
    // The probe leaves no file on the e-reader.
    let names: Vec<_> = fs::read_dir(&mount)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from(".kobo")]);
}

#[test]
fn another_fault_stays_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let mount = dir.path().join("KOBOeReader");
    assert_eq!(
        device_fault(&mount, Fault::DiskFull, &SYNCED_FILES),
        Fault::DiskFull
    );
    assert_eq!(
        device_fault(&mount, Fault::LowMemory, &SYNCED_FILES),
        Fault::LowMemory
    );
}

/// A mount without the right to write. Root writes anyway, so the test checks only as
/// another user.
#[cfg(unix)]
#[test]
fn an_e_reader_that_takes_no_new_file_is_read_only() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().unwrap();
    let mount = dir.path().join("KOBOeReader");
    fs::create_dir(&mount).unwrap();
    fs::set_permissions(&mount, fs::Permissions::from_mode(0o555)).unwrap();
    // SAFETY: a call without arguments.
    let root = unsafe { libc::geteuid() } == 0;
    let fault = device_fault(&mount, Fault::DeviceGone, &SYNCED_FILES);
    fs::set_permissions(&mount, fs::Permissions::from_mode(0o755)).unwrap();
    if !root {
        assert_eq!(fault, Fault::DeviceReadOnly);
    }
}

/// The eject of the file manager on Linux: udisks unmounts the e-reader, and its folder
/// stays for a moment as the bare folder of the system, which only root can open. A read of
/// the app in that moment fails: the e-reader left, it is not read-only. Root opens the
/// folder anyway, so the test checks only as another user.
#[cfg(unix)]
#[test]
fn the_folder_of_an_e_reader_that_udisks_just_unmounted_is_an_e_reader_that_left() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().unwrap();
    let mount = dir.path().join("Kindle");
    fs::create_dir(&mount).unwrap();
    fs::set_permissions(&mount, fs::Permissions::from_mode(0o000)).unwrap();
    // SAFETY: a call without arguments.
    let root = unsafe { libc::geteuid() } == 0;
    let faults = [Fault::DeviceReadOnly, Fault::DeviceGone, Fault::DiskError]
        .map(|fault| device_fault(&mount, fault, &SYNCED_FILES));
    fs::set_permissions(&mount, fs::Permissions::from_mode(0o755)).unwrap();
    if !root {
        assert_eq!(faults, [Fault::DeviceGone; 3]);
    }
}

/// A database of the Kobo that takes no change makes the e-reader read-only for the sync.
/// Root writes anyway, so the test checks only as another user.
#[cfg(unix)]
#[test]
fn an_e_reader_whose_database_takes_no_change_is_read_only() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().unwrap();
    let mount = dir.path().join("KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    let database = mount.join(".kobo/KoboReader.sqlite");
    fs::write(&database, b"db").unwrap();
    fs::set_permissions(&database, fs::Permissions::from_mode(0o444)).unwrap();
    // SAFETY: a call without arguments.
    let root = unsafe { libc::geteuid() } == 0;
    let fault = device_fault(&mount, Fault::DeviceReadOnly, &SYNCED_FILES);
    // A disk error of one write does not look at the files: the e-reader did not leave.
    let disk = device_fault(&mount, Fault::DiskError, &SYNCED_FILES);
    fs::set_permissions(&database, fs::Permissions::from_mode(0o644)).unwrap();
    if !root {
        assert_eq!(fault, Fault::DeviceReadOnly);
    }
    assert_eq!(disk, Fault::DiskError);
}

#[test]
fn a_folder_that_takes_a_new_file_has_no_fault() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(probe_folder(dir.path()), None);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    assert_eq!(
        probe_folder(&dir.path().join("gone")),
        Some(Fault::FolderGone)
    );
    let file = dir.path().join("index.db");
    assert_eq!(probe_file(&file), None);
    fs::write(&file, b"x").unwrap();
    assert_eq!(probe_file(&file), None);
}
