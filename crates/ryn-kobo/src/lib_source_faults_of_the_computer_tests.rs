use super::*;
use ryn_api::fault::Fault;
#[cfg(unix)]
use ryn_fixtures::kobo::{KoboBook, write_device};

#[test]
fn a_comparison_with_a_file_of_the_computer_that_is_gone_is_no_fault_of_the_e_reader() {
    let root = tempfile::tempdir().unwrap();
    let on_device = root.path().join("on-device.epub");
    fs::write(&on_device, b"book").unwrap();
    let error = same_content(&root.path().join("gone.epub"), &on_device).unwrap_err();
    assert_eq!(error.fault(), None, "{error}");
    assert_eq!(error.to_string(), Fault::FileGone.message());
}

// Only Unix opens a folder as a file, and then refuses the read.
#[cfg(unix)]
#[test]
fn a_book_of_the_computer_that_does_not_read_during_the_copy_is_no_fault_of_the_e_reader() {
    let root = tempfile::tempdir().unwrap();
    let book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = crate::detect(root.path()).remove(0);
    let unread = root.path().join("a-folder.epub");
    fs::create_dir(&unread).unwrap();
    let error = device.copy_book(&unread, "Books/New.epub").unwrap_err();
    assert!(matches!(error, KoboError::Invalid(_)), "{error:?}");
    assert_eq!(error.to_string(), Fault::FileFailed.message());
    assert!(!device.mount.join("Books/New.epub").exists());
}
