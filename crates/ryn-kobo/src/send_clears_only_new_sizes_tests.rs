//! The database without the new sizes, which goes to the Kobo before the new files of a send
//! through another Mac.

use super::*;
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_fixtures::sqlite;

const DATABASE: &str = crate::files::DATABASE;

fn size_of(database: &Path, book: &KoboBook) -> i64 {
    sqlite::integer(
        database,
        &format!(
            "SELECT ___FileSize FROM content WHERE ContentID = '{}'",
            book.content_id()
        ),
    )
}

fn new_file(on_card: bool, path: &str, size: u64) -> NewFile {
    NewFile {
        on_card,
        path: path.to_owned(),
        size,
    }
}

#[test]
fn only_a_row_with_the_size_of_its_new_file_loses_its_size() {
    let dir = tempfile::tempdir().unwrap();
    // The row has the name in NFC, and the volume gives it in NFD.
    let resent = KoboBook::new("Books/Caf\u{e9}.kepub.epub", "Resent", "A");
    let mut on_card = KoboBook::new("Books/Card.kepub.epub", "Card", "A");
    on_card.on_card = true;
    // The library file changed: the send left the old size, and the Kobo adds the book again.
    let other_content = KoboBook::new("Books/Other.kepub.epub", "Other", "A");
    // The same path as the book of the card, on the internal storage.
    let twin = KoboBook::new("Books/Card.kepub.epub", "Twin", "A");
    let books = [resent, on_card, other_content, twin];
    write_device(dir.path(), &books);
    let database = dir.path().join(DATABASE);
    // A Kobo has its database in WAL mode.
    sqlite::execute(&database, "PRAGMA journal_mode = WAL;");
    sqlite::execute(&database, "UPDATE content SET ___FileSize = 200;");
    let files = [
        new_file(false, "Books/Cafe\u{301}.kepub.epub", 200),
        new_file(true, "Books/Card.kepub.epub", 200),
        new_file(false, "Books/Other.kepub.epub", 300),
    ];

    assert!(clear_new_sizes(&database, &files).unwrap());

    let folder = database.parent().unwrap();
    assert!(!folder.join("KoboReader.sqlite-wal").exists());
    let sizes = books.each_ref().map(|book| size_of(&database, book));
    assert_eq!(sizes, [0, 0, 200, 200]);
}

#[test]
fn a_database_without_a_new_size_stays_byte_for_byte() {
    let dir = tempfile::tempdir().unwrap();
    write_device(dir.path(), &[KoboBook::new("Books/A.kepub.epub", "A", "A")]);
    let database = dir.path().join(DATABASE);
    sqlite::execute(&database, "UPDATE content SET ___FileSize = 200;");
    let before = fs::read(&database).unwrap();

    let files = [new_file(false, "Books/A.kepub.epub", 300)];

    assert!(!clear_new_sizes(&database, &files).unwrap());
    assert_eq!(fs::read(&database).unwrap(), before);
}
