use std::time::Duration;

use unicode_normalization::UnicodeNormalization;

use super::*;

/// APFS finds a name in NFD at its joined path, so the test runs on Linux.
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
