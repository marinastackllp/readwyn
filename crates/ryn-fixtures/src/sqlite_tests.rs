use super::*;

fn word_count(database: &Path) -> rusqlite::Result<i64> {
    rusqlite::Connection::open(database)?
        .query_row("SELECT count(*) FROM words", [], |row| row.get(0))
}

/// The one helper of a hot journal serves a database of a Kobo and of a Kindle. The change
/// of the stopped transaction is in the database file, and the next open rolls it back.
/// Another open connection of the process stands for a test that runs at the same time:
/// the connections of one process share one page cache, and a hot journal must also then
/// hold the pages that SQLite wrote into the database file.
#[test]
fn the_database_file_alone_holds_the_change_and_an_open_gives_the_committed_rows() {
    let other_folder = tempfile::tempdir().unwrap();
    let other = rusqlite::Connection::open(other_folder.path().join("other.db")).unwrap();
    other.execute_batch("CREATE TABLE t (x)").unwrap();
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("words.db");
    let conn = rusqlite::Connection::open(&database).unwrap();
    conn.execute_batch(
        "CREATE TABLE words (word TEXT);
         INSERT INTO words VALUES ('sere'), ('perfunctory');",
    )
    .unwrap();
    drop(conn);

    write_hot_journal(&database, "DELETE FROM words;");

    let alone = tempfile::tempdir().unwrap();
    fs::copy(&database, alone.path().join("words.db")).unwrap();
    assert_ne!(
        word_count(&alone.path().join("words.db")).ok(),
        Some(2),
        "the database file alone gives the committed rows"
    );
    assert!(
        fs::metadata(with_suffix(&database, "-journal"))
            .unwrap()
            .len()
            > 0
    );
    assert_eq!(word_count(&database).unwrap(), 2);
    drop(other);
}
