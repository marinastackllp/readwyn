use super::*;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, kindle_mbp, write_kindle};

const BOOK: &str = "documents/Book 1 - Author 1.mobi";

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

#[test]
fn a_replacement_that_stopped_after_the_new_book_finishes_at_the_next_start() {
    let (_root, device, backups) = device();
    let old = device
        .state_of_another_book(BOOK, 77, &mut FileFinder::new())
        .unwrap()
        .expect("a book with another unique ID");
    let documents = device.mount.join("documents");
    let new = b"the new book";
    ryn_device::journal::begin_replacement(&device.mount, &backups, &old, new).unwrap();
    ryn_device::journal::recover(&backups, &device.mount).unwrap();
    assert!(documents.join("Book 1 - Author 1.mbp").is_file());
    assert!(documents.join("Book 1 - Author 1.sdr/x.mbs").is_file());
    assert_eq!(journals(&backups), 0);

    ryn_device::journal::begin_replacement(&device.mount, &backups, &old, new).unwrap();
    std::fs::write(device.mount.join(BOOK), new).unwrap();
    ryn_device::journal::recover(&backups, &device.mount).unwrap();
    assert!(!documents.join("Book 1 - Author 1.mbp").exists());
    assert!(!documents.join("Book 1 - Author 1.sdr").exists());
    assert_eq!(std::fs::read(device.mount.join(BOOK)).unwrap(), new);
    assert!(documents.join("Book 2 - Author 2.mobi").is_file());
    assert_eq!(journals(&backups), 0);
}

#[test]
fn a_replacement_that_cannot_write_the_new_book_keeps_the_files_of_the_old_one() {
    let (_root, device, backups) = device();
    let mut finder = FileFinder::new();
    let old = device.state_of_another_book(BOOK, 77, &mut finder);
    let old = old.unwrap().expect("a book with another unique ID");
    let failed: Result<bool, KindleError> =
        ryn_device::journal::replace_book(&device.mount, Some(&backups), &old, b"new", || {
            Err(KindleError::Invalid("no space".to_owned()))
        });
    assert!(failed.is_err());
    ryn_device::journal::recover(&backups, &device.mount).unwrap();
    let documents = device.mount.join("documents");
    assert!(documents.join("Book 1 - Author 1.mbp").is_file());
    assert!(documents.join("Book 1 - Author 1.sdr/x.mbs").is_file());

    assert!(
        device
            .replace_book(b"new", &old, Some(&backups), &mut finder)
            .unwrap()
    );
    assert!(!documents.join("Book 1 - Author 1.mbp").exists());
    assert!(!documents.join("Book 1 - Author 1.sdr").exists());
    assert_eq!(journals(&backups), 0);
}

#[test]
fn a_book_with_the_unique_id_of_the_send_is_not_of_another_program() {
    let (_root, device, _) = device();
    let mut finder = FileFinder::new();
    let same = device.state_of_another_book(BOOK, 1, &mut finder).unwrap();
    assert_eq!(same, None);
}
