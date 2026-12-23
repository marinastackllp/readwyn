//! The check of a file of a Kindle that this Mac copied, at the write-back. If the file went
//! away, a write of it gives `client-device-changed`, and a removal of it is no conflict.
//! Another entry than a regular file at its path (a folder) gives `client-device-changed`, and
//! a link gives `client-device-link`. A file that does not read gives the error of the
//! e-reader. A file that the copy did not have is no change. A refused write-back leaves no
//! backup.

use super::*;

/// A copy of a Kindle at `base`, with the hash of each file of `recorded`.
fn copy_at(base: &Path, recorded: &[(&str, &[u8])]) -> DeviceCopy {
    let mount = base.join("Volumes").join("Kindle");
    let root = base.join("copies").join("x").join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(&root).unwrap();
    DeviceCopy {
        mount,
        root,
        hashes: recorded
            .iter()
            .map(|(path, bytes)| ((*path).to_owned(), sha256_hex(bytes)))
            .collect(),
        server: None,
        backups: base.join("app").join("kobo-backups"),
        backup: None,
        kindle: true,
        empty: Default::default(),
        card: None,
        on_card: false,
        name_limit: ryn_device::files::MAX_NAME_BYTES,
        left: LeftOut::default(),
        listing: false,
    }
}

const SIDECAR: &str = "documents/Book.sdr/Book.mbp";

#[test]
fn a_copied_sidecar_that_went_away_refuses_the_write_back() {
    let base = tempfile::tempdir().unwrap();
    fs::create_dir_all(base.path().join("app")).unwrap();
    // This Mac copied the sidecar; the other copy removed it from the Kindle since.
    let mut copy = copy_at(base.path(), &[(SIDECAR, b"positions")]);
    let changes = vec![(SIDECAR.to_owned(), Some(b"new positions".to_vec()))];
    let result = copy.check_and_back_up_kindle(&changes);
    assert_eq!(
        result,
        Err(ApiError::invalid(text!("client-device-changed"))),
        "a sidecar that went away was not seen"
    );
    assert!(copy.backup().is_none());
}

#[test]
fn a_copied_sidecar_that_became_a_folder_refuses_the_write_back() {
    let base = tempfile::tempdir().unwrap();
    fs::create_dir_all(base.path().join("app")).unwrap();
    let mut copy = copy_at(base.path(), &[(SIDECAR, b"positions")]);
    fs::create_dir_all(copy.mount.join(SIDECAR)).unwrap();
    let changes = vec![(SIDECAR.to_owned(), Some(b"new positions".to_vec()))];
    assert_eq!(
        copy.check_and_back_up_kindle(&changes),
        Err(ApiError::invalid(text!("client-device-changed")))
    );
}

#[test]
fn a_new_sidecar_that_the_copy_did_not_have_is_no_change_of_the_kindle() {
    let base = tempfile::tempdir().unwrap();
    fs::create_dir_all(base.path().join("app")).unwrap();
    // The Kindle had no sidecar when this Mac copied it, and has none now: the write-back
    // makes it.
    let mut copy = copy_at(base.path(), &[]);
    let changes = vec![(SIDECAR.to_owned(), Some(b"new positions".to_vec()))];
    assert_eq!(copy.check_and_back_up_kindle(&changes), Ok(()));
    assert!(copy.backup().is_none());
}

#[test]
fn a_removal_of_a_copied_sidecar_that_is_gone_already_is_no_conflict() {
    let base = tempfile::tempdir().unwrap();
    fs::create_dir_all(base.path().join("app")).unwrap();
    // Both copies remove the sidecar: the other copy removed it first, and the removal of
    // this copy has nothing left to do.
    let mut copy = copy_at(base.path(), &[(SIDECAR, b"positions")]);
    let changes: Vec<(String, Option<Vec<u8>>)> = vec![(SIDECAR.to_owned(), None)];
    assert_eq!(copy.check_and_back_up_kindle(&changes), Ok(()));
    assert!(copy.backup().is_none());
}

/// A copied sidecar that does not read stops the write-back with the error of the e-reader,
/// not with "the device changed", and nothing is backed up.
#[cfg(unix)]
#[test]
fn a_copied_sidecar_that_does_not_read_stops_the_write_back() {
    use std::os::unix::fs::PermissionsExt as _;
    // Root reads a file of mode 000.
    // SAFETY: `geteuid` only reads the ID of the user.
    if unsafe { libc::geteuid() } == 0 {
        ryn_test_rules::skip("the test runs as the superuser, who reads a file of mode 000");
        return;
    }
    let base = tempfile::tempdir().unwrap();
    fs::create_dir_all(base.path().join("app")).unwrap();
    let mut copy = copy_at(base.path(), &[(SIDECAR, b"positions")]);
    let file = copy.mount.join(SIDECAR);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, b"positions").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    let changes = vec![(SIDECAR.to_owned(), Some(b"new positions".to_vec()))];
    let result = copy.check_and_back_up_kindle(&changes);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    let error = result.unwrap_err();
    assert_ne!(error, ApiError::invalid(text!("client-device-changed")));
    assert!(copy.backup().is_none());
    assert_eq!(fs::read(&file).unwrap(), b"positions");
}

#[cfg(unix)]
#[test]
fn a_link_at_the_path_of_a_copied_sidecar_names_the_link() {
    let base = tempfile::tempdir().unwrap();
    fs::create_dir_all(base.path().join("app")).unwrap();
    let mut copy = copy_at(base.path(), &[(SIDECAR, b"positions")]);
    let link = copy.mount.join(SIDECAR);
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(base.path().join("elsewhere"), &link).unwrap();
    let changes: Vec<(String, Option<Vec<u8>>)> = vec![(SIDECAR.to_owned(), None)];
    assert_eq!(
        copy.check_and_back_up_kindle(&changes),
        Err(ApiError::invalid(text!("client-device-link")))
    );
}

#[test]
fn a_refusal_after_an_earlier_file_leaves_no_backup() {
    let base = tempfile::tempdir().unwrap();
    fs::create_dir_all(base.path().join("app")).unwrap();
    const FIRST: &str = "documents/A.sdr/A.mbp";
    let mut copy = copy_at(base.path(), &[(FIRST, b"a"), (SIDECAR, b"positions")]);
    // The first file is as this Mac copied it; the second went away.
    let first = copy.mount.join(FIRST);
    fs::create_dir_all(first.parent().unwrap()).unwrap();
    fs::write(&first, b"a").unwrap();
    let changes = vec![
        (FIRST.to_owned(), Some(b"new a".to_vec())),
        (SIDECAR.to_owned(), Some(b"new positions".to_vec())),
    ];
    assert_eq!(
        copy.check_and_back_up_kindle(&changes),
        Err(ApiError::invalid(text!("client-device-changed")))
    );
    assert!(copy.backup().is_none());
    assert!(
        !copy.backups.exists(),
        "a refused write-back left a backup folder"
    );
}

#[test]
fn the_removal_of_a_sidecar_with_a_long_name_backs_it_up() {
    let base = tempfile::tempdir().unwrap();
    fs::create_dir_all(base.path().join("app")).unwrap();
    // 250 bytes: the file system allows 255.
    let sidecar = format!("documents/{}.mbp", "a".repeat(246));
    let mut copy = copy_at(base.path(), &[(&sidecar, b"positions")]);
    fs::write(copy.mount.join(&sidecar), b"positions").unwrap();
    let changes: Vec<(String, Option<PathBuf>)> = vec![(sidecar.clone(), None)];
    assert_eq!(copy.check_and_back_up_kindle(&changes), Ok(()));
    let backup = copy.backup().unwrap();
    assert_eq!(fs::read(backup.join(&sidecar)).unwrap(), b"positions");
    place_files(&copy.mount, changes).unwrap();
    assert!(!copy.mount.join(&sidecar).exists());
}
