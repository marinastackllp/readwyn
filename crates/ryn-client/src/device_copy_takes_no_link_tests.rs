use super::*;

fn mount_in(base: &Path, volume: &str) -> (PathBuf, PathBuf, PathBuf) {
    let mount = base.join("Volumes").join(volume);
    fs::create_dir_all(&mount).unwrap();
    (mount, base.join("copies"), base.join("backups"))
}

#[cfg(unix)]
#[test]
fn sec_a_wal_link_refuses_the_copy_as_the_local_sync_does() {
    let base = tempfile::tempdir().unwrap();
    let (mount, copies, backups) = mount_in(base.path(), "KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    fs::write(mount.join(DATABASE), b"a database").unwrap();
    let target = base.path().join("outside-wal");
    let wal = mount.join(".kobo/KoboReader.sqlite-wal");
    std::os::unix::fs::symlink(&target, &wal).unwrap();
    let error = DeviceCopy::make(&mount, &copies, &backups)
        .err()
        .expect("the copy refuses the device");
    assert_eq!(
        error.message,
        text!("kobo-not-a-file-open", path = wal.display().to_string())
    );
    assert!(fs::symlink_metadata(&target).is_err());
}

#[cfg(unix)]
#[test]
fn sec_a_hard_linked_shm_refuses_the_copy_before_the_database_opens() {
    let base = tempfile::tempdir().unwrap();
    let (mount, copies, backups) = mount_in(base.path(), "KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    fs::create_dir_all(mount.join("Books")).unwrap();
    fs::write(mount.join(DATABASE), b"a database").unwrap();
    let book = mount.join("Books/Zoo Book.epub");
    fs::write(&book, b"the bytes of a book").unwrap();
    let shm = mount.join(".kobo/KoboReader.sqlite-shm");
    fs::hard_link(&book, &shm).unwrap();
    let error = DeviceCopy::make(&mount, &copies, &backups)
        .err()
        .expect("the copy refuses the device");
    assert_eq!(
        error.message,
        text!("kobo-linked-file-open", path = shm.display().to_string())
    );
    assert_eq!(fs::read(&book).unwrap(), b"the bytes of a book");
}

#[cfg(unix)]
#[test]
fn sec_a_kobo_folder_link_refuses_the_copy() {
    let base = tempfile::tempdir().unwrap();
    let (mount, copies, backups) = mount_in(base.path(), "KOBOeReader");
    let elsewhere = base.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::write(elsewhere.join("KoboReader.sqlite"), b"a database").unwrap();
    std::os::unix::fs::symlink(&elsewhere, mount.join(".kobo")).unwrap();
    let error = DeviceCopy::make(&mount, &copies, &backups)
        .err()
        .expect("the copy refuses the device");
    assert_eq!(
        error.message,
        text!(
            "kobo-not-a-folder-open",
            path = mount.join(".kobo").display().to_string()
        )
    );
}

#[cfg(unix)]
#[test]
fn sec_the_copy_takes_no_small_file_through_a_link() {
    let base = tempfile::tempdir().unwrap();
    let (mount, copies, backups) = mount_in(base.path(), "KOBOeReader");
    let outside = base.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    for name in ["metadata.calibre", "version", "device-id"] {
        fs::write(outside.join(name), b"behind the link").unwrap();
    }
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    fs::create_dir_all(mount.join(".readwyn")).unwrap();
    std::os::unix::fs::symlink(
        outside.join("metadata.calibre"),
        mount.join("metadata.calibre"),
    )
    .unwrap();
    std::os::unix::fs::symlink(outside.join("version"), mount.join(".kobo/version")).unwrap();
    std::os::unix::fs::symlink(outside.join("device-id"), mount.join(".readwyn/device-id"))
        .unwrap();
    let copy = DeviceCopy::make(&mount, &copies, &backups).unwrap();
    for relative in ["metadata.calibre", ".kobo/version", ".readwyn/device-id"] {
        assert!(
            fs::symlink_metadata(copy.root().join(relative)).is_err(),
            "{relative}"
        );
        assert!(!copy.hashes.contains_key(relative), "{relative}");
    }
}

#[cfg(unix)]
#[test]
fn sec_the_copy_takes_no_file_of_a_linked_own_folder() {
    let base = tempfile::tempdir().unwrap();
    let (mount, copies, backups) = mount_in(base.path(), "KOBOeReader");
    let outside = base.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("device-id"), b"behind the link").unwrap();
    std::os::unix::fs::symlink(&outside, mount.join(".readwyn")).unwrap();
    let copy = DeviceCopy::make(&mount, &copies, &backups).unwrap();
    assert!(fs::symlink_metadata(copy.root().join(".readwyn/device-id")).is_err());
    assert!(copy.hashes.is_empty());
}

#[cfg(unix)]
#[test]
fn sec_the_copy_takes_no_book_through_a_folder_link() {
    let base = tempfile::tempdir().unwrap();
    let (mount, copies, backups) = mount_in(base.path(), "KOBOeReader");
    let outside = base.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("Linked.epub"), b"linked secret context").unwrap();
    fs::create_dir_all(mount.join("Books")).unwrap();
    std::os::unix::fs::symlink(&outside, mount.join("Books/elsewhere")).unwrap();
    let mut copy = DeviceCopy::make(&mount, &copies, &backups).unwrap();
    copy.copy_file("Books/elsewhere/Linked.epub").unwrap();
    assert!(fs::symlink_metadata(copy.root().join("Books/elsewhere")).is_err());
    assert!(!copy.hashes.contains_key("Books/elsewhere/Linked.epub"));
}

#[cfg(unix)]
#[test]
fn sec_the_copy_takes_no_book_file_that_is_a_link() {
    let base = tempfile::tempdir().unwrap();
    let (mount, copies, backups) = mount_in(base.path(), "KOBOeReader");
    let outside = base.path().join("secret.epub");
    fs::write(&outside, b"linked secret context").unwrap();
    fs::create_dir_all(mount.join("Books")).unwrap();
    std::os::unix::fs::symlink(&outside, mount.join("Books/Linked.epub")).unwrap();
    let mut copy = DeviceCopy::make(&mount, &copies, &backups).unwrap();
    copy.copy_file("Books/Linked.epub").unwrap();
    assert!(fs::symlink_metadata(copy.root().join("Books/Linked.epub")).is_err());
    assert!(copy.hashes.is_empty());
}

#[test]
fn sec_the_copy_leaves_out_a_path_out_of_the_device() {
    let base = tempfile::tempdir().unwrap();
    let (mount, copies, backups) = mount_in(base.path(), "KOBOeReader");
    fs::write(base.path().join("secret.txt"), b"a file of the Mac").unwrap();
    // The folder must be there, so that the path reaches the file of the Mac.
    fs::create_dir_all(mount.join("Books")).unwrap();
    let mut copy = DeviceCopy::make(&mount, &copies, &backups).unwrap();
    let relative = "Books/../../../secret.txt";
    copy.copy_file(relative).unwrap();
    copy.copy_head(relative).unwrap();
    assert!(copy.hashes.is_empty());
    let beside = copy.root().join(relative);
    assert!(
        fs::symlink_metadata(&beside).is_err(),
        "{}",
        beside.display()
    );
}

#[cfg(unix)]
#[test]
fn sec_the_kindle_copy_takes_no_file_through_a_link() {
    use std::os::unix::fs::symlink;
    let base = tempfile::tempdir().unwrap();
    let (mount, copies, backups) = mount_in(base.path(), "Kindle");
    let outside = base.path().join("outside");
    fs::create_dir_all(outside.join("books")).unwrap();
    fs::create_dir_all(outside.join("Book.sdr")).unwrap();
    fs::write(outside.join("version.txt"), b"behind the link").unwrap();
    fs::write(outside.join("Book.mbp"), b"behind the link").unwrap();
    fs::write(outside.join("Book.mobi"), b"behind the link").unwrap();
    fs::write(outside.join("books/Other.mbp"), b"behind the link").unwrap();
    fs::write(outside.join("Book.sdr/Book.pds"), b"behind the link").unwrap();
    fs::write(outside.join("wal"), b"behind the link").unwrap();
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    fs::write(mount.join("system/vocabulary/vocab.db"), b"a database").unwrap();
    symlink(
        outside.join("wal"),
        mount.join("system/vocabulary/vocab.db-wal"),
    )
    .unwrap();
    symlink(
        outside.join("version.txt"),
        mount.join("system/version.txt"),
    )
    .unwrap();
    symlink(outside.join("Book.mbp"), mount.join("documents/Book.mbp")).unwrap();
    symlink(outside.join("Book.mobi"), mount.join("documents/Book.mobi")).unwrap();
    symlink(outside.join("books"), mount.join("documents/books")).unwrap();
    symlink(outside.join("Book.sdr"), mount.join("documents/Book.sdr")).unwrap();
    let copy = DeviceCopy::make(&mount, &copies, &backups).unwrap();
    assert!(copy.kindle);
    for relative in [
        "system/version.txt",
        "system/vocabulary/vocab.db",
        "system/vocabulary/vocab.db-wal",
        "documents/Book.mbp",
        "documents/Book.mobi",
        "documents/books",
        "documents/Book.sdr",
    ] {
        assert!(
            fs::symlink_metadata(copy.root().join(relative)).is_err(),
            "{relative}"
        );
    }
    assert!(copy.hashes.is_empty(), "{:?}", copy.hashes);
}

#[test]
fn the_kindle_copy_takes_the_regular_files() {
    let base = tempfile::tempdir().unwrap();
    let (mount, copies, backups) = mount_in(base.path(), "Kindle");
    fs::create_dir_all(mount.join("documents/Book.sdr")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), b"Kindle 5.16").unwrap();
    fs::write(mount.join("documents/Book.mbp"), b"a sidecar").unwrap();
    fs::write(mount.join("documents/Book.sdr/Book.pds"), b"a state").unwrap();
    fs::write(mount.join("documents/Book.mobi"), b"not a palm book").unwrap();
    let copy = DeviceCopy::make(&mount, &copies, &backups).unwrap();
    assert!(copy.kindle);
    for relative in [
        "system/version.txt",
        "documents/Book.mbp",
        "documents/Book.sdr/Book.pds",
        "documents/Book.mobi",
    ] {
        assert!(copy.hashes.contains_key(relative), "{relative}");
        assert!(copy.root().join(relative).is_file(), "{relative}");
    }
}

#[cfg(unix)]
#[test]
fn sec_the_write_back_refuses_a_path_through_a_link_of_the_device() {
    use super::device_write_back_bounds_its_downloads_tests::{kobo_copy, wired_naming};
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let outside = base.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, copy.mount.join("Books")).unwrap();
    let (wired, _asked) = wired_naming(vec!["Books/New.epub".to_owned()]);
    let error = copy
        .write_back(&wired)
        .expect_err("the write-back refuses the path");
    assert_eq!(error.message, text!("client-device-link"));
    assert!(fs::symlink_metadata(outside.join("New.epub")).is_err());
    assert!(fs::read_dir(&outside).unwrap().next().is_none());
}

#[cfg(unix)]
#[test]
fn sec_the_write_back_leaves_out_a_file_that_is_a_link() {
    use super::device_write_back_bounds_its_downloads_tests::{kobo_copy, wired_naming};
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let outside = base.path().join("device-id");
    fs::write(&outside, b"behind the link").unwrap();
    fs::create_dir_all(copy.mount.join(".readwyn")).unwrap();
    let link = copy.mount.join(".readwyn/device-id");
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    let (wired, _asked) = wired_naming(vec![".readwyn/device-id".to_owned()]);
    copy.write_back(&wired).unwrap();
    assert_eq!(fs::read(&outside).unwrap(), b"behind the link");
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}
