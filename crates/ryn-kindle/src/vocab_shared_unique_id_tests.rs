use std::fs;

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, write_kindle};

use super::VOCAB_DB;
use crate::KindleDevice;

const DUNE: &str = "documents/Dune - Frank Herbert.mobi";
const EMMA: &str = "documents/Emma - Jane Austen.mobi";

fn device_with(books: &[KindleBook], rows: &str) -> (tempfile::TempDir, KindleDevice) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    write_kindle(&mount, books);
    fs::write(mount.join("system/version.txt"), b"Kindle 5.16.2.1.1\n").unwrap();
    fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    let conn = rusqlite::Connection::open(mount.join(VOCAB_DB)).unwrap();
    conn.execute_batch(
        "CREATE TABLE WORDS (id TEXT PRIMARY KEY, word TEXT, stem TEXT, lang TEXT,
             category INTEGER, timestamp INTEGER, profileid TEXT);
         CREATE TABLE LOOKUPS (id TEXT PRIMARY KEY, word_key TEXT, book_key TEXT,
             dict_key TEXT, pos TEXT, usage TEXT, timestamp INTEGER);
         CREATE TABLE BOOK_INFO (id TEXT PRIMARY KEY, asin TEXT, guid TEXT, lang TEXT,
             title TEXT, authors TEXT);
         INSERT INTO WORDS VALUES ('en:sere', 'sere', 'sere', 'en', 0, 1790000000000, '');
         INSERT INTO LOOKUPS VALUES ('l1', 'en:sere', 'b-dune', 'd', '', 'The sere sand.', 1790000000000);",
    )
    .unwrap();
    conn.execute_batch(rows).unwrap();
    drop(conn);
    let device = KindleDevice::at(&mount).unwrap();
    (root, device)
}

#[test]
fn a_word_of_a_book_whose_unique_id_another_book_shares_goes_to_its_book_by_the_title() {
    let (_root, device) = device_with(
        &[
            KindleBook::new(DUNE, BookSpec::new("Dune", "Frank Herbert"), 1),
            KindleBook::new(EMMA, BookSpec::new("Emma", "Jane Austen"), 1),
        ],
        "INSERT INTO BOOK_INFO VALUES ('b-dune', NULL, 'Dune:00000001', 'en', 'Dune', 'Frank Herbert');
         INSERT INTO BOOK_INFO VALUES ('b-emma', NULL, 'Emma:00000001', 'en', 'Emma', 'Jane Austen');",
    );
    let words = device.read_words().unwrap().unwrap();
    assert_eq!(words.len(), 1, "{words:?}");
    assert_eq!(
        words[0].book_key().as_deref(),
        Some(DUNE),
        "the word that was looked up in Dune is given to another book"
    );
}

#[test]
fn a_word_of_a_removed_book_does_not_go_to_a_book_with_the_same_unique_id() {
    let (_root, device) = device_with(
        &[KindleBook::new(
            EMMA,
            BookSpec::new("Emma", "Jane Austen"),
            1,
        )],
        "INSERT INTO BOOK_INFO VALUES ('b-dune', NULL, 'Dune:00000001', 'en', 'Dune', 'Frank Herbert');",
    );
    let words = device.read_words().unwrap().unwrap();
    assert_eq!(words.len(), 1, "{words:?}");
    assert_eq!(words[0].text, "sere");
    assert_eq!(words[0].book_key(), None);
}

#[test]
fn a_word_of_a_removed_book_does_not_go_to_a_book_whose_title_starts_its_title() {
    let (_root, device) = device_with(
        &[KindleBook::new(
            DUNE,
            BookSpec::new("Dune", "Frank Herbert"),
            1,
        )],
        "INSERT INTO BOOK_INFO VALUES ('b-dune', NULL, 'Messiah:00000002', 'en', 'Dune: Messiah', 'Frank Herbert');",
    );
    let words = device.read_words().unwrap().unwrap();
    assert_eq!(words.len(), 1, "{words:?}");
    assert_eq!(words[0].book_key(), None);
}

#[test]
fn a_word_of_a_book_that_got_a_new_title_on_the_kindle_stays_with_it() {
    let (_root, device) = device_with(
        &[KindleBook::new(
            DUNE,
            BookSpec::new("Dune (Dune Chronicles 1)", "Frank Herbert"),
            1,
        )],
        "INSERT INTO BOOK_INFO VALUES ('b-dune', NULL, 'Dune:00000001', 'en', 'Dune', 'Herbert, Frank');",
    );
    let words = device.read_words().unwrap().unwrap();
    assert_eq!(words.len(), 1, "{words:?}");
    assert_eq!(words[0].book_key().as_deref(), Some(DUNE));
}
