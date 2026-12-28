use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const JOURNAL_MAGIC: [u8; 8] = [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];

pub(crate) fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

/// No fixture lives longer than its test, so no write waits for the disk.
pub(crate) fn open(database: &Path) -> rusqlite::Connection {
    let conn = rusqlite::Connection::open(database).unwrap();
    conn.execute_batch("PRAGMA synchronous = OFF").unwrap();
    conn
}

pub fn execute(database: &Path, change: &str) {
    let conn = open(database);
    conn.execute_batch(change).unwrap();
}

pub fn integer(database: &Path, query: &str) -> i64 {
    let conn = rusqlite::Connection::open(database).unwrap();
    conn.query_row(query, [], |r| r.get(0)).unwrap()
}

/// The filler rows need more pages than the cache of 2 pages holds, so SQLite writes pages of the
/// transaction into the database file before the commit.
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
