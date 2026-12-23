//! A put of a file whose blob is damaged stores the good bytes. A disk fault, or a synced
//! folder that brought a part of the file, leaves other bytes at the name of a blob
//! (`docs/security.md`, "Local storage").

use super::*;

const BOOK: &[u8] = b"a whole book";

/// Puts [`BOOK`], damages its blob with `damage`, puts it again, and checks the blob.
fn put_again_after(damage: impl FnOnce(&Path)) {
    let dir = tempfile::tempdir().unwrap();
    let store = BlobStore::new(dir.path().join("blobs"));
    let blob = store.put_bytes(BOOK, "epub").unwrap();
    let path = store.path(&blob);
    damage(&path);
    let source = dir.path().join("book.epub");
    fs::write(&source, BOOK).unwrap();
    assert_eq!(store.put_file(&source, "epub").unwrap(), blob);
    assert!(!is_not_regular(&path));
    assert_eq!(
        String::from_utf8_lossy(&fs::read(&path).unwrap()),
        String::from_utf8_lossy(BOOK)
    );
    // No temporary file stays behind.
    assert_eq!(fs::read_dir(store.root()).unwrap().count(), 1);
}

#[test]
fn a_put_replaces_a_blob_that_lost_its_end() {
    put_again_after(|path| fs::write(path, &BOOK[..4]).unwrap());
}

#[test]
fn a_put_replaces_a_blob_of_the_same_length_with_other_bytes() {
    put_again_after(|path| fs::write(path, b"a wh\0\0\0\0book").unwrap());
}

/// The link goes, and the file that it named keeps its bytes.
#[cfg(unix)]
#[test]
fn a_put_replaces_a_link_at_the_name_of_a_blob_and_not_its_target() {
    let dir = tempfile::tempdir().unwrap();
    let other = dir.path().join("other.txt");
    fs::write(&other, b"another file").unwrap();
    put_again_after(|path| {
        fs::remove_file(path).unwrap();
        std::os::unix::fs::symlink(&other, path).unwrap();
    });
    assert_eq!(fs::read(&other).unwrap(), b"another file");
}

/// A put never says that it stored the bytes if it did not.
#[test]
fn a_put_fails_if_a_folder_is_at_the_name_of_a_blob() {
    let dir = tempfile::tempdir().unwrap();
    let store = BlobStore::new(dir.path());
    let blob = store.put_bytes(BOOK, "epub").unwrap();
    let path = store.path(&blob);
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(store.put_bytes(BOOK, "epub").is_err());
    assert!(path.is_dir());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}
