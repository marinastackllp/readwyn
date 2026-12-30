use std::path::PathBuf;

use ryn_api::BookId;

use super::*;

#[test]
fn a_full_disk_is_the_one_of_the_computer_that_has_the_library() {
    let full = Fault::DiskFull.error();
    assert_eq!(fault_of(&full, false), Some(LibraryFault::DiskFull));
    assert_eq!(fault_of(&full, true), Some(LibraryFault::LibraryDiskFull));
    // The other computer can have another language.
    for mark in [ErrorMark::AlmostOutOfSpace, ErrorMark::DiskFull] {
        let marked = ApiError::new(ErrorKind::Io, "Voll").marked(mark);
        assert_eq!(fault_of(&marked, true), Some(LibraryFault::LibraryDiskFull));
    }
}

#[test]
fn a_library_on_a_disk_that_left_is_out_of_reach_and_not_gone() {
    let gone = Fault::FolderGone.error();
    assert_eq!(fault_of(&gone, false), Some(LibraryFault::OutOfReach));
}

#[test]
fn only_a_report_without_the_book_is_a_refusal() {
    let file = PathBuf::from("book.epub");
    let added = AddReport {
        added: vec![BookId(1)],
        ..AddReport::default()
    };
    let held = AddReport {
        duplicates: vec![(file.clone(), BookId(1))],
        ..AddReport::default()
    };
    let failed = AddReport {
        failed: vec![(file, ApiError::other("why"))],
        ..AddReport::default()
    };
    assert_eq!(refusal(&added), None);
    assert_eq!(refusal(&held), None);
    assert_eq!(refusal(&failed).unwrap().message, "why");
    assert!(refusal(&AddReport::default()).is_some());
}
