// Tests of `crates/ryn-kindle/src/lib.rs` (`docs/security.md`, "A connected Kobo or
// Kindle"): the list of the books and the read of their highlights find the file of each
// book through one read of each folder.

use std::time::Duration;

use unicode_normalization::UnicodeNormalization;

use super::*;

/// 20,000 empty `.sdr` folders and 1,000 books whose names are in NFD, as a Mac writes
/// them. The file system of Linux keeps the bytes of a name, so no book is at the joined
/// path of its NFC key, and a read of `documents/` for each book reads 2 x 10^7 names in
/// each step. APFS finds such a name at its joined path, so the test runs on Linux.
#[test]
fn fix_the_books_of_names_in_nfd_are_found_by_one_read_of_their_folder() {
    let root = tempfile::tempdir().unwrap();
    let documents = root.path().join(DOCUMENTS);
    for i in 0..20_000 {
        fs::create_dir_all(documents.join(format!("Folder {i}.sdr"))).unwrap();
    }
    for i in 1..=1_000 {
        let name: String = format!("Café {i}.txt").nfd().collect();
        fs::write(documents.join(name), b"A short text book.\n").unwrap();
    }
    let device = KindleDevice {
        mount: root.path().to_owned(),
        name: "Kindle".to_owned(),
        generation: Generation::Classic,
    };
    let (books, annotations, found) = ryn_test_rules::cpu::within(
        Duration::from_secs(15),
        "the list of 1,000 books beside 20,000 folders",
        move || {
            let books = device.list_books();
            let annotations = device.read_annotations();
            let file = books.first().and_then(|b| device.book_file(b));
            (books.len(), annotations.len(), file.is_some())
        },
    );
    assert_eq!((books, annotations, found), (1_000, 0, true));
}
