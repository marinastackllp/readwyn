//! Readwyn never writes this database: no device confirmed that the Kindle shows a row that another
//! program adds, and the cloud sync can replace such a row.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use rusqlite::types::ValueRef;
use rusqlite::{OpenFlags, OptionalExtension};
use ryn_api::Timestamp;
use ryn_device::calibre::CalibreIndex;
use ryn_device::database::{ReadConnection, ReadError};
use ryn_device::titles::{NamedBook, TitleRule, by_title, shares_an_author, title_key};
use ryn_device::words::{DeviceWord, MAX_FIELD_BYTES, MAX_WORD_BYTES, MAX_WORDS};

use crate::header::BookHeader;
use crate::{KindleDevice, KindleError};

pub const VOCAB_DB: &str = "system/vocabulary/vocab.db";

pub fn is_vocab_file(relative: &str) -> bool {
    relative.to_ascii_lowercase().starts_with(VOCAB_DB)
}

/// The end of the year 9999, in milliseconds since 1970, so that no date of the app overflows.
const LATEST_TIME: i64 = 253_402_300_799_999;

/// The largest file of `vocab.db` that a read copies, so that its three copies stay under 100 MB. A
/// real database of 410 words has 280 KB, and SQLite checkpoints a `-wal` file at about 4 MiB.
pub const MAX_VOCAB_COPY: u64 = 30 << 20;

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

fn utf8(value: ValueRef<'_>) -> Option<String> {
    match value {
        ValueRef::Text(bytes) => std::str::from_utf8(bytes).ok().map(str::to_owned),
        _ => None,
    }
}

fn lossy(value: ValueRef<'_>) -> Option<String> {
    match value {
        ValueRef::Text(bytes) => Some(String::from_utf8_lossy(bytes).into_owned()),
        _ => None,
    }
}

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
    authors: Option<String>,
}

impl BookInfo {
    fn has_title_of(&self, book: &BookHeader) -> bool {
        let title = title_key(self.title.as_deref().unwrap_or_default());
        title.is_empty() || book.title.as_deref().map(title_key) == Some(title)
    }

    fn has_author_of(&self, book: &BookHeader) -> bool {
        let authors = self.authors.as_deref().unwrap_or_default();
        shares_an_author(authors, &book.authors)
    }
}

fn volume_id(path: &str) -> String {
    format!("{}{path}", ryn_device::CONTENT_PREFIX)
}

impl KindleDevice {
    pub fn read_words(&self) -> Result<Option<Vec<DeviceWord>>, KindleError> {
        // Check the links on the real path of the mount: a linked folder above the device (`/var`
        // on macOS) is no link of the device.
        let mount = std::fs::canonicalize(&self.mount).map_err(crate::read_error(&self.mount))?;
        let Some(path) = ryn_device::files::database_file(&mount, VOCAB_DB)? else {
            return Ok(None);
        };
        let conn = open(&path)?;
        let words = self.words_in(&conn);
        match words {
            Err(KindleError::Database(error)) if conn.is_copy() => Err(KindleError::of_copy(error)),
            words => words,
        }
    }

    fn words_in(
        &self,
        conn: &rusqlite::Connection,
    ) -> Result<Option<Vec<DeviceWord>>, KindleError> {
        // SQLite works out the values of a virtual table or a generated column at each read: a
        // crafted file of a few kilobytes could make values of a gigabyte.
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
        let mut books: BTreeMap<String, BookInfo> = BTreeMap::new();
        if has("BOOK_INFO")? {
            let has_authors: bool = conn.query_row(
                "SELECT EXISTS (SELECT 1 FROM pragma_table_xinfo('BOOK_INFO')
                 WHERE name = 'authors' COLLATE NOCASE)",
                [],
                |r| r.get(0),
            )?;
            let authors = if has_authors { "authors" } else { "NULL" };
            // SQLite gets the length of a value from the record without loading it.
            let mut stmt = conn.prepare(&format!(
                "SELECT id, asin, guid, title, {authors} FROM BOOK_INFO
                 WHERE id IS NOT NULL
                   AND octet_length(id) <= ?1
                   AND IFNULL(octet_length(asin), 0) <= ?1
                   AND IFNULL(octet_length(guid), 0) <= ?1
                   AND IFNULL(octet_length(title), 0) <= ?1
                   AND IFNULL(octet_length({authors}), 0) <= ?1
                 LIMIT ?2"
            ))?;
            let rows = stmt.query_map([MAX_FIELD_BYTES as i64, MAX_WORDS as i64], |r| {
                Ok((
                    lossy(r.get_ref(0)?),
                    BookInfo {
                        asin: lossy(r.get_ref(1)?),
                        guid: lossy(r.get_ref(2)?),
                        title: lossy(r.get_ref(3)?),
                        authors: lossy(r.get_ref(4)?),
                    },
                ))
            })?;
            for row in rows {
                if let (Some(id), info) = row? {
                    books.insert(id, info);
                }
            }
        }
        // Two Readwyn libraries give their books the same unique IDs, so a shared ID names neither
        // book (`None`).
        let mut by_uid: HashMap<u32, Option<String>> = HashMap::new();
        let mut by_asin: HashMap<String, String> = HashMap::new();
        let mut named: Vec<NamedBook> = Vec::new();
        let mut seen: HashSet<(String, Vec<String>)> = HashSet::new();
        let mut headers: HashMap<String, BookHeader> = HashMap::new();
        let mut finder = ryn_device::files::FileFinder::new();
        let entries = self.calibre_books();
        let calibre = CalibreIndex::new(&entries);
        let mut all: Vec<NamedBook> = Vec::new();
        for path in crate::book_paths(&self.mount) {
            let header = self.header_with(&path, &mut finder).ok().flatten();
            all.push(crate::named_book(&calibre, &path, header.clone()));
            let Some(found) = header else {
                continue;
            };
            if let Some(uid) = found.unique_id {
                add_unique(&mut by_uid, uid, &path);
            }
            if let Some(asin) = &found.asin {
                by_asin.insert(asin.clone(), path.clone());
            }
            // `by_title` gives nothing to two books that fit, but two copies of one book are one
            // book.
            if let Some(title) = &found.title
                && (found.authors.is_empty()
                    || seen.insert((title_key(title), found.authors.clone())))
            {
                named.push(NamedBook {
                    path: path.clone(),
                    names: vec![title.clone()],
                    authors: found.authors.clone(),
                });
            }
            headers.insert(path, found);
        }
        let rows: Vec<(&String, &BookInfo)> = books.iter().collect();
        let paths_by_title = |books: &[NamedBook], rule| -> HashMap<&String, String> {
            let titled = by_title(
                &rows,
                |(_, info)| {
                    let title = info.title.as_deref().unwrap_or_default();
                    (title, info.authors.as_deref())
                },
                books,
                rule,
            );
            let found = titled.found.into_iter();
            found
                .flat_map(|(path, rows)| rows.into_iter().map(move |(key, _)| (*key, path.clone())))
                .collect()
        };
        let of_title = paths_by_title(&named, TitleRule::Whole);
        // A KFX book has no header. Every book takes part, as for the clippings, so that the
        // longest title wins.
        let mut without_header = paths_by_title(&all, TitleRule::Start);
        without_header.retain(|_, path| !headers.contains_key(path));
        let path_of = |key: &String, info: &BookInfo| -> Option<&String> {
            let uid = info
                .guid
                .as_deref()
                .and_then(|g| g.rsplit(':').next())
                .and_then(|h| u32::from_str_radix(h, 16).ok());
            let of_uid = uid.and_then(|u| by_uid.get(&u)?.as_ref());
            of_uid
                .filter(|path| info.has_title_of(&headers[*path]))
                .or_else(|| by_asin.get(info.asin.as_deref()?))
                .or_else(|| of_title.get(key))
                // A send with new details gives the book on the Kindle another title.
                .or_else(|| of_uid.filter(|path| info.has_author_of(&headers[*path])))
                .or_else(|| without_header.get(key))
        };
        let volumes: HashMap<&str, String> = books
            .iter()
            .filter_map(|(key, info)| Some((key.as_str(), volume_id(path_of(key, info)?))))
            .collect();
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
            let (Some(text), book, created) = row? else {
                continue;
            };
            let text = text.trim();
            if text.is_empty() {
                continue;
            }
            let volume = book
                .as_deref()
                .and_then(|key| volumes.get(key).cloned())
                .unwrap_or_default();
            let title = book
                .as_deref()
                .and_then(|key| books.get(key)?.title.clone());
            words.push(DeviceWord {
                text: text.to_owned(),
                volume_id: volume,
                book_title: title,
                dict_suffix: None,
                created,
            });
        }
        Ok(Some(words))
    }
}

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
