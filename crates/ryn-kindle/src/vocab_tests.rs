use rusqlite::Connection;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, write_kindle};

use super::*;

fn device_with_vocab(sql: &str) -> (tempfile::TempDir, KindleDevice) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).unwrap();
    std::fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    let conn = Connection::open(mount.join(VOCAB_DB)).unwrap();
    conn.execute_batch(sql).unwrap();
    drop(conn);
    let device = KindleDevice::at(&mount).unwrap();
    (root, device)
}

#[test]
fn words_come_with_the_book_and_time_of_their_first_lookup() {
    let (_root, device) = device_with_vocab(
        "CREATE TABLE WORDS (id TEXT PRIMARY KEY, word TEXT, stem TEXT, lang TEXT,
                 category INTEGER, timestamp INTEGER, profileid TEXT);
             CREATE TABLE LOOKUPS (id TEXT PRIMARY KEY, word_key TEXT, book_key TEXT,
                 dict_key TEXT, pos TEXT, usage TEXT, timestamp INTEGER);
             CREATE TABLE BOOK_INFO (id TEXT PRIMARY KEY, asin TEXT, guid TEXT, lang TEXT,
                 title TEXT, authors TEXT);
             INSERT INTO WORDS VALUES ('en:perfunctory', 'perfunctory', 'perfunctory', 'en', 0, 300, '');
             INSERT INTO WORDS VALUES ('en:sere', 'sere', 'sere', 'en', 0, 100, '');
             INSERT INTO LOOKUPS VALUES ('l1', 'en:perfunctory', 'b1', 'd', '', 'x', 300);
             INSERT INTO LOOKUPS VALUES ('l2', 'en:perfunctory', 'b1', 'd', '', 'y', 250);
             INSERT INTO LOOKUPS VALUES ('l3', 'en:sere', 'b9', 'd', '', 'z', 100);
             INSERT INTO BOOK_INFO VALUES ('b1', 'A1', 'Dune:0000ABCD', 'en', 'Dune', 'Herbert');",
    );
    let words = device.read_words().unwrap().unwrap();
    assert_eq!(words.len(), 2);
    assert_eq!(words[0].text, "sere");
    assert_eq!(words[0].created, Some(Timestamp(100)));
    assert_eq!(words[0].book_key(), None);
    assert_eq!(words[1].text, "perfunctory");
    assert_eq!(words[1].created, Some(Timestamp(250)));
}

#[test]
fn a_kindle_without_the_vocabulary_builder_has_no_words() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).unwrap();
    std::fs::create_dir_all(mount.join("system")).unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    assert_eq!(device.read_words().unwrap(), None);
}

#[cfg(unix)]
#[test]
fn the_words_of_a_kindle_reached_through_a_linked_folder_come_from_it() {
    let (root, _) = device_with_vocab(
        "CREATE TABLE WORDS (id TEXT PRIMARY KEY, word TEXT, stem TEXT, lang TEXT,
                 category INTEGER, timestamp INTEGER, profileid TEXT);
             CREATE TABLE LOOKUPS (id TEXT PRIMARY KEY, word_key TEXT, book_key TEXT,
                 dict_key TEXT, pos TEXT, usage TEXT, timestamp INTEGER);
             CREATE TABLE BOOK_INFO (id TEXT PRIMARY KEY, asin TEXT, guid TEXT, lang TEXT,
                 title TEXT, authors TEXT);
             INSERT INTO WORDS VALUES ('en:sere', 'sere', 'sere', 'en', 0, 100, '');
             INSERT INTO LOOKUPS VALUES ('l1', 'en:sere', 'b9', 'd', '', 'z', 100);",
    );
    let link = root.path().join("linked");
    std::os::unix::fs::symlink(root.path(), &link).unwrap();
    let device = KindleDevice::at(&link.join("Kindle")).unwrap();
    let words = device.read_words().unwrap().unwrap();
    assert_eq!(words.len(), 1);
    assert_eq!(words[0].text, "sere");
}

#[test]
fn a_word_does_not_go_to_a_book_of_the_same_title_by_another_author() {
    let (_root, device) = device_with_vocab(
        "CREATE TABLE WORDS (id TEXT PRIMARY KEY, word TEXT, stem TEXT, lang TEXT,
                 category INTEGER, timestamp INTEGER, profileid TEXT);
             CREATE TABLE LOOKUPS (id TEXT PRIMARY KEY, word_key TEXT, book_key TEXT,
                 dict_key TEXT, pos TEXT, usage TEXT, timestamp INTEGER);
             CREATE TABLE BOOK_INFO (id TEXT PRIMARY KEY, asin TEXT, guid TEXT, lang TEXT,
                 title TEXT, authors TEXT);
             INSERT INTO WORDS VALUES ('en:darkling', 'darkling', 'darkling', 'en', 0, 100, '');
             INSERT INTO LOOKUPS VALUES ('l1', 'en:darkling', 'b1', 'd', '', 'x', 100);
             INSERT INTO BOOK_INFO VALUES ('b1', NULL, 'Selected_Poems:00000005', 'en',
                 'Selected Poems', 'John Keats');",
    );
    let yeats = BookSpec::new("Selected Poems", "W. B. Yeats");
    let path = "documents/Selected Poems - W. B. Yeats.mobi";
    write_kindle(&device.mount, &[KindleBook::new(path, yeats, 9)]);
    let words = device.read_words().unwrap().unwrap();
    assert_eq!(words.len(), 1);
    assert_eq!(words[0].text, "darkling");
    assert_eq!(words[0].book_key(), None);
}
