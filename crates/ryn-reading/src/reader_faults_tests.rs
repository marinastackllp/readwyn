use super::*;

use ryn_formats::FormatError;
use std::io;

#[test]
fn a_disk_fault_of_a_book_file_is_the_message_of_the_fault() {
    let path = Path::new("/books/outside.epub");
    let denied = FormatError::Io(io::Error::from(io::ErrorKind::PermissionDenied));
    assert_eq!(
        format_error(path, denied).message,
        Fault::NoAccess.message()
    );
    let full = FormatError::Io(io::Error::from(io::ErrorKind::StorageFull));
    assert_eq!(format_error(path, full).message, Fault::DiskFull.message());
}

#[test]
fn a_book_file_in_a_folder_that_is_gone_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let path = dir.path().join("gone/outside.epub");
    let missing = FormatError::Io(io::Error::from(io::ErrorKind::NotFound));
    assert_eq!(
        format_error(&path, missing).message,
        Fault::FolderGone.message()
    );
}

#[test]
fn a_damaged_book_is_no_fault_of_the_disk() {
    let error = format_error(
        Path::new("/books/outside.epub"),
        FormatError::Malformed("no container".to_owned()),
    );
    assert_eq!(error.kind, ryn_api::ErrorKind::Other);
    assert_eq!(error.message, ryn_text::text!("formats-book-does-not-read"));
}

#[test]
fn an_unknown_error_of_a_book_file_shows_no_words_of_the_system() {
    let error = FormatError::Io(io::Error::other("the words of the system"));
    let error = format_error(Path::new("/x/a.epub"), error);
    assert_eq!(error.message, Fault::FileFailed.message());
    assert_eq!(error.kind, ryn_api::ErrorKind::Other);
}
