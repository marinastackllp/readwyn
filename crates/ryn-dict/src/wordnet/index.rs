//! The index of Open English WordNet on this computer: an SQLite file that the download
//! builds once from the WN-LMF file.
//!
//! - Each lexical entry of the file (one lemma, one part of speech) is one row of
//!   `entries`: the key of its word ([`ryn_api::word_key`]), its class of part of speech
//!   (`n`, `v`, `a`, `r`), and a record of the parts that the lookup shows, as deflated
//!   JSON.
//! - Each irregular form of an entry ("gave" of "give") is one row of `forms`: the key of
//!   the form and the headword of its entry.
//! - An index on each key finds the rows of a word in a few B-tree pages, so a lookup
//!   reads no more than it needs.
//! - The table `meta` holds the format version ([`FORMAT`]). An index of another version is
//!   not used: Open English WordNet is `NotDownloaded`, and the user downloads it again.
//!   The app has no migration of an index.
//! - The index is not a log. It is derived from the download, like a cache. It is in
//!   `Application Support`, not in `Caches`: macOS can delete `Caches`, and the build of the
//!   index takes time.
//! - The build reads the file with the bounds of [`super::lmf`]. The synsets come after
//!   the entries in the file, so the build keeps the entries, their senses, and the
//!   `derivation` links of the senses in temporary tables of its connection, and writes
//!   the records when the file ends. The irregular forms need no synset: the build writes
//!   them into `forms` at once.

use ryn_text::text;
use std::collections::HashSet;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use rusqlite::{Connection, OpenFlags, OptionalExtension, Transaction, params};
use ryn_api::fault::Fault;
use serde::{Deserialize, Serialize};

use super::lmf::{self, Item, LexEntry, Pronunciation};

/// The version of the index format. An index of another version is not available: the
/// user downloads Open English WordNet again.
pub const FORMAT: &str = "1";

/// The most derived words that the record of one entry keeps. The build keeps the first
/// of them in the order of the links and leaves out the rest. So a file with many
/// `derivation` links of one entry cannot make its record, or its lookup, long. The 2026
/// edition has at most 8 derived words in one entry ("propel", "ascend", "arbor"): every
/// real entry keeps all of them.
pub(crate) const DERIVED: usize = 20;

/// The longest record, as JSON, that the index keeps. A longer record is left out of the build,
/// and a longer stored record is not read. The record of the longest real entry ("break",
/// verb, 59 senses) is under 20 KB.
pub(crate) const RECORD_BYTES: usize = 1 << 20;

/// The most lexical entries of the English lexicons of the file. More fail the build. The
/// 2026 edition has 136,018.
pub(crate) const ENTRIES: u64 = 1_000_000;

/// The most synsets of the English lexicons of the file. More fail the build. The 2026
/// edition has 107,535.
pub(crate) const SYNSETS: u64 = 1_000_000;

/// The most rows of the senses, the irregular forms, and the `derivation` links of the
/// English lexicons of the file together, for the whole build. More fail the build. The
/// 2026 edition has 185,181 senses, 4,473 forms, and 73,518 links: 263,172 rows together.
pub(crate) const ROWS: u64 = 2_000_000;

/// The most bytes of the definitions, the examples, the derived words, and the irregular forms
/// with their headwords that the build copies for all the entries together. More fail the
/// build: a small file whose entries share one long text would otherwise write hundreds of
/// gigabytes. The records of the 2026 edition hold 21,717,825 bytes of JSON.
pub(crate) const TEXT: u64 = 128 << 20;

/// One lexical entry of Open English WordNet, as the index keeps it: what the lookup shows.
/// The headword (`writtenForm` of `Lemma`), the part of speech, one pronunciation
/// ([`pronunciation`]), the senses, and up to [`DERIVED`] derived words. A sense keeps the
/// `Definition` of its synset and the first `Example` of the synset, without its
/// `dc:source`. The derived words are the headwords of the `derivation` targets of all the
/// senses, without duplicates, with their parts of speech. The record leaves out the other
/// relations, the other examples, and the synsets without a sense of the entry.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub(crate) struct Record {
    #[serde(rename = "w")]
    pub word: String,
    /// The part of speech of the file: `n`, `v`, `a`, `s`, `r`.
    #[serde(rename = "p")]
    pub pos: String,
    #[serde(rename = "i", default, skip_serializing_if = "Option::is_none")]
    pub ipa: Option<String>,
    #[serde(rename = "s", default)]
    pub senses: Vec<RecordSense>,
    #[serde(rename = "d", default, skip_serializing_if = "Vec::is_empty")]
    pub derived: Vec<Derived>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub(crate) struct RecordSense {
    /// The definition of the synset.
    #[serde(rename = "t")]
    pub text: String,
    /// The first example of the synset.
    #[serde(rename = "x", default, skip_serializing_if = "Option::is_none")]
    pub example: Option<String>,
}

/// A word derived from the headword, with its part of speech of the file.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub(crate) struct Derived {
    #[serde(rename = "w")]
    pub word: String,
    #[serde(rename = "p")]
    pub pos: String,
}

/// The class of a part of speech of the file, as the rules of the base forms use it: a
/// satellite adjective (`s`) is an adjective (`a`).
pub(crate) fn class(pos: &str) -> &str {
    if pos == "s" { "a" } else { pos }
}

/// The pronunciation of an entry: the one without a variety, else the one of `US`, else
/// the first.
fn pronunciation(list: &[Pronunciation]) -> Option<String> {
    list.iter()
        .find(|p| p.variety.is_none())
        .or_else(|| list.iter().find(|p| p.variety.as_deref() == Some("US")))
        .or_else(|| list.first())
        .map(|p| p.text.clone())
}

/// The message of an error of SQLite: the message of the fault of the computer if the
/// error is one, else `dict-wordnet-not-saved`, and the words of SQLite go to the log.
/// SQLite says "disk I/O error" for a full disk, a missing permission, and a folder that
/// is gone alike: the caller finds the cause with a probe of the folder.
fn sql(error: rusqlite::Error) -> String {
    let fault = match &error {
        rusqlite::Error::SqliteFailure(failure, _) => Fault::of_sqlite(failure.extended_code),
        _ => None,
    };
    match fault {
        Some(fault) => fault.message(),
        None => {
            log::warn!("the index of Open English WordNet: {error}");
            text!("dict-wordnet-not-saved").to_owned()
        }
    }
}

/// The message of an error of a file: the message of the fault of the computer if the
/// error is one, else `dict-wordnet-not-saved`, and the words of the system go to the log.
fn file_error(path: &Path, error: &io::Error) -> String {
    Fault::of_io(path, error).map_or_else(
        || {
            log::warn!(
                "the index of Open English WordNet: {}: {error}",
                path.display()
            );
            text!("dict-wordnet-not-saved").to_owned()
        },
        Fault::message,
    )
}

/// Builds the index at `path` from the WN-LMF file `data` (XML, plain or gzip). It writes a
/// file next to `path` and puts it in place only when it is complete and on the disk. It
/// returns the number of entries. The build reads the lexicons with `language` `en` (or
/// `en-` and a region) and skips the others. A file without an English lexicon, or without
/// an entry in it, fails the build with `dict-wordnet-no-english`. The folder of `path`
/// must exist: the build never makes it. If the build fails, the file next to `path`
/// goes, and the index that was there stays.
///
/// The rename reaches the disk with a checked sync of the folder. If that sync fails (a
/// disk error, a full disk), the build fails: after a power loss, the index could be the
/// old one or none, so the build never says that it worked.
pub(crate) fn build(data: &mut dyn Read, path: &Path) -> Result<u64, String> {
    build_with(data, path, ryn_api::fs_temp::sync_folder_checked)
}

/// [`build`] with `sync_folder` as the sync of the folder after the rename.
fn build_with(
    data: &mut dyn Read,
    path: &Path,
    sync_folder: fn(&Path) -> io::Result<()>,
) -> Result<u64, String> {
    build_within(data, path, sync_folder, BOUNDS)
}

/// [`build_with`] with `bounds` in place of [`BOUNDS`].
fn build_within(
    data: &mut dyn Read,
    path: &Path,
    sync_folder: fn(&Path) -> io::Result<()>,
    bounds: Bounds,
) -> Result<u64, String> {
    let folder = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty());
    if folder.is_some_and(|folder| !folder.is_dir()) {
        return Err(Fault::FolderGone.message());
    }
    let part = part_path(path);
    let result = build_at(data, &part, bounds).and_then(|entries| {
        // The data of the build reaches the disk before the rename: a power loss cannot
        // leave a part of an index under the real name.
        // A sync needs a handle that can write (Windows: `FlushFileBuffers`).
        fs::OpenOptions::new()
            .write(true)
            .open(&part)
            .and_then(|file| file.sync_all())
            .map_err(|e| file_error(&part, &e))?;
        fs::rename(&part, path).map_err(|e| file_error(path, &e))?;
        if let Some(folder) = folder {
            sync_folder(folder).map_err(|e| file_error(folder, &e))?;
        }
        Ok(entries)
    });
    if result.is_err() {
        let _ = fs::remove_file(&part);
    }
    result
}

/// The file of a build of the index at `path`: a temporary file of this process beside it
/// ([`ryn_api::fs_temp::temporary_name`]), written with the journal off and synced before
/// its rename. Two builds at once (two copies of the app) write
/// two files, and each rename puts a whole index in place. A file that a stopped process
/// left goes with the sweep of the folder at the next start ([`super::WordNet::new`]).
fn part_path(path: &Path) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(ryn_api::fs_temp::temporary_name(&name))
}

/// The bounds of the counts of a build: [`ENTRIES`], [`SYNSETS`], [`ROWS`], and [`TEXT`], or
/// less in a test.
#[derive(Clone, Copy)]
struct Bounds {
    entries: u64,
    synsets: u64,
    rows: u64,
    text: u64,
}

const BOUNDS: Bounds = Bounds {
    entries: ENTRIES,
    synsets: SYNSETS,
    rows: ROWS,
    text: TEXT,
};

/// The counts of a build.
#[derive(Default)]
struct Counts {
    entries: u64,
    synsets: u64,
    rows: u64,
    text: u64,
}

impl Counts {
    fn add(count: &mut u64, by: u64, bound: u64) -> Result<(), String> {
        *count = count.saturating_add(by);
        if *count > bound {
            return Err(text!("dict-wordnet-too-many").to_owned());
        }
        Ok(())
    }
}

/// The tables of the build: in the temporary database of the connection, so they leave
/// with it. An ID names one row, the first of the file: a hostile file that repeats an ID
/// would otherwise multiply the rows of the joins in [`record_of`].
const BUILD_TABLES: &str = "
    CREATE TEMP TABLE lemmas (id INTEGER PRIMARY KEY, word TEXT NOT NULL,
        pos TEXT NOT NULL, ipa TEXT);
    CREATE TEMP TABLE senses (lemma INTEGER NOT NULL, synset TEXT NOT NULL);
    CREATE TEMP TABLE sense_ids (id TEXT PRIMARY KEY, lemma INTEGER NOT NULL);
    CREATE TEMP TABLE links (lemma INTEGER NOT NULL, target TEXT NOT NULL);
    CREATE TEMP TABLE synsets (id TEXT PRIMARY KEY, definition TEXT, example TEXT);";

/// Writes one lexical entry into the tables of the build.
fn keep_entry(
    transaction: &Transaction<'_>,
    entry: LexEntry,
    counts: &mut Counts,
    bounds: Bounds,
) -> Result<(), String> {
    let word = entry.word.trim();
    if word.is_empty() {
        return Ok(());
    }
    Counts::add(&mut counts.entries, 1, bounds.entries)?;
    let senses = entry.senses.len() as u64;
    let links: u64 = entry.senses.iter().map(|s| s.derived.len() as u64).sum();
    Counts::add(
        &mut counts.rows,
        senses + links + entry.forms.len() as u64,
        bounds.rows,
    )?;
    transaction
        .prepare_cached("INSERT INTO lemmas (word, pos, ipa) VALUES (?1, ?2, ?3)")
        .and_then(|mut insert| {
            insert.execute(params![
                word,
                entry.pos,
                pronunciation(&entry.pronunciations)
            ])
        })
        .map_err(sql)?;
    let lemma = transaction.last_insert_rowid();
    for form in &entry.forms {
        let key = ryn_api::word_key(form);
        if key.is_empty() {
            continue;
        }
        let length = key.len() + word.len();
        Counts::add(&mut counts.text, length as u64, bounds.text)?;
        transaction
            .prepare_cached("INSERT INTO forms (key, word) VALUES (?1, ?2)")
            .and_then(|mut insert| insert.execute(params![key, word]))
            .map_err(sql)?;
    }
    for sense in &entry.senses {
        transaction
            .prepare_cached("INSERT INTO senses (lemma, synset) VALUES (?1, ?2)")
            .and_then(|mut insert| insert.execute(params![lemma, sense.synset]))
            .map_err(sql)?;
        transaction
            .prepare_cached("INSERT OR IGNORE INTO sense_ids (id, lemma) VALUES (?1, ?2)")
            .and_then(|mut insert| insert.execute(params![sense.id, lemma]))
            .map_err(sql)?;
        for target in &sense.derived {
            transaction
                .prepare_cached("INSERT INTO links (lemma, target) VALUES (?1, ?2)")
                .and_then(|mut insert| insert.execute(params![lemma, target]))
                .map_err(sql)?;
        }
    }
    Ok(())
}

/// The record of the lemma `id` from the tables of the build. `None` for an entry without
/// a sense that has a definition, and for an entry whose senses are longer than
/// [`RECORD_BYTES`].
fn record_of(
    transaction: &Transaction<'_>,
    id: i64,
    word: String,
    pos: String,
    ipa: Option<String>,
    counts: &mut Counts,
    bounds: Bounds,
) -> Result<Option<Record>, String> {
    let mut senses_query = transaction
        .prepare_cached(
            "SELECT y.definition, y.example FROM senses s JOIN synsets y ON y.id = s.synset
             WHERE s.lemma = ?1 ORDER BY s.rowid",
        )
        .map_err(sql)?;
    let rows = senses_query
        .query_map([id], |row| {
            Ok((
                row.get::<_, Option<String>>(0)?,
                row.get::<_, Option<String>>(1)?,
            ))
        })
        .map_err(sql)?;
    let mut senses: Vec<RecordSense> = Vec::new();
    let mut bytes = 0;
    for (text, example) in rows.filter_map(Result::ok) {
        let length = [&text, &example]
            .into_iter()
            .flatten()
            .map(String::len)
            .sum::<usize>();
        Counts::add(&mut counts.text, length as u64, bounds.text)?;
        bytes += length;
        if bytes > RECORD_BYTES {
            return Ok(None);
        }
        if let Some(text) = text {
            senses.push(RecordSense { text, example });
        }
    }
    if senses.is_empty() {
        return Ok(None);
    }
    let mut derived_query = transaction
        .prepare_cached(
            "SELECT l.word, l.pos FROM links k JOIN sense_ids i ON i.id = k.target
             JOIN lemmas l ON l.id = i.lemma WHERE k.lemma = ?1 ORDER BY k.rowid",
        )
        .map_err(sql)?;
    let mut derived: Vec<Derived> = Vec::new();
    let mut seen: HashSet<Derived> = HashSet::new();
    let rows = derived_query
        .query_map([id], |row| {
            Ok(Derived {
                word: row.get(0)?,
                pos: row.get(1)?,
            })
        })
        .map_err(sql)?;
    for item in rows.filter_map(Result::ok) {
        if derived.len() >= DERIVED {
            break;
        }
        let length = item.word.len() + item.pos.len();
        Counts::add(&mut counts.text, length as u64, bounds.text)?;
        if item.word != word && seen.insert(item.clone()) {
            derived.push(item);
        }
    }
    Ok(Some(Record {
        word,
        pos,
        ipa,
        senses,
        derived,
    }))
}

fn build_at(data: &mut dyn Read, part: &Path, bounds: Bounds) -> Result<u64, String> {
    let _ = fs::remove_file(part);
    let mut db = Connection::open(part).map_err(sql)?;
    db.execute_batch(
        "PRAGMA journal_mode = OFF;
         PRAGMA synchronous = OFF;
         CREATE TABLE meta (name TEXT PRIMARY KEY, value TEXT NOT NULL);
         CREATE TABLE entries (key TEXT NOT NULL, class TEXT NOT NULL, data BLOB NOT NULL);
         CREATE TABLE forms (key TEXT NOT NULL, word TEXT NOT NULL);",
    )
    .map_err(sql)?;
    db.execute_batch(BUILD_TABLES).map_err(sql)?;
    let transaction = db.transaction().map_err(sql)?;
    let mut counts = Counts::default();
    let english = lmf::read(data, |item| match item {
        Item::Entry(entry) => keep_entry(&transaction, entry, &mut counts, bounds),
        Item::Synset(synset) => {
            Counts::add(&mut counts.synsets, 1, bounds.synsets)?;
            transaction
                .prepare_cached(
                    "INSERT OR IGNORE INTO synsets (id, definition, example) VALUES (?1, ?2, ?3)",
                )
                .and_then(|mut insert| {
                    insert.execute(params![synset.id, synset.definition, synset.example])
                })
                .map(|_| ())
                .map_err(sql)
        }
    })?;
    if !english {
        return Err(text!("dict-wordnet-no-english").to_owned());
    }
    transaction
        .execute_batch(
            "CREATE INDEX temp.senses_lemma ON senses (lemma);
             CREATE INDEX temp.links_lemma ON links (lemma);",
        )
        .map_err(sql)?;
    let mut entries = 0u64;
    {
        let mut lemmas = transaction
            .prepare("SELECT id, word, pos, ipa FROM lemmas ORDER BY id")
            .map_err(sql)?;
        let mut rows = lemmas.query([]).map_err(sql)?;
        let mut insert = transaction
            .prepare("INSERT INTO entries (key, class, data) VALUES (?1, ?2, ?3)")
            .map_err(sql)?;
        while let Some(row) = rows.next().map_err(sql)? {
            let id: i64 = row.get(0).map_err(sql)?;
            let word: String = row.get(1).map_err(sql)?;
            let pos: String = row.get(2).map_err(sql)?;
            let ipa: Option<String> = row.get(3).map_err(sql)?;
            let Some(record) = record_of(&transaction, id, word, pos, ipa, &mut counts, bounds)?
            else {
                continue;
            };
            let Some(data) = pack(&record) else {
                continue;
            };
            insert
                .execute(params![
                    ryn_api::word_key(&record.word),
                    class(&record.pos),
                    data
                ])
                .map_err(sql)?;
            entries += 1;
        }
    }
    if entries == 0 {
        return Err(text!("dict-wordnet-no-english").to_owned());
    }
    transaction
        .execute_batch(
            "CREATE INDEX entries_key ON entries (key);
             CREATE INDEX forms_key ON forms (key);",
        )
        .map_err(sql)?;
    transaction
        .execute(
            "INSERT INTO meta (name, value) VALUES ('format', ?1), ('entries', ?2)",
            params![FORMAT, entries.to_string()],
        )
        .map_err(sql)?;
    transaction.commit().map_err(sql)?;
    db.close().map_err(|(_, e)| sql(e))?;
    Ok(entries)
}

/// A record as deflated JSON. `None` if its JSON is longer than [`RECORD_BYTES`].
fn pack(record: &Record) -> Option<Vec<u8>> {
    let json = serde_json::to_vec(record).expect("a `Record` holds only text and lists");
    if json.len() > RECORD_BYTES {
        return None;
    }
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(&json).expect("a `Vec` takes every byte");
    Some(encoder.finish().expect("a `Vec` takes every byte"))
}

/// The record of deflated JSON. `None` if the JSON is not a record, or if it is longer
/// than [`RECORD_BYTES`].
fn unpack(data: &[u8]) -> Option<Record> {
    let mut json = Vec::new();
    DeflateDecoder::new(data)
        .take(RECORD_BYTES as u64 + 1)
        .read_to_end(&mut json)
        .ok()?;
    if json.len() > RECORD_BYTES {
        return None;
    }
    serde_json::from_slice(&json).ok()
}

pub(crate) struct Index {
    db: Connection,
}

impl Index {
    /// Opens the index at `path`. `None` if there is none, if it has another format, or if
    /// it does not read.
    pub fn open(path: &Path) -> Option<Index> {
        if !path.is_file() {
            return None;
        }
        Index::open_built(path).ok().flatten()
    }

    /// Opens the index at `path` that a build just made. `None` if it has another format.
    /// An error of the disk gives the message of its fault (`sql`).
    pub fn open_built(path: &Path) -> Result<Option<Index>, String> {
        let db = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(sql)?;
        let format: Option<String> = db
            .query_row("SELECT value FROM meta WHERE name = 'format'", [], |row| {
                row.get(0)
            })
            .optional()
            .map_err(sql)?;
        Ok((format.as_deref() == Some(FORMAT)).then_some(Index { db }))
    }

    /// The records of the words with key `key`, in the order of the file.
    pub fn records(&self, key: &str) -> Vec<Record> {
        let Ok(mut query) = self
            .db
            .prepare_cached("SELECT data FROM entries WHERE key = ?1 ORDER BY rowid")
        else {
            return Vec::new();
        };
        let Ok(rows) = query.query_map([key], |row| row.get::<_, Vec<u8>>(0)) else {
            return Vec::new();
        };
        rows.filter_map(Result::ok)
            .filter_map(|data| unpack(&data))
            .collect()
    }

    pub fn has(&self, key: &str) -> bool {
        self.db
            .prepare_cached("SELECT 1 FROM entries WHERE key = ?1 LIMIT 1")
            .and_then(|mut query| query.exists([key]))
            .unwrap_or(false)
    }

    /// Whether the index has the word with key `key` in the class of part of speech
    /// `class` ([`class`]).
    pub fn has_in(&self, key: &str, class: &str) -> bool {
        self.db
            .prepare_cached("SELECT 1 FROM entries WHERE key = ?1 AND class = ?2 LIMIT 1")
            .and_then(|mut query| query.exists([key, class]))
            .unwrap_or(false)
    }

    /// The headwords whose irregular form has the key `key`, in the order of the file:
    /// "give" for "gave".
    pub fn lemmas_of_form(&self, key: &str) -> Vec<String> {
        let Ok(mut query) = self
            .db
            .prepare_cached("SELECT word FROM forms WHERE key = ?1 ORDER BY rowid")
        else {
            return Vec::new();
        };
        let Ok(rows) = query.query_map([key], |row| row.get::<_, String>(0)) else {
            return Vec::new();
        };
        let mut words: Vec<String> = Vec::new();
        for word in rows.filter_map(Result::ok) {
            if !words.contains(&word) {
                words.push(word);
            }
        }
        words
    }
}

#[cfg(test)]
#[path = "index_record_size_limit_tests.rs"]
mod index_record_size_limit_tests;

#[cfg(test)]
#[path = "index_web_page_tests.rs"]
mod index_web_page_tests;

#[cfg(test)]
#[path = "index_faults_tests.rs"]
mod index_faults_tests;

#[cfg(test)]
#[path = "index_folder_sync_tests.rs"]
mod index_folder_sync_tests;

#[cfg(test)]
#[path = "index_two_builds_tests.rs"]
mod index_two_builds_tests;

#[cfg(test)]
#[path = "index_hostile_file_tests.rs"]
mod index_hostile_file_tests;
