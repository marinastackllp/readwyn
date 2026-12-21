// A fault of the disk while the reader reads a book file gives the message of the fault,
// not the words of the system and not "the file is damaged" (`docs/storage.md`, "Faults of
// the computer").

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
}
