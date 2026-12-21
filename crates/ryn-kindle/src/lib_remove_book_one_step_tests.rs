//! A removal of a book from a Kindle is one step (`docs/devices/kindle.md`, "A sync that stops"):
//! the book goes first, then the files beside it, with a journal on the Mac.

use super::*;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, kindle_mbp, write_kindle};

const BOOK: &str = "documents/Book 1 - Author 1.mobi";

/// A classic Kindle with one opened book (an `.mbp` file and a `.sdr` folder beside it)
/// and another book, and the backup folder `<root>/app/kobo-backups` of an app folder.
fn device() -> (tempfile::TempDir, KindleDevice, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KindleBook::new(BOOK, BookSpec::new("Book 1", "Author 1"), 1);
    book.mbp = Some(kindle_mbp("Book1", 1, 0, 1_799_000_000, &[]));
    let other = KindleBook::new(
        "documents/Book 2 - Author 2.mobi",
        BookSpec::new("Book 2", "Author 2"),
        2,
    );
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[book, other]);
    std::fs::create_dir_all(mount.join("documents/Book 1 - Author 1.sdr")).unwrap();
    std::fs::write(mount.join("documents/Book 1 - Author 1.sdr/x.mbs"), b"x").unwrap();
    std::fs::create_dir_all(root.path().join("app")).unwrap();
    let backups = root.path().join("app/kobo-backups");
    let device = KindleDevice::at(&mount).unwrap();
    (root, device, backups)
}

fn journals(backups: &Path) -> usize {
    std::fs::read_dir(backups).map_or(0, |entries| {
        entries
            .flatten()
            .filter(|e| e.path().join(ryn_device::journal::JOURNAL).is_file())
            .count()
    })
}

#[test]
fn a_removal_with_a_journal_removes_the_book_and_the_files_beside_it() {
    let (_root, device, backups) = device();
    assert!(device.remove_book_noted(BOOK, Some(&backups)).unwrap());
    let documents = device.mount.join("documents");
    assert!(!documents.join("Book 1 - Author 1.mobi").exists());
    assert!(!documents.join("Book 1 - Author 1.mbp").exists());
    assert!(!documents.join("Book 1 - Author 1.sdr").exists());
    assert!(documents.join("Book 2 - Author 2.mobi").is_file());
    assert_eq!(journals(&backups), 0);
    assert!(!device.remove_book_noted(BOOK, Some(&backups)).unwrap());
}

/// A removal that stopped after the book went: the next start (`journal::recover`)
/// removes the `.mbp` file and the `.sdr` folder, so the Kindle is as after the removal.
#[test]
fn a_removal_that_stopped_after_the_book_finishes_at_the_next_start() {
    let (_root, device, backups) = device();
    let removal = device.removal_of(BOOK).unwrap();
    assert_eq!(
        removal.beside,
        [
            "documents/Book 1 - Author 1.mbp".to_owned(),
            "documents/Book 1 - Author 1.sdr".to_owned()
        ]
    );
    ryn_device::journal::begin_removal(&device.mount, &backups, &removal).unwrap();
    std::fs::remove_file(device.mount.join(BOOK)).unwrap();
    ryn_device::journal::recover(&backups, &device.mount).unwrap();
    let documents = device.mount.join("documents");
    assert!(!documents.join("Book 1 - Author 1.mbp").exists());
    assert!(!documents.join("Book 1 - Author 1.sdr").exists());
    assert!(documents.join("Book 2 - Author 2.mobi").is_file());
    assert_eq!(journals(&backups), 0);
}

#[test]
fn the_folders_of_a_book_in_a_folder_go_up_to_documents() {
    let (_root, device, _) = device();
    let removal = device.removal_of("documents/A/B/Book.mobi").unwrap();
    assert_eq!(
        removal.folders,
        ["documents/A/B".to_owned(), "documents/A".to_owned()]
    );
    assert!(
        device
            .removal_of("other/Book.mobi")
            .unwrap()
            .folders
            .is_empty()
    );
}
