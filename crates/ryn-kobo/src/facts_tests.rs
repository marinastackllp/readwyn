use super::*;
use ryn_fixtures::kobo::{KoboBook, write_device};

fn device() -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let dune = KoboBook::new("Books/Herbert - Dune.kepub.epub", "Dune", "Herbert");
    let mut card = KoboBook::new("Books/Emma.epub", "Emma", "Austen");
    card.on_card = true;
    write_device(&root.path().join("KOBOeReader"), &[dune, card]);
    let device = crate::detect(root.path()).remove(0);
    (root, device)
}

#[test]
fn the_device_tells_its_space_and_its_book_count() {
    let (_root, device) = device();
    let space = device
        .space()
        .expect("a temporary folder has a file system");
    assert!(space.total > 0 && space.free <= space.total);
    assert_eq!(device.book_count().unwrap(), 2);
}

#[test]
fn removing_a_book_deletes_its_file_only() {
    let (_root, device) = device();
    let file = device.mount.join("Books/Herbert - Dune.kepub.epub");
    let database = std::fs::read(device.mount.join(".kobo/KoboReader.sqlite")).unwrap();
    assert!(
        device
            .remove_book("Books/Herbert - Dune.kepub.epub")
            .unwrap()
    );
    assert!(!file.exists());
    assert_eq!(
        std::fs::read(device.mount.join(".kobo/KoboReader.sqlite")).unwrap(),
        database
    );
    assert!(
        !device
            .remove_book("Books/Herbert - Dune.kepub.epub")
            .unwrap()
    );
    assert!(device.remove_book("../outside.epub").is_err());
    assert!(device.remove_book(".kobo/KoboReader.sqlite").is_err());
}

#[test]
fn nothing_is_removed_while_the_kobo_adds_books() {
    let (_root, device) = device();
    std::fs::write(device.mount.join("Books/New.epub"), b"new").unwrap();
    assert!(
        device
            .remove_book("Books/Herbert - Dune.kepub.epub")
            .is_err()
    );
    assert!(
        device
            .mount
            .join("Books/Herbert - Dune.kepub.epub")
            .exists()
    );
    // A book that the Kobo has not added yet can go: the Kobo never saw it.
    assert!(device.remove_book("Books/New.epub").unwrap());
    assert!(!device.mount.join("Books/New.epub").exists());
}

#[test]
fn a_book_with_decomposed_letters_in_its_path_stays_while_the_kobo_adds_books() {
    // The path as a library title can give it: `É` as `E` + U+0301.
    let path = "Books/Clarke - E\u{301}dition.kepub.epub";
    let root = tempfile::tempdir().unwrap();
    let book = KoboBook::new(path, "E\u{301}dition", "Clarke");
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = crate::detect(root.path()).remove(0);
    std::fs::write(device.mount.join("Books/New.epub"), b"new").unwrap();

    // The Kobo has added the book: its row is read in composed form (NFC).
    assert!(device.remove_book(path).is_err());
    assert!(device.mount.join(path).exists());
}
