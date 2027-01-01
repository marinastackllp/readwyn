use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::{Connection, OpenFlags, OptionalExtension, Transaction, params, params_from_iter};
use ryn_api::{
    Annotation, AnnotationAnchor, AnnotationContext, AnnotationKind, AnnotationLocation,
    BookDetail, BookId, BookKind, BookOrigin, BookQuery, BookRow, BookSection, BookVoice, Bookmark,
    FacetValue, Facets, FileInfo, Filter, Format, Genre, HighlightColor, LibraryId, MetadataFetch,
    ReadOutcome, ReadRecord, ReadingStatus, Rgb, SeriesRef, ServiceBookState, ServiceProgress,
    ServiceProgressSent, ServiceReview, SortKey, StatusFilter, Timestamp, VoiceSource, same_review,
};

use crate::StoreError;
use crate::author_sort::author_sort_key;
use crate::blob::{BlobRef, BlobStore, is_not_regular};
use crate::event::Event;
use crate::log::LogRecord;

mod device_time;
mod health;
mod reading_stats;
mod shown;
mod smart;
pub use device_time::DeviceTime;
use device_time::{device_times, set_time_spent};
pub use health::{HealthRow, NotDuplicateMarks, StoredConversion, StoredFormat, UncheckedFile};
pub use reading_stats::{StatsBook, StatsHighlight, StatsRead, StatsSession};
pub use shown::{MAX_NAME_CHARS, name as shown_name};
pub use smart::{BookScope, SmartSql, smart_sql};

/// Increase this number when the schema or the projection changes: the app then rebuilds the cache
/// from the log.
pub const SCHEMA_VERSION: i64 = 56;

/// A larger ID in a hostile record would leave no IDs for the new books of the library.
pub const MAX_BOOK_ID: u64 = 1 << 40;

/// The most seconds of one value of a record, 100 years: a sum stays far from the overflow of an
/// `i64`.
pub const MAX_SECONDS: u64 = 100 * 365 * 24 * 60 * 60;

/// The most words or pages of one sample: more than 100 years at 1,000 words per minute.
pub const MAX_SAMPLE_AMOUNT: u64 = 100_000_000_000;

/// A caller can turn these seconds into milliseconds in an `i64`.
const MAX_SAMPLE_SUM: f64 = (1u64 << 50) as f64;

fn in_range(books: &[BookId]) -> Vec<BookId> {
    books
        .iter()
        .copied()
        .filter(|b| b.0 <= MAX_BOOK_ID)
        .collect()
}

fn capped(value: u64, max: u64) -> i64 {
    clamp_i64(value.min(max))
}

fn clamp_i64(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn clamp_u64(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

fn clamp_u32(value: i64) -> u32 {
    u32::try_from(value.max(0)).unwrap_or(u32::MAX)
}

/// The longest source of a progress: a device key is a kind and a UUID, far shorter.
const MAX_PROGRESS_SOURCE: usize = 128;

fn progress_source(source: Option<&str>) -> Option<&str> {
    source.filter(|s| {
        s.len() <= MAX_PROGRESS_SOURCE && (s.starts_with("kobo:") || s.starts_with("kindle:"))
    })
}

fn clamp_f32(value: f64) -> f32 {
    if value.is_nan() {
        return 0.0;
    }
    value.clamp(f64::from(f32::MIN), f64::from(f32::MAX)) as f32
}

fn book_key(book: BookId) -> i64 {
    clamp_i64(book.0)
}

fn book_id(r: &rusqlite::Row<'_>, column: usize) -> rusqlite::Result<BookId> {
    let id: i64 = r.get(column)?;
    u64::try_from(id)
        .map(BookId)
        .map_err(|_| rusqlite::Error::IntegralValueOutOfRange(column, id))
}

fn sample_sum(total: f64) -> u64 {
    if total.is_nan() {
        return 0;
    }
    total.clamp(0.0, MAX_SAMPLE_SUM) as u64
}

const CACHE_KIB: i64 = 8 * 1024;

const MMAP_BYTES: i64 = 256 * 1024 * 1024;

const WAL_PAGES: i64 = 128;

const FULL_SCAN_ROWS: usize = if cfg!(test) { 20 } else { 500 };

/// In the macOS VM after a pause of 300 ms, the list of 10,000 books took 33 to 37 ms on one
/// connection and 18 to 21 ms in 4 parts.
const PARALLEL_ROWS: usize = if cfg!(test) { 40 } else { 2_000 };

const LIST_HELPERS: usize = 3;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnnotationCapture {
    pub context: Option<AnnotationContext>,
    pub anchor: Option<AnnotationAnchor>,
    pub location: Option<AnnotationLocation>,
}

const CAPTURE_COLUMNS: &str = "context_before, context_after, context_notes, anchor_chapter, \
    anchor_start, anchor_end, book_position, print_page, anchor_rules, anchor_hash, \
    anchor_before, anchor_after";

const ANNOTATION_COLUMNS: &str =
    // Not UI text: the columns of an SQL query.
    "id, kind, text, note, chapter_title, chapter_index, chapter_progress, created, modified";

fn place_at(r: &rusqlite::Row<'_>, first: usize) -> rusqlite::Result<ryn_api::ReadingPosition> {
    Ok(ryn_api::ReadingPosition {
        chapter: r.get(first)?,
        offset: r.get(first + 1)?,
        block: r.get(first + 2)?,
    })
}

/// The query selects [`ANNOTATION_COLUMNS`], [`CAPTURE_COLUMNS`], `source`, and `color`, in this
/// order.
fn annotation_row(r: &rusqlite::Row) -> rusqlite::Result<Annotation> {
    let captured = capture(r, 9)?;
    Ok(Annotation {
        id: r.get(0)?,
        source: r.get(21)?,
        color: r
            .get::<_, Option<String>>(22)?
            .and_then(|c| color_from_str(&c))
            .unwrap_or_default(),
        kind: if r.get::<_, String>(1)? == "note" {
            AnnotationKind::Note
        } else {
            AnnotationKind::Highlight
        },
        text: r.get(2)?,
        note: r.get(3)?,
        chapter_title: r.get(4)?,
        chapter_index: r.get::<_, Option<u32>>(5)?,
        chapter_progress: clamp_f32(r.get(6)?),
        created: r.get::<_, Option<i64>>(7)?.map(Timestamp),
        modified: r.get::<_, Option<i64>>(8)?.map(Timestamp),
        context: captured.context,
        anchor: captured.anchor,
        location: captured.location,
        page: None,
    })
}

fn capture(r: &rusqlite::Row, first: usize) -> rusqlite::Result<AnnotationCapture> {
    let notes: Option<String> = r.get(first + 2)?;
    let context = match (
        r.get::<_, Option<String>>(first)?,
        r.get::<_, Option<String>>(first + 1)?,
    ) {
        (Some(before), Some(after)) => Some(AnnotationContext {
            before,
            after,
            notes: notes
                .and_then(|n| serde_json::from_str(&n).ok())
                .unwrap_or_default(),
        }),
        _ => None,
    };
    let anchor = match (
        r.get::<_, Option<String>>(first + 3)?,
        r.get::<_, Option<u32>>(first + 4)?,
        r.get::<_, Option<u32>>(first + 5)?,
        r.get::<_, Option<u32>>(first + 8)?,
        r.get::<_, Option<String>>(first + 9)?,
        r.get::<_, Option<String>>(first + 10)?,
        r.get::<_, Option<String>>(first + 11)?,
    ) {
        (
            Some(chapter),
            Some(start),
            Some(end),
            Some(rules),
            Some(book_hash),
            Some(before),
            Some(after),
        ) => Some(AnnotationAnchor {
            chapter,
            start,
            end,
            rules,
            book_hash,
            before,
            after,
        }),
        _ => None,
    };
    let location = r
        .get::<_, Option<f64>>(first + 6)?
        .map(|position| -> rusqlite::Result<AnnotationLocation> {
            Ok(AnnotationLocation {
                position: clamp_f32(position),
                print_page: r.get(first + 7)?,
            })
        })
        .transpose()?;
    Ok(AnnotationCapture {
        context,
        anchor,
        location,
    })
}

fn color_name(color: HighlightColor) -> &'static str {
    match color {
        HighlightColor::Yellow => "yellow",
        HighlightColor::Pink => "pink",
        HighlightColor::Blue => "blue",
        HighlightColor::Green => "green",
    }
}

fn color_from_str(name: &str) -> Option<HighlightColor> {
    HighlightColor::ALL
        .into_iter()
        .find(|c| color_name(*c) == name)
}

/// SQLite uses the partial index `annotations_noted` only for a query with the same term, so each
/// count of notes takes its text from here, without a table name.
macro_rules! noted {
    () => {
        "trim(COALESCE(note, '')) != ''"
    };
}

const SCHEMA: &str = concat!(
    r#"
CREATE TABLE applied (seq INTEGER NOT NULL);
CREATE TABLE segments (name TEXT PRIMARY KEY, len INTEGER NOT NULL);
CREATE TABLE books (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    sort_title TEXT NOT NULL,
    author_sort TEXT,
    search TEXT NOT NULL,
    added_at INTEGER NOT NULL,
    removed INTEGER NOT NULL DEFAULT 0,
    series TEXT,
    series_index REAL,
    description TEXT,
    publisher TEXT,
    pubdate TEXT,
    page_count INTEGER,
    page_count_estimated INTEGER NOT NULL DEFAULT 0,
    word_count INTEGER,
    word_count_at INTEGER,
    metadata_sources TEXT,
    metadata_at INTEGER,
    voice_auto TEXT,
    voice_source TEXT,
    voice_rules INTEGER,
    voice_chosen TEXT,
    section_chosen TEXT,
    cover TEXT,
    cover_origin TEXT,
    spine TEXT,
    spine_origin TEXT,
    spine_width INTEGER,
    spine_height INTEGER,
    status TEXT,
    status_at INTEGER,
    rating INTEGER,
    rating_at INTEGER,
    review TEXT,
    review_at INTEGER,
    review_spoilers INTEGER NOT NULL DEFAULT 0,
    percent_read REAL,
    progress_at INTEGER,
    progress_source TEXT,
    last_read INTEGER,
    time_spent INTEGER,
    time_in_reader INTEGER NOT NULL DEFAULT 0,
    rest_estimate INTEGER,
    rest_estimate_at INTEGER,
    reading_changed_at INTEGER
);
CREATE INDEX books_added ON books (added_at);
-- The orders that the library opens with, the latest first (`list_sql`): SQLite walks
-- the index and sorts no rows. The columns of the expression make the second index
-- cover the query of the IDs.
CREATE INDEX books_list_added ON books (added_at DESC, sort_title, id) WHERE removed = 0;
CREATE INDEX books_list_recent ON books
    (MAX(added_at, COALESCE(last_read, added_at)) DESC, sort_title, id, added_at, last_read)
    WHERE removed = 0;
CREATE INDEX books_rating ON books (rating);
CREATE INDEX books_last_read ON books (last_read);
CREATE INDEX books_percent ON books (percent_read);
CREATE INDEX books_title ON books (sort_title);
CREATE INDEX books_author ON books (author_sort);
CREATE INDEX books_status ON books (status);
CREATE INDEX books_series ON books (series);
CREATE TABLE authors (book INTEGER NOT NULL, pos INTEGER NOT NULL, name TEXT NOT NULL,
    PRIMARY KEY (book, pos));
CREATE INDEX authors_name ON authors (name);
CREATE TABLE languages (book INTEGER NOT NULL, pos INTEGER NOT NULL, lang TEXT NOT NULL,
    PRIMARY KEY (book, pos));
CREATE INDEX languages_lang ON languages (lang);
CREATE TABLE shelves (book INTEGER NOT NULL, shelf TEXT NOT NULL, PRIMARY KEY (book, shelf));
CREATE INDEX shelves_shelf ON shelves (shelf);
CREATE TABLE identifiers (book INTEGER NOT NULL, scheme TEXT NOT NULL, value TEXT NOT NULL,
    PRIMARY KEY (book, scheme));
CREATE TABLE genres (book INTEGER NOT NULL, pos INTEGER NOT NULL, genre TEXT NOT NULL,
    PRIMARY KEY (book, pos));
CREATE TABLE tags (book INTEGER NOT NULL, pos INTEGER NOT NULL, tag TEXT NOT NULL,
    PRIMARY KEY (book, pos));
CREATE INDEX tags_tag ON tags (tag, book);
CREATE TABLE formats (book INTEGER NOT NULL, format TEXT NOT NULL, blob TEXT NOT NULL,
    size INTEGER NOT NULL, original_name TEXT, added_at INTEGER, PRIMARY KEY (book, format));
CREATE INDEX formats_blob ON formats (blob);
CREATE TABLE conversions (book INTEGER NOT NULL, source TEXT NOT NULL, blob TEXT,
    size INTEGER, converter INTEGER NOT NULL, failure TEXT, at INTEGER, notes TEXT,
    PRIMARY KEY (book, source));
CREATE INDEX conversions_blob ON conversions (blob);
CREATE TABLE reads (book INTEGER NOT NULL, number INTEGER NOT NULL, started INTEGER,
    finished INTEGER, outcome TEXT NOT NULL, rating INTEGER, PRIMARY KEY (book, number));
CREATE TABLE extra (book INTEGER NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL,
    PRIMARY KEY (book, key));
CREATE TABLE device_paths (book INTEGER NOT NULL, device TEXT NOT NULL, path TEXT NOT NULL,
    PRIMARY KEY (book, device));
CREATE INDEX device_paths_path ON device_paths (device, path);
CREATE TABLE annotations (book INTEGER NOT NULL, id TEXT NOT NULL, kind TEXT NOT NULL,
    text TEXT NOT NULL, note TEXT, chapter_title TEXT, chapter_index INTEGER,
    chapter_progress REAL NOT NULL, position TEXT NOT NULL, created INTEGER, modified INTEGER,
    source TEXT NOT NULL, context_before TEXT, context_after TEXT, context_notes TEXT,
    anchor_chapter TEXT, anchor_start INTEGER, anchor_end INTEGER, book_position REAL,
    print_page TEXT, anchor_rules INTEGER, anchor_hash TEXT, anchor_before TEXT,
    anchor_after TEXT, color TEXT, PRIMARY KEY (book, id));
CREATE TABLE bookmarks (book INTEGER NOT NULL, id TEXT NOT NULL, chapter TEXT NOT NULL,
    offset INTEGER NOT NULL, block INTEGER NOT NULL, title TEXT, text TEXT NOT NULL,
    created INTEGER NOT NULL,
    PRIMARY KEY (book, id));
CREATE TABLE smart_shelves (id TEXT PRIMARY KEY, name TEXT NOT NULL, rules TEXT NOT NULL);
CREATE TABLE devices (key TEXT PRIMARY KEY, model TEXT, volume TEXT NOT NULL,
    first_seen INTEGER NOT NULL, name TEXT);
CREATE TABLE syncs (peer TEXT NOT NULL, direction TEXT, changes INTEGER NOT NULL,
    unticked INTEGER NOT NULL, left_out INTEGER NOT NULL, at INTEGER NOT NULL);
CREATE INDEX syncs_at ON syncs (at);
CREATE TABLE reading_positions (book INTEGER PRIMARY KEY, chapter TEXT NOT NULL,
    offset INTEGER NOT NULL, block INTEGER NOT NULL, at INTEGER NOT NULL);
CREATE TABLE words (key TEXT PRIMARY KEY, term TEXT NOT NULL, library TEXT, book INTEGER,
    saved_at INTEGER NOT NULL);
CREATE INDEX words_saved ON words (saved_at);
CREATE TABLE service_synced (book INTEGER NOT NULL, service TEXT NOT NULL, at INTEGER NOT NULL,
    PRIMARY KEY (book, service));
CREATE TABLE service_reviews (book INTEGER NOT NULL, service TEXT NOT NULL,
    updated INTEGER NOT NULL, PRIMARY KEY (book, service));
CREATE TABLE service_base (book INTEGER NOT NULL, service TEXT NOT NULL, account TEXT,
    remote_id TEXT, status TEXT,
    shelves TEXT NOT NULL, rating INTEGER, review TEXT, review_spoilers INTEGER NOT NULL,
    read_at INTEGER, PRIMARY KEY (book, service));
CREATE TABLE service_progress (book INTEGER NOT NULL, service TEXT NOT NULL,
    account TEXT, remote_id TEXT, percent INTEGER NOT NULL, at INTEGER NOT NULL,
    PRIMARY KEY (book, service));
CREATE TABLE reading_time (book INTEGER NOT NULL, started INTEGER NOT NULL,
    seconds INTEGER NOT NULL, sample_words INTEGER NOT NULL, sample_seconds INTEGER NOT NULL,
    sample_pages INTEGER NOT NULL DEFAULT 0);
-- The device is '' for a time without an e-reader.
CREATE TABLE device_time (book INTEGER NOT NULL, device TEXT NOT NULL, seconds INTEGER NOT NULL,
    at INTEGER NOT NULL, PRIMARY KEY (book, device));
CREATE TABLE cover_colors (cover TEXT PRIMARY KEY, rgb INTEGER);
CREATE TABLE removed_ids (id INTEGER PRIMARY KEY);
CREATE TABLE not_duplicates (mark INTEGER NOT NULL, book INTEGER NOT NULL,
    PRIMARY KEY (mark, book));
CREATE TABLE merges (removed INTEGER PRIMARY KEY, kept INTEGER NOT NULL, at INTEGER NOT NULL);
CREATE TABLE ignored_findings (book INTEGER NOT NULL, check_id TEXT NOT NULL,
    PRIMARY KEY (book, check_id));
CREATE TABLE settled_covers (book INTEGER PRIMARY KEY, cover TEXT NOT NULL,
    sources TEXT NOT NULL);
CREATE TABLE text_prints (blob TEXT PRIMARY KEY, rules INTEGER NOT NULL, print TEXT);
CREATE TABLE file_checks (blob TEXT PRIMARY KEY, rules INTEGER NOT NULL, broken TEXT,
    drm INTEGER NOT NULL);
CREATE TABLE cover_sizes (cover TEXT PRIMARY KEY, width INTEGER, height INTEGER);
-- Each blob that a record of a book names, also in a record that a later record replaced:
-- compaction weighs these blobs (`Cache::blobs_of_removed_books`).
CREATE TABLE book_blobs (book INTEGER NOT NULL, blob TEXT NOT NULL, PRIMARY KEY (book, blob));
"#,
    "CREATE INDEX annotations_noted ON annotations (book, note) WHERE ",
    noted!(),
    ";\n",
    "CREATE INDEX annotations_dated ON annotations (book) WHERE created IS NOT NULL;\n"
);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredDevice {
    pub key: String,
    pub model: Option<String>,
    pub volume: String,
    pub first_seen: Timestamp,
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredSync {
    /// The device key, or `service:<id>` for a reading service.
    pub peer: String,
    pub direction: Option<ryn_api::SyncDirection>,
    pub changes: u32,
    pub unticked: u32,
    pub left_out: u32,
    pub at: Timestamp,
}

fn direction_name(direction: ryn_api::SyncDirection) -> &'static str {
    match direction {
        ryn_api::SyncDirection::FromDevice => "from-device",
        ryn_api::SyncDirection::ToDevice => "to-device",
    }
}

fn direction_from(name: &str) -> Option<ryn_api::SyncDirection> {
    match name {
        "from-device" => Some(ryn_api::SyncDirection::FromDevice),
        "to-device" => Some(ryn_api::SyncDirection::ToDevice),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceBase {
    pub account: Option<String>,
    pub state: ServiceBookState,
}

impl ServiceBase {
    pub fn new(account: &str, state: ServiceBookState) -> ServiceBase {
        ServiceBase {
            account: (!account.is_empty()).then(|| account.to_owned()),
            state,
        }
    }

    pub fn is_of(&self, account: &str) -> bool {
        self.account.as_deref().unwrap_or_default() == account
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredWord {
    pub term: String,
    pub library: Option<LibraryId>,
    pub book: Option<BookId>,
    pub saved_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GenreRow {
    pub id: BookId,
    pub section_chosen: Option<Genre>,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Library3dRow {
    pub id: BookId,
    pub title: String,
    pub authors: Vec<String>,
    pub series: Option<SeriesRef>,
    pub pubdate: Option<String>,
    pub page_count: Option<u32>,
    pub word_count: Option<u64>,
    pub cover: Option<BlobRef>,
    /// `None`: the cache has no colour yet. `Some(None)`: the cover does not decode.
    pub cover_color: Option<Option<Rgb>>,
    pub readable: bool,
    pub status: Option<ReadingStatus>,
    pub percent_read: Option<f32>,
    pub section_chosen: Option<Genre>,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
    pub language: Option<String>,
    pub spine: Option<BlobRef>,
    pub spine_origin: Option<ryn_api::SpineOrigin>,
    pub spine_size: Option<(u32, u32)>,
}

pub struct Cache {
    conn: Connection,
    path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ReadingState {
    pub status: Option<ReadingStatus>,
    pub status_at: Option<Timestamp>,
    pub rating: Option<u8>,
    pub rating_at: Option<Timestamp>,
    pub review: Option<String>,
    pub review_at: Option<Timestamp>,
    pub percent_read: Option<f32>,
    pub progress_at: Option<Timestamp>,
    pub progress_source: Option<String>,
    pub last_read: Option<Timestamp>,
    /// The time in the reader and the time on the e-readers together.
    pub time_spent: Option<u64>,
    pub time_in_reader: u64,
    pub device_time: Vec<DeviceTime>,
    pub rest_estimate: Option<u64>,
    pub changed_at: Option<Timestamp>,
    pub review_spoilers: bool,
    pub shelves: Vec<String>,
    pub reads: Vec<ReadRecord>,
}

static DAMAGE_REPORTS: AtomicU64 = AtomicU64::new(0);

/// It counts for all caches of the process: an error of SQLite does not name its file.
pub(crate) fn damage_reports() -> u64 {
    DAMAGE_REPORTS.load(Ordering::Relaxed)
}

fn is_damage(error: &rusqlite::Error) -> bool {
    matches!(
        error.sqlite_error_code(),
        Some(rusqlite::ErrorCode::NotADatabase | rusqlite::ErrorCode::DatabaseCorrupt)
    )
}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> StoreError {
        if is_damage(&error) {
            DAMAGE_REPORTS.fetch_add(1, Ordering::Relaxed);
        }
        StoreError::Cache(error)
    }
}

impl StoreError {
    pub(crate) fn is_damaged_cache(&self) -> bool {
        matches!(self, StoreError::Cache(error) if is_damage(error))
    }
}

impl Cache {
    /// The second value is `true` if the cache starts empty.
    pub fn open(path: &Path) -> Result<(Cache, bool), StoreError> {
        match Cache::open_files(path) {
            Err(error) if error.is_damaged_cache() => {
                remove_cache_files(path)?;
                Cache::open_files(path)
            }
            opened => opened,
        }
    }

    pub(crate) fn is_damaged(&self) -> bool {
        // `quick_check` does not find an index that lacks a row of its table.
        let found = self
            .conn
            .query_row("PRAGMA integrity_check(1)", [], |r| r.get::<_, String>(0));
        match found {
            Ok(found) => found != "ok",
            Err(error) => is_damage(&error),
        }
    }

    /// After an error, the cache has no table.
    pub(crate) fn make_again(&mut self) -> Result<(), StoreError> {
        // Windows deletes no file that this connection holds.
        self.conn = Connection::open_in_memory()?;
        remove_cache_files(&self.path)?;
        *self = Cache::open(&self.path)?.0;
        Ok(())
    }

    fn open_files(path: &Path) -> Result<(Cache, bool), StoreError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| StoreError::io(parent, e))?;
        }
        let existing = path.exists();
        let mut fresh = !existing;
        // Through the memory map, SQLite reads the file a page at a time, and each page that is not
        // in memory waits for the disk.
        if existing {
            let _ = ryn_api::fs_read_ahead::read_ahead(path, MMAP_BYTES.unsigned_abs());
        }
        let mut conn = Connection::open(path)?;
        // A test of a locked cache does not wait for the 5 s of `rusqlite`.
        #[cfg(test)]
        conn.busy_timeout(std::time::Duration::from_millis(50))?;
        if existing {
            // Another error fails the open and keeps the files: a lock, or a write-ahead log that
            // another program holds (Windows), is no cache to delete.
            if schema(&conn)? != Some(SCHEMA_VERSION) {
                drop(conn);
                remove_cache_files(path)?;
                conn = Connection::open(path)?;
                fresh = true;
            }
        }
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        // The app quits without a close: a small log costs the next open little.
        conn.pragma_update(None, "wal_autocheckpoint", WAL_PAGES)?;
        // After a kill or a crash, each later process reads through the log again: 144 ms for the
        // first list of 10,000 books, 41 ms after a checkpoint.
        let wal = path.with_extension("db-wal");
        if std::fs::metadata(&wal).is_ok_and(|m| m.len() > 0) {
            conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
        }
        // The books of a library of 10,000 books and their lists are about 6 MB. With the default 2
        // MB, each list read them from the file again.
        conn.pragma_update(None, "cache_size", -CACHE_KIB)?;
        // The first list of 10,000 books took 34 ms through the page cache and 25 ms through the
        // map, with a smaller footprint.
        conn.pragma_update(None, "mmap_size", MMAP_BYTES)?;
        smart::add_fold_function(&conn)?;
        if fresh {
            let tx = conn.transaction()?;
            tx.execute_batch(SCHEMA)?;
            tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
            tx.commit()?;
        }
        Ok((
            Cache {
                conn,
                path: path.to_owned(),
            },
            fresh,
        ))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn applied(&self) -> Result<u64, StoreError> {
        Ok(self
            .conn
            .query_row("SELECT seq FROM applied", [], |r| r.get::<_, i64>(0))
            .optional()?
            .unwrap_or(0) as u64)
    }

    pub fn applied_segments(&self) -> Result<HashMap<String, u64>, StoreError> {
        let mut stmt = self.conn.prepare("SELECT name, len FROM segments")?;
        let rows = stmt.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn apply(
        &mut self,
        records: &[LogRecord],
        marks: &[(String, u64)],
    ) -> Result<(), StoreError> {
        self.begin_write()?.apply(records, marks)
    }

    pub fn replace(
        &mut self,
        records: &[LogRecord],
        marks: &[(String, u64)],
    ) -> Result<(), StoreError> {
        let write = self.begin_write()?;
        write.clear()?;
        write.apply(records, marks)
    }

    /// `Immediate`: a locked cache fails here, before `Store::append` writes the records to the
    /// log.
    pub fn begin_write(&mut self) -> Result<CacheWrite<'_>, StoreError> {
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        Ok(CacheWrite { tx })
    }
}

pub struct CacheWrite<'a> {
    tx: Transaction<'a>,
}

impl CacheWrite<'_> {
    fn clear(&self) -> Result<(), StoreError> {
        let tables: Vec<String> = {
            let mut stmt = self
                .tx
                .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")?;
            stmt.query_map([], |r| r.get(0))?
                .collect::<Result<_, _>>()?
        };
        for table in tables {
            self.tx.execute(&format!("DELETE FROM {table}"), [])?;
        }
        Ok(())
    }

    pub fn apply(self, records: &[LogRecord], marks: &[(String, u64)]) -> Result<(), StoreError> {
        let tx = self.tx;
        let mut applied: u64 = tx
            .query_row("SELECT seq FROM applied", [], |r| r.get::<_, i64>(0))
            .optional()?
            .unwrap_or(0) as u64;
        for record in records {
            if record.seq <= applied {
                continue;
            }
            let out_of_range = record.event.book().is_some_and(|b| b.0 > MAX_BOOK_ID);
            if !out_of_range && let Some(event) = shown::shown(&record.event) {
                apply_event(&tx, &event, record.ts)?;
            }
            // Also for an ID out of range: compaction keeps the blobs of each record of a book that
            // is not removed.
            if let Some(book) = record.event.book() {
                for blob in record.event.blobs() {
                    tx.execute(
                        "INSERT OR IGNORE INTO book_blobs (book, blob) VALUES (?1, ?2)",
                        params![book_key(book), blob.file_name()],
                    )?;
                }
            }
            if !out_of_range && is_reading_event(&record.event) {
                tx.execute(
                    "UPDATE books SET reading_changed_at = ?2 WHERE id = ?1",
                    params![record.event.book().map(|b| b.0 as i64), record.ts.0],
                )?;
            }
            applied = record.seq;
        }
        tx.execute("DELETE FROM applied", [])?;
        // The columns keep the 64 bits of the `u64`, and `Cache::applied` and
        // `Cache::applied_segments` read them back: no SQL compares them.
        tx.execute(
            "INSERT INTO applied (seq) VALUES (?1)",
            params![applied as i64],
        )?;
        {
            let mut mark =
                tx.prepare_cached("INSERT OR REPLACE INTO segments (name, len) VALUES (?1, ?2)")?;
            for (name, len) in marks {
                mark.execute(params![name, *len as i64])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
}

impl Cache {
    pub fn book_exists(&self, book: BookId) -> Result<bool, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT 1 FROM books WHERE id = ?1 AND removed = 0",
                [book_key(book)],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    pub fn book_id_used(&self, book: BookId) -> Result<bool, StoreError> {
        Ok(self.conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM books WHERE id = ?1)
                 OR EXISTS (SELECT 1 FROM removed_ids WHERE id = ?1)",
            [book_key(book)],
            |r| r.get(0),
        )?)
    }

    pub fn max_book_id(&self) -> Result<u64, StoreError> {
        let highest = self.conn.query_row(
            "SELECT MAX(COALESCE((SELECT MAX(id) FROM books), 0),
                        COALESCE((SELECT MAX(id) FROM removed_ids), 0))",
            [],
            |r| r.get::<_, i64>(0),
        )?;
        Ok(clamp_u64(highest))
    }

    pub fn cover_origin(&self, book: BookId) -> Result<Option<ryn_api::CoverOrigin>, StoreError> {
        let text: Option<String> = self
            .conn
            .query_row(
                "SELECT cover_origin FROM books WHERE id = ?1",
                [book_key(book)],
                |r| r.get(0),
            )
            .optional()?
            .flatten();
        Ok(text.as_deref().and_then(origin_from_text))
    }

    #[allow(clippy::type_complexity)]
    pub fn spine_sources(
        &self,
        books: &[BookId],
    ) -> Result<Vec<Option<(Option<BlobRef>, Option<BlobRef>)>>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT spine, cover FROM books WHERE id = ?1 AND removed = 0")?;
        let blob = |text: Option<String>| text.and_then(|t| t.parse::<BlobRef>().ok());
        books
            .iter()
            .map(|book| {
                if book.0 > MAX_BOOK_ID {
                    return Ok(None);
                }
                Ok(stmt
                    .query_row([book.0 as i64], |r| {
                        Ok((
                            r.get::<_, Option<String>>(0)?,
                            r.get::<_, Option<String>>(1)?,
                        ))
                    })
                    .optional()?
                    .map(|(spine, cover)| (blob(spine), blob(cover))))
            })
            .collect()
    }

    pub fn spine_info(
        &self,
        book: BookId,
        blobs: &BlobStore,
    ) -> Result<Option<ryn_api::SpineInfo>, StoreError> {
        type Row = (Option<String>, Option<String>, Option<i64>, Option<i64>);
        let row: Option<Row> = self
            .conn
            .query_row(
                "SELECT spine, spine_origin, spine_width, spine_height FROM books WHERE id = ?1",
                [book_key(book)],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;
        let Some((Some(spine), origin, width, height)) = row else {
            return Ok(None);
        };
        let Ok(blob) = spine.parse::<BlobRef>() else {
            return Ok(None);
        };
        let (width, height) = spine_size(width, height).unwrap_or((0, 0));
        Ok(Some(ryn_api::SpineInfo {
            thumb_path: blobs.path(&blob),
            origin: origin
                .as_deref()
                .map_or(ryn_api::SpineOrigin::BookFile, spine_origin_from_text),
            width,
            height,
        }))
    }

    pub fn removed_books(&self) -> Result<Vec<BookId>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id FROM books WHERE removed = 1")?;
        let rows = stmt.query_map([], |r| book_id(r, 0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The same rule as `Store::compact_with`.
    pub fn blobs_of_removed_books(&self) -> Result<Vec<BlobRef>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT blob FROM book_blobs
             WHERE book IN (SELECT id FROM books WHERE removed = 1)
               AND blob NOT IN (SELECT blob FROM book_blobs
                   WHERE book NOT IN (SELECT id FROM books WHERE removed = 1))
             ORDER BY blob",
        )?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            if let Ok(blob) = row?.parse::<BlobRef>() {
                out.push(blob);
            }
        }
        Ok(out)
    }

    pub fn blob_of_a_book_that_stays(&self, blob: &BlobRef) -> Result<bool, StoreError> {
        Ok(self.conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM book_blobs WHERE blob = ?1
                AND book NOT IN (SELECT id FROM books WHERE removed = 1))",
            params![blob.file_name()],
            |r| r.get(0),
        )?)
    }

    pub fn book_with_blob(&self, blob: &BlobRef) -> Result<Option<BookId>, StoreError> {
        // Cached: the page of a book source asks for each book of its list.
        let mut stmt = self.conn.prepare_cached(BOOK_WITH_BLOB)?;
        Ok(stmt
            .query_row([blob.file_name()], |r| book_id(r, 0))
            .optional()?)
    }

    pub fn files_to_convert(
        &self,
        converter: u32,
    ) -> Result<Vec<(BookId, Format, BlobRef)>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT f.book, f.format, f.blob FROM formats f JOIN books b ON b.id = f.book
             WHERE b.removed = 0 AND f.format NOT IN ('cbz', 'cb7', 'cbt') AND NOT EXISTS (
                SELECT 1 FROM conversions c WHERE c.book = f.book AND c.source = f.blob
                    AND (c.blob IS NOT NULL OR c.converter >= ?1))
             ORDER BY f.book, f.format",
        )?;
        let rows = stmt.query_map([converter as i64], |r| {
            Ok((
                book_id(r, 0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (book, format, blob) = row?;
            if let (Some(format), Ok(blob)) = (Format::from_extension(&format), blob.parse()) {
                out.push((book, format, blob));
            }
        }
        Ok(out)
    }

    pub fn needs_conversion(
        &self,
        book: BookId,
        blob: &BlobRef,
        converter: u32,
    ) -> Result<bool, StoreError> {
        self.no_conversion_stands(book, blob, converter, None)
    }

    /// As [`Cache::needs_conversion`], but the record that names `lost` does not count. `None`: the
    /// record of a failed conversion.
    pub fn needs_conversion_again(
        &self,
        book: BookId,
        blob: &BlobRef,
        converter: u32,
        lost: Option<&BlobRef>,
    ) -> Result<bool, StoreError> {
        self.no_conversion_stands(book, blob, converter, Some(lost))
    }

    fn no_conversion_stands(
        &self,
        book: BookId,
        blob: &BlobRef,
        converter: u32,
        lost: Option<Option<&BlobRef>>,
    ) -> Result<bool, StoreError> {
        Ok(self.conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM formats f JOIN books b ON b.id = f.book
             WHERE f.book = ?1 AND f.blob = ?2 AND b.removed = 0
             AND NOT EXISTS (
                SELECT 1 FROM conversions c WHERE c.book = f.book AND c.source = f.blob
                    AND (c.blob IS NOT NULL OR c.converter >= ?3)
                    AND NOT (?4 AND c.blob IS ?5)))",
            params![
                book_key(book),
                blob.file_name(),
                converter as i64,
                lost.is_some(),
                lost.flatten().map(BlobRef::file_name),
            ],
            |r| r.get::<_, bool>(0),
        )?)
    }

    pub fn conversion_failure(
        &self,
        book: BookId,
        source: &BlobRef,
    ) -> Result<Option<ryn_api::conversion::ConversionFailure>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT failure FROM conversions WHERE book = ?1 AND source = ?2",
                params![book_key(book), source.file_name()],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten()
            .as_deref()
            .map(health::failure))
    }

    pub fn extra_values(&self, key: &str) -> Result<HashMap<BookId, String>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT book, value FROM extra WHERE key = ?1")?;
        let rows = stmt.query_map([key], |r| Ok((book_id(r, 0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn book_at_device_path(
        &self,
        device: &str,
        path: &str,
    ) -> Result<Option<BookId>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT d.book FROM device_paths d JOIN books b ON b.id = d.book
                 WHERE d.device = ?1 AND d.path = ?2 AND b.removed = 0",
                params![device, path],
                |r| book_id(r, 0),
            )
            .optional()?)
    }

    pub fn device_path(&self, book: BookId, device: &str) -> Result<Option<String>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT path FROM device_paths WHERE book = ?1 AND device = ?2",
                params![book_key(book), device],
                |r| r.get(0),
            )
            .optional()?)
    }

    pub fn annotation_times(
        &self,
        book: BookId,
    ) -> Result<HashMap<String, Option<Timestamp>>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, modified FROM annotations WHERE book = ?1")?;
        let rows = stmt.query_map([book_key(book)], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<i64>>(1)?.map(Timestamp),
            ))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn registered_device(&self, key: &str) -> Result<Option<RegisteredDevice>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT model, volume, first_seen, name FROM devices WHERE key = ?1",
                [key],
                |r| {
                    Ok(RegisteredDevice {
                        key: key.to_owned(),
                        model: r.get(0)?,
                        volume: r.get(1)?,
                        first_seen: Timestamp(r.get(2)?),
                        name: r.get(3)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn registered_devices(&self) -> Result<Vec<RegisteredDevice>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT key, model, volume, first_seen, name FROM devices ORDER BY first_seen, key",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(RegisteredDevice {
                key: r.get(0)?,
                model: r.get(1)?,
                volume: r.get(2)?,
                first_seen: Timestamp(r.get(3)?),
                name: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn device_book_count(&self, device: &str) -> Result<u32, StoreError> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM device_paths d JOIN books b ON b.id = d.book
             WHERE d.device = ?1 AND b.removed = 0",
            [device],
            |r| r.get(0),
        )?;
        Ok(clamp_u32(count))
    }

    pub fn book_device_paths(&self, book: BookId) -> Result<Vec<(String, String)>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT device, path FROM device_paths WHERE book = ?1 ORDER BY device")?;
        let rows = stmt.query_map([book_key(book)], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn last_sync(&self, peer: &str) -> Result<Option<Timestamp>, StoreError> {
        let at: Option<i64> =
            self.conn
                .query_row("SELECT MAX(at) FROM syncs WHERE peer = ?1", [peer], |r| {
                    r.get(0)
                })?;
        Ok(at.map(Timestamp))
    }

    pub fn recent_syncs(&self, limit: u32) -> Result<Vec<StoredSync>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT peer, direction, changes, unticked, left_out, at FROM syncs
             ORDER BY at DESC, rowid DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([i64::from(limit)], |r| {
            Ok(StoredSync {
                peer: r.get(0)?,
                direction: r
                    .get::<_, Option<String>>(1)?
                    .as_deref()
                    .and_then(direction_from),
                changes: clamp_u32(r.get(2)?),
                unticked: clamp_u32(r.get(3)?),
                left_out: clamp_u32(r.get(4)?),
                at: Timestamp(r.get(5)?),
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn device_paths(&self, device: &str) -> Result<Vec<(BookId, String)>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT book, path FROM device_paths WHERE device = ?1 ORDER BY book")?;
        let rows = stmt.query_map([device], |r| Ok((book_id(r, 0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn live_device_paths(&self, device: &str) -> Result<Vec<(BookId, String)>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT d.book, d.path FROM device_paths d JOIN books b ON b.id = d.book
             WHERE d.device = ?1 AND b.removed = 0 ORDER BY d.book",
        )?;
        let rows = stmt.query_map([device], |r| Ok((book_id(r, 0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn annotation_position(
        &self,
        book: BookId,
        id: &str,
    ) -> Result<Option<String>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT position FROM annotations WHERE book = ?1 AND id = ?2",
                params![book_key(book), id],
                |r| r.get(0),
            )
            .optional()?)
    }

    pub fn annotation_captures(
        &self,
        book: BookId,
    ) -> Result<HashMap<String, AnnotationCapture>, StoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT id, {CAPTURE_COLUMNS} FROM annotations
             WHERE book = ?1 AND (context_before IS NOT NULL OR book_position IS NOT NULL)"
        ))?;
        let rows = stmt.query_map([book_key(book)], |r| {
            Ok((r.get::<_, String>(0)?, capture(r, 1)?))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    fn annotations(&self, book: BookId) -> Result<Vec<Annotation>, StoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {ANNOTATION_COLUMNS}, {CAPTURE_COLUMNS}, source, color
             FROM annotations WHERE book = ?1
             ORDER BY chapter_index IS NULL, chapter_index, chapter_progress, created, id"
        ))?;
        let rows = stmt.query_map([book_key(book)], annotation_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn annotation(&self, book: BookId, id: &str) -> Result<Option<Annotation>, StoreError> {
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT {ANNOTATION_COLUMNS}, {CAPTURE_COLUMNS}, source, color
             FROM annotations WHERE book = ?1 AND id = ?2"
        ))?;
        Ok(stmt
            .query_row(params![book_key(book), id], annotation_row)
            .optional()?)
    }

    fn bookmarks(&self, book: BookId) -> Result<Vec<Bookmark>, StoreError> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT id, chapter, offset, block, title, text, created FROM bookmarks
             WHERE book = ?1 ORDER BY created, id",
        )?;
        let rows = stmt.query_map([book_key(book)], |r| {
            Ok(Bookmark {
                id: r.get(0)?,
                position: place_at(r, 1)?,
                title: r.get(4)?,
                text: r.get(5)?,
                created: Timestamp(r.get(6)?),
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn comic_hashes(&self, book: BookId) -> Result<Vec<String>, StoreError> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT blob FROM formats WHERE book = ?1 AND format IN ('cbz', 'cb7', 'cbt')",
        )?;
        let blobs = stmt
            .query_map([book_key(book)], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(blobs
            .into_iter()
            .filter_map(|blob| blob.parse::<BlobRef>().ok())
            .map(|blob| blob.hash)
            .collect())
    }

    pub fn reading_position(
        &self,
        book: BookId,
    ) -> Result<Option<ryn_api::ReadingPosition>, StoreError> {
        Ok(self
            .reading_position_at(book)?
            .map(|(position, _)| position))
    }

    pub fn reading_position_at(
        &self,
        book: BookId,
    ) -> Result<Option<(ryn_api::ReadingPosition, Timestamp)>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT chapter, offset, block, at FROM reading_positions WHERE book = ?1",
                [book_key(book)],
                |r| Ok((place_at(r, 0)?, Timestamp(r.get(3)?))),
            )
            .optional()?)
    }

    pub fn service_synced(
        &self,
        book: BookId,
        service: &str,
    ) -> Result<Option<Timestamp>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT at FROM service_synced WHERE book = ?1 AND service = ?2
                 AND NOT EXISTS (SELECT 1 FROM service_base WHERE book = ?1 AND service = ?2
                     AND remote_id IS NOT (SELECT value FROM identifiers
                         WHERE book = ?1 AND scheme = ?2))",
                params![book_key(book), service],
                |r| r.get::<_, i64>(0),
            )
            .optional()?
            .map(Timestamp))
    }

    /// The base counts only while the book has the same identifier: else the next sync merges the
    /// book as at a first sync. The caller checks the account ([`ServiceBase::is_of`]).
    pub fn service_base(
        &self,
        book: BookId,
        service: &str,
    ) -> Result<Option<ServiceBase>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT status, shelves, rating, review, review_spoilers, read_at, account
                 FROM service_base WHERE book = ?1 AND service = ?2
                 AND remote_id = (SELECT value FROM identifiers WHERE book = ?1 AND scheme = ?2)",
                params![book_key(book), service],
                |r| {
                    let shelves: String = r.get(1)?;
                    Ok(ServiceBase {
                        account: r.get(6)?,
                        state: ServiceBookState {
                            edition: None,
                            status: r.get::<_, Option<String>>(0)?.and_then(|s| s.parse().ok()),
                            shelves: serde_json::from_str(&shelves).unwrap_or_default(),
                            rating: r
                                .get::<_, Option<i64>>(2)?
                                .and_then(|v| u8::try_from(v).ok())
                                .filter(|v| ryn_api::rating::is_valid(*v)),
                            review: r.get(3)?,
                            review_spoilers: r.get::<_, i64>(4)? != 0,
                            read_at: r.get::<_, Option<i64>>(5)?.map(Timestamp),
                        },
                    })
                },
            )
            .optional()?)
    }

    pub fn service_progress_sent(
        &self,
        book: BookId,
        service: &str,
    ) -> Result<Option<ServiceProgressSent>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT percent, at FROM service_progress WHERE book = ?1 AND service = ?2
                 AND remote_id = (SELECT value FROM identifiers WHERE book = ?1 AND scheme = ?2)
                 AND account IS (SELECT account FROM service_base
                     WHERE book = ?1 AND service = ?2)",
                params![book_key(book), service],
                |r| {
                    Ok(ServiceProgressSent {
                        percent: u8::try_from(r.get::<_, i64>(0)?.clamp(0, 100)).unwrap_or(100),
                        at: Timestamp(r.get(1)?),
                    })
                },
            )
            .optional()?)
    }

    pub fn service_progress(&self, book: BookId) -> Result<Vec<ServiceProgress>, StoreError> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT service FROM service_base WHERE book = ?1
             UNION SELECT service FROM service_progress WHERE book = ?1 ORDER BY 1",
        )?;
        let services = stmt
            .query_map(params![book_key(book)], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        let mut out = Vec::new();
        for service in services {
            let base = self.service_base(book, &service)?;
            out.push(ServiceProgress {
                currently_reading: base
                    .is_some_and(|b| b.state.status == Some(ReadingStatus::CurrentlyReading)),
                last_sent: self.service_progress_sent(book, &service)?,
                service,
            });
        }
        Ok(out)
    }

    /// The same rule as `BookDetail::reading_epub`.
    pub fn reading_epubs(&self) -> Result<Vec<(BookId, BlobRef)>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT b.id,
                (SELECT COALESCE(c.blob, f.blob) FROM formats f
                    LEFT JOIN conversions c
                        ON c.book = f.book AND c.source = f.blob AND c.blob IS NOT NULL
                    WHERE f.book = b.id AND (c.blob IS NOT NULL OR f.format = 'epub')
                    ORDER BY f.added_at, f.format LIMIT 1)
             FROM books b WHERE b.removed = 0 ORDER BY b.id",
        )?;
        let rows = stmt.query_map([], |r| Ok((book_id(r, 0)?, r.get::<_, Option<String>>(1)?)))?;
        let mut out = Vec::new();
        for row in rows {
            let (book, reading) = row?;
            if let Some(Ok(blob)) = reading.map(|b| b.parse::<BlobRef>()) {
                out.push((book, blob));
            }
        }
        Ok(out)
    }

    pub fn sort_titles(&self) -> Result<HashMap<BookId, String>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, sort_title FROM books WHERE removed = 0")?;
        let rows = stmt.query_map([], |r| Ok((book_id(r, 0)?, r.get::<_, String>(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    #[allow(clippy::type_complexity)]
    pub fn annotation_texts(
        &self,
    ) -> Result<Vec<(BookId, String, String, Option<String>)>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT a.book, a.id, a.text, a.note FROM annotations a
             JOIN books b ON b.id = a.book WHERE b.removed = 0",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((book_id(r, 0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn all_book_ids(&self) -> Result<Vec<BookId>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id FROM books WHERE removed = 0 ORDER BY id")?;
        let rows = stmt.query_map([], |r| book_id(r, 0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn list_books(
        &self,
        query: &BookQuery,
        blobs: &BlobStore,
    ) -> Result<Vec<BookRow>, StoreError> {
        self.list_books_in(query, None, &BookScope::default(), blobs)
    }

    pub fn list_books_scoped(
        &self,
        query: &BookQuery,
        scope: &BookScope,
        blobs: &BlobStore,
    ) -> Result<Vec<BookRow>, StoreError> {
        self.list_books_in(query, None, scope, blobs)
    }

    pub fn list_books_page(
        &self,
        query: &BookQuery,
        offset: u32,
        limit: u32,
        blobs: &BlobStore,
    ) -> Result<(Vec<BookRow>, u32), StoreError> {
        let (conditions, args) = filter_sql(&query.filter, None, &BookScope::default());
        let total: i64 = self.conn.query_row(
            &format!("SELECT COUNT(*) FROM books b WHERE b.removed = 0{conditions}"),
            params_from_iter(args.iter()),
            |r| r.get(0),
        )?;
        // These two orders walk an index and read only the IDs of the page: a deep page of 60,000
        // books sorts no rows.
        let indexed = match (query.sort, query.descending) {
            _ if query.filter.series.is_some() => None,
            // Not UI text: a part of a statement of SQL.
            (SortKey::DateAdded, true) => Some("b.added_at DESC, b.id DESC"),
            // Not UI text: a part of a statement of SQL.
            (SortKey::Title, false) => Some("b.sort_title ASC, b.id ASC"),
            _ => None,
        };
        let rows = match indexed {
            Some(order) => {
                let mut stmt = self.conn.prepare(&format!(
                    "SELECT b.id FROM books b WHERE b.removed = 0{conditions} \
                     ORDER BY {order} LIMIT {limit} OFFSET {offset}"
                ))?;
                let ids = stmt
                    .query_map(params_from_iter(args.iter()), |r| book_id(r, 0))?
                    .collect::<Result<Vec<_>, _>>()?;
                self.book_rows(&ids, blobs)?
            }
            None => {
                self.list_books_in(query, Some((offset, limit)), &BookScope::default(), blobs)?
            }
        };
        Ok((rows, clamp_u32(total)))
    }

    pub fn list_book_ids_scoped(
        &self,
        query: &BookQuery,
        scope: &BookScope,
    ) -> Result<Vec<BookId>, StoreError> {
        let (sql, args) = list_sql("b.id", query, None, scope);
        let mut stmt = self.conn.prepare(&sql)?;
        let ids = stmt.query_map(params_from_iter(args.iter()), |r| book_id(r, 0))?;
        Ok(ids.collect::<Result<_, _>>()?)
    }

    fn list_books_in(
        &self,
        query: &BookQuery,
        page: Option<(u32, u32)>,
        scope: &BookScope,
        blobs: &BlobStore,
    ) -> Result<Vec<BookRow>, StoreError> {
        if page.is_none() && self.book_count()? >= PARALLEL_ROWS {
            let ids = self.list_book_ids_scoped(query, scope)?;
            if ids.len() >= PARALLEL_ROWS {
                return self.rows_in_parts(&ids, blobs);
            }
        }
        let (sql, args) = list_sql(BOOK_COLUMNS, query, page, scope);
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(args.iter()), |r| book_row(r, blobs))?;
        let mut books: Vec<BookRow> = rows.collect::<Result<_, _>>()?;
        self.fill_lists(&mut books)?;
        Ok(books)
    }

    fn book_count(&self) -> Result<usize, StoreError> {
        let count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM books WHERE removed = 0", [], |r| {
                    r.get(0)
                })?;
        Ok(usize::try_from(count).unwrap_or(0))
    }

    /// The helpers close at the end, so their memory maps do not stay in the memory of the app.
    fn rows_in_parts(&self, ids: &[BookId], blobs: &BlobStore) -> Result<Vec<BookRow>, StoreError> {
        let mut sorted: Vec<u64> = ids.iter().map(|b| b.0).collect();
        sorted.sort_unstable();
        let ranges: Vec<(u64, u64)> = sorted
            .chunks(sorted.len().div_ceil(LIST_HELPERS + 1).max(1))
            .map(|part| (part[0], part[part.len() - 1]))
            .collect();
        let path = self.path.as_path();
        let parts: Vec<Result<Vec<BookRow>, StoreError>> = std::thread::scope(|scope| {
            let threads: Vec<_> = ranges
                .iter()
                .skip(1)
                .map(|&range| {
                    scope.spawn(move || {
                        let conn = list_helper(path).ok()?;
                        Some(rows_in_range(&conn, range, blobs))
                    })
                })
                .collect();
            let first = rows_in_range(&self.conn, ranges[0], blobs);
            let mut parts = vec![first];
            for (thread, &range) in threads.into_iter().zip(ranges.iter().skip(1)) {
                let part = thread
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
                parts.push(part.unwrap_or_else(|| rows_in_range(&self.conn, range, blobs)));
            }
            parts
        });
        let mut by_id: HashMap<u64, BookRow> = HashMap::with_capacity(ids.len());
        for part in parts {
            by_id.extend(part?.into_iter().map(|row| (row.id.0, row)));
        }
        Ok(ids.iter().filter_map(|b| by_id.remove(&b.0)).collect())
    }

    fn fill_lists(&self, books: &mut [BookRow]) -> Result<(), StoreError> {
        fill_lists_on(&self.conn, books, None)
    }

    pub fn section_chosen(&self, book: BookId) -> Result<Option<Genre>, StoreError> {
        let id: Option<Option<String>> = self
            .conn
            .query_row(
                "SELECT section_chosen FROM books WHERE id = ?1",
                [book_key(book)],
                |r| r.get(0),
            )
            .optional()?;
        Ok(id.flatten().as_deref().and_then(Genre::from_id))
    }

    pub fn library_3d_rows(&self) -> Result<Vec<Library3dRow>, StoreError> {
        let mut stmt = self.conn.prepare(LIBRARY_3D_ROWS)?;
        let rows = stmt.query_map([], |r| {
            let known_color: bool = r.get(8)?;
            let rgb: Option<u32> = r.get(9)?;
            Ok(Library3dRow {
                id: book_id(r, 0)?,
                title: r.get(1)?,
                series: series_ref(r.get(2)?, r.get(3)?),
                pubdate: r.get(4)?,
                page_count: r.get::<_, Option<i64>>(5)?.map(clamp_u32),
                word_count: r.get::<_, Option<i64>>(6)?.map(clamp_u64),
                cover: r
                    .get::<_, Option<String>>(7)?
                    .and_then(|c| c.parse::<BlobRef>().ok()),
                cover_color: known_color.then(|| rgb.map(Rgb::from_u32)),
                status: r.get::<_, Option<String>>(10)?.and_then(|s| s.parse().ok()),
                percent_read: r.get::<_, Option<f64>>(11)?.map(clamp_f32),
                section_chosen: r
                    .get::<_, Option<String>>(12)?
                    .as_deref()
                    .and_then(Genre::from_id),
                spine: r
                    .get::<_, Option<String>>(13)?
                    .and_then(|c| c.parse::<BlobRef>().ok()),
                spine_origin: r
                    .get::<_, Option<String>>(14)?
                    .as_deref()
                    .map(spine_origin_from_text),
                spine_size: spine_size(r.get(15)?, r.get(16)?),
                readable: r.get(17)?,
                authors: Vec::new(),
                genres: Vec::new(),
                tags: Vec::new(),
                language: None,
            })
        })?;
        let mut books: Vec<Library3dRow> = rows.collect::<Result<_, _>>()?;
        let mut each =
            |sql: &str, f: &mut dyn FnMut(&mut Library3dRow, String)| -> Result<(), StoreError> {
                let mut stmt = self.conn.prepare(sql)?;
                let mut rows = stmt.query([])?;
                let mut at = 0usize;
                while let Some(row) = rows.next()? {
                    let book = book_id(row, 0)?;
                    if books.get(at).is_none_or(|b| b.id != book) {
                        match books.binary_search_by_key(&book, |b| b.id) {
                            Ok(i) => at = i,
                            Err(_) => continue,
                        }
                    }
                    f(&mut books[at], row.get(1)?);
                }
                Ok(())
            };
        each(
            "SELECT book, name FROM authors ORDER BY book, pos",
            &mut |b, v| b.authors.push(v),
        )?;
        each(
            "SELECT book, genre FROM genres ORDER BY book, pos",
            &mut |b, v| b.genres.push(v),
        )?;
        each(
            "SELECT book, tag FROM tags ORDER BY book, pos",
            &mut |b, v| b.tags.push(v),
        )?;
        each(
            "SELECT book, lang FROM languages WHERE pos = 0 ORDER BY book",
            &mut |b, v| b.language = Some(v),
        )?;
        Ok(books)
    }

    pub fn genre_rows(&self) -> Result<Vec<GenreRow>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, section_chosen FROM books WHERE removed = 0 ORDER BY id")?;
        let mut books: Vec<GenreRow> = stmt
            .query_map([], |r| {
                Ok(GenreRow {
                    id: book_id(r, 0)?,
                    section_chosen: r
                        .get::<_, Option<String>>(1)?
                        .as_deref()
                        .and_then(Genre::from_id),
                    genres: Vec::new(),
                    tags: Vec::new(),
                })
            })?
            .collect::<Result<_, _>>()?;
        for (sql, tags) in [
            ("SELECT book, genre FROM genres ORDER BY book, pos", false),
            ("SELECT book, tag FROM tags ORDER BY book, pos", true),
        ] {
            let mut stmt = self.conn.prepare(sql)?;
            let mut rows = stmt.query([])?;
            let mut at = 0usize;
            while let Some(row) = rows.next()? {
                let book = book_id(row, 0)?;
                if books.get(at).is_none_or(|b| b.id != book) {
                    match books.binary_search_by_key(&book, |b| b.id) {
                        Ok(i) => at = i,
                        Err(_) => continue,
                    }
                }
                let list = if tags {
                    &mut books[at].tags
                } else {
                    &mut books[at].genres
                };
                list.push(row.get(1)?);
            }
        }
        Ok(books)
    }

    pub fn set_cover_colors(&self, colors: &[(String, Option<Rgb>)]) -> Result<(), StoreError> {
        if colors.is_empty() {
            return Ok(());
        }
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt =
                tx.prepare("INSERT OR REPLACE INTO cover_colors (cover, rgb) VALUES (?1, ?2)")?;
            for (cover, rgb) in colors {
                stmt.execute(params![cover, rgb.map(|c| i64::from(c.to_u32()))])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// The highlights, the highlights with a note, and the books with a highlight.
    pub fn highlight_counts(&self) -> Result<(u32, u32, u32), StoreError> {
        Ok(self.conn.query_row(HIGHLIGHT_COUNTS, [], |r| {
            Ok((
                clamp_u32(r.get(0)?),
                clamp_u32(r.get(1)?),
                clamp_u32(r.get(2)?),
            ))
        })?)
    }

    pub fn names(&self, names: &str) -> Result<Vec<FacetValue>, StoreError> {
        let sql = match names {
            "authors" => {
                "SELECT a.name, COUNT(DISTINCT a.book) FROM authors a
                 WHERE a.book IN (SELECT b.id FROM books b WHERE b.removed = 0)
                 GROUP BY a.name ORDER BY a.name"
            }
            "series" => {
                "SELECT b.series, COUNT(*) FROM books b
                 WHERE b.removed = 0 AND b.series IS NOT NULL
                 GROUP BY b.series ORDER BY b.series"
            }
            "shelves" => {
                "SELECT s.shelf, COUNT(*) FROM shelves s
                 WHERE s.book IN (SELECT b.id FROM books b WHERE b.removed = 0)
                 GROUP BY s.shelf ORDER BY s.shelf"
            }
            // Not UI text: an error for developers: the app names only a list of the store.
            other => return Err(StoreError::Invalid(format!("no list of {other}"))),
        };
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map([], |r| {
            Ok(FacetValue {
                value: r.get(0)?,
                count: clamp_u32(r.get(1)?),
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn facets(&self) -> Result<Facets, StoreError> {
        self.facets_for(&Filter::default())
    }

    /// `IN` a list of the books, not a join: for the authors of 60,000 books, the join took about
    /// 170 ms in a VM, the list about 30 ms.
    pub fn facets_for(&self, filter: &Filter) -> Result<Facets, StoreError> {
        self.facets_in(filter, &BookScope::default())
    }

    pub fn facets_scoped(&self, filter: &Filter, scope: &BookScope) -> Result<Facets, StoreError> {
        self.facets_in(filter, scope)
    }

    fn facets_in(&self, filter: &Filter, scope: &BookScope) -> Result<Facets, StoreError> {
        let counts = |sql: &str, args: &[String]| -> Result<Vec<FacetValue>, StoreError> {
            let mut stmt = self.conn.prepare(sql)?;
            let rows = stmt.query_map(params_from_iter(args.iter()), |r| {
                Ok(FacetValue {
                    value: r.get(0)?,
                    count: clamp_u32(r.get(1)?),
                })
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        };
        let (status_where, status_args) = filter_sql(filter, Some(FacetKind::Status), scope);
        let statuses = counts(
            &format!(
                "SELECT b.status, COUNT(*) FROM books b
                 WHERE b.removed = 0 AND b.status IS NOT NULL{status_where} GROUP BY b.status"
            ),
            &status_args,
        )?
        .into_iter()
        .filter_map(|f| f.value.parse().ok().map(|s| (s, f.count)))
        .collect::<BTreeMap<ReadingStatus, u32>>()
        .into_iter()
        .collect();
        let total = clamp_u32(self.conn.query_row(
            &format!("SELECT COUNT(*) FROM books b WHERE b.removed = 0{status_where}"),
            params_from_iter(status_args.iter()),
            |r| r.get::<_, i64>(0),
        )?);
        let (shelf_where, shelf_args) = filter_sql(filter, Some(FacetKind::Shelf), scope);
        let (author_where, author_args) = filter_sql(filter, Some(FacetKind::Author), scope);
        let (series_where, series_args) = filter_sql(filter, Some(FacetKind::Series), scope);
        let (language_where, language_args) = filter_sql(filter, Some(FacetKind::Language), scope);
        let (tag_where, tag_args) = filter_sql(filter, Some(FacetKind::Tag), scope);
        let (kind_where, kind_args) = filter_sql(filter, Some(FacetKind::Kind), scope);
        let (comics, books): (i64, i64) = self.conn.query_row(
            &format!(
                "SELECT COALESCE(SUM({IS_COMIC}), 0), COUNT(*) FROM books b
                 WHERE b.removed = 0{kind_where}"
            ),
            params_from_iter(kind_args.iter()),
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let kinds = [
            (BookKind::Comic, clamp_u32(comics)),
            (BookKind::Ebook, clamp_u32(books - comics)),
        ]
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .collect();
        Ok(Facets {
            smart_shelves: Vec::new(),
            kinds,
            total,
            statuses,
            shelves: counts(
                &format!(
                    "SELECT s.shelf, COUNT(*) FROM shelves s
                     WHERE s.book IN (SELECT b.id FROM books b WHERE b.removed = 0{shelf_where})
                     GROUP BY s.shelf ORDER BY s.shelf"
                ),
                &shelf_args,
            )?,
            authors: counts(
                &format!(
                    "SELECT a.name, COUNT(DISTINCT a.book) FROM authors a
                     WHERE a.book IN (SELECT b.id FROM books b WHERE b.removed = 0{author_where})
                     GROUP BY a.name ORDER BY a.name"
                ),
                &author_args,
            )?,
            series: counts(
                &format!(
                    "SELECT b.series, COUNT(*) FROM books b
                     WHERE b.removed = 0 AND b.series IS NOT NULL{series_where}
                     GROUP BY b.series ORDER BY b.series"
                ),
                &series_args,
            )?,
            languages: counts(
                &format!(
                    "SELECT l.lang, COUNT(DISTINCT l.book) FROM languages l
                     WHERE l.book IN (SELECT b.id FROM books b WHERE b.removed = 0{language_where})
                     GROUP BY l.lang ORDER BY l.lang"
                ),
                &language_args,
            )?,
            tags: counts(&tags_sql(&tag_where), &tag_args)?,
            genres: Vec::new(),
        })
    }

    pub fn series_numbers(&self) -> Result<HashMap<String, Vec<f64>>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT series, series_index FROM books
             WHERE removed = 0 AND series IS NOT NULL",
        )?;
        let mut numbers: HashMap<String, Vec<f64>> = HashMap::new();
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let index: Option<f64> = row.get(1)?;
            numbers
                .entry(row.get(0)?)
                .or_default()
                .push(index.unwrap_or(1.0));
        }
        Ok(numbers)
    }

    pub fn tag_facets(&self) -> Result<Vec<FacetValue>, StoreError> {
        let mut stmt = self.conn.prepare(&tags_sql(""))?;
        let rows = stmt.query_map([], |r| {
            Ok(FacetValue {
                value: r.get(0)?,
                count: clamp_u32(r.get(1)?),
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn book_ids(&self, filter: &Filter) -> Result<Vec<BookId>, StoreError> {
        self.book_ids_scoped(filter, &BookScope::default())
    }

    pub fn book_ids_scoped(
        &self,
        filter: &Filter,
        scope: &BookScope,
    ) -> Result<Vec<BookId>, StoreError> {
        let (conditions, args) = filter_sql(filter, None, scope);
        let mut stmt = self.conn.prepare(&format!(
            "SELECT b.id FROM books b WHERE b.removed = 0{conditions}"
        ))?;
        let rows = stmt.query_map(params_from_iter(args.iter()), |r| book_id(r, 0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn book(&self, book: BookId, blobs: &BlobStore) -> Result<Option<BookDetail>, StoreError> {
        self.book_detail(book, blobs, true)
    }

    pub fn book_without_notes(
        &self,
        book: BookId,
        blobs: &BlobStore,
    ) -> Result<Option<BookDetail>, StoreError> {
        self.book_detail(book, blobs, false)
    }

    #[allow(clippy::type_complexity)]
    fn book_detail(
        &self,
        book: BookId,
        blobs: &BlobStore,
        notes: bool,
    ) -> Result<Option<BookDetail>, StoreError> {
        let row = self.list_books_by_id(book, blobs)?;
        let Some(mut row) = row else {
            return Ok(None);
        };
        if row.cover_path.as_deref().is_some_and(is_not_regular) {
            row.cover_path = None;
        }
        let id = book_key(book);
        let (description, publisher, pubdate, page_count, word_count, time_spent, rest, review): (
            Option<String>,
            Option<String>,
            Option<String>,
            Option<i64>,
            Option<i64>,
            Option<i64>,
            Option<i64>,
            Option<String>,
        ) = self.conn.query_row(
            "SELECT description, publisher, pubdate, page_count, word_count, time_spent,
                    rest_estimate, review FROM books WHERE id = ?1",
            [id],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                ))
            },
        )?;
        let pairs = |sql: &str| -> Result<Vec<(String, String)>, StoreError> {
            let mut stmt = self.conn.prepare(sql)?;
            let rows = stmt.query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?;
            Ok(rows.collect::<Result<_, _>>()?)
        };
        let list = |sql: &str| -> Result<Vec<String>, StoreError> {
            let mut stmt = self.conn.prepare(sql)?;
            let rows = stmt.query_map([id], |r| r.get(0))?;
            Ok(rows.collect::<Result<_, _>>()?)
        };
        let mut files = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT format, blob, size, original_name, added_at FROM formats WHERE book = ?1
                 ORDER BY format",
            )?;
            let rows = stmt.query_map([id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                ))
            })?;
            for row in rows {
                let (format, blob, size, original_name, added) = row?;
                let (Some(format), Ok(blob)) =
                    (Format::from_extension(&format), blob.parse::<BlobRef>())
                else {
                    continue;
                };
                let path = blobs.path(&blob);
                if is_not_regular(&path) {
                    continue;
                }
                files.push(FileInfo {
                    format,
                    path,
                    content_hash: blob.hash.clone(),
                    size: clamp_u64(size),
                    original_name,
                    converted_from: None,
                    added: added.map(Timestamp),
                });
            }
        }
        {
            let mut stmt = self.conn.prepare(
                "SELECT c.blob, c.size, c.source, c.at FROM conversions c
                 JOIN formats f ON f.book = c.book AND f.blob = c.source
                 WHERE c.book = ?1 AND c.blob IS NOT NULL ORDER BY f.format",
            )?;
            let rows = stmt.query_map([id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<i64>>(3)?,
                ))
            })?;
            for row in rows {
                let (blob, size, source, at) = row?;
                let (Ok(blob), Ok(source)) = (blob.parse::<BlobRef>(), source.parse::<BlobRef>())
                else {
                    continue;
                };
                let path = blobs.path(&blob);
                if is_not_regular(&path) {
                    continue;
                }
                files.push(FileInfo {
                    format: Format::Epub,
                    path,
                    content_hash: blob.hash.clone(),
                    size: clamp_u64(size),
                    original_name: None,
                    converted_from: Some(source.hash.clone()),
                    added: at.map(Timestamp),
                });
            }
        }
        let (spoilers, estimated, word_count_at, metadata_sources, metadata_at): (
            i64,
            i64,
            Option<i64>,
            Option<String>,
            Option<i64>,
        ) = self.conn.query_row(
            "SELECT review_spoilers, page_count_estimated, word_count_at, metadata_sources,
                    metadata_at
             FROM books WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )?;
        let metadata_fetched = match (metadata_sources, metadata_at) {
            (Some(sources), Some(at)) => Some(MetadataFetch {
                sources: serde_json::from_str(&sources).unwrap_or_default(),
                at: Timestamp(at),
            }),
            _ => None,
        };
        let service_reviews = {
            let mut stmt = self.conn.prepare(
                "SELECT service, updated FROM service_reviews WHERE book = ?1 ORDER BY service",
            )?;
            let rows = stmt.query_map([id], |r| {
                let service: String = r.get(0)?;
                Ok(ServiceReview {
                    name: service.clone(),
                    service,
                    updated: Timestamp(r.get(1)?),
                    unchanged_here: false,
                })
            })?;
            let mut reviews = rows.collect::<Result<Vec<_>, _>>()?;
            for on_service in &mut reviews {
                on_service.unchanged_here = self
                    .service_base(book, &on_service.service)?
                    .is_some_and(|b| {
                        same_review(b.state.review.as_deref(), review.as_deref())
                            && b.state.review_spoilers == (spoilers != 0)
                    });
            }
            reviews
        };
        let service_progress = self.service_progress(book)?;
        let spine = self.spine_info(book, blobs)?;
        Ok(Some(BookDetail {
            spine,
            file_spine: false,
            narrated: false,
            guest_sees: None,
            row,
            description,
            publisher,
            pubdate,
            identifiers: pairs(
                "SELECT scheme, value FROM identifiers WHERE book = ?1 ORDER BY scheme",
            )?
            .into_iter()
            .collect(),
            genres: list("SELECT genre FROM genres WHERE book = ?1 ORDER BY pos")?,
            tags: list("SELECT tag FROM tags WHERE book = ?1 ORDER BY pos")?,
            page_count: page_count.map(clamp_u32),
            page_count_estimated: estimated != 0,
            word_count: word_count.map(clamp_u64),
            time_spent_seconds: time_spent.map(clamp_u64),
            rest_of_book_estimate_seconds: rest.map(clamp_u64),
            review,
            reads: self.reads(book)?,
            annotations: if notes {
                self.annotations(book)?
            } else {
                Vec::new()
            },
            bookmarks: if notes {
                self.bookmarks(book)?
            } else {
                Vec::new()
            },
            files,
            extra: pairs("SELECT key, value FROM extra WHERE book = ?1 ORDER BY key")?
                .into_iter()
                .collect(),
            voice: self.conn.query_row(
                "SELECT voice_auto, voice_source, voice_chosen FROM books WHERE id = ?1",
                [id],
                |r| {
                    let source: Option<String> = r.get(1)?;
                    Ok(BookVoice {
                        automatic: r.get(0)?,
                        source: source.as_deref().and_then(source_from_name),
                        chosen: r.get(2)?,
                    })
                },
            )?,
            review_spoilers: spoilers != 0,
            service_reviews,
            service_progress,
            word_count_at: word_count_at.map(Timestamp),
            metadata_fetched,
            origin: BookOrigin::Added,
            time_left_seconds: None,
            comic: None,
            section: BookSection {
                automatic: Genre::Other,
                chosen: self.section_chosen(book)?,
            },
        }))
    }

    /// SQLite `total()` never fails with an overflow, as `sum()` does.
    pub fn reading_speed(&self) -> Result<(u64, u64), StoreError> {
        let (words, seconds): (f64, f64) = self.conn.query_row(
            "SELECT TOTAL(sample_words), TOTAL(sample_seconds)
             FROM reading_time WHERE sample_pages = 0",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        Ok((sample_sum(words), sample_sum(seconds)))
    }

    pub fn comic_speed(&self) -> Result<(u64, u64), StoreError> {
        let (pages, seconds): (f64, f64) = self.conn.query_row(
            "SELECT TOTAL(sample_pages), TOTAL(sample_seconds)
             FROM reading_time WHERE sample_pages > 0",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        Ok((sample_sum(pages), sample_sum(seconds)))
    }

    pub fn voice_rules(&self, book: BookId) -> Result<Option<u32>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT voice_rules FROM books WHERE id = ?1",
                [book_key(book)],
                |r| r.get::<_, Option<u32>>(0),
            )
            .optional()?
            .flatten())
    }

    pub fn book_rows(
        &self,
        books: &[BookId],
        blobs: &BlobStore,
    ) -> Result<Vec<BookRow>, StoreError> {
        if books.is_empty() {
            return Ok(Vec::new());
        }
        let ids = books
            .iter()
            .map(|b| b.0.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {BOOK_COLUMNS} FROM books b WHERE b.removed = 0 AND b.id IN ({ids})"
        ))?;
        let mut rows = stmt
            .query_map([], |r| book_row(r, blobs))?
            .collect::<Result<Vec<_>, _>>()?;
        self.fill_lists(&mut rows)?;
        let mut by_id: HashMap<u64, BookRow> = rows.into_iter().map(|r| (r.id.0, r)).collect();
        Ok(books.iter().filter_map(|b| by_id.remove(&b.0)).collect())
    }

    pub fn book_row(&self, book: BookId, blobs: &BlobStore) -> Result<Option<BookRow>, StoreError> {
        self.list_books_by_id(book, blobs)
    }

    fn list_books_by_id(
        &self,
        book: BookId,
        blobs: &BlobStore,
    ) -> Result<Option<BookRow>, StoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {BOOK_COLUMNS} FROM books b WHERE b.removed = 0 AND b.id = ?1"
        ))?;
        let row = stmt
            .query_row([book_key(book)], |r| book_row(r, blobs))
            .optional()?;
        let Some(row) = row else { return Ok(None) };
        let mut rows = [row];
        self.fill_lists(&mut rows)?;
        let [row] = rows;
        Ok(Some(row))
    }

    fn reads(&self, book: BookId) -> Result<Vec<ReadRecord>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT number, started, finished, outcome, rating FROM reads WHERE book = ?1
             ORDER BY number",
        )?;
        let rows = stmt.query_map([book_key(book)], |r| {
            Ok(ReadRecord {
                number: r.get::<_, u32>(0)?,
                started: r.get::<_, Option<i64>>(1)?.map(Timestamp),
                finished: r.get::<_, Option<i64>>(2)?.map(Timestamp),
                outcome: parse_outcome(&r.get::<_, String>(3)?),
                rating: r.get::<_, Option<u8>>(4)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn reading_state(&self, book: BookId) -> Result<Option<ReadingState>, StoreError> {
        let state = self
            .conn
            .query_row(
                "SELECT status, rating, rating_at, review, review_at, percent_read, progress_at,
                        last_read, time_spent, time_in_reader, rest_estimate, reading_changed_at,
                        review_spoilers, progress_source, status_at
                 FROM books WHERE id = ?1 AND removed = 0",
                [book_key(book)],
                |r| {
                    Ok(ReadingState {
                        status: r.get::<_, Option<String>>(0)?.and_then(|s| s.parse().ok()),
                        status_at: r.get::<_, Option<i64>>(14)?.map(Timestamp),
                        rating: r.get::<_, Option<u8>>(1)?,
                        rating_at: r.get::<_, Option<i64>>(2)?.map(Timestamp),
                        review: r.get(3)?,
                        review_at: r.get::<_, Option<i64>>(4)?.map(Timestamp),
                        percent_read: r.get::<_, Option<f64>>(5)?.map(clamp_f32),
                        progress_at: r.get::<_, Option<i64>>(6)?.map(Timestamp),
                        progress_source: r.get(13)?,
                        last_read: r.get::<_, Option<i64>>(7)?.map(Timestamp),
                        time_spent: r.get::<_, Option<i64>>(8)?.map(clamp_u64),
                        time_in_reader: clamp_u64(r.get(9)?),
                        device_time: Vec::new(),
                        rest_estimate: r.get::<_, Option<i64>>(10)?.map(clamp_u64),
                        changed_at: r.get::<_, Option<i64>>(11)?.map(Timestamp),
                        review_spoilers: r.get::<_, i64>(12)? != 0,
                        shelves: Vec::new(),
                        reads: Vec::new(),
                    })
                },
            )
            .optional()?;
        let Some(mut state) = state else {
            return Ok(None);
        };
        let mut stmt = self
            .conn
            .prepare("SELECT shelf FROM shelves WHERE book = ?1 ORDER BY shelf")?;
        state.shelves = stmt
            .query_map([book_key(book)], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        state.reads = self.reads(book)?;
        state.device_time = device_times(&self.conn, book_key(book))?;
        Ok(Some(state))
    }

    pub fn book_on_shelf(&self, book: BookId, shelf: &str) -> Result<Option<bool>, StoreError> {
        if !self.book_exists(book)? {
            return Ok(None);
        }
        let mut stmt = self
            .conn
            .prepare_cached("SELECT 1 FROM shelves WHERE book = ?1 AND shelf = ?2")?;
        Ok(Some(stmt.exists(params![book_key(book), shelf])?))
    }

    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    pub fn words(&self) -> Result<Vec<StoredWord>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT term, library, book, saved_at FROM words ORDER BY saved_at DESC, key",
        )?;
        let rows = stmt.query_map([], stored_word)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn word(&self, term: &str) -> Result<Option<StoredWord>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT term, library, book, saved_at FROM words WHERE key = ?1",
                [ryn_api::word_key(term)],
                stored_word,
            )
            .optional()?)
    }
}

fn stored_word(r: &rusqlite::Row<'_>) -> rusqlite::Result<StoredWord> {
    Ok(StoredWord {
        term: r.get(0)?,
        library: r.get::<_, Option<String>>(1)?.map(LibraryId),
        book: r
            .get::<_, Option<i64>>(2)?
            .map(|_| book_id(r, 2))
            .transpose()?,
        saved_at: Timestamp(r.get(3)?),
    })
}

pub fn cache_files(path: &Path) -> [PathBuf; 3] {
    ["", "-wal", "-shm"].map(|suffix| {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        PathBuf::from(name)
    })
}

fn schema(conn: &Connection) -> Result<Option<i64>, StoreError> {
    match conn.query_row("PRAGMA user_version", [], |r| r.get(0)) {
        Ok(version) => Ok(Some(version)),
        Err(error) if is_damage(&error) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub(crate) fn schema_of(path: &Path) -> Result<Option<i64>, StoreError> {
    if !path.exists() {
        return Ok(None);
    }
    Ok(schema(&Connection::open(path)?)?.filter(|version| *version > 0))
}

pub(crate) fn remove_cache_files(path: &Path) -> Result<(), StoreError> {
    for file in cache_files(path) {
        match ryn_api::fs_retry::remove_file(&file) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(StoreError::io(&file, e)),
        }
    }
    Ok(())
}

const BOOK_WITH_BLOB: &str = "SELECT f.book FROM formats f JOIN books b ON b.id = f.book
     WHERE f.blob = ?1 AND b.removed = 0
     UNION ALL
     SELECT c.book FROM conversions c JOIN books b ON b.id = c.book
     WHERE c.blob = ?1 AND b.removed = 0
     LIMIT 1";

const LIBRARY_3D_ROWS: &str =
    "SELECT b.id, b.title, b.series, b.series_index, b.pubdate, b.page_count,
            b.word_count, b.cover, c.cover IS NOT NULL, c.rgb, b.status,
            b.percent_read, b.section_chosen, b.spine, b.spine_origin,
            b.spine_width, b.spine_height,
            EXISTS (SELECT 1 FROM formats f WHERE f.book = b.id AND f.format IN ('epub', 'cbz', 'cb7', 'cbt'))
            OR EXISTS (SELECT 1 FROM conversions v JOIN formats f ON f.book = v.book
                AND f.blob = v.source WHERE v.book = b.id AND v.blob IS NOT NULL)
     FROM books b LEFT JOIN cover_colors c ON c.cover = b.cover
     WHERE b.removed = 0 ORDER BY b.id";

const BOOK_COLUMNS: &str = "b.id, b.title, b.series, b.series_index, b.status, b.rating,
    b.percent_read, b.last_read, b.added_at, b.cover, b.review";

fn list_sql(
    columns: &str,
    query: &BookQuery,
    page: Option<(u32, u32)>,
    scope: &BookScope,
) -> (String, Vec<String>) {
    let (conditions, args) = filter_sql(&query.filter, None, scope);
    let mut sql = format!("SELECT {columns} FROM books b WHERE b.removed = 0{conditions}");
    let column = match query.sort {
        SortKey::DateAdded => "b.added_at",
        SortKey::Rating => "b.rating",
        SortKey::LastRead => "b.last_read",
        // Not UI text: a part of a statement of SQL.
        SortKey::Recent => "MAX(b.added_at, COALESCE(b.last_read, b.added_at))",
        SortKey::PercentRead => "b.percent_read",
        SortKey::Title => "b.sort_title",
        SortKey::Author => "b.author_sort",
    };
    let direction = if query.descending { "DESC" } else { "ASC" };
    let in_progress = if query.sort == SortKey::LastRead && query.descending {
        // Not UI text: a part of a statement of SQL.
        "b.status IS NOT 'currently-reading', "
    } else {
        ""
    };
    let series = if page.is_some() && query.filter.series.is_some() {
        // Not UI text: a part of a statement of SQL.
        "b.series_index IS NULL, b.series_index ASC, "
    } else {
        ""
    };
    // The date added and the sort title always have a value. Without the order of the NULLs, the
    // indexes of the list give the order, and SQLite sorts no rows.
    let nulls = match query.sort {
        SortKey::DateAdded | SortKey::Recent | SortKey::Title => String::new(),
        // Not UI text: a part of a statement of SQL.
        _ => format!("{column} IS NULL, "),
    };
    // SQLite sorts again if the order of the titles names the sort title twice.
    let ties = match query.sort {
        // Not UI text: a part of a statement of SQL.
        SortKey::Title => "b.id ASC",
        // Not UI text: a part of a statement of SQL.
        _ => "b.sort_title ASC, b.id ASC",
    };
    sql.push_str(&format!(
        // Not UI text: a part of a statement of SQL.
        " ORDER BY {series}{in_progress}{nulls}{column} {direction}, {ties}"
    ));
    if let Some((offset, limit)) = page {
        // Not UI text: a part of a statement of SQL.
        sql.push_str(&format!(" LIMIT {limit} OFFSET {offset}"));
    }
    (sql, args)
}

fn note_counts_sql(only: &str) -> String {
    format!(
        concat!(
            "SELECT book, COUNT(*) FROM annotations WHERE ",
            noted!(),
            " AND {} GROUP BY book"
        ),
        only
    )
}

const HIGHLIGHT_COUNTS: &str = concat!(
    "SELECT COUNT(*),
        (SELECT COUNT(*) FROM annotations n JOIN books b ON b.id = n.book
         WHERE b.removed = 0 AND ",
    noted!(),
    "),
        COUNT(DISTINCT n.book)
     FROM annotations n JOIN books b ON b.id = n.book WHERE b.removed = 0"
);

fn book_row(r: &rusqlite::Row<'_>, blobs: &BlobStore) -> rusqlite::Result<BookRow> {
    Ok(BookRow {
        id: book_id(r, 0)?,
        title: r.get(1)?,
        authors: Vec::new(),
        series: series_ref(r.get(2)?, r.get(3)?),
        status: r.get_ref(4)?.as_str_or_null()?.and_then(|s| s.parse().ok()),
        shelves: Vec::new(),
        rating: r.get::<_, Option<u8>>(5)?,
        percent_read: r.get::<_, Option<f64>>(6)?.map(clamp_f32),
        last_read: r.get::<_, Option<i64>>(7)?.map(Timestamp),
        date_added: Timestamp(r.get(8)?),
        languages: Vec::new(),
        formats: Vec::new(),
        readable: false,
        cover_path: r
            .get_ref(9)?
            .as_str_or_null()?
            .and_then(|name| blobs.path_of_name(name)),
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: r
            .get_ref(10)?
            .as_str_or_null()?
            .is_some_and(|review| !review.trim().is_empty()),
        series_group: None,
    })
}

fn list_helper(path: &Path) -> Result<Connection, StoreError> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_URI,
    )?;
    conn.pragma_update(None, "mmap_size", MMAP_BYTES)?;
    Ok(conn)
}

fn rows_in_range(
    conn: &Connection,
    (low, high): (u64, u64),
    blobs: &BlobStore,
) -> Result<Vec<BookRow>, StoreError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {BOOK_COLUMNS} FROM books b WHERE b.removed = 0 AND b.id BETWEEN {low} AND {high}"
    ))?;
    let rows = stmt.query_map([], |r| book_row(r, blobs))?;
    let mut books: Vec<BookRow> = rows.collect::<Result<_, _>>()?;
    fill_lists_on(conn, &mut books, Some((low, high)))?;
    Ok(books)
}

fn fill_lists_on(
    conn: &Connection,
    books: &mut [BookRow],
    range: Option<(u64, u64)>,
) -> Result<(), StoreError> {
    if books.is_empty() {
        return Ok(());
    }
    let index: HashMap<u64, usize> = books.iter().enumerate().map(|(i, b)| (b.id.0, i)).collect();
    let (only, only_conversions) = if let Some((low, high)) = range {
        // Not UI text: a part of a statement of SQL.
        (
            format!("book BETWEEN {low} AND {high}"),
            format!("c.book BETWEEN {low} AND {high}"),
        )
    } else if books.len() > FULL_SCAN_ROWS {
        ("1".to_owned(), "1".to_owned())
    } else {
        let ids = books
            .iter()
            .map(|b| b.id.0.to_string())
            .collect::<Vec<_>>()
            .join(",");
        // Not UI text: a part of a statement of SQL.
        (format!("book IN ({ids})"), format!("c.book IN ({ids})"))
    };
    let mut each = |sql: String, f: &mut dyn FnMut(&mut BookRow, &str)| -> Result<(), StoreError> {
        let mut stmt = conn.prepare(&sql)?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            let book = book_id(r, 0)?;
            if let Some(&i) = index.get(&book.0) {
                let value = r.get_ref(1)?.as_str().map_err(rusqlite::Error::from)?;
                f(&mut books[i], value);
            }
        }
        Ok(())
    };
    each(
        format!("SELECT book, name FROM authors WHERE {only} ORDER BY book, pos"),
        &mut |b, v| b.authors.push(v.to_owned()),
    )?;
    each(
        format!("SELECT book, shelf FROM shelves WHERE {only} ORDER BY book, shelf"),
        &mut |b, v| b.shelves.push(v.to_owned()),
    )?;
    each(
        format!("SELECT book, lang FROM languages WHERE {only} ORDER BY book, pos"),
        &mut |b, v| b.languages.push(v.to_owned()),
    )?;
    each(
        format!("SELECT book, format FROM formats WHERE {only} ORDER BY book, format"),
        &mut |b, v| {
            if let Some(format) = Format::from_extension(v) {
                b.readable |= matches!(
                    format,
                    Format::Epub | Format::Cbz | Format::Cb7 | Format::Cbt
                );
                b.formats.push(format);
            }
        },
    )?;
    each(
        format!(
            // Most books have a conversion without a file. Without the index, SQLite reads each
            // format and looks for its conversion, for no row.
            "SELECT DISTINCT c.book, '' FROM conversions c INDEXED BY conversions_blob
             JOIN formats f ON f.book = c.book AND f.blob = c.source
             WHERE c.blob IS NOT NULL AND {only_conversions}"
        ),
        &mut |b, _| b.readable = true,
    )?;
    let mut counts = |sql: String, f: &mut dyn FnMut(&mut BookRow, u32)| {
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map([], |r| Ok((book_id(r, 0)?, r.get::<_, i64>(1)?)))?;
        for row in rows {
            let (book, count) = row?;
            if let Some(&i) = index.get(&book.0) {
                f(&mut books[i], clamp_u32(count));
            }
        }
        Ok::<(), StoreError>(())
    };
    counts(
        format!("SELECT book, COUNT(*) FROM annotations WHERE {only} GROUP BY book"),
        &mut |b, n| b.highlights = n,
    )?;
    counts(note_counts_sql(&only), &mut |b, n| b.notes = n)?;
    Ok(())
}

fn series_ref(name: Option<String>, index: Option<f64>) -> Option<SeriesRef> {
    name.map(|name| SeriesRef {
        name,
        index: index.unwrap_or(1.0),
    })
}

fn outcome_str(outcome: ReadOutcome) -> &'static str {
    match outcome {
        ReadOutcome::InProgress => "in-progress",
        ReadOutcome::Finished => "finished",
        ReadOutcome::Abandoned => "abandoned",
    }
}

fn parse_outcome(text: &str) -> ReadOutcome {
    match text {
        "finished" => ReadOutcome::Finished,
        "abandoned" => ReadOutcome::Abandoned,
        _ => ReadOutcome::InProgress,
    }
}

pub fn sort_title(title: &str) -> String {
    title.trim().to_lowercase()
}

/// A change of this fold needs a new [`SCHEMA_VERSION`]: each cache then gets its search text
/// again.
pub fn search_fold(text: &str) -> String {
    ryn_search::loose::fold(text)
}

fn refresh_search(tx: &Transaction, book: i64) -> rusqlite::Result<()> {
    let text: Option<String> = tx
        .query_row(
            "SELECT title || ' ' ||
                COALESCE((SELECT group_concat(name, ' ') FROM authors WHERE book = ?1), '')
                || ' ' || COALESCE(series, '')
             FROM books WHERE id = ?1",
            [book],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(text) = text {
        tx.execute(
            "UPDATE books SET search = ?2 WHERE id = ?1",
            params![book, search_fold(&text)],
        )?;
    }
    Ok(())
}

fn tags_sql(conditions: &str) -> String {
    format!(
        "SELECT t.tag, COUNT(DISTINCT t.book) FROM tags t
         WHERE t.book IN (SELECT b.id FROM books b WHERE b.removed = 0{conditions})
         GROUP BY t.tag ORDER BY t.tag"
    )
}

fn refresh_author_sort(tx: &Transaction, book: i64, authors: &[String]) -> rusqlite::Result<()> {
    tx.execute(
        "UPDATE books SET author_sort = ?2 WHERE id = ?1",
        params![book, authors.first().and_then(|a| author_sort_key(a))],
    )?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FacetKind {
    Status,
    Shelf,
    Author,
    Series,
    Language,
    Kind,
    Tag,
}

const IS_COMIC: &str =
    // Not UI text: a part of a statement of SQL.
    "EXISTS (SELECT 1 FROM formats f WHERE f.book = b.id AND f.format IN ('cbz', 'cb7', 'cbt'))";

/// A JSON array, because SQLite limits the number of arguments.
fn id_list(books: &[BookId]) -> String {
    let ids: Vec<String> = books.iter().map(|b| b.0.to_string()).collect();
    format!("[{}]", ids.join(","))
}

fn filter_sql(
    filter: &Filter,
    except: Option<FacetKind>,
    scope: &BookScope,
) -> (String, Vec<String>) {
    let mut sql = String::new();
    let mut args: Vec<String> = Vec::new();
    let keep = |kind: FacetKind| except != Some(kind);
    if let Some(books) = &scope.among {
        // Not UI text: a part of a statement of SQL.
        sql.push_str(" AND b.id IN (SELECT value FROM json_each(?))");
        args.push(books.clone());
    }
    if keep(FacetKind::Status) {
        match filter.status {
            Some(StatusFilter::Is(status)) => {
                // Not UI text: a part of a statement of SQL.
                sql.push_str(" AND b.status = ?");
                args.push(status.as_str().to_owned());
            }
            // Not UI text: a part of a statement of SQL.
            Some(StatusFilter::NoStatus) => sql.push_str(" AND b.status IS NULL"),
            None => {}
        }
    }
    let any_of = |sql: &mut String, args: &mut Vec<String>, select: &str, values: Vec<&str>| {
        if values.is_empty() {
            return;
        }
        let marks = vec!["?"; values.len()].join(", ");
        // Not UI text: a part of a statement of SQL.
        sql.push_str(&format!(" AND b.id IN ({select} IN ({marks}))"));
        args.extend(values.into_iter().map(str::to_owned));
    };
    if keep(FacetKind::Shelf) {
        let shelves = filter.chosen_shelves();
        if filter.smart_shelves.is_empty() {
            any_of(
                &mut sql,
                &mut args,
                "SELECT book FROM shelves WHERE shelf",
                shelves,
            );
        } else {
            // Not UI text: a part of a statement of SQL.
            sql.push_str(" AND (");
            if !shelves.is_empty() {
                let marks = vec!["?"; shelves.len()].join(", ");
                sql.push_str(&format!(
                    // Not UI text: a part of a statement of SQL.
                    "b.id IN (SELECT book FROM shelves WHERE shelf IN ({marks})) OR "
                ));
                args.extend(shelves.into_iter().map(str::to_owned));
            }
            match &scope.smart {
                Some(smart) => {
                    sql.push_str(&smart.sql);
                    args.extend(smart.args.iter().cloned());
                }
                None => sql.push('0'),
            }
            sql.push(')');
        }
    }
    if keep(FacetKind::Author) {
        any_of(
            &mut sql,
            &mut args,
            "SELECT book FROM authors WHERE name",
            filter.chosen_authors(),
        );
    }
    if keep(FacetKind::Tag) {
        any_of(
            &mut sql,
            &mut args,
            "SELECT book FROM tags WHERE tag",
            filter.chosen_tags(),
        );
    }
    if keep(FacetKind::Series)
        && let Some(series) = &filter.series
    {
        // Not UI text: a part of a statement of SQL.
        sql.push_str(" AND b.series = ?");
        args.push(series.clone());
    }
    if keep(FacetKind::Language)
        && let Some(language) = &filter.language
    {
        // Not UI text: a part of a statement of SQL.
        sql.push_str(" AND b.id IN (SELECT book FROM languages WHERE lang = ?)");
        args.push(language.clone());
    }
    if keep(FacetKind::Kind) {
        match filter.kind {
            // Not UI text: a part of a statement of SQL.
            Some(BookKind::Comic) => sql.push_str(&format!(" AND {IS_COMIC}")),
            // Not UI text: a part of a statement of SQL.
            Some(BookKind::Ebook) => sql.push_str(&format!(" AND NOT {IS_COMIC}")),
            None => {}
        }
    }
    for word in ryn_search::loose::words(filter.text.as_deref().unwrap_or_default()) {
        // Not UI text: a part of a statement of SQL.
        sql.push_str(" AND instr(b.search, ?) > 0");
        args.push(word);
    }
    if filter.highlighted {
        // Not UI text: a part of a statement of SQL.
        sql.push_str(" AND EXISTS (SELECT 1 FROM annotations n WHERE n.book = b.id)");
    }
    (sql, args)
}

fn replace_list(
    tx: &Transaction,
    table: &str,
    column: &str,
    book: i64,
    values: &[String],
) -> rusqlite::Result<()> {
    tx.execute(&format!("DELETE FROM {table} WHERE book = ?1"), [book])?;
    let mut stmt = tx.prepare(&format!(
        "INSERT OR IGNORE INTO {table} (book, pos, {column}) VALUES (?1, ?2, ?3)"
    ))?;
    for (pos, value) in values.iter().enumerate() {
        stmt.execute(params![book, pos as i64, value])?;
    }
    Ok(())
}

fn source_name(source: VoiceSource) -> &'static str {
    match source {
        VoiceSource::Setting => "setting",
        VoiceSource::Spelling => "spelling",
        VoiceSource::Isbn => "isbn",
        VoiceSource::Publisher => "publisher",
        VoiceSource::LanguageTag => "language-tag",
    }
}

fn source_from_name(name: &str) -> Option<VoiceSource> {
    Some(match name {
        "setting" => VoiceSource::Setting,
        "spelling" => VoiceSource::Spelling,
        "isbn" => VoiceSource::Isbn,
        "publisher" => VoiceSource::Publisher,
        "language-tag" => VoiceSource::LanguageTag,
        _ => return None,
    })
}

fn apply_spine(
    tx: &Transaction,
    book: i64,
    spine: Option<&BlobRef>,
    origin: Option<ryn_api::SpineOrigin>,
    (width, height): (u32, u32),
) -> rusqlite::Result<()> {
    let origin = origin.unwrap_or(ryn_api::SpineOrigin::BookFile);
    if spine.is_some() && origin == ryn_api::SpineOrigin::BookFile {
        let current: Option<String> = tx
            .query_row(
                "SELECT spine_origin FROM books WHERE id = ?1",
                [book],
                |r| r.get(0),
            )
            .optional()?
            .flatten();
        if current.as_deref() == Some(spine_origin_text(ryn_api::SpineOrigin::Chosen)) {
            return Ok(());
        }
    }
    let size = |value: u32| (spine.is_some() && value > 0).then_some(i64::from(value));
    tx.execute(
        "UPDATE books SET spine = ?2, spine_origin = ?3, spine_width = ?4, spine_height = ?5
         WHERE id = ?1",
        params![
            book,
            spine.map(BlobRef::file_name),
            spine.map(|_| spine_origin_text(origin)),
            size(width),
            size(height)
        ],
    )?;
    Ok(())
}

fn spine_origin_text(origin: ryn_api::SpineOrigin) -> &'static str {
    match origin {
        ryn_api::SpineOrigin::Chosen => "chosen",
        ryn_api::SpineOrigin::BookFile => "book-file",
    }
}

fn spine_origin_from_text(text: &str) -> ryn_api::SpineOrigin {
    match text {
        "chosen" => ryn_api::SpineOrigin::Chosen,
        _ => ryn_api::SpineOrigin::BookFile,
    }
}

fn spine_size(width: Option<i64>, height: Option<i64>) -> Option<(u32, u32)> {
    let side = |v: Option<i64>| v.and_then(|v| u32::try_from(v).ok()).filter(|v| *v > 0);
    Some((side(width)?, side(height)?))
}

fn origin_text(origin: &ryn_api::CoverOrigin) -> String {
    match origin {
        ryn_api::CoverOrigin::Chosen => "chosen".to_owned(),
        ryn_api::CoverOrigin::BookFile => "book-file".to_owned(),
        // Not UI text: the stored origin of a cover.
        ryn_api::CoverOrigin::Fetched(source) => format!("fetched:{source}"),
    }
}

fn origin_from_text(text: &str) -> Option<ryn_api::CoverOrigin> {
    match text {
        "chosen" => Some(ryn_api::CoverOrigin::Chosen),
        "book-file" => Some(ryn_api::CoverOrigin::BookFile),
        _ => text
            .strip_prefix("fetched:")
            .map(|source| ryn_api::CoverOrigin::Fetched(source.to_owned())),
    }
}

/// A rebuild orders the records of two devices by `seq`, so a record of an older converter can come
/// after one of a newer converter. The newer result stays.
#[allow(clippy::too_many_arguments)]
fn put_conversion(
    tx: &Transaction,
    book: i64,
    source: &BlobRef,
    blob: Option<&BlobRef>,
    size: Option<i64>,
    converter: u32,
    failure: Option<&str>,
    at: Option<Timestamp>,
    notes: Option<&str>,
) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO conversions (book, source, blob, size, converter, failure, at, notes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT (book, source) DO UPDATE SET
             blob = excluded.blob, size = excluded.size, converter = excluded.converter,
             failure = excluded.failure, at = excluded.at, notes = excluded.notes
         WHERE excluded.converter >= conversions.converter",
        params![
            book,
            source.file_name(),
            blob.map(BlobRef::file_name),
            size,
            i64::from(converter),
            failure,
            at.map(|t| t.0),
            notes
        ],
    )?;
    Ok(())
}

fn keep_reading_file(tx: &Transaction, book: i64, source: &BlobRef) -> rusqlite::Result<()> {
    tx.execute(
        "UPDATE formats AS f
         SET added_at = (SELECT MIN(MAX(added_at), 9223372036854775806) + 1 FROM formats
             WHERE book = ?1)
         WHERE f.book = ?1 AND f.blob = ?2 AND f.format != 'epub'
         AND NOT EXISTS (SELECT 1 FROM conversions c
             WHERE c.book = ?1 AND c.source = f.blob AND c.blob IS NOT NULL)
         AND EXISTS (SELECT 1 FROM formats o WHERE o.book = ?1 AND o.blob != f.blob
             AND o.added_at >= f.added_at
             AND (o.format = 'epub' OR EXISTS (SELECT 1 FROM conversions c
                 WHERE c.book = ?1 AND c.source = o.blob AND c.blob IS NOT NULL)))
         AND (EXISTS (SELECT 1 FROM reading_positions WHERE book = ?1)
             OR EXISTS (SELECT 1 FROM bookmarks WHERE book = ?1)
             OR EXISTS (SELECT 1 FROM annotations WHERE book = ?1))",
        params![book, source.file_name()],
    )?;
    Ok(())
}

fn set_column(
    tx: &Transaction,
    column: &str,
    book: i64,
    value: impl rusqlite::ToSql,
) -> rusqlite::Result<()> {
    tx.execute(
        &format!("UPDATE books SET {column} = ?2 WHERE id = ?1"),
        params![book, value],
    )?;
    Ok(())
}

fn is_reading_event(event: &Event) -> bool {
    matches!(
        event,
        Event::StatusSet { .. }
            | Event::ShelfAdded { .. }
            | Event::ShelfRemoved { .. }
            | Event::ReadSet { .. }
            | Event::ProgressRecorded { .. }
            | Event::RatingSet { .. }
            | Event::ReviewSet { .. }
            | Event::ReviewSpoilersSet { .. }
    )
}

fn apply_event(tx: &Transaction, event: &Event, ts: Timestamp) -> rusqlite::Result<()> {
    let book = match event {
        Event::DeviceRegistered {
            key,
            model,
            volume,
            first_seen,
        } => {
            tx.execute(
                "INSERT OR IGNORE INTO devices (key, model, volume, first_seen)
                 VALUES (?1, ?2, ?3, ?4)",
                params![key, model, volume, first_seen.0],
            )?;
            return Ok(());
        }
        Event::DeviceRenamed { key, name } => {
            tx.execute(
                "UPDATE devices SET name = ?2 WHERE key = ?1",
                params![key, name],
            )?;
            return Ok(());
        }
        Event::DeviceForgotten { key } => {
            tx.execute("DELETE FROM devices WHERE key = ?1", [key])?;
            tx.execute("DELETE FROM device_paths WHERE device = ?1", [key])?;
            tx.execute("DELETE FROM syncs WHERE peer = ?1", [key])?;
            return Ok(());
        }
        Event::SyncApplied {
            peer,
            direction,
            changes,
            unticked,
            left_out,
            at,
        } => {
            tx.execute(
                "INSERT INTO syncs (peer, direction, changes, unticked, left_out, at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    peer,
                    direction.map(direction_name),
                    i64::from(*changes),
                    i64::from(*unticked),
                    i64::from(*left_out),
                    at.0
                ],
            )?;
            return Ok(());
        }
        Event::WordSaved {
            term,
            library,
            book,
            saved_at,
        } => {
            tx.execute(
                "INSERT INTO words (key, term, library, book, saved_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (key) DO UPDATE SET term = excluded.term,
                    library = excluded.library, book = excluded.book,
                    saved_at = excluded.saved_at
                 WHERE excluded.saved_at < words.saved_at",
                params![
                    ryn_api::word_key(term),
                    term,
                    library.0,
                    (book.0 <= MAX_BOOK_ID).then_some(book.0 as i64),
                    saved_at.0
                ],
            )?;
            return Ok(());
        }
        Event::WordRemoved { term } => {
            tx.execute(
                "DELETE FROM words WHERE key = ?1",
                [ryn_api::word_key(term)],
            )?;
            return Ok(());
        }
        Event::SmartShelfSet { id, name, rules } => {
            smart::apply_set(tx, id, name, rules)?;
            return Ok(());
        }
        Event::SmartShelfRemoved { id } => {
            tx.execute("DELETE FROM smart_shelves WHERE id = ?1", [id])?;
            return Ok(());
        }
        Event::NotDuplicates { books } => {
            let books = in_range(books);
            health::apply_not_duplicates(tx, &books)?;
            return Ok(());
        }
        Event::NotDuplicatesUndone { books } => {
            health::apply_not_duplicates_undone(tx, &in_range(books))?;
            return Ok(());
        }
        event => event.book().map_or(0, |b| b.0 as i64),
    };
    match event {
        Event::BookAdded {
            title,
            authors,
            added_at,
            ..
        } => {
            tx.execute(
                "INSERT OR REPLACE INTO books (id, title, sort_title, search, added_at)
                 VALUES (?1, ?2, ?3, '', ?4)",
                params![book, title, sort_title(title), added_at.0],
            )?;
            replace_list(tx, "authors", "name", book, authors)?;
            refresh_author_sort(tx, book, authors)?;
            refresh_search(tx, book)?;
        }
        Event::BookRemoved { .. } => {
            set_column(tx, "removed", book, 1)?;
            // Compaction keeps only this record of the removed book with the highest ID: the ID
            // stays used.
            tx.execute("INSERT OR IGNORE INTO removed_ids (id) VALUES (?1)", [book])?;
        }
        Event::TitleSet { title, .. } => {
            tx.execute(
                "UPDATE books SET title = ?2, sort_title = ?3 WHERE id = ?1",
                params![book, title, sort_title(title)],
            )?;
            refresh_search(tx, book)?;
        }
        Event::AuthorsSet { authors, .. } => {
            replace_list(tx, "authors", "name", book, authors)?;
            refresh_author_sort(tx, book, authors)?;
            refresh_search(tx, book)?;
        }
        Event::SeriesSet { series, .. } => {
            tx.execute(
                "UPDATE books SET series = ?2, series_index = ?3 WHERE id = ?1",
                params![
                    book,
                    series.as_ref().map(|s| s.name.clone()),
                    series.as_ref().map(|s| s.index)
                ],
            )?;
            refresh_search(tx, book)?;
        }
        Event::LanguagesSet { languages, .. } => {
            replace_list(tx, "languages", "lang", book, languages)?
        }
        Event::IdentifierSet { scheme, value, .. } => match value {
            Some(value) => {
                tx.execute(
                    "INSERT OR REPLACE INTO identifiers (book, scheme, value) VALUES (?1, ?2, ?3)",
                    params![book, scheme, value],
                )?;
            }
            None => {
                tx.execute(
                    "DELETE FROM identifiers WHERE book = ?1 AND scheme = ?2",
                    params![book, scheme],
                )?;
            }
        },
        Event::DescriptionSet { description, .. } => {
            set_column(tx, "description", book, description)?
        }
        Event::PublisherSet { publisher, .. } => set_column(tx, "publisher", book, publisher)?,
        Event::PubdateSet { pubdate, .. } => set_column(tx, "pubdate", book, pubdate)?,
        Event::GenresSet { genres, .. } => replace_list(tx, "genres", "genre", book, genres)?,
        Event::TagsSet { tags, .. } => replace_list(tx, "tags", "tag", book, tags)?,
        Event::PageCountSet {
            pages, estimated, ..
        } => {
            set_column(tx, "page_count", book, pages)?;
            set_column(tx, "page_count_estimated", book, estimated)?;
        }
        Event::WordCountSet { words, .. } => {
            set_column(tx, "word_count", book, words.map(clamp_i64))?;
            set_column(tx, "word_count_at", book, words.map(|_| ts.0))?;
        }
        Event::VoiceDetected {
            voice,
            source,
            rules,
            ..
        } => {
            set_column(tx, "voice_auto", book, voice)?;
            set_column(tx, "voice_source", book, source.map(source_name))?;
            set_column(tx, "voice_rules", book, i64::from(*rules))?;
        }
        Event::VoiceChosen { voice, .. } => set_column(tx, "voice_chosen", book, voice)?,
        Event::SectionChosen { genre, .. } => set_column(tx, "section_chosen", book, genre)?,
        Event::CoverSet { cover, origin, .. } => {
            set_column(tx, "cover", book, cover.as_ref().map(BlobRef::file_name))?;
            let origin = cover.as_ref().and(origin.as_ref()).map(origin_text);
            set_column(tx, "cover_origin", book, origin)?;
        }
        Event::SpineSet {
            spine,
            origin,
            width,
            height,
            ..
        } => apply_spine(tx, book, spine.as_ref(), *origin, (*width, *height))?,
        Event::FormatAdded {
            format,
            blob,
            size,
            original_name,
            ..
        } => {
            // A format joins after each format that is there already: a clock that went back must
            // not move the reader to the file of a later format.
            tx.execute(
                "INSERT OR REPLACE INTO formats (book, format, blob, size, original_name, added_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, MAX(?6, COALESCE((SELECT MIN(MAX(added_at),
                     9223372036854775806) + 1 FROM formats WHERE book = ?1 AND format != ?2),
                     ?6)))",
                params![
                    book,
                    format.extension(),
                    blob.file_name(),
                    clamp_i64(*size),
                    original_name,
                    ts.0
                ],
            )?;
        }
        Event::FormatRemoved { format, .. } => {
            tx.execute(
                "DELETE FROM conversions WHERE book = ?1 AND source IN
                    (SELECT blob FROM formats WHERE book = ?1 AND format = ?2)",
                params![book, format.extension()],
            )?;
            tx.execute(
                "DELETE FROM formats WHERE book = ?1 AND format = ?2",
                params![book, format.extension()],
            )?;
        }
        Event::ConversionAdded {
            source,
            blob,
            size,
            converter,
            notes,
            ..
        } => {
            let notes = if notes.is_empty() {
                None
            } else {
                serde_json::to_string(notes).ok()
            };
            keep_reading_file(tx, book, source)?;
            put_conversion(
                tx,
                book,
                source,
                Some(blob),
                Some(clamp_i64(*size)),
                *converter,
                None,
                Some(ts),
                notes.as_deref(),
            )?;
        }
        Event::ConversionFailed {
            source,
            converter,
            reason,
            ..
        } => {
            let reason = serde_json::to_string(reason).ok();
            put_conversion(
                tx,
                book,
                source,
                None,
                None,
                *converter,
                reason.as_deref(),
                None,
                None,
            )?;
        }
        Event::ConversionNotNeeded {
            source, converter, ..
        } => {
            put_conversion(tx, book, source, None, None, *converter, None, None, None)?;
        }
        Event::StatusSet { status, at, .. } => {
            tx.execute(
                "UPDATE books SET status = ?2, status_at = ?3 WHERE id = ?1",
                params![book, status.map(ReadingStatus::as_str), at.map(|t| t.0)],
            )?;
        }
        Event::ShelfAdded { shelf, .. } => {
            tx.execute(
                "INSERT OR IGNORE INTO shelves (book, shelf) VALUES (?1, ?2)",
                params![book, shelf],
            )?;
        }
        Event::ShelfRemoved { shelf, .. } => {
            tx.execute(
                "DELETE FROM shelves WHERE book = ?1 AND shelf = ?2",
                params![book, shelf],
            )?;
        }
        Event::ReadSet {
            read,
            started,
            finished,
            outcome,
            rating,
            ..
        } => {
            tx.execute(
                "INSERT OR REPLACE INTO reads (book, number, started, finished, outcome, rating)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    book,
                    *read as i64,
                    started.map(|t| t.0),
                    finished.map(|t| t.0),
                    outcome_str(*outcome),
                    rating.map(i64::from)
                ],
            )?;
        }
        Event::ProgressRecorded {
            percent,
            at,
            source,
            undated,
            ..
        } => {
            tx.execute(
                "UPDATE books SET percent_read = ?2, progress_at = ?3,
                        last_read = CASE WHEN ?5 THEN last_read ELSE ?3 END,
                        progress_source = ?4
                 WHERE id = ?1",
                params![
                    book,
                    *percent as f64,
                    at.0,
                    progress_source(source.as_deref()),
                    undated
                ],
            )?;
        }
        Event::TimeSpentRecorded {
            seconds,
            at,
            device,
            ..
        } => {
            tx.execute(
                "INSERT OR REPLACE INTO device_time (book, device, seconds, at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    book,
                    device.as_deref().unwrap_or_default(),
                    capped(*seconds, MAX_SECONDS),
                    at.0
                ],
            )?;
            set_time_spent(tx, book)?;
        }
        Event::RestEstimateRecorded { seconds, at, .. } => {
            tx.execute(
                "UPDATE books SET rest_estimate = ?2, rest_estimate_at = ?3 WHERE id = ?1",
                params![book, capped(*seconds, MAX_SECONDS), at.0],
            )?;
        }
        Event::RatingSet { rating, at, .. } => {
            tx.execute(
                "UPDATE books SET rating = ?2, rating_at = ?3 WHERE id = ?1",
                params![book, rating.map(i64::from), at.0],
            )?;
        }
        Event::ReviewSet { review, at, .. } => {
            tx.execute(
                "UPDATE books SET review = ?2, review_at = ?3 WHERE id = ?1",
                params![book, review, at.0],
            )?;
        }
        Event::ReviewSpoilersSet { spoilers, .. } => {
            set_column(tx, "review_spoilers", book, i64::from(*spoilers))?
        }
        Event::ServiceReviewUpdated {
            service, updated, ..
        } => match updated {
            Some(updated) => {
                tx.execute(
                    "INSERT OR REPLACE INTO service_reviews (book, service, updated)
                     VALUES (?1, ?2, ?3)",
                    params![book, service, updated.0],
                )?;
            }
            None => {
                tx.execute(
                    "DELETE FROM service_reviews WHERE book = ?1 AND service = ?2",
                    params![book, service],
                )?;
            }
        },
        Event::MetadataFetched { sources, at, .. } => {
            tx.execute(
                "UPDATE books SET metadata_sources = ?2, metadata_at = ?3 WHERE id = ?1",
                params![
                    book,
                    serde_json::to_string(sources).expect("a list of text always serializes"),
                    at.0
                ],
            )?;
        }
        Event::ReadingTimeRecorded {
            started,
            seconds,
            sample_words,
            sample_seconds,
            sample_pages,
            ..
        } => {
            let seconds = capped(*seconds, MAX_SECONDS);
            tx.execute(
                "UPDATE books SET time_in_reader = MIN(time_in_reader + ?2, ?3) WHERE id = ?1",
                params![book, seconds, MAX_SECONDS as i64],
            )?;
            set_time_spent(tx, book)?;
            tx.execute(
                "INSERT INTO reading_time
                    (book, started, seconds, sample_words, sample_seconds, sample_pages)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    book,
                    started.0,
                    seconds,
                    capped(*sample_words, MAX_SAMPLE_AMOUNT),
                    capped(*sample_seconds, MAX_SECONDS),
                    capped(*sample_pages, MAX_SAMPLE_AMOUNT)
                ],
            )?;
        }
        Event::ExtraSet { key, value, .. } => match value {
            Some(value) => {
                tx.execute(
                    "INSERT OR REPLACE INTO extra (book, key, value) VALUES (?1, ?2, ?3)",
                    params![book, key, value],
                )?;
            }
            None => {
                tx.execute(
                    "DELETE FROM extra WHERE book = ?1 AND key = ?2",
                    params![book, key],
                )?;
            }
        },
        Event::DevicePathSet { device, path, .. } => match path {
            Some(path) => {
                tx.execute(
                    "INSERT OR REPLACE INTO device_paths (book, device, path) VALUES (?1, ?2, ?3)",
                    params![book, device, path],
                )?;
            }
            None => {
                tx.execute(
                    "DELETE FROM device_paths WHERE book = ?1 AND device = ?2",
                    params![book, device],
                )?;
            }
        },
        Event::AnnotationSet {
            id,
            kind,
            text,
            note,
            chapter_title,
            chapter_index,
            chapter_progress,
            position,
            created,
            modified,
            source,
            color,
            context,
            anchor,
            location,
            ..
        } => {
            let notes = context
                .as_ref()
                .filter(|c| !c.notes.is_empty())
                .map(|c| serde_json::to_string(&c.notes).expect("a `Footnote` is only text"));
            tx.execute(
                "INSERT OR REPLACE INTO annotations (book, id, kind, text, note, chapter_title,
                    chapter_index, chapter_progress, position, created, modified, source,
                    context_before, context_after, context_notes, anchor_chapter, anchor_start,
                    anchor_end, book_position, print_page, anchor_rules, anchor_hash,
                    anchor_before, anchor_after, color)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16,
                    ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25)",
                params![
                    book,
                    id,
                    match kind {
                        AnnotationKind::Highlight => "highlight",
                        AnnotationKind::Note => "note",
                    },
                    text,
                    note,
                    chapter_title,
                    chapter_index.map(i64::from),
                    *chapter_progress as f64,
                    position,
                    created.map(|t| t.0),
                    modified.map(|t| t.0),
                    source,
                    context.as_ref().map(|c| c.before.clone()),
                    context.as_ref().map(|c| c.after.clone()),
                    notes,
                    anchor.as_ref().map(|a| a.chapter.clone()),
                    anchor.as_ref().map(|a| i64::from(a.start)),
                    anchor.as_ref().map(|a| i64::from(a.end)),
                    location.as_ref().map(|l| f64::from(l.position)),
                    location.as_ref().and_then(|l| l.print_page.clone()),
                    anchor.as_ref().map(|a| i64::from(a.rules)),
                    anchor.as_ref().map(|a| a.book_hash.as_str()),
                    anchor.as_ref().map(|a| a.before.as_str()),
                    anchor.as_ref().map(|a| a.after.as_str()),
                    color_name(*color),
                ],
            )?;
        }
        Event::AnnotationRemoved { id, .. } => {
            tx.execute(
                "DELETE FROM annotations WHERE book = ?1 AND id = ?2",
                params![book, id],
            )?;
        }
        Event::BookmarkSet {
            id,
            chapter,
            offset,
            block,
            title,
            text,
            created,
            ..
        } => {
            tx.execute(
                "INSERT OR REPLACE INTO bookmarks
                     (book, id, chapter, offset, block, title, text, created)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    book,
                    id,
                    chapter,
                    i64::from(*offset),
                    i64::from(*block),
                    title,
                    text,
                    created.0
                ],
            )?;
        }
        Event::BookmarkRemoved { id, .. } => {
            tx.execute(
                "DELETE FROM bookmarks WHERE book = ?1 AND id = ?2",
                params![book, id],
            )?;
        }
        Event::DeviceRegistered { .. }
        | Event::DeviceRenamed { .. }
        | Event::DeviceForgotten { .. }
        | Event::SyncApplied { .. }
        | Event::WordSaved { .. }
        | Event::WordRemoved { .. }
        | Event::SmartShelfSet { .. }
        | Event::SmartShelfRemoved { .. }
        | Event::NotDuplicates { .. }
        | Event::NotDuplicatesUndone { .. } => {}
        Event::BooksMerged { removed, reads, .. } => {
            health::apply_merge(tx, book, &in_range(removed), *reads, ts)?
        }
        Event::FindingIgnored { check, ignored, .. } => {
            health::apply_ignored(tx, book, check, *ignored)?
        }
        Event::TallerCoverNotFound { cover, sources, .. } => {
            health::apply_settled(tx, book, cover, sources)?
        }
        Event::ReadingPositionSet {
            chapter,
            offset,
            block,
            at,
            ..
        } => {
            tx.execute(
                "INSERT OR REPLACE INTO reading_positions (book, chapter, offset, block, at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![book, chapter, i64::from(*offset), i64::from(*block), at.0],
            )?;
        }
        Event::ServiceSynced { service, at, .. } => {
            tx.execute(
                "INSERT OR REPLACE INTO service_synced (book, service, at) VALUES (?1, ?2, ?3)",
                params![book, service, at.0],
            )?;
        }
        Event::ServiceBaseSet {
            service,
            account,
            remote_id,
            status,
            shelves,
            rating,
            review,
            review_spoilers,
            read_at,
            ..
        } => {
            let shelves = serde_json::to_string(shelves).unwrap_or_else(|_| "[]".to_owned());
            tx.execute(
                "INSERT OR REPLACE INTO service_base
                 (book, service, account, remote_id, status, shelves, rating, review,
                  review_spoilers, read_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    book,
                    service,
                    account,
                    remote_id,
                    status.map(ReadingStatus::as_str),
                    shelves,
                    rating.map(i64::from),
                    review,
                    i64::from(*review_spoilers),
                    read_at.map(|t| t.0)
                ],
            )?;
        }
        Event::ServiceProgressSent {
            service,
            account,
            remote_id,
            percent,
            at,
            ..
        } => {
            tx.execute(
                "INSERT OR REPLACE INTO service_progress
                 (book, service, account, remote_id, percent, at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![book, service, account, remote_id, i64::from(*percent), at.0],
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "cache_out_of_range_values_tests.rs"]
mod out_of_range_values_tests;

#[cfg(test)]
#[path = "cache_plan_tests.rs"]
mod plan;

#[cfg(test)]
#[path = "cache_wal_tests.rs"]
mod wal_tests;

#[cfg(test)]
#[path = "cache_first_read_tests.rs"]
mod first_read_tests;

#[cfg(test)]
#[path = "cache_list_in_parts_tests.rs"]
mod list_in_parts_tests;

#[cfg(test)]
#[path = "cache_open_locked_tests.rs"]
mod open_locked_tests;

#[cfg(test)]
#[path = "cache_shown_values_tests.rs"]
mod shown_values_tests;

#[cfg(test)]
#[path = "cache_one_highlight_and_one_shelf_tests.rs"]
mod one_highlight_and_one_shelf_tests;
