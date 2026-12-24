use std::fs::OpenOptions;
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;

/// No store may have the cache open.
pub fn damage_table(cache: &Path, table: &str) {
    let conn = rusqlite::Connection::open(cache).expect("the cache opens");
    let page: u32 = conn
        .query_row(
            "SELECT rootpage FROM sqlite_master WHERE name = ?1",
            [table],
            |r| r.get(0),
        )
        .expect("the table has a page");
    let size: u32 = conn
        .query_row("PRAGMA page_size", [], |r| r.get(0))
        .expect("the cache has a page size");
    conn.close().expect("the cache closes");
    let mut file = OpenOptions::new()
        .write(true)
        .open(cache)
        .expect("the cache opens for a write");
    file.seek(SeekFrom::Start(u64::from(page - 1) * u64::from(size)))
        .and_then(|_| file.write_all(&vec![0xFF; size as usize]))
        .expect("the page takes the damage");
}
