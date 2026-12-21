//! The Vocabulary Builder reader on a real `vocab.db` of a Kindle of firmware 5 or later
//! (`docs/devices/kindle.md`, "My Words"). The database is a private file
//! (`ryn_test_rules::private`), `crates/ryn-kindle/tests/real/vocab.db`: it holds the data of
//! a real person.

use std::path::PathBuf;

use ryn_api::Timestamp;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, write_kindle};
use ryn_kindle::KindleDevice;
use ryn_kindle::vocab::VOCAB_DB;

/// The real `vocab.db`, or `None` after a skip if the private files are absent. The caller
/// returns.
fn real_vocab() -> Option<PathBuf> {
    ryn_test_rules::private::file("crates/ryn-kindle/tests/real/vocab.db")
}

/// A Kindle with the real `vocab.db` and the book "What If?". The unique ID of the book is
/// the one at the end of its `guid` in `BOOK_INFO` (`CR!…:F638F155`). `None` after a skip
/// ([`real_vocab`]).
fn kindle() -> Option<(tempfile::TempDir, KindleDevice)> {
    let vocab = real_vocab()?;
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    let book = KindleBook::new(
        "documents/What If - Randall Munroe.mobi",
        BookSpec::new("What If?", "Randall Munroe"),
        0xF638_F155,
    );
    write_kindle(&mount, &[book]);
    std::fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    std::fs::copy(vocab, mount.join(VOCAB_DB)).unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    Some((root, device))
}

#[test]
fn every_looked_up_word_comes_with_the_time_of_its_first_lookup() {
    let Some((_root, device)) = kindle() else {
        return;
    };
    let words = device
        .read_words()
        .unwrap()
        .expect("the Vocabulary Builder");
    // The database has 410 words, each with at least one lookup (431 lookups).
    assert_eq!(words.len(), 410);
    assert_eq!(words[0].text, "collection");
    assert_eq!(words[0].created, Some(Timestamp(1_523_711_510_225)));
    assert_eq!(words[1].text, "hypothetical");
    assert_eq!(words.last().unwrap().text, "LORSQUE");
    assert_eq!(
        words.last().unwrap().created,
        Some(Timestamp(1_643_397_139_046))
    );
    assert!(words.windows(2).all(|w| w[0].created <= w[1].created));
    assert!(
        words
            .iter()
            .all(|w| !w.text.is_empty() && w.created.is_some())
    );
}

#[test]
fn a_word_has_its_book_if_the_book_is_on_the_kindle() {
    let Some((_root, device)) = kindle() else {
        return;
    };
    let words = device.read_words().unwrap().unwrap();
    let key = Some("documents/What If - Randall Munroe.mobi".to_owned());
    let of_book: Vec<&str> = words
        .iter()
        .filter(|w| w.book_key() == key)
        .map(|w| w.text.as_str())
        .collect();
    assert_eq!(
        of_book,
        ["collection", "hypothetical", "scenario", "nuclear"]
    );
    // The other 31 books of `BOOK_INFO` are not on this Kindle: their words have no book.
    assert!(
        words
            .iter()
            .filter(|w| w.book_key() != key)
            .all(|w| w.book_key().is_none())
    );
}

#[test]
fn reading_the_database_leaves_it_as_it_was() {
    let Some((_root, device)) = kindle() else {
        return;
    };
    let path = device.mount.join(VOCAB_DB);
    let before = std::fs::read(&path).unwrap();
    device.read_words().unwrap().unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let folder = path.parent().unwrap();
    let mut names: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["vocab.db"]);
}
