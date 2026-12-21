//! A read of the device database writes nothing to the Kobo: no checkpoint, no removal,
//! and no new file (`docs/devices/kobo.md`, "Reading the database").

use super::*;
use crate::test_state::{change_in_wal, kobo_files};
use ryn_fixtures::kobo::{KoboBook, write_device};

fn device() -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, &[KoboBook::new("Books/A - B.kepub.epub", "B", "A")]);
    let device = detect(root.path()).remove(0);
    Connection::open(device.database())
        .unwrap()
        .query_row("PRAGMA journal_mode = WAL", [], |r| r.get::<_, String>(0))
        .unwrap();
    (root, device)
}

/// A book row that the Kobo added in its `-wal` file.
const BOOK_IN_THE_WAL: &str = "INSERT INTO content (ContentID, ContentType, MimeType, Title,
    Attribution, ___UserID) VALUES ('file:///mnt/onboard/Books/C - D.kepub.epub', 6,
    'application/epub+zip', 'D', 'C', '')";

#[test]
fn a_read_of_a_database_with_changes_in_its_wal_file_changes_no_file_of_the_kobo() {
    let (_root, device) = device();
    change_in_wal(&device, BOOK_IN_THE_WAL);
    let before = kobo_files(&device);
    let titles: Vec<String> = device
        .read_books()
        .unwrap()
        .into_iter()
        .map(|b| b.title)
        .collect();
    // The read sees the change of the `-wal` file.
    assert_eq!(titles, ["B", "D"]);
    device.layout().unwrap();
    device.read_collections().unwrap();
    assert_eq!(kobo_files(&device), before);
}

#[test]
fn a_read_of_a_clean_database_makes_no_file_on_the_kobo() {
    let (_root, device) = device();
    let before = kobo_files(&device);
    let conn = device.open_for_reading().unwrap();
    let books: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM content WHERE ContentType = 6",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(books, 1);
    // No `-wal` or `-shm` file while the connection is open either.
    assert_eq!(kobo_files(&device), before);
    drop(conn);
    assert_eq!(kobo_files(&device), before);
}

#[test]
fn a_connection_for_reading_cannot_write() {
    let (_root, device) = device();
    let conn = device.open_for_reading().unwrap();
    assert!(conn.execute("DELETE FROM content", []).is_err());
}

/// A `-journal` file whose end names a super-journal: after a rollback, SQLite deletes the
/// file of that name, also a file outside the device. The read refuses the database with
/// the message of a database that does not read, and the file stays.
#[test]
fn a_journal_that_names_a_super_journal_is_refused_and_the_named_file_stays() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, &[KoboBook::new("Books/A - B.kepub.epub", "B", "A")]);
    let device = detect(root.path()).remove(0);
    ryn_fixtures::sqlite::write_hot_journal(&device.database(), "");
    let victim = root.path().join("a file of the computer");
    std::fs::write(&victim, "kept").unwrap();
    let journal = device.database().with_extension("sqlite-journal");
    ryn_fixtures::sqlite::name_super_journal(&journal, &victim);
    let before = kobo_files(&device);
    let error = device.read_books().unwrap_err();
    assert!(
        victim.exists(),
        "the read deleted the file that the journal names"
    );
    assert_eq!(error.to_string(), text!("kobo-database-unreadable"));
    assert_eq!(error.fault(), None);
    assert_eq!(kobo_files(&device), before);
}
