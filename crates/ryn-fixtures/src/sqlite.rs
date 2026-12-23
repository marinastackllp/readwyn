//! The states of the journal of an SQLite database that a test reads: a hot journal, and a
//! journal that names a super-journal. Also the statements on a database for the tests of a
//! crate that does not use SQLite.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The 8 bytes at the start of a journal header of SQLite, and at the end of the record
/// that names a super-journal.
const JOURNAL_MAGIC: [u8; 8] = [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];

/// `path` with `suffix` after its name: `vocab.db-journal`.
pub(crate) fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

/// Runs the SQL statements `change` on the database `database`.
pub fn execute(database: &Path, change: &str) {
    let conn = rusqlite::Connection::open(database).unwrap();
    conn.execute_batch(change).unwrap();
}

/// The integer that the SQL query `query` gives on the database `database`: the first column
/// of its first row.
pub fn integer(database: &Path, query: &str) -> i64 {
    let conn = rusqlite::Connection::open(database).unwrap();
    conn.query_row(query, [], |r| r.get(0)).unwrap()
}

/// Puts a hot journal beside the database `database`, which must be in a rollback journal
/// mode. A new connection to a copy of `database` begins a write transaction, runs the SQL
/// statements `change`, and then adds 400 filler rows. The filler rows fill more pages than
/// the cache of 2 pages holds, so SQLite syncs the journal and writes pages of the
/// transaction into the database file before the commit: the helper asserts that the
/// database file changed. The database file and its `-journal` file are copied back while
/// the transaction is open. The next open of `database` rolls the journal back and gives
/// the committed state.
///
/// What the database file alone gives depends on `change` and on the database. If `change`
/// deletes the rows of a small table, the database file alone does not give them
/// (`tests::the_database_file_alone_holds_the_change_and_an_open_gives_the_committed_rows`).
/// A test that needs another state of the database file alone checks it.
///
/// The connection is new and holds no page of `database` in its cache.
pub fn write_hot_journal(database: &Path, change: &str) {
    let committed = fs::read(database).unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let copy = scratch.path().join("database");
    fs::copy(database, &copy).unwrap();
    let conn = rusqlite::Connection::open(&copy).unwrap();
    conn.execute_batch(&format!(
        "PRAGMA cache_size = 2;
         BEGIN;
         {change}
         CREATE TABLE ryn_filler (data BLOB);
         INSERT INTO ryn_filler SELECT zeroblob(1000) FROM
             (WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 400)
              SELECT i FROM n);"
    ))
    .unwrap();
    let journal = fs::read(with_suffix(&copy, "-journal")).unwrap();
    assert_eq!(journal.get(..8), Some(&JOURNAL_MAGIC[..]), "no hot journal");
    let spilled = fs::read(&copy).unwrap();
    assert_ne!(spilled, committed, "no page was spilled");
    fs::write(database, spilled).unwrap();
    fs::write(with_suffix(database, "-journal"), journal).unwrap();
    conn.execute_batch("ROLLBACK").unwrap();
}

/// Adds to the end of the journal `journal` the record that names the super-journal `name`,
/// as SQLite writes it for a transaction of more than one database: the name, its length
/// and the sum of its bytes as big-endian 32-bit numbers, and the magic of a journal.
/// After SQLite rolls such a hot journal back, it deletes the file `name`.
pub fn name_super_journal(journal: &Path, name: &Path) {
    let name = name.to_string_lossy().into_owned().into_bytes();
    let sum = name
        .iter()
        .fold(0u32, |sum, &b| sum.wrapping_add(u32::from(b)));
    let mut file = fs::OpenOptions::new().append(true).open(journal).unwrap();
    file.write_all(&name).unwrap();
    file.write_all(&(name.len() as u32).to_be_bytes()).unwrap();
    file.write_all(&sum.to_be_bytes()).unwrap();
    file.write_all(&JOURNAL_MAGIC).unwrap();
}

#[cfg(test)]
#[path = "sqlite_tests.rs"]
mod tests;
