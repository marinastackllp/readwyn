use ryn_api::fs_retry::test_holds::hold;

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
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn no_blob_is_deleted_through_a_linked_blob_folder() {
    let dir = tempfile::tempdir().unwrap();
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

#[test]
fn a_delete_waits_for_another_program_that_holds_the_blob() {
    let dir = tempfile::tempdir().unwrap();
    let store = BlobStore::new(dir.path());
    let blob = store.put_bytes(b"a removed book", "epub").unwrap();
    let hold = hold(&store.path(&blob), 2);
    assert!(store.delete(&blob).unwrap());
    assert!(hold.has_ended());
    assert!(!store.contains(&blob));
}

#[test]
fn a_put_leaves_no_temporary_file_that_another_program_holds() {
    let dir = tempfile::tempdir().unwrap();
    let temp = tempfile_in(dir.path()).unwrap();
    let hold = hold(&temp.path, 2);
    temp.discard();
    assert!(hold.has_ended());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[cfg(windows)]
#[test]
fn a_delete_waits_for_a_program_that_shares_the_blob_only_for_a_read() {
    use std::os::windows::fs::OpenOptionsExt as _;
    const FILE_SHARE_READ: u32 = 1;
    let dir = tempfile::tempdir().unwrap();
    let store = BlobStore::new(dir.path());
    let blob = store.put_bytes(b"a removed book", "epub").unwrap();
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(store.path(&blob))
        .unwrap();
    let release = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(200));
        drop(held);
    });
    assert!(store.delete(&blob).unwrap());
    release.join().unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn a_folder_that_its_file_system_cannot_sync_counts_as_synced() {
    let folder = Path::new("/proc/self");
    let error = File::open(folder).unwrap().sync_all().unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    sync_dir(folder).unwrap();
}

#[cfg(unix)]
#[test]
fn a_folder_that_does_not_open_does_not_count_as_synced() {
    let dir = tempfile::tempdir().unwrap();
    let gone = dir.path().join("blobs");
    let StoreError::Io { path, source } = sync_dir(&gone).unwrap_err() else {
        panic!("the error names no path");
    };
    assert_eq!(path, gone);
    assert_eq!(source.kind(), io::ErrorKind::NotFound);
}
