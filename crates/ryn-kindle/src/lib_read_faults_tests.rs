use super::*;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, kindle_mbp, write_kindle};

fn device() -> (tempfile::TempDir, KindleDevice, KindleBook) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KindleBook::new(
        "documents/Dune - Frank Herbert.mobi",
        BookSpec::new("Dune", "Frank Herbert"),
        0x0000_ABCD,
    );
    let length = book.html().len() as u32;
    book.mbp = Some(kindle_mbp("Dune", book.uid, length / 2, 1_790_000_000, &[]));
    write_kindle(&root.path().join("Kindle"), std::slice::from_ref(&book));
    let device = detect(root.path()).remove(0);
    (root, device, book)
}

#[cfg(unix)]
fn unreadable(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(file, fs::Permissions::from_mode(0o000)).unwrap();
    fs::read(file).is_err()
}

#[cfg(unix)]
fn readable(file: &Path) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(file, fs::Permissions::from_mode(0o644)).unwrap();
}

#[cfg(unix)]
#[test]
fn a_book_that_the_disk_cannot_read_stops_the_list_of_the_books() {
    let (_root, device, book) = device();
    let file = device.mount.join(&book.path);
    let listed = device.list_books_checked().unwrap();
    assert!(listed[0].percent_read.is_some(), "{listed:?}");
    if !unreadable(&file) {
        ryn_test_rules::skip("the test runs as the superuser, who reads a file without permission");
        return;
    }
    let error = device.list_books_checked().unwrap_err();
    assert!(error.fault().is_some(), "{error}");
    assert_eq!(device.list_books().len(), 1);
    readable(&file);
}

#[cfg(unix)]
#[test]
fn a_reading_state_that_the_disk_cannot_read_stops_the_read_of_the_state() {
    let (_root, device, book) = device();
    let mbp = device.mount.join(&book.path).with_extension("mbp");
    assert!(
        device
            .book_state_checked(&book.path)
            .unwrap()
            .last_read
            .is_some()
    );
    if !unreadable(&mbp) {
        ryn_test_rules::skip("the test runs as the superuser, who reads a file without permission");
        return;
    }
    assert!(device.book_state_checked(&book.path).is_err());
    assert!(device.list_books_checked().is_err());
    assert!(device.read_annotations_checked().is_err());
    assert_eq!(device.book_state(&book.path), BookState::default());
    readable(&mbp);
}

#[cfg(unix)]
#[test]
fn a_calibre_list_that_the_disk_cannot_read_stops_the_list_of_the_books() {
    let (_root, device, _book) = device();
    let list = device.mount.join("metadata.calibre");
    fs::write(&list, b"[]").unwrap();
    assert!(device.list_books_checked().is_ok());
    if !unreadable(&list) {
        ryn_test_rules::skip("the test runs as the superuser, who reads a file without permission");
        return;
    }
    assert!(device.calibre_books_checked().is_err());
    assert!(device.list_books_checked().is_err());
    readable(&list);
}
