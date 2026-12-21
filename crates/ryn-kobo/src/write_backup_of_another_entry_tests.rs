//! The copy of a backup meets another entry than a regular file (a folder, a link, a pipe)
//! that took the place of a file of the Kobo after its check: the copy does not follow it
//! or wait for it, and the error is the message of the check (`docs/security.md`).

use super::*;

#[test]
fn sec_a_folder_in_the_place_of_a_file_gives_the_message_of_the_check() {
    let base = tempfile::tempdir().unwrap();
    let from = base.path().join("KoboReader.sqlite");
    fs::create_dir_all(&from).unwrap();
    let to = base.path().join("backup.sqlite");
    let error = copy_durably(&from, &to).unwrap_err();
    assert_eq!(
        error.to_string(),
        check_backup_file(&from).unwrap_err().to_string()
    );
    assert!(matches!(error, KoboError::Invalid(_)));
    assert!(!to.exists());
}

/// A file that grew over the limit after its check: the copy reads at most the limit, gives
/// the message of a file that is too large, and leaves no backup.
#[test]
fn a_file_that_grew_after_its_check_is_too_large_and_leaves_no_backup() {
    let base = tempfile::tempdir().unwrap();
    let from = base.path().join("KoboReader.sqlite");
    let to = base.path().join("backup.sqlite");
    let error = copy_durably_from(&b"12345"[..], &from, &to, 4).unwrap_err();
    assert_eq!(error.to_string(), too_large(&from, 4).to_string());
    assert!(!to.exists());
    // A file within the limit is copied whole.
    copy_durably_from(&b"1234"[..], &from, &to, 4).unwrap();
    assert_eq!(fs::read(&to).unwrap(), b"1234");
}

/// A copy of a backup that fails after the first file (a `-wal` file that grew past the
/// limit, or that went away) removes the backup folder: no backup without its `-wal` file
/// stays.
#[test]
fn a_backup_that_fails_after_its_first_file_leaves_no_folder() {
    let base = tempfile::tempdir().unwrap();
    let database = base.path().join("KoboReader.sqlite");
    fs::write(&database, b"the database").unwrap();
    let folder = base.path().join("backups/2026-11-26");
    fs::create_dir_all(&folder).unwrap();
    let files = vec![
        (database.clone(), folder.join("KoboReader.sqlite")),
        (
            base.path().join("KoboReader.sqlite-wal"),
            folder.join("KoboReader.sqlite-wal"),
        ),
    ];
    assert!(copy_backup(&folder, &files).is_err());
    assert!(!folder.exists(), "a backup without its -wal file stayed");
}

/// A backup that fails while its files go into its staging folder removes only that folder:
/// the backup of the same second before it stays whole, and no folder of a time name holds
/// a part of a backup.
#[test]
fn a_failed_backup_removes_only_its_staging_folder() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("kobo-backups");
    let at = Timestamp(1_795_000_000_000);
    let first = ryn_device::backups::new_staging_folder(&root).unwrap();
    fs::write(first.join("KoboReader.sqlite"), b"the first backup").unwrap();
    let first = ryn_device::backups::publish_backup(&root, &first, at, "").unwrap();
    let second = ryn_device::backups::new_staging_folder(&root).unwrap();
    let files = vec![(
        base.path().join("missing.sqlite"),
        second.join("KoboReader.sqlite"),
    )];
    assert!(copy_backup(&second, &files).is_err());
    assert!(!second.exists());
    let names: Vec<_> = fs::read_dir(&root).unwrap().flatten().collect();
    assert_eq!(names.len(), 1, "{names:?}");
    assert_eq!(
        fs::read(first.join("KoboReader.sqlite")).unwrap(),
        b"the first backup"
    );
}

/// A link in the place of the file: the copy does not follow it.
#[cfg(unix)]
#[test]
fn sec_a_link_in_the_place_of_a_file_gives_the_message_of_the_check() {
    let base = tempfile::tempdir().unwrap();
    let target = base.path().join("a file of the Mac");
    fs::write(&target, b"private").unwrap();
    let from = base.path().join("KoboReader.sqlite");
    std::os::unix::fs::symlink(&target, &from).unwrap();
    let to = base.path().join("backup.sqlite");
    let error = copy_durably(&from, &to).unwrap_err();
    assert_eq!(
        error.to_string(),
        check_backup_file(&from).unwrap_err().to_string()
    );
    assert!(!to.exists());
}

/// A named pipe in the place of the file: the copy does not wait for a writer.
#[cfg(unix)]
#[test]
fn sec_a_pipe_in_the_place_of_a_file_gives_the_message_of_the_check() {
    let base = tempfile::tempdir().unwrap();
    let from = base.path().join("KoboReader.sqlite");
    let name = std::ffi::CString::new(from.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: `name` is a path that ends with a zero byte.
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    let to = base.path().join("backup.sqlite");
    let error = copy_durably(&from, &to).unwrap_err();
    assert_eq!(
        error.to_string(),
        check_backup_file(&from).unwrap_err().to_string()
    );
    assert!(!to.exists());
}
