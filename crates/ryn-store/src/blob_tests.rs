use super::*;

#[test]
fn blob_is_named_by_content_hash() {
    let dir = tempfile::tempdir().unwrap();
    let store = BlobStore::new(dir.path().join("blobs"));
    let blob = store.put_bytes(b"hello", "EPUB").unwrap();
    assert_eq!(
        blob.hash,
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
    );
    assert_eq!(blob.extension, "epub");
    assert_eq!(fs::read(store.path(&blob)).unwrap(), b"hello");
    assert_eq!(blob.file_name().parse::<BlobRef>().unwrap(), blob);
}

#[test]
fn existing_blob_is_never_rewritten() {
    let dir = tempfile::tempdir().unwrap();
    let store = BlobStore::new(dir.path());
    let blob = store.put_bytes(b"same", "jpg").unwrap();
    let path = store.path(&blob);
    let before = fs::metadata(&path).unwrap().modified().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    let again = store.put_bytes(b"same", "jpg").unwrap();
    assert_eq!(again, blob);
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), before);
    // No temporary file stays behind.
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

/// A blob folder that is a symbolic link can point at the blob folder of another
/// library. The store deletes nothing through it.
#[cfg(unix)]
#[test]
fn no_blob_is_deleted_through_a_linked_blob_folder() {
    let dir = tempfile::tempdir().unwrap();
    // The blob store makes only its own folder, never the library folder above it.
    fs::create_dir(dir.path().join("other")).unwrap();
    let other = BlobStore::new(dir.path().join("other/blobs"));
    let blob = other
        .put_bytes(b"a book of another library", "epub")
        .unwrap();
    std::os::unix::fs::symlink(dir.path().join("other/blobs"), dir.path().join("blobs")).unwrap();
    let linked = BlobStore::new(dir.path().join("blobs"));
    assert!(matches!(
        linked.check_not_linked(),
        Err(StoreError::Invalid(_))
    ));
    assert!(matches!(linked.delete(&blob), Err(StoreError::Invalid(_))));
    assert!(other.contains(&blob));
    assert!(other.check_not_linked().is_ok());
    assert!(
        BlobStore::new(dir.path().join("absent"))
            .check_not_linked()
            .is_ok()
    );
}
