//! A Mac writes a name to a volume in NFD, but the paths of the books are in NFC.

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::kindle_mobi;
use unicode_normalization::UnicodeNormalization;

use super::*;

const BOOK: &str = "documents/José Saramago - Ensaio.mobi";
const ASIN: &str = "B00ENSAIO1";

/// The record of the title (503) becomes the record of the ASIN (113).
fn kindle() -> (tempfile::TempDir, KindleDevice) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    let mut spec = BookSpec::new(ASIN, "José Saramago");
    spec.chapters = vec![vec!["Uma manhã de cegueira.".into()]];
    let mut mobi = kindle_mobi(&spec, 0x0000_ABCD);
    let at = mobi
        .windows(4)
        .position(|bytes| bytes == 503u32.to_be_bytes())
        .unwrap();
    mobi[at..at + 4].copy_from_slice(&113u32.to_be_bytes());
    let stored: String = BOOK.nfd().collect();
    assert_ne!(stored, BOOK);
    fs::write(mount.join(stored), mobi).unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    (root, device)
}

#[test]
fn the_list_has_the_title_and_the_author_of_the_book_and_no_clippings_as_its_highlights() {
    let (_root, device) = kindle();
    fs::write(
        device.mount.join("documents/My Clippings.txt"),
        "José Saramago - Ensaio (Saramago, José)\r\n\
         - Your Highlight on page 3 | Location 40-41 | Added on Monday, September 28, 2026 1:03:31 AM\r\n\r\n\
         Uma manhã de cegueira.\r\n==========\r\n",
    )
    .unwrap();
    let books = device.list_books_checked().unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].path, BOOK);
    assert_eq!(books[0].title, ASIN);
    assert_eq!(books[0].attribution.as_deref(), Some("José Saramago"));
    // A MOBI book takes its highlights from its own files, which this Kindle does not have.
    assert_eq!(device.read_annotations_checked().unwrap().found, []);
}

#[test]
fn a_collection_that_names_the_asin_of_the_book_holds_it() {
    let (_root, device) = kindle();
    fs::write(
        device.mount.join(collections::FILE),
        format!(r##"{{"Lidos@en-US":{{"items":["#{ASIN}^EBOK"],"lastAccess":1}}}}"##),
    )
    .unwrap();
    let found = device.read_collections_checked().unwrap().unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].content_id, BOOK);
}

#[test]
fn a_word_that_the_reader_looked_up_in_the_book_names_it() {
    let (_root, device) = kindle();
    let conn = rusqlite::Connection::open(device.mount.join(vocab::VOCAB_DB)).unwrap();
    conn.execute_batch(
        "CREATE TABLE WORDS (id TEXT PRIMARY KEY, word TEXT, stem TEXT, lang TEXT,
             category INTEGER, timestamp INTEGER, profileid TEXT);
         CREATE TABLE LOOKUPS (id TEXT PRIMARY KEY, word_key TEXT, book_key TEXT,
             dict_key TEXT, pos TEXT, usage TEXT, timestamp INTEGER);
         CREATE TABLE BOOK_INFO (id TEXT PRIMARY KEY, asin TEXT, guid TEXT, lang TEXT,
             title TEXT, authors TEXT);
         INSERT INTO WORDS VALUES ('pt:cego', 'cego', 'cego', 'pt', 0, 100, '');
         INSERT INTO LOOKUPS VALUES ('l1', 'pt:cego', 'b1', 'd', '', 'x', 100);
         INSERT INTO BOOK_INFO VALUES ('b1', 'none', 'Ensaio:0000ABCD', 'pt', 'Ensaio', 'Saramago, José');
         INSERT INTO WORDS VALUES ('pt:olho', 'olho', 'olho', 'pt', 0, 200, '');
         INSERT INTO LOOKUPS VALUES ('l2', 'pt:olho', 'b2', 'd', '', 'x', 200);",
    )
    .unwrap();
    conn.execute(
        "INSERT INTO BOOK_INFO VALUES ('b2', ?1, 'Outro:00000001', 'pt', 'Outro', 'Alguém')",
        [ASIN],
    )
    .unwrap();
    drop(conn);
    let words = device.read_words().unwrap().unwrap();
    let books: Vec<(&str, Option<String>)> = words
        .iter()
        .map(|word| (word.text.as_str(), word.book_key()))
        .collect();
    let book = Some(BOOK.to_owned());
    assert_eq!(
        books,
        [("cego", book.clone()), ("olho", book)],
        "the unique ID, and the ASIN"
    );
}
