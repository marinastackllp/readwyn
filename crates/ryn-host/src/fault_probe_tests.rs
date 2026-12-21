use super::*;
use std::fs;

#[test]
fn a_folder_that_takes_a_file_has_no_fault() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(probe_folder(dir.path()), None);
    // The probe leaves nothing.
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn a_folder_that_is_gone_is_the_fault() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        probe_folder(&dir.path().join("gone")),
        Some(Fault::FolderGone)
    );
    let error = refine(Fault::DiskError.error(), &[&dir.path().join("gone")]);
    assert_eq!(error.message, Fault::FolderGone.message());
}

#[test]
fn a_clear_error_stays() {
    let dir = tempfile::tempdir().unwrap();
    let error = refine(Fault::DiskFull.error(), &[&dir.path().join("gone")]);
    assert_eq!(error.message, Fault::DiskFull.message());
}

#[test]
fn an_e_reader_that_left_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let error = refine_device(Fault::DiskError.error(), &dir.path().join("KOBOeReader"));
    assert_eq!(error.message, Fault::DeviceGone.message());
}

#[test]
fn an_e_reader_that_is_still_there_did_not_leave() {
    let dir = tempfile::tempdir().unwrap();
    let error = refine_device(Fault::DeviceGone.error(), dir.path());
    assert_eq!(error.message, Fault::DiskError.message());
}

/// A folder without the right to write. Root writes anyway, so the test checks only as
/// another user.
#[cfg(unix)]
#[test]
fn a_read_only_e_reader_says_so() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().unwrap();
    let mount = dir.path().join("KOBOeReader");
    fs::create_dir(&mount).unwrap();
    fs::set_permissions(&mount, fs::Permissions::from_mode(0o555)).unwrap();
    // SAFETY: a call without arguments.
    let root = unsafe { libc::geteuid() } == 0;
    let error = refine_device(Fault::DeviceGone.error(), &mount);
    fs::set_permissions(&mount, fs::Permissions::from_mode(0o755)).unwrap();
    if !root {
        assert_eq!(error.message, Fault::DeviceReadOnly.message());
    }
}

#[test]
fn a_file_that_opens_or_is_not_there_has_no_fault() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("index.db");
    assert_eq!(probe_file(&file), None);
    fs::write(&file, b"x").unwrap();
    assert_eq!(probe_file(&file), None);
    // A clear folder fault comes first; the file is not probed then.
    let error = refine_with_files(
        Fault::DiskError.error(),
        &[&dir.path().join("gone")],
        &[&file],
    );
    assert_eq!(error.message, Fault::FolderGone.message());
}

/// A file without the right to write. Root writes anyway, so the test checks only as
/// another user.
#[cfg(unix)]
#[test]
fn a_file_without_the_right_to_write_is_the_fault() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("index.db");
    fs::write(&file, b"x").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o444)).unwrap();
    // SAFETY: a call without arguments.
    let root = unsafe { libc::geteuid() } == 0;
    let error = refine_with_files(Fault::DiskError.error(), &[dir.path()], &[&file]);
    if !root {
        assert_eq!(error.message, Fault::NoAccess.message());
    }
}
