use std::time::Duration;

use super::*;

/// With fewer books, a copy that reads the folder for each book can stay within the budget.
const BOOKS: usize = 1_000;

#[test]
fn fix_the_copy_of_many_books_reads_each_folder_once() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    let books = mount.join("Books");
    fs::create_dir_all(&books).unwrap();
    let mut stored = Vec::new();
    let mut asked = Vec::new();
    for i in 0..BOOKS {
        let name = format!("Cafe\u{301} {i:05}.kepub.epub");
        fs::write(books.join(&name), b"x").unwrap();
        stored.push(format!("Books/{name}"));
        asked.push(format!("Books/Caf\u{e9} {i:05}.kepub.epub"));
    }
    let folder = base.path().join("copies");
    let backups = base.path().join("backups");
    let limit = ryn_device::files::MAX_NAME_BYTES;
    let copied = ryn_test_rules::cpu::within(
        Duration::from_secs(2),
        "the copy of books whose files are named in NFD",
        move || {
            let mut copy = DeviceCopy::empty(&mount, &folder, &backups, false, limit).unwrap();
            copy.copy_books(&asked).unwrap();
            copy.hashes.keys().cloned().collect::<Vec<String>>()
        },
    );
    assert_eq!(copied, stored, "each book, by the name on the device");
}
