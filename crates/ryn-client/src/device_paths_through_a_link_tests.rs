//! No part of a path on the e-reader is a symbolic link: the copy, the check, and the
//! write-back never read, write, or remove a file of this Mac through a link on the
//! e-reader (`docs/security.md`).

use super::*;

/// A folder of this Mac outside the e-reader, with the file `name` in it.
#[cfg(unix)]
fn outside_with(base: &Path, name: &str) -> PathBuf {
    let outside = base.join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join(name), b"a file of this Mac").unwrap();
    outside
}

#[cfg(unix)]
#[test]
fn sec_a_write_back_never_writes_through_a_link_on_the_device() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = super::device_write_back_bounds_its_downloads_tests::kobo_copy(base.path());
    let outside = base.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, copy.mount.join("Books")).unwrap();
    let (wired, _asked) = super::device_write_back_bounds_its_downloads_tests::wired_naming(vec![
        "Books/New.epub".to_owned(),
    ]);
    // A folder on the e-reader is a link: the write-back refuses before it writes.
    assert_eq!(
        copy.write_back(&wired),
        Err(ApiError::invalid(text!("client-device-link")))
    );
    assert!(
        !outside.join("New.epub").exists(),
        "the write-back wrote through a link on the device"
    );
}

/// A Kindle copy with an empty mount under `base`, and the hash of each file of `recorded`.
#[cfg(unix)]
fn kindle_copy(base: &Path, recorded: &[(&str, &[u8])]) -> DeviceCopy {
    let mount = base.join("Volumes").join("Kindle");
    let root = base.join("copies").join("x").join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(base.join("app")).unwrap();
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

#[cfg(unix)]
const SIDECAR: &str = "documents/Book.sdr/Book.mbp";

#[cfg(unix)]
#[test]
fn sec_the_copy_never_follows_a_link_on_the_device() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kindle_copy(base.path(), &[]);
    let outside = outside_with(base.path(), "Book.mbp");
    // A link in the path, and a link as the file.
    std::os::unix::fs::symlink(&outside, copy.mount.join("documents/Book.sdr")).unwrap();
    std::os::unix::fs::symlink(
        outside.join("Book.mbp"),
        copy.mount.join("documents/Other.mbp"),
    )
    .unwrap();
    copy.copy_file(SIDECAR).unwrap();
    copy.copy_file("documents/Other.mbp").unwrap();
    // The walk of the copy of a Kindle enters no folder that is a link.
    copy.copy_kindle().unwrap();
    assert!(
        copy.hashes.is_empty(),
        "the copy read a file of this Mac through a link: {:?}",
        copy.hashes.keys().collect::<Vec<_>>()
    );
    assert!(!copy.root.join(SIDECAR).exists());
    assert!(!copy.root.join("documents/Other.mbp").exists());
}

#[cfg(unix)]
#[test]
fn sec_the_kindle_check_names_the_link_of_a_copied_file() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kindle_copy(base.path(), &[(SIDECAR, b"a file of this Mac")]);
    let outside = outside_with(base.path(), "Book.mbp");
    std::os::unix::fs::symlink(&outside, copy.mount.join("documents/Book.sdr")).unwrap();
    let changes = vec![(SIDECAR.to_owned(), Some(b"new positions".to_vec()))];
    assert_eq!(
        copy.check_and_back_up_kindle(&changes),
        Err(ApiError::invalid(text!("client-device-link")))
    );
    assert!(copy.backup().is_none());
}

#[cfg(unix)]
#[test]
fn sec_the_kindle_check_names_a_link_and_backs_up_nothing_behind_it() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kindle_copy(base.path(), &[]);
    let outside = outside_with(base.path(), "Book.mbp");
    std::os::unix::fs::symlink(&outside, copy.mount.join("documents/Book.sdr")).unwrap();
    let changes = vec![(SIDECAR.to_owned(), Some(b"new positions".to_vec()))];
    assert_eq!(
        copy.check_and_back_up_kindle(&changes),
        Err(ApiError::invalid(text!("client-device-link")))
    );
    assert!(
        copy.backup().is_none(),
        "the check backed up a file of this Mac"
    );
}

#[cfg(unix)]
#[test]
fn sec_a_kobo_database_behind_a_link_is_never_written() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = super::device_write_back_bounds_its_downloads_tests::kobo_copy(base.path());
    let outside = outside_with(base.path(), "KoboReader.sqlite");
    std::os::unix::fs::symlink(&outside, copy.mount.join(".kobo")).unwrap();
    let (wired, _asked) = super::device_write_back_bounds_its_downloads_tests::wired_naming(vec![
        DATABASE.to_owned(),
    ]);
    assert_eq!(
        copy.write_back(&wired),
        Err(ApiError::invalid(text!("client-device-link")))
    );
    assert_eq!(
        fs::read(outside.join("KoboReader.sqlite")).unwrap(),
        b"a file of this Mac"
    );
    assert!(copy.backup().is_none());
}

/// A Kobo mount under `base` with a version file.
#[cfg(unix)]
fn kobo_mount(base: &Path) -> PathBuf {
    let mount = base.join("media/KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    fs::write(mount.join(".kobo/version"), b"N000,4.38").unwrap();
    mount
}

#[cfg(unix)]
#[test]
fn sec_the_copy_of_a_kobo_lists_no_name_through_a_link() {
    let base = tempfile::tempdir().unwrap();
    let mount = kobo_mount(base.path());
    let outside = outside_with(base.path(), "id_ed25519");
    // The dictionaries are a link to a folder of this Mac, and a book is a link.
    std::os::unix::fs::symlink(&outside, mount.join(".kobo/dict")).unwrap();
    fs::create_dir_all(mount.join("Books")).unwrap();
    std::os::unix::fs::symlink(outside.join("id_ed25519"), mount.join("Books/Linked.epub"))
        .unwrap();
    let copies = base.path().join("cache/Device copies");
    let copy = DeviceCopy::make(&mount, &copies, &base.path().join("kobo-backups")).unwrap();
    assert!(!copy.root().join(".kobo/dict/id_ed25519").exists());
    assert!(!copy.root().join("Books/Linked.epub").exists());
}

#[cfg(unix)]
#[test]
fn sec_a_named_pipe_as_a_book_does_not_stop_the_copy() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kindle_copy(base.path(), &[]);
    let pipe = copy.mount.join("documents/Book.mobi");
    let name = std::ffi::CString::new(pipe.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: `name` is a path that ends with a zero byte.
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    // A plain open of a named pipe waits for a writer: the copy must not.
    let (done, wait) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = copy.copy_head("documents/Book.mobi");
        let _ = done.send((result, copy.hashes.is_empty()));
    });
    let (result, no_hash) = wait
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("the copy waited for a writer of a named pipe");
    assert_eq!(result, Ok(()));
    assert!(no_hash, "a named pipe got the hash of a book");
}

#[cfg(unix)]
#[test]
fn sec_a_sign_of_the_firmware_through_a_link_is_no_sign() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kindle_copy(base.path(), &[]);
    let outside = outside_with(base.path(), "x");
    fs::create_dir_all(copy.mount.join("system")).unwrap();
    std::os::unix::fs::symlink(&outside, copy.mount.join("system/thumbnails")).unwrap();
    copy.copy_kindle().unwrap();
    assert!(!copy.root.join("system/thumbnails").exists());
}

/// A link that was there when this Mac copied the e-reader: each write-back names the link,
/// and none says that the e-reader changed.
#[cfg(unix)]
#[test]
fn sec_a_link_of_the_copy_time_names_the_link_at_each_write_back() {
    let base = tempfile::tempdir().unwrap();
    let mount = kobo_mount(base.path());
    let outside = base.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, mount.join("Books")).unwrap();
    let copies = base.path().join("cache/Device copies");
    let mut copy = DeviceCopy::make(&mount, &copies, &base.path().join("kobo-backups")).unwrap();
    copy.server = Some(PathBuf::from("/server/uploads/KOBOeReader"));
    for _ in 0..2 {
        let (wired, _asked) =
            super::device_write_back_bounds_its_downloads_tests::wired_naming(vec![
                "Books/New.epub".to_owned(),
            ]);
        assert_eq!(
            copy.write_back(&wired),
            Err(ApiError::invalid(text!("client-device-link")))
        );
    }
    assert!(!outside.join("New.epub").exists());
}

/// The changes name only a journal file of the Kobo database, and the database itself is a
/// link: the write-back names the link.
#[cfg(unix)]
#[test]
fn sec_a_kobo_database_that_is_a_link_names_the_link() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = super::device_write_back_bounds_its_downloads_tests::kobo_copy(base.path());
    let outside = outside_with(base.path(), "KoboReader.sqlite");
    fs::create_dir_all(copy.mount.join(".kobo")).unwrap();
    std::os::unix::fs::symlink(outside.join("KoboReader.sqlite"), copy.mount.join(DATABASE))
        .unwrap();
    let (wired, _asked) =
        super::device_write_back_bounds_its_downloads_tests::wired_naming(vec![format!(
            "{DATABASE}-wal"
        )]);
    assert_eq!(
        copy.write_back(&wired),
        Err(ApiError::invalid(text!("client-device-link")))
    );
    assert_eq!(
        fs::read(outside.join("KoboReader.sqlite")).unwrap(),
        b"a file of this Mac"
    );
}

/// A link that took the place of a file after the check: the error of its read names the
/// link, not the error of the open. A file that is still a file keeps the error of the
/// e-reader.
#[cfg(unix)]
#[test]
fn sec_a_read_error_of_a_link_that_came_after_the_check_names_the_link() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("mount");
    fs::create_dir_all(&mount).unwrap();
    let outside = outside_with(base.path(), "Book.mbp");
    let link = mount.join("Book.mbp");
    std::os::unix::fs::symlink(outside.join("Book.mbp"), &link).unwrap();
    let loop_error = || std::io::Error::from_raw_os_error(libc::ELOOP);
    assert_eq!(
        device_read_error(&mount, &link, loop_error()),
        ApiError::invalid(text!("client-device-link"))
    );
    let file = mount.join("Other.mbp");
    fs::write(&file, b"a").unwrap();
    assert_ne!(
        device_read_error(&mount, &file, loop_error()),
        ApiError::invalid(text!("client-device-link"))
    );
}

/// A folder that took the place of a file after the check is a change of the e-reader.
#[test]
fn a_read_error_of_a_folder_that_came_after_the_check_is_a_change() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("mount");
    let folder = mount.join("Book.mbp");
    fs::create_dir_all(&folder).unwrap();
    let error = std::io::Error::new(std::io::ErrorKind::InvalidInput, "not a regular file");
    assert_eq!(
        device_read_error(&mount, &folder, error),
        ApiError::invalid(text!("client-device-changed"))
    );
}
