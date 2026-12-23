use super::*;
use ryn_fixtures::kobo::{KoboBook, KoboLayout, KoboStoreBook, add_store_books, write_device_at};

fn device(books: &[KoboStoreBook], version: u32) -> (tempfile::TempDir, KoboDevice) {
    let dir = tempfile::tempdir().unwrap();
    let sideloaded = [KoboBook::new("Books/Dune.epub", "Dune", "Frank Herbert")];
    let mount = dir.path().join("KOBOeReader");
    write_device_at(&mount, &sideloaded, &KoboLayout::new(version));
    add_store_books(&mount, books);
    let device = crate::detect(dir.path()).remove(0);
    (dir, device)
}

fn book(id: &str, file: bool) -> KoboStoreBook {
    KoboStoreBook::new(id, id, "An Author", file.then(|| b"PK".to_vec()))
}

#[test]
fn a_store_book_tells_where_its_file_is() {
    let mut books = vec![
        book("a", true),
        book("b", true),
        book("c", false),
        book("d", false),
    ];
    books[1].key = true;
    books[3].downloaded = true;
    for version in [126, 176, 222] {
        let (_dir, device) = device(&books, version);
        let found = device.store_books().unwrap();
        let files: Vec<_> = found.iter().map(|b| (b.path.as_str(), b.file)).collect();
        assert_eq!(
            files,
            [
                (".kobo/kepub/a", StoreFile::Here),
                (".kobo/kepub/b", StoreFile::Protected),
                (".kobo/kepub/c", StoreFile::Cloud),
                (".kobo/kepub/d", StoreFile::Gone),
            ],
            "database version {version}"
        );
        assert_eq!(found[0].attribution.as_deref(), Some("An Author"));
        // The sync does not see them.
        assert_eq!(device.read_books().unwrap().len(), 1);
    }
}

#[test]
fn a_preview_and_an_audiobook_are_no_books_of_the_reader() {
    // A preview on the device has the title of the whole book, and only its first pages.
    let mut books = vec![
        book("preview", false),
        book("preview-here", true),
        book("audio", true),
    ];
    books[0].accessibility = 6;
    books[1].accessibility = 6;
    books[2].mime_type = "application/x-kobo-mp3z".to_owned();
    let (_dir, device) = device(&books, 176);
    assert_eq!(device.store_books().unwrap(), []);
}

/// The device gives the ID, and the ID names a file: it never names another place.
#[test]
fn an_id_that_is_no_plain_file_name_is_left_out() {
    let ids = [
        "../KoboReader.sqlite",
        "/usr/local/Kobo/help/a",
        "..",
        "a\\b",
        "C:x",
        ".x",
    ];
    let books: Vec<_> = ids.iter().map(|id| book(id, false)).collect();
    let (_dir, device) = device(&books, 176);
    assert_eq!(device.store_books().unwrap(), []);
}

#[cfg(unix)]
#[test]
fn a_link_in_the_place_of_a_file_is_no_file() {
    let (dir, device) = device(&[book("a", false)], 176);
    let outside = dir.path().join("outside");
    std::fs::write(&outside, b"PK").unwrap();
    std::os::unix::fs::symlink(&outside, dir.path().join("KOBOeReader/.kobo/kepub/a")).unwrap();
    assert_eq!(device.store_books().unwrap()[0].file, StoreFile::Cloud);
}
