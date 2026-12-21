//! The Vocabulary Builder of Kindle firmware 5 and later: `system/vocabulary/vocab.db`,
//! an SQLite database. Readwyn reads it and never writes it (`docs/devices/kindle.md`).
//!
//! A read changes no file of the Kindle: no checkpoint of the WAL, no rollback of a
//! journal, no removal of a file, and no new file (`open`). If no `-wal` or `-journal`
//! file has changes, the read opens the file read-only and immutable. Else it reads a copy
//! of the database with these files on this computer, so it sees the words that the Kindle
//! did not checkpoint. A read-write connection with `query_only` is not enough: SQLite rolls
//! back a hot journal at the first read, and checkpoints the WAL and removes the `-wal` and
//! `-shm` files at the close, with no guard of `ryn_device::facts::begin_write` that
//! "Eject" waits for. A copied `-journal` file that names a super-journal is refused:
//! after its rollback, SQLite would delete the file of that name on this computer. The
//! sync then leaves out My Words with a note. A fault of this computer in the copy (a
//! full disk) stops the sync with the fault ([`KindleError::Computer`]).
//!
//! The mirror of an MTP Kindle (`ryn-mtp`) copies the files of `vocab.db` one by one while
//! the Kindle runs, so the copies can be of different moments. The worst result is a read
//! with missing words, or one that fails and leaves out My Words: a file of `vocab.db`
//! never goes back to the Kindle ([`is_vocab_file`]).
//!
//! The tables that Readwyn reads: `WORDS` (`id`, `word`, `timestamp`), `LOOKUPS`
//! (`word_key`, `book_key`, `timestamp`), and `BOOK_INFO` (`id`, `asin`, `guid`,
//! `title`). A time counts milliseconds since 1970. A word gets the book and the time of
//! its first lookup. A book of `BOOK_INFO` matches a book on the device by the unique ID
//! at the end of its `guid` (`<name>:<unique ID in hexadecimal>`), else by its ASIN, else
//! by its title. A unique ID that two books of the device have names neither of them, so
//! the ASIN or the title decides: "Send to device" gives a MOBI book the ID of its library
//! book as its unique ID, and each library numbers its books from 1, so books of two
//! libraries on one Kindle can share it.
//!
//! Firmware before 5.4, and a classic Kindle, have no Vocabulary Builder, so Readwyn then
//! has no words. From 5.19.6, a word can have the ID of a household profile, and the device
//! shows only the words of the active profile. Readwyn brings the words of every profile,
//! because no file of the storage names the active profile. Readwyn does not write words
//! to the Kindle: no public description tells how to add a word, no device confirmed that
//! the Kindle shows a row that another program adds, and the cloud sync can replace such a
//! row.
//!
//! The device writes the file, so a value can have any type: a word that is not UTF-8 is
//! left out, a key that is not UTF-8 gets replacement characters, and a time that is not
//! an integer of a real date is unknown (`docs/security.md`).

use std::collections::HashMap;
use std::path::Path;

use rusqlite::types::ValueRef;
use rusqlite::{OpenFlags, OptionalExtension};
use ryn_api::Timestamp;
use ryn_device::database::{ReadConnection, ReadError};
use ryn_device::words::{DeviceWord, MAX_FIELD_BYTES, MAX_WORD_BYTES, MAX_WORDS};

use crate::{KindleDevice, KindleError, header};

pub const VOCAB_DB: &str = "system/vocabulary/vocab.db";

/// True if `relative`, a path from the root of a Kindle, is a file of `vocab.db` in any
/// letter case: the database, or its `-wal`, `-shm`, or `-journal` file. Readwyn never
/// writes or removes such a file on a Kindle: not in the write-back of the mirror of an
/// MTP Kindle (`ryn-mtp`) or of the copy for another computer (`ryn-client`), and not in a
/// restore of a backup (`ryn-core`).
pub fn is_vocab_file(relative: &str) -> bool {
    relative.to_ascii_lowercase().starts_with(VOCAB_DB)
}

/// The latest time of a word that Readwyn keeps: the end of the year 9999, in
/// milliseconds since 1970. A later time is unknown, so no date of the app overflows.
const LATEST_TIME: i64 = 253_402_300_799_999;

/// The largest file of `vocab.db` (the database, its `-wal`, or its `-journal` file) that a
/// read copies to this computer: 30 MiB. The real database of the checks has 410 words in
/// 280 KB (a private file of the tests), and SQLite checkpoints a `-wal` file at about
/// 4 MiB. A larger file leaves out My Words. The three copies of one read stay
/// under 100 MB (`docs/security.md`, "A hostile file").
pub const MAX_VOCAB_COPY: u64 = 30 << 20;

/// A connection that reads `vocab.db` at `path` and changes no file of the Kindle: an
/// immutable read-only open, or a copy on this computer if a `-wal` or `-journal` file has
/// changes (`ryn_device::database::open_for_reading`). SQLite opens no symbolic link on
/// the device (`SQLITE_OPEN_NOFOLLOW`). A file larger than [`MAX_VOCAB_COPY`] is not
/// copied, and the read gives an error. A copied `-journal` file that names a
/// super-journal gives an error, and SQLite does not open the copy. The copy goes after
/// the connection.
fn open(path: &Path) -> Result<ReadConnection, KindleError> {
    ryn_device::database::open_for_reading(
        path,
        OpenFlags::SQLITE_OPEN_NOFOLLOW,
        |from, to| -> Result<(), KindleError> {
            let Some(bytes) = crate::read_checked(from, MAX_VOCAB_COPY)? else {
                return Err(KindleError::Invalid(format!(
                    // Not UI text: an error of the device file, for developers.
                    "{} is not a regular file of at most {MAX_VOCAB_COPY} bytes",
                    from.display()
                )));
            };
            std::fs::write(to, bytes).map_err(|error| KindleError::of_copy_file(to, error))
        },
    )
}

/// The text of a value, if it is a text of UTF-8.
fn utf8(value: ValueRef<'_>) -> Option<String> {
    match value {
        ValueRef::Text(bytes) => std::str::from_utf8(bytes).ok().map(str::to_owned),
        _ => None,
    }
}

/// The text of a value, with a replacement character for each byte that is not UTF-8.
fn lossy(value: ValueRef<'_>) -> Option<String> {
    match value {
        ValueRef::Text(bytes) => Some(String::from_utf8_lossy(bytes).into_owned()),
        _ => None,
    }
}

/// The time of a value: an integer from 1 ms to [`LATEST_TIME`]. A real, a text, or a
/// time out of that range is unknown.
fn time(value: ValueRef<'_>) -> Option<Timestamp> {
    match value {
        ValueRef::Integer(t) if (1..=LATEST_TIME).contains(&t) => Some(Timestamp(t)),
        _ => None,
    }
}

struct BookInfo {
    asin: Option<String>,
    guid: Option<String>,
    title: Option<String>,
}

/// The `volume_id` of a word of the book at `path`, in the form that
/// [`DeviceWord::book_key`] reads.
fn volume_id(path: &str) -> String {
    format!("{}{path}", ryn_device::CONTENT_PREFIX)
}

impl KindleDevice {
    /// The words of the Vocabulary Builder, oldest first. `None` without the database (a
    /// firmware without the Vocabulary Builder). An error for a database that does not
    /// read: a symbolic link in its path, a file that is not a regular file, a damaged
    /// file or one that is not SQLite, or a table that computes its values. The sync then
    /// leaves out the words and syncs the rest.
    pub fn read_words(&self) -> Result<Option<Vec<DeviceWord>>, KindleError> {
        // The check of the links runs on the real path of the mount: a linked folder above
        // the device (`/var` on macOS) is not a link of the device, and SQLite, which opens
        // no path with a link, then refuses only a link that came after the check.
        let mount = std::fs::canonicalize(&self.mount).map_err(|source| KindleError::Io {
            path: self.mount.clone(),
            source,
        })?;
        let Some(path) = ryn_device::files::database_file(&mount, VOCAB_DB)? else {
            return Ok(None);
        };
        let conn = open(&path)?;
        let words = self.words_in(&conn);
        // An error of SQLite at a read of the copy is an error of this computer.
        match words {
            Err(KindleError::Database(error)) if conn.is_copy() => Err(KindleError::of_copy(error)),
            words => words,
        }
    }

    /// The words of the Vocabulary Builder that `conn` reads ([`KindleDevice::read_words`]).
    fn words_in(
        &self,
        conn: &rusqlite::Connection,
    ) -> Result<Option<Vec<DeviceWord>>, KindleError> {
        // True if the database has the plain table `table`. A virtual table, or a table with
        // a generated column, is an error: SQLite works out such values at each read, so a
        // crafted file of a few kilobytes could make values of a gigabyte. The real tables
        // of the Vocabulary Builder hold their values (`docs/security.md`).
        let has = |table: &str| -> Result<bool, KindleError> {
            let sql: Option<Option<String>> = conn
                .query_row(
                    "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1",
                    [table],
                    |r| Ok(lossy(r.get_ref(0)?)),
                )
                .optional()?;
            let Some(sql) = sql else {
                return Ok(false);
            };
            let virtual_table = sql
                .unwrap_or_default()
                .trim_start()
                .to_ascii_uppercase()
                .starts_with("CREATE VIRTUAL");
            let computed: i64 = conn.query_row(
                "SELECT COUNT(*) FROM pragma_table_xinfo(?1) WHERE hidden != 0",
                [table],
                |r| r.get(0),
            )?;
            if virtual_table || computed > 0 {
                return Err(KindleError::Invalid(format!(
                    // Not UI text: an error of the device file, for developers.
                    "the table {table} of the Vocabulary Builder has computed values"
                )));
            }
            Ok(true)
        };
        if !has("WORDS")? || !has("LOOKUPS")? {
            return Ok(None);
        }
        let mut books: HashMap<String, BookInfo> = HashMap::new();
        if has("BOOK_INFO")? {
            // The lengths come before the values: SQLite gets the length of a value from
            // the record without loading it. A row with a longer value is left out.
            let mut stmt = conn.prepare(
                "SELECT id, asin, guid, title FROM BOOK_INFO
                 WHERE id IS NOT NULL
                   AND octet_length(id) <= ?1
                   AND IFNULL(octet_length(asin), 0) <= ?1
                   AND IFNULL(octet_length(guid), 0) <= ?1
                   AND IFNULL(octet_length(title), 0) <= ?1
                 LIMIT ?2",
            )?;
            let rows = stmt.query_map([MAX_FIELD_BYTES as i64, MAX_WORDS as i64], |r| {
                Ok((
                    lossy(r.get_ref(0)?),
                    BookInfo {
                        asin: lossy(r.get_ref(1)?),
                        guid: lossy(r.get_ref(2)?),
                        title: lossy(r.get_ref(3)?),
                    },
                ))
            })?;
            for row in rows {
                if let (Some(id), info) = row? {
                    books.insert(id, info);
                }
            }
        }
        // A unique ID that two books of the device share names neither of them (`None`):
        // two Readwyn libraries give their books the same unique IDs, so the ASIN or the
        // title decides.
        let mut by_uid: HashMap<u32, Option<String>> = HashMap::new();
        let mut by_asin: HashMap<String, String> = HashMap::new();
        let mut by_title: HashMap<String, String> = HashMap::new();
        for path in crate::book_paths(&self.mount) {
            let Some(found) = header::read_header(&self.mount.join(&path)) else {
                continue;
            };
            if let Some(uid) = found.unique_id {
                add_unique(&mut by_uid, uid, &path);
            }
            if let Some(asin) = found.asin {
                by_asin.insert(asin, path.clone());
            }
            if let Some(title) = found.title {
                by_title.insert(ryn_device::nfc(&title), path.clone());
            }
        }
        let book_path = |key: &str| -> Option<String> {
            let info = books.get(key)?;
            let uid = info
                .guid
                .as_deref()
                .and_then(|g| g.rsplit(':').next())
                .and_then(|h| u32::from_str_radix(h, 16).ok());
            uid.and_then(|u| by_uid.get(&u).cloned().flatten())
                .or_else(|| by_asin.get(info.asin.as_deref()?).cloned())
                .or_else(|| {
                    by_title
                        .get(&ryn_device::nfc(info.title.as_deref()?))
                        .cloned()
                })
        };
        // A word longer than [`MAX_WORD_BYTES`], or a book key longer than
        // [`MAX_FIELD_BYTES`], is left out, and at most [`MAX_WORDS`] words are read, as for
        // the words of a Kobo (`docs/security.md`). The real database of the checks has 410
        // words, each a few dozen bytes.
        let mut stmt = conn.prepare(
            "SELECT w.word, l.book_key, MIN(COALESCE(l.timestamp, w.timestamp))
             FROM WORDS w JOIN LOOKUPS l ON l.word_key = w.id
             WHERE w.word IS NOT NULL
               AND octet_length(w.word) <= ?1
               AND IFNULL(octet_length(l.book_key), 0) <= ?2
               AND TRIM(w.word) != ''
             GROUP BY w.id ORDER BY 3 LIMIT ?3",
        )?;
        let limits = [
            MAX_WORD_BYTES as i64,
            MAX_FIELD_BYTES as i64,
            MAX_WORDS as i64,
        ];
        let rows = stmt.query_map(limits, |r| {
            Ok((
                utf8(r.get_ref(0)?),
                lossy(r.get_ref(1)?),
                time(r.get_ref(2)?),
            ))
        })?;
        let mut words = Vec::new();
        for row in rows {
            // A word that is not UTF-8 is left out: its letters are not known.
            let (Some(text), book, created) = row? else {
                continue;
            };
            let text = text.trim();
            if text.is_empty() {
                continue;
            }
            let volume = book
                .as_deref()
                .and_then(book_path)
                .map(|p| volume_id(&p))
                .unwrap_or_default();
            words.push(DeviceWord {
                text: text.to_owned(),
                volume_id: volume,
                dict_suffix: None,
                created,
            });
        }
        Ok(Some(words))
    }
}

/// Adds `path` under the unique ID `uid`. An ID that another path has already names no
/// book.
fn add_unique(map: &mut HashMap<u32, Option<String>>, uid: u32, path: &str) {
    map.entry(uid)
        .and_modify(|found| {
            if found.as_deref() != Some(path) {
                *found = None;
            }
        })
        .or_insert_with(|| Some(path.to_owned()));
}

#[cfg(test)]
#[path = "vocab_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "vocab_shared_unique_id_tests.rs"]
mod vocab_shared_unique_id_tests;

#[cfg(test)]
#[path = "vocab_hostile_values_tests.rs"]
mod vocab_hostile_values_tests;
