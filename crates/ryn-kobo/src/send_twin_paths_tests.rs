//! A send changes the row of the file that it replaces, never the row of a second file
//! whose name differs only in its Unicode form (`Café` with `é` as one character, NFC, and
//! as two, NFD). Linux and Windows keep the two names apart, as the Kobo does. macOS folds
//! them, so these tests do not run there.

use super::tests::{details, sent};
use super::*;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kobo::{KoboBook, write_device};

const COMPOSED: &str = "Books/Caf\u{e9}.kepub.epub";
const DECOMPOSED: &str = "Books/Cafe\u{301}.kepub.epub";

/// A Kobo with the file `old` at each path of `files`, and a row with the title `Old` and
/// the size of `old` for each path of `rows`.
fn device(root: &Path, files: &[&str], rows: &[&str], old: &[u8]) -> KoboDevice {
    let mount = root.join("KOBOeReader");
    let books: Vec<KoboBook> = rows
        .iter()
        .map(|path| KoboBook::new(path, "Old", "Susanna Clarke"))
        .collect();
    write_device(&mount, &books);
    fs::remove_dir_all(mount.join("Books")).unwrap();
    fs::create_dir_all(mount.join("Books")).unwrap();
    for path in files {
        fs::write(mount.join(path), old).unwrap();
    }
    Connection::open(mount.join(".kobo/KoboReader.sqlite"))
        .unwrap()
        .execute(
            "UPDATE content SET ___FileSize = ?1 WHERE ContentType = 6",
            [old.len() as i64],
        )
        .unwrap();
    crate::detect(root).remove(0)
}

/// The title and the size in the row of the book at `path`.
fn row(device: &KoboDevice, path: &str) -> (String, i64) {
    device
        .open_for_reading()
        .unwrap()
        .query_row(
            "SELECT Title, ___FileSize FROM content WHERE ContentID = ?1",
            [format!("file:///mnt/onboard/{path}")],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap()
}

/// Two KEPUBs of one book that differ only in the package document, and in their size.
fn old_and_new(dir: &Path) -> (Vec<u8>, Vec<u8>) {
    let spec = BookSpec::new("Piranesi", "Susanna Clarke");
    let (_, old) = sent(dir, &spec, "Old");
    let (_, new) = sent(dir, &spec, "A new and much longer title");
    assert_ne!(old.len(), new.len());
    (old, new)
}

/// Sends `new` with its title to `path`.
fn send(root: &Path, device: &KoboDevice, new: &[u8], path: &str) {
    let written = device.send_book(
        new,
        path,
        &details("A new and much longer title"),
        &root.join("backups"),
        Timestamp(1_790_000_000_000),
        &mut SentFiles::default(),
    );
    assert!(written.unwrap());
}

#[test]
fn a_send_changes_the_row_of_its_own_file_and_not_of_the_twin() {
    for (path, twin) in [(COMPOSED, DECOMPOSED), (DECOMPOSED, COMPOSED)] {
        let root = tempfile::tempdir().unwrap();
        let (old, new) = old_and_new(root.path());
        let both = [COMPOSED, DECOMPOSED];
        let device = device(root.path(), &both, &both, &old);
        send(root.path(), &device, &new, path);
        assert_eq!(fs::read(device.mount.join(path)).unwrap(), new);
        assert_eq!(fs::read(device.mount.join(twin)).unwrap(), old);
        assert_eq!(
            (row(&device, path), row(&device, twin)),
            (
                ("A new and much longer title".to_owned(), new.len() as i64),
                ("Old".to_owned(), old.len() as i64)
            ),
            "the rows of {path:?} and of its twin"
        );
    }
}

#[test]
fn a_file_that_the_kobo_has_not_added_does_not_take_the_row_of_its_twin() {
    let root = tempfile::tempdir().unwrap();
    let (old, new) = old_and_new(root.path());
    let files = [COMPOSED, DECOMPOSED];
    let device = device(root.path(), &files, &[DECOMPOSED], &old);
    send(root.path(), &device, &new, COMPOSED);
    assert_eq!(fs::read(device.mount.join(COMPOSED)).unwrap(), new);
    assert_eq!(fs::read(device.mount.join(DECOMPOSED)).unwrap(), old);
    assert_eq!(
        row(&device, DECOMPOSED),
        ("Old".to_owned(), old.len() as i64)
    );
}

#[test]
fn the_one_row_of_a_file_is_found_in_another_unicode_form_and_letter_case() {
    for (stored, path) in [
        (DECOMPOSED, COMPOSED),
        (COMPOSED, "Books/CAF\u{c9}.kepub.epub"),
    ] {
        let root = tempfile::tempdir().unwrap();
        let (old, new) = old_and_new(root.path());
        let device = device(root.path(), &[stored], &[COMPOSED], &old);
        send(root.path(), &device, &new, path);
        assert_eq!(fs::read(device.mount.join(stored)).unwrap(), new);
        assert_eq!(
            row(&device, COMPOSED),
            ("A new and much longer title".to_owned(), new.len() as i64)
        );
    }
}
