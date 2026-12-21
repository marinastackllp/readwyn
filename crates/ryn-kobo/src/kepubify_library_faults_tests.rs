//! A book of the library that the conversion cannot read gives the message of its fault
//! of the computer, not the raw text of the system (`docs/storage.md`, "Faults of the
//! computer").

use super::*;
use ryn_api::fault::Fault;

#[test]
fn a_book_whose_folder_is_gone_gives_the_message_of_a_folder_that_is_gone() {
    let root = tempfile::tempdir().unwrap();
    let error = convert(&root.path().join("Libraries/Gone/blobs/ab.epub")).unwrap_err();
    assert_eq!(error, Fault::FolderGone.message());
}

#[test]
fn a_book_that_is_gone_gives_the_message_of_a_file_that_is_gone() {
    let root = tempfile::tempdir().unwrap();
    let error = convert(&root.path().join("ab.epub")).unwrap_err();
    assert_eq!(error, Fault::FileGone.message());
}
