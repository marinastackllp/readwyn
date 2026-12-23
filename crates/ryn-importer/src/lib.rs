//! The one-time calibre importer.
//!
//! The importer reads a calibre library folder: `metadata.db`, the book files, and the
//! covers. It reads a copy of `metadata.db` and never writes to the calibre library. It
//! keeps book IDs, identifiers, covers, files, ratings, reviews, and all Kobo and
//! Goodreads data. A custom column without a native field, and a value that the native
//! field of its column cannot take, are kept as extra fields named `#<label>`.
//!
//! A calibre library comes from outside (`docs/security.md`). The importer copies only
//! regular files inside the library folder, reads only the tables of `metadata.db` (no
//! view), and reads at most a fixed amount of text and cover bytes.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use ryn_text::text;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::Hash;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use rusqlite::config::DbConfig;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OptionalExtension};
use ryn_api::fault::Fault;
use ryn_api::{
    ApiError, BookId, ErrorKind, Format, ReadOutcome, ReadingStatus, SeriesRef, Timestamp,
};
use ryn_device::DeviceError;
use ryn_device::database::{ReadConnection, ReadError};
use ryn_parse::clean::{clean_text, clean_value};
use ryn_parse::cut::{cut_bytes, cut_text};
use ryn_store::{BlobStore, Event, Store, StoreError};

/// The extra field that keeps a book's calibre `uuid`. Device sync uses it to match the
/// books that calibre put on a Kobo (`metadata.calibre` on the device lists them by
/// `uuid`).
pub const CALIBRE_UUID: &str = "calibre:uuid";

/// The extra field that keeps the calibre book ID of a book that got another ID: an import
/// into a library that had books ([`CalibreLibrary::book_events_as`]). A book without it
/// has its calibre ID as its ID.
pub const CALIBRE_ID: &str = "calibre:id";

/// The identifiers of a calibre book that a match with the books of a library reads
/// (`docs/library/health.md`, "Match strengths").
const MATCHED_IDENTIFIERS: [&str; 3] = ["isbn", "openlibrary", "openlibrary_work"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportSummary {
    pub books: u32,
    pub warnings: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("{0} is not a calibre library: it has no metadata.db")]
    NotALibrary(PathBuf),
    #[error("cannot read the calibre database: {0}")]
    Database(#[from] rusqlite::Error),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("the calibre database gives more than {1} MB of data for {0}")]
    TooLarge(&'static str, u64),
    /// A change of calibre that did not end is beside `metadata.db`, in a form that only
    /// calibre can end ([`ReadError::refused`]).
    #[error("{}", text!("importer-library-unfinished"))]
    Unfinished,
    /// The copy of `metadata.db` was not made.
    #[error("cannot copy the calibre database: {0}")]
    Copy(String),
    /// A fault of the computer stopped the import: for example, the calibre library folder
    /// or a file that the scan found went away during the import.
    #[error("{}", fault_message(.0))]
    Fault(Fault),
}

fn fault_message(fault: &Fault) -> String {
    fault.message()
}

impl ImportError {
    /// The fault of the computer that gave this error, if one did (`docs/storage.md`,
    /// "Faults of the computer"). An error of a file or of SQLite gives the fault as the
    /// store gives it (`StoreError::fault`).
    pub fn fault(&self) -> Option<Fault> {
        match self {
            ImportError::Fault(fault) => Some(*fault),
            ImportError::Store(error) => error.fault(),
            ImportError::Database(rusqlite::Error::SqliteFailure(error, _)) => {
                StoreError::Cache(rusqlite::Error::SqliteFailure(*error, None)).fault()
            }
            _ => None,
        }
    }
}

impl From<DeviceError> for ImportError {
    fn from(error: DeviceError) -> ImportError {
        match error {
            DeviceError::Io { path, source } => ImportError::Store(StoreError::Io { path, source }),
            DeviceError::Invalid(reason) => ImportError::Copy(reason),
        }
    }
}

/// The errors of the copy of `metadata.db` ([`open_read_only`]). An error of a file, of the
/// calibre library or of the copy, keeps its fault of the computer.
impl ReadError for ImportError {
    fn refused() -> ImportError {
        ImportError::Unfinished
    }

    fn of_copy_file(path: &Path, error: io::Error) -> ImportError {
        ImportError::Store(StoreError::io(path, error))
    }
}

/// The error of a call that the import stopped: the message of the fault of the computer,
/// if a fault stopped it. The user never reads the words of the system, for example
/// "…/blobs: No such file or directory (os error 2)".
impl From<ImportError> for ApiError {
    fn from(error: ImportError) -> ApiError {
        if let Some(fault) = error.fault() {
            return fault.error();
        }
        let kind = match error {
            ImportError::NotALibrary(_) => ErrorKind::NotFound,
            ImportError::Store(StoreError::Io { .. }) => ErrorKind::Io,
            _ => ErrorKind::Other,
        };
        ApiError::new(kind, error.to_string())
    }
}

/// The fault of a file that the scan found and that is gone now: the calibre library
/// folder or the folder of the book went away with it, or only the file did.
fn gone(root: &Path, folder: &Path) -> Fault {
    if root.is_dir() && folder.is_dir() {
        Fault::FileGone
    } else {
        Fault::FolderGone
    }
}

const MIB: u64 = 1024 * 1024;

/// The longest single value that the importer reads from `metadata.db`: 64 MiB. A value of
/// a real calibre library is at most a book description or a review of some kB; SQLite's
/// own default is 1,000,000,000 bytes. A crafted schema (the default value of a column
/// that a row does not store) can make a value of that size for each row of a small file
/// (`docs/security.md`). The importer reads no generated column ([`ReadRule`]).
const MAX_VALUE_BYTES: i32 = 64 * 1024 * 1024;

/// The largest `metadata.db`, and the largest `-wal` or `-journal` file beside it, that the
/// import copies: 4 GiB. The database of a library of 60,000 books has some hundred MB; a
/// sparse file from an archive can have any size and would fill the disk
/// (`docs/security.md`).
const MAX_DATABASE_BYTES: u64 = 4 * 1024 * MIB;

/// The memory that the scan keeps for all books, as [`MemoryBudget`] counts it (the rows
/// of `books`, the custom columns and their values, and the file names): 1 GiB. By this
/// count a book costs about 700 bytes and a custom value about 220 bytes, so a library of
/// 60,000 books with ten custom columns keeps about 200 MB. A join can repeat a row for
/// every book, so the size of `metadata.db` alone does not bound it. The growth of a
/// `Vec` or a `HashMap` can at most double the count (`docs/security.md`).
const MAX_SCAN_BYTES: u64 = 1024 * MIB;

/// The memory that the scan keeps for one book, as [`MemoryBudget`] counts it (its
/// authors, languages, tags, series, publishers, ratings, identifiers, and files): 256 MiB,
/// far above the few kB of a real book (`docs/security.md`).
const MAX_BOOK_BYTES: u64 = 256 * MIB;

/// The longest name that the importer reads from `metadata.db`: 256 KiB. A name is each
/// text other than a description, a review, and a value of a custom column: a title, an
/// author, a series, a publisher, a tag, a language, an identifier, a shelf, a name of a
/// file, a path, a date. A longer name is cut and ends in "…". A real title has some ten
/// characters; a default value can give a name of 64 MiB for each row of a small file,
/// and the cache makes several copies of a name (its sort key, its search text)
/// (`docs/security.md`).
const MAX_NAME_BYTES: usize = 256 * 1024;

/// The highest calibre book ID that the import keeps as the ID of the book: 2^32. A book
/// with an ID of 0, a negative ID, or a higher ID gets a free ID. calibre counts its IDs
/// from 1; the IDs of the library end at `MAX_BOOK_ID` of `ryn-store` (2^40), and a kept
/// ID near that end would leave no ID for new books (`docs/security.md`).
const MAX_KEPT_BOOK_ID: i64 = 1 << 32;

/// The most custom columns that the importer reads: 1,000. A calibre user has some ten
/// custom columns. The importer runs a query for each column (`docs/security.md`).
const MAX_CUSTOM_COLUMNS: i64 = 1000;

/// The bytes that [`MemoryBudget`] counts for each heap allocation of an item, on top of
/// its text: the allocator rounds a small block up and keeps a header. With it, an empty
/// text still costs memory, so a join that repeats empty rows cannot grow a list without
/// bound (`docs/security.md`).
const ALLOCATION_BYTES: usize = 32;

/// The largest `cover.jpg` that the import copies: 64 MiB. calibre keeps a cover of some
/// hundred kB; a scan of a cover at 600 dpi is about 10 MB (`docs/security.md`).
const MAX_COVER_BYTES: u64 = 64 * MIB;

// The longest description that the import keeps: the bound of every description from
// outside (`ryn_parse::markup::MAX_DESCRIPTION_BYTES`). A longer description is cut and
// ends in "…", with a warning.
use ryn_parse::markup::MAX_DESCRIPTION_BYTES;

// The most Goodreads shelves that one book keeps: the bound of the shelves of a book from
// outside (`ryn_api::MAX_BOOK_SHELVES`). The shelves after them in the order of their names
// go, with a warning.
use ryn_api::MAX_BOOK_SHELVES;

/// The most warnings that the import of one book gives: 100. The warnings past it are
/// counted, not made, and one more warning gives their count. A real book gives a few
/// warnings; 100,000 rows of `data` gave a warning each (`docs/security.md`).
const MAX_BOOK_WARNINGS: usize = 100;

/// The longest name in a warning, in characters: 200. A longer title, path, or format is
/// cut and ends in "…". A warning names the title of its book, and a title can have
/// [`MAX_NAME_BYTES`] (`docs/security.md`).
const MAX_WARNING_NAME: usize = 200;

/// `text` as a warning names it: cut to [`MAX_WARNING_NAME`] characters, with "…" at the
/// end if the cut took a part of it, and under the clean text rule.
fn warning_name(text: &str) -> String {
    match text.char_indices().nth(MAX_WARNING_NAME) {
        Some((end, _)) => {
            let mut name = clean_text(&text[..end]);
            name.push('…');
            name
        }
        None => clean_text(text),
    }
}

/// The warnings of the import of one book, in the list of the caller: at most
/// [`MAX_BOOK_WARNINGS`]. A warning past the limit is counted and not made, and
/// [`BookWarnings::finish`] gives the count in one more warning.
struct BookWarnings<'a> {
    out: &'a mut Vec<String>,
    start: usize,
    more: u64,
}

impl<'a> BookWarnings<'a> {
    fn new(out: &'a mut Vec<String>) -> BookWarnings<'a> {
        let start = out.len();
        BookWarnings {
            out,
            start,
            more: 0,
        }
    }

    /// Adds the warning that `warning` makes, if the book has room for it.
    fn push(&mut self, warning: impl FnOnce() -> String) {
        if self.out.len().saturating_sub(self.start) < MAX_BOOK_WARNINGS {
            self.out.push(warning());
        } else {
            self.more += 1;
        }
    }

    /// Adds the count of the warnings past the limit, if any.
    fn finish(self, title: &str, id: i64) {
        if self.more > 0 {
            self.out.push(text!(
                "importer-more-warnings",
                title = title,
                id = id,
                count = self.more
            ));
        }
    }
}

/// A count of the memory that the importer may still keep for what it reads from
/// `metadata.db`. Each item costs the size of its record, [`ALLOCATION_BYTES`] for each of
/// its heap allocations, and the bytes of its text. An empty item therefore costs bytes
/// too, and the count bounds the number of items as well as their text.
struct MemoryBudget {
    left: u64,
    limit: u64,
    what: &'static str,
}

impl MemoryBudget {
    fn new(limit: u64, what: &'static str) -> MemoryBudget {
        MemoryBudget {
            left: limit,
            limit,
            what,
        }
    }

    fn take(&mut self, bytes: usize) -> Result<(), ImportError> {
        match self.left.checked_sub(bytes as u64) {
            Some(left) => {
                self.left = left;
                Ok(())
            }
            None => Err(ImportError::TooLarge(self.what, self.limit / MIB)),
        }
    }

    fn item(&mut self, record: usize, allocations: usize, text: usize) -> Result<(), ImportError> {
        self.take(
            record
                .saturating_add(allocations.saturating_mul(ALLOCATION_BYTES))
                .saturating_add(text),
        )
    }
}

fn string_cost(text: &str) -> usize {
    std::mem::size_of::<String>() + ALLOCATION_BYTES + text.len()
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum LibraryFile {
    /// A regular file inside the library folder: its path with symbolic links resolved,
    /// and its size.
    File {
        path: PathBuf,
        size: u64,
    },
    Missing,
    /// The path, with symbolic links resolved, is outside the library folder: an absolute
    /// `books.path`, a `..`, or a symbolic link that leads out.
    Outside,
    /// The path is inside, but not a regular file: a folder, a FIFO, or a device.
    NotAFile,
}

/// Checks the file at `path` against the library folder `root` (with symbolic links
/// resolved). The import copies only a [`LibraryFile::File`].
fn library_file(root: &Path, path: &Path) -> LibraryFile {
    let Some(real) = std::fs::canonicalize(path)
        .ok()
        .or_else(|| in_other_form(path).and_then(|p| std::fs::canonicalize(p).ok()))
    else {
        return LibraryFile::Missing;
    };
    if !real.starts_with(root) {
        return LibraryFile::Outside;
    }
    match std::fs::metadata(&real) {
        Ok(meta) if meta.is_file() => LibraryFile::File {
            path: real,
            size: meta.len(),
        },
        Ok(_) => LibraryFile::NotAFile,
        Err(_) => LibraryFile::Missing,
    }
}

/// `path` with each missing part found under its other Unicode form. calibre stores a name
/// composed (NFC); a library that a Mac copied can hold it decomposed (NFD), or the other
/// way. `None` if a part is missing in both forms, or if two names of one folder match.
fn in_other_form(path: &Path) -> Option<PathBuf> {
    use unicode_normalization::UnicodeNormalization as _;
    if path.exists() {
        return Some(path.to_owned());
    }
    let parent = in_other_form(path.parent()?)?;
    let wanted: String = path.file_name()?.to_str()?.nfc().collect();
    let mut matches = std::fs::read_dir(&parent).ok()?.flatten().filter(|entry| {
        entry
            .file_name()
            .to_str()
            .is_some_and(|name| name.nfc().eq(wanted.chars()))
    });
    let found = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    Some(parent.join(found.file_name()))
}

/// Reads the file at `path`, but at most `cap` bytes: `None` if it is longer. The error of
/// the system if the file does not read.
fn read_capped(path: &Path, cap: u64) -> io::Result<Option<Vec<u8>>> {
    let file = std::fs::File::open(path)?;
    let mut bytes = Vec::new();
    file.take(cap + 1).read_to_end(&mut bytes)?;
    Ok((bytes.len() as u64 <= cap).then_some(bytes))
}

/// The calibre library location that calibre itself uses: `library_path` in
/// `global.py.json` of the calibre preferences (`~/Library/Preferences/calibre` on macOS,
/// `~/.config/calibre` on Linux, `%APPDATA%\calibre` on Windows), else `~/Calibre Library`.
pub fn default_library_location(home: &Path) -> PathBuf {
    let own_home = std::env::home_dir().is_some_and(|h| h == home);
    let app_data = own_home
        .then(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .flatten();
    let prefs = calibre_prefs_file(home, app_data.as_deref());
    std::fs::read_to_string(prefs)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|json| json.get("library_path")?.as_str().map(PathBuf::from))
        // Not UI text: the default folder of a calibre library.
        .unwrap_or_else(|| home.join("Calibre Library"))
}

/// The file of the calibre preferences under `home`. On Windows, `app_data` is
/// `%APPDATA%` of the user, if `home` is the home folder of the user; else the file is in
/// `<home>\AppData\Roaming`.
fn calibre_prefs_file(home: &Path, app_data: Option<&Path>) -> PathBuf {
    if cfg!(target_os = "linux") {
        home.join(".config/calibre/global.py.json")
    } else if cfg!(windows) {
        app_data
            .map(Path::to_path_buf)
            // Not UI text: the names of folders.
            .unwrap_or_else(|| home.join("AppData").join("Roaming"))
            .join("calibre")
            .join("global.py.json")
    } else {
        home.join("Library/Preferences/calibre/global.py.json")
    }
}

/// The exclusive Goodreads shelves, in the order that wins if a book has several.
const STATUS_PRIORITY: [ReadingStatus; 5] = [
    ReadingStatus::CurrentlyReading,
    ReadingStatus::Read,
    ReadingStatus::DidNotFinish,
    ReadingStatus::NextUp,
    ReadingStatus::ToRead,
];

/// Parses a calibre timestamp, for example `2024-05-01 12:34:56.123456+00:00`.
/// calibre stores an unknown date as the year 101; that is `None`.
pub fn parse_calibre_datetime(text: &str) -> Option<Timestamp> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let normalized = if text.len() > 10 && text.as_bytes()[10] == b' ' {
        format!("{}T{}", &text[..10], &text[11..])
    } else if text.len() == 10 {
        format!("{text}T00:00:00+00:00")
    } else {
        text.to_owned()
    };
    let timestamp = Timestamp::parse_rfc3339(&normalized)?;
    if timestamp.to_datetime().year() <= 101 {
        return None;
    }
    Some(timestamp)
}

#[derive(Debug, Clone)]
struct Column {
    id: i64,
    label: String,
    datatype: String,
    normalized: bool,
    /// `is_multiple`: a value of the column is a list, also with one entry.
    multiple: bool,
}

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Int(i64),
    Float(f64),
    Text(String),
    Texts(Vec<String>),
}

impl Value {
    fn render(&self) -> String {
        match self {
            Value::Int(n) => n.to_string(),
            Value::Float(f) => f.to_string(),
            Value::Text(t) => t.clone(),
            Value::Texts(t) => t.join(", "),
        }
    }

    fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(n) => Some(*n),
            Value::Float(f) => Some(*f as i64),
            Value::Text(t) => t.trim().parse().ok(),
            Value::Texts(_) => None,
        }
    }

    fn texts(&self) -> Vec<String> {
        match self {
            Value::Texts(t) => t.clone(),
            other => vec![other.render()],
        }
    }
}

/// A text of `metadata.db` as the importer reads it, cut to at most `max` bytes
/// ([`cut_bytes`]): a TEXT or a BLOB with each byte that is not UTF-8 replaced by
/// U+FFFD, a number as its decimal text, and no text for NULL. SQLite keeps the type of
/// each value, not of its column, so a column of text can hold any type, and a text can
/// hold any bytes (`docs/security.md`).
fn text_at(row: &rusqlite::Row<'_>, index: usize, max: usize) -> rusqlite::Result<Option<String>> {
    Ok(match row.get_ref(index)? {
        ValueRef::Null => None,
        ValueRef::Integer(n) => Some(n.to_string()),
        ValueRef::Real(f) => Some(f.to_string()),
        ValueRef::Text(bytes) | ValueRef::Blob(bytes) => Some(cut_bytes(bytes, max)),
    })
}

/// An integer of `metadata.db`: an INTEGER, a REAL without a fraction, or a TEXT that
/// holds an integer. Else none (see [`text_at`]).
fn int_at(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<Option<i64>> {
    Ok(match row.get_ref(index)? {
        ValueRef::Integer(n) => Some(n),
        ValueRef::Real(f) => (f.fract() == 0.0 && f.abs() < 9.0e18).then_some(f as i64),
        ValueRef::Text(bytes) => std::str::from_utf8(bytes)
            .ok()
            .and_then(|text| text.trim().parse().ok()),
        ValueRef::Null | ValueRef::Blob(_) => None,
    })
}

/// A finite number of `metadata.db`: an INTEGER, a REAL, or a TEXT that holds a number.
/// Else none (see [`text_at`]).
fn real_at(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<Option<f64>> {
    let number = match row.get_ref(index)? {
        ValueRef::Integer(n) => Some(n as f64),
        ValueRef::Real(f) => Some(f),
        ValueRef::Text(bytes) => std::str::from_utf8(bytes)
            .ok()
            .and_then(|text| text.trim().parse::<f64>().ok()),
        ValueRef::Null | ValueRef::Blob(_) => None,
    };
    Ok(number.filter(|n| n.is_finite()))
}

/// A flag of `metadata.db`: true for an integer other than 0 ([`int_at`]).
fn flag_at(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<bool> {
    Ok(int_at(row, index)?.is_some_and(|n| n != 0))
}

/// A value of a custom column: a number, or a text as [`text_at`] reads it. A BLOB or
/// NULL is no value.
fn value_at(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<Option<Value>> {
    Ok(match row.get_ref(index)? {
        ValueRef::Null | ValueRef::Blob(_) => None,
        ValueRef::Integer(n) => Some(Value::Int(n)),
        ValueRef::Real(f) => Some(Value::Float(f)),
        ValueRef::Text(bytes) => Some(Value::Text(cut_bytes(bytes, MAX_VALUE_BYTES as usize))),
    })
}

/// The generated columns that a query of the importer named, each as (table, column) in
/// ASCII lower case. The authorizer of the connection ([`ReadRule`]) fills it while SQLite
/// prepares a statement.
type LeftOut = Arc<Mutex<BTreeSet<(String, String)>>>;

/// The rule of the columns that the importer reads from `metadata.db`: no generated
/// column. A generated column has no stored value, or a value that SQLite computed with an
/// expression of the file: an expression of a few bytes can cost tens of milliseconds for
/// each row (`docs/security.md`). A calibre library has no generated column. The rule is
/// the authorizer of the connection, so each statement of the importer follows it.
///
/// `rusqlite` panics on a name that is not UTF-8 before it calls the authorizer. Each name
/// that SQLite gives it is a name of a query of the importer, which SQLite matched without
/// the case of ASCII letters, or the name of the column that `rowid` reads
/// ([`rowid_name`] reads no `rowid` of a table with a name that is not UTF-8).
struct ReadRule {
    /// The generated columns of the tables of `metadata.db`, each as (table, column) in
    /// ASCII lower case. SQLite compares names without the case of ASCII letters.
    generated: HashSet<(String, String)>,
    /// The tables, in ASCII lower case, whose columns SQLite could not list. A query that
    /// reads one of them fails, as a query on a missing table fails.
    unchecked: HashSet<String>,
    left_out: LeftOut,
}

impl ReadRule {
    /// The generated columns of `conn` and the tables that it could not check. It reads
    /// the names of the tables from the schema: SQLite refuses a schema whose names
    /// disagree with the `CREATE` statements.
    fn of(conn: &Connection) -> rusqlite::Result<ReadRule> {
        let mut tables = conn.prepare("SELECT name FROM sqlite_master WHERE type = 'table'")?;
        let names: Vec<String> = tables
            .query_map([], |row| {
                // A name that is not UTF-8 is no name of a table that the importer reads.
                Ok(match row.get_ref(0)? {
                    ValueRef::Text(bytes) => std::str::from_utf8(bytes).ok().map(str::to_owned),
                    _ => None,
                })
            })?
            .filter_map(Result::transpose)
            .collect::<rusqlite::Result<_>>()?;
        let mut columns =
            conn.prepare("SELECT name FROM pragma_table_xinfo(?1, 'main') WHERE hidden IN (2, 3)")?;
        let mut generated = HashSet::new();
        let mut unchecked = HashSet::new();
        for table in names {
            let table = table.to_ascii_lowercase();
            let found = columns.query_map([&table], |row| {
                Ok(String::from_utf8_lossy(row.get_ref(0)?.as_bytes()?).to_ascii_lowercase())
            });
            match found.and_then(|rows| rows.collect::<rusqlite::Result<Vec<String>>>()) {
                Ok(found) => {
                    for column in found {
                        generated.insert((table.clone(), column));
                    }
                }
                Err(_) => {
                    unchecked.insert(table);
                }
            }
        }
        Ok(ReadRule {
            generated,
            unchecked,
            left_out: LeftOut::default(),
        })
    }

    /// What SQLite does with `action` of a statement that it prepares: a read of a
    /// generated column reads NULL, and the column goes into `left_out`; a read of an
    /// unchecked table is an error. Every other action is allowed.
    fn authorize(&self, action: &AuthAction<'_>) -> Authorization {
        let AuthAction::Read {
            table_name,
            column_name,
        } = action
        else {
            return Authorization::Allow;
        };
        let table = table_name.to_ascii_lowercase();
        if self.unchecked.contains(&table) {
            return Authorization::Deny;
        }
        let key = (table, column_name.to_ascii_lowercase());
        if !self.generated.contains(&key) {
            return Authorization::Allow;
        }
        self.left_out
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key);
        Authorization::Ignore
    }
}

/// The warnings of `left_out`: one for each generated column that a query named.
fn left_out_warnings(left_out: &LeftOut) -> Vec<String> {
    let left_out = left_out.lock().unwrap_or_else(PoisonError::into_inner);
    left_out
        .iter()
        .map(|(table, column)| {
            text!(
                "importer-column-computed",
                table = warning_name(table),
                column = warning_name(column)
            )
        })
        .collect()
}

/// Copies the file `from` of the calibre database to `to`: a regular file of at most
/// [`MAX_DATABASE_BYTES`].
fn copy_database_file(from: &Path, to: &Path) -> Result<(), ImportError> {
    let failed = |error| ImportError::Store(StoreError::io(from, error));
    let file = ryn_device::files::open_device_file(from).map_err(failed)?;
    if file.metadata().map_err(failed)?.len() > MAX_DATABASE_BYTES {
        // Not UI text: an argument of `ImportError::TooLarge`, an error for developers.
        return Err(ImportError::TooLarge("its file", MAX_DATABASE_BYTES / MIB));
    }
    let mut out = std::fs::File::create(to).map_err(failed)?;
    // The limit holds also for a file that grows during the copy.
    io::copy(&mut file.take(MAX_DATABASE_BYTES), &mut out).map_err(failed)?;
    Ok(())
}

/// Opens a copy of `metadata.db` for reading, with the limits of `docs/security.md` and the
/// [`ReadRule`]. Also gives the list of the generated columns that the queries name.
///
/// calibre can change its library during the import, which reads the descriptions until its
/// last book, and calibre can have stopped in the middle of a change. The copy holds one
/// committed state (`ryn_device::database::open_copy_for_reading`), and SQLite makes no
/// file beside the calibre database and takes no lock of it.
fn open_read_only(path: &Path) -> Result<(ReadConnection, LeftOut), ImportError> {
    let conn = ryn_device::database::open_copy_for_reading(path, copy_database_file, || {
        ImportError::Fault(Fault::FileInUse)
    })?;
    // The database comes from outside (`docs/security.md`). The importer reads tables
    // only: a view can be a query without end. The schema runs no function that is not
    // innocuous.
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_VIEW, false)?;
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    // SAFETY: the handle is valid while `conn` lives, and `sqlite3_limit` changes only a
    // limit of this connection.
    unsafe {
        rusqlite::ffi::sqlite3_limit(
            conn.handle(),
            rusqlite::ffi::SQLITE_LIMIT_LENGTH,
            MAX_VALUE_BYTES,
        );
    }
    // The importer reads no generated column. The rule needs the schema, so it starts after
    // the first queries.
    let rule = ReadRule::of(&conn)?;
    let left_out = Arc::clone(&rule.left_out);
    conn.authorizer(Some(move |context: AuthContext<'_>| {
        rule.authorize(&context.action)
    }))?;
    Ok((conn, left_out))
}

/// The custom columns of the library, at most [`MAX_CUSTOM_COLUMNS`]. A table
/// `custom_columns` that cannot be read gives no column and a warning.
fn custom_columns(
    conn: &Connection,
    budget: &mut MemoryBudget,
    warnings: &mut Vec<String>,
) -> Result<Vec<Column>, ImportError> {
    let exists: Option<String> = conn
        .query_row(
            "SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'custom_columns'",
            [],
            |r| r.get(0),
        )
        .optional()?;
    if exists.is_none() {
        return Ok(Vec::new());
    }
    match read_columns(conn, budget) {
        Err(ImportError::Database(_)) => {
            warnings.push(text!("importer-table-skipped", table = "custom_columns"));
            Ok(Vec::new())
        }
        other => other,
    }
}

fn read_columns(conn: &Connection, budget: &mut MemoryBudget) -> Result<Vec<Column>, ImportError> {
    let mut stmt = conn.prepare(
        "SELECT id, label, datatype, normalized, is_multiple FROM custom_columns
         WHERE mark_for_delete = 0 AND datatype != 'composite' ORDER BY id LIMIT ?1",
    )?;
    let mut rows = stmt.query([MAX_CUSTOM_COLUMNS])?;
    let mut columns = Vec::new();
    while let Some(row) = rows.next()? {
        let (Some(id), Some(label), Some(datatype)) = (
            int_at(row, 0)?,
            text_at(row, 1, MAX_NAME_BYTES)?,
            text_at(row, 2, MAX_NAME_BYTES)?,
        ) else {
            continue;
        };
        let column = Column {
            id,
            label,
            datatype,
            normalized: flag_at(row, 3)?,
            multiple: flag_at(row, 4)?,
        };
        budget.item(std::mem::size_of::<Column>(), 0, column_cost(&column))?;
        columns.push(column);
    }
    Ok(columns)
}

/// The heap memory of a column definition (its label and its datatype), which each value
/// of the column keeps a copy of, for [`MemoryBudget`]. The record is not in it.
fn column_cost(column: &Column) -> usize {
    2 * ALLOCATION_BYTES + column.label.len() + column.datatype.len()
}

/// The heap memory of a value, for [`MemoryBudget`]. The record is not in it, so a number
/// costs 0 here.
fn value_cost(value: &Value) -> usize {
    match value {
        Value::Int(_) | Value::Float(_) => 0,
        Value::Text(text) => ALLOCATION_BYTES + text.len(),
        Value::Texts(texts) => {
            ALLOCATION_BYTES + texts.iter().map(|t| string_cost(t)).sum::<usize>()
        }
    }
}

/// The values of the custom columns for the books of `known`. A column whose tables
/// cannot be read (a table is missing or is a view, or a value is over
/// [`MAX_VALUE_BYTES`]) is skipped with a warning; the other columns stay.
fn custom_values(
    conn: &Connection,
    columns: &[Column],
    known: &HashSet<i64>,
    budget: &mut MemoryBudget,
    warnings: &mut Vec<String>,
) -> Result<HashMap<i64, Vec<(Column, Value)>>, ImportError> {
    let mut values: HashMap<i64, Vec<(Column, Value)>> = HashMap::new();
    for column in columns {
        match column_values(conn, column, known, budget) {
            Ok(found) => {
                for (book, value) in found {
                    values
                        .entry(book)
                        .or_default()
                        .push((column.clone(), value));
                }
            }
            Err(ImportError::Database(_)) => warnings.push(text!(
                "importer-column-skipped",
                column = clean_value(&column.label).unwrap_or_default()
            )),
            Err(other) => return Err(other),
        }
    }
    Ok(values)
}

/// The values of one custom column for the books of `known`, each with its book. Each row
/// of the query costs [`ALLOCATION_BYTES`] of `budget`, also a row that the scan drops: a
/// join that repeats rows stops at the budget.
fn column_values(
    conn: &Connection,
    column: &Column,
    known: &HashSet<i64>,
    budget: &mut MemoryBudget,
) -> Result<Vec<(i64, Value)>, ImportError> {
    let id = column.id;
    let mut found = Vec::new();
    if column.normalized {
        // A series column keeps the number of a book in `extra` of the link.
        let series = column.datatype == "series";
        let extra = if series { "l.extra" } else { "NULL" };
        // The names of the tables are in quotes: an ID can be negative.
        let mut stmt = conn.prepare(&format!(
            "SELECT l.book, v.value, {extra}, l.id FROM \"books_custom_column_{id}_link\" l
             JOIN \"custom_column_{id}\" v ON v.id = l.value"
        ))?;
        let mut rows = stmt.query([])?;
        let mut by_book: BTreeMap<i64, Vec<(i64, Value)>> = BTreeMap::new();
        while let Some(row) = rows.next()? {
            budget.take(ALLOCATION_BYTES)?;
            let (Some(book), Some(value)) = (int_at(row, 0)?, value_at(row, 1)?) else {
                continue;
            };
            if !known.contains(&book) {
                continue;
            }
            // The record of a value in `by_book`, and a key of `by_book` for each.
            budget.item(
                std::mem::size_of::<(i64, Value)>() + std::mem::size_of::<(i64, Vec<Value>)>(),
                0,
                value_cost(&value),
            )?;
            // A value of a series column keeps its number: "Foo [3]", "Foo [1.5]". A value
            // without a number is the name only.
            let value = match real_at(row, 2)? {
                Some(number) if series => {
                    Value::Text(format!("{} [{}]", value.render(), series_number(number)))
                }
                _ => value,
            };
            let order = int_at(row, 3)?.unwrap_or(0);
            by_book.entry(book).or_default().push((order, value));
        }
        for (book, mut list) in by_book {
            // The order of the links, as calibre keeps it.
            list.sort_by_key(|&(order, _)| order);
            let mut list: Vec<Value> = list.into_iter().map(|(_, value)| value).collect();
            let value = if list.len() == 1 && column.datatype != "text" {
                list.remove(0)
            } else {
                Value::Texts(list.iter().map(Value::render).collect())
            };
            let value = match value {
                Value::Texts(mut texts) if texts.len() == 1 && !column.multiple => {
                    Value::Text(texts.remove(0))
                }
                other => other,
            };
            budget.item(
                std::mem::size_of::<(Column, Value)>(),
                0,
                value_cost(&value) + column_cost(column),
            )?;
            found.push((book, value));
        }
    } else {
        let mut stmt = conn.prepare(&format!("SELECT book, value FROM \"custom_column_{id}\""))?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            budget.take(ALLOCATION_BYTES)?;
            let (Some(book), Some(value)) = (int_at(row, 0)?, value_at(row, 1)?) else {
                continue;
            };
            if !known.contains(&book) {
                continue;
            }
            let value = match (column.datatype.as_str(), value) {
                ("bool", Value::Int(n)) => {
                    Value::Text(if n != 0 { "true" } else { "false" }.into())
                }
                (_, value) => value,
            };
            budget.item(
                std::mem::size_of::<(Column, Value)>(),
                0,
                value_cost(&value) + column_cost(column),
            )?;
            found.push((book, value));
        }
    }
    Ok(found)
}

/// The number of a book in a series as calibre's input takes it: "3" for 3.0, "1.5".
fn series_number(number: f64) -> String {
    if number.fract() == 0.0 && number.abs() < 1e15 {
        format!("{}", number as i64)
    } else {
        number.to_string()
    }
}

/// Turns calibre's HTML comments into plain text: paragraphs and line breaks become
/// newlines, tags are dropped, the content of `script` and `style` elements is dropped
/// (`ryn_api::details::without_code_elements`), and common entities are decoded. The
/// text is made in one pass: a text of many lines makes no list of its lines. calibre
/// keeps a comment as it was given, so a comment that is not HTML
/// (`ryn_api::details::is_html`) keeps every character: a "<" in it ("<3") is text, not a
/// tag. The review of a book (the column `goodreads_review`) comes over through it.
pub fn html_to_text(html: &str) -> String {
    let markup = ryn_api::details::is_html(html);
    let html = ryn_api::details::without_code_elements(html);
    let mut text = String::new();
    let mut rest: &str = &html;
    while markup && let Some(start) = rest.find('<') {
        text.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('>') else {
            rest = &rest[start..];
            break;
        };
        let tag = rest[start + 1..start + end].trim().to_ascii_lowercase();
        let name = tag
            .trim_start_matches('/')
            .split([' ', '/'])
            .next()
            .unwrap_or("");
        if matches!(name, "br" | "p" | "div" | "li") && !text.ends_with('\n') && !text.is_empty() {
            text.push('\n');
        }
        rest = &rest[start + end + 1..];
    }
    text.push_str(rest);
    let decoded = ryn_parse::entities::decode_comment(&text);
    let mut out = String::with_capacity(decoded.len());
    for (index, line) in decoded.lines().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        out.push_str(line.trim());
    }
    out.trim().to_owned()
}

/// The title of a calibre book under the clean text rule (`docs/security.md`, "Clean
/// text"). A title of only such characters gives the title of a book without a title.
fn book_title(title: &str) -> String {
    if title.trim().is_empty() {
        return title.to_owned();
    }
    clean_value(title)
        // Not UI text: the stored title of a book without a title, a value of the library.
        .unwrap_or_else(|| "Untitled".to_owned())
}

/// The names of `texts` under the clean text rule, each name once, without a name of only
/// such characters: the authors, the languages, the tags, and the shelves of a calibre
/// book.
fn clean_names(texts: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    texts
        .iter()
        .map(String::as_str)
        .filter_map(clean_value)
        .filter(|name| seen.insert(name.clone()))
        .collect()
}

struct BookRow {
    /// The ID of the book in calibre: the key of its rows in the other tables.
    id: i64,
    /// The ID of the book in the library: `id`, or a free ID if `id` is out of range
    /// ([`assign_book_ids`]).
    book: BookId,
    uuid: Option<String>,
    title: String,
    timestamp: Option<String>,
    pubdate: Option<String>,
    series_index: f64,
    path: String,
    has_cover: bool,
    last_modified: Option<String>,
}

/// The rows of `books`, in the order of their IDs. A row without an integer ID, or with
/// the ID of an earlier row, is no book.
fn book_rows(conn: &Connection, budget: &mut MemoryBudget) -> Result<Vec<BookRow>, ImportError> {
    let mut stmt = conn.prepare(
        "SELECT id, title, timestamp, pubdate, series_index, path, has_cover, last_modified, uuid
         FROM books ORDER BY id",
    )?;
    let mut query = stmt.query([])?;
    let mut seen = HashSet::new();
    let mut rows = Vec::new();
    while let Some(r) = query.next()? {
        let Some(id) = int_at(r, 0)?.filter(|id| seen.insert(*id)) else {
            continue;
        };
        let row = BookRow {
            id,
            book: BookId(0),
            title: book_title(&text_at(r, 1, MAX_NAME_BYTES)?.unwrap_or_default()),
            timestamp: text_at(r, 2, MAX_NAME_BYTES)?,
            pubdate: text_at(r, 3, MAX_NAME_BYTES)?,
            series_index: real_at(r, 4)?.unwrap_or(1.0),
            path: text_at(r, 5, MAX_NAME_BYTES)?.unwrap_or_default(),
            has_cover: flag_at(r, 6)?,
            last_modified: text_at(r, 7, MAX_NAME_BYTES)?,
            uuid: text_at(r, 8, MAX_NAME_BYTES)?,
        };
        budget.item(
            std::mem::size_of::<BookRow>() + std::mem::size_of::<ScannedBook>(),
            0,
            row_cost(&row),
        )?;
        rows.push(row);
    }
    Ok(rows)
}

/// Gives each book its ID in the library. A book keeps its calibre ID from 1 to
/// [`MAX_KEPT_BOOK_ID`]. A book with another ID (0, a negative ID, or a higher ID) gets the
/// next free ID after the highest kept ID, with a warning, so the IDs of the library keep
/// room for new books (`MAX_BOOK_ID` of `ryn-store`, `docs/security.md`).
fn assign_book_ids(rows: &mut [BookRow], warnings: &mut Vec<String>) {
    let kept = |id: i64| (1..=MAX_KEPT_BOOK_ID).contains(&id);
    let mut next = rows
        .iter()
        .map(|row| row.id)
        .filter(|&id| kept(id))
        .max()
        .unwrap_or(0);
    for row in rows.iter_mut() {
        if kept(row.id) {
            row.book = BookId(row.id as u64);
            continue;
        }
        next += 1;
        row.book = BookId(next as u64);
        warnings.push(text!(
            "importer-book-number-changed",
            title = warning_name(&row.title),
            id = row.id,
            number = next
        ));
    }
}

/// The rows that a table about the books gives for each book, by its calibre ID.
type Lists<T> = HashMap<i64, Vec<T>>;

/// Reads the columns after the first (the book) of a row of a pass: the key of its order
/// and its item, or none.
type Reader<T> = for<'a, 'b> fn(&'a rusqlite::Row<'b>) -> rusqlite::Result<Option<(i64, T)>>;

/// The rows of `items` for the book `book`.
fn of<T>(items: &Lists<T>, book: i64) -> &[T] {
    items.get(&book).map(Vec::as_slice).unwrap_or_default()
}

/// What the tables about the books of `metadata.db` give for each book. The scan reads
/// each table once (`docs/security.md`): a query for each book would read a table without
/// its index once for each book.
struct Links {
    authors: Lists<String>,
    languages: Lists<String>,
    tags: Lists<String>,
    series: Lists<String>,
    publishers: Lists<String>,
    ratings: Lists<i64>,
    /// The scheme and the value of each identifier.
    identifiers: Lists<(String, String)>,
    /// The format and the name of each file of `data`.
    files: Lists<(String, String)>,
    /// The key of the row of `comments` ([`rowid_name`]). The import reads the
    /// description of a book when it imports the book, so the scan keeps no description.
    comments: Lists<i64>,
    /// The name of the key of the rows of `comments`, if the table has one.
    comment_key: Option<&'static str>,
}

/// A key of order and a name: the columns 1 and 2 of a row.
fn ordered_name(row: &rusqlite::Row<'_>) -> rusqlite::Result<Option<(i64, String)>> {
    let order = int_at(row, 1)?.unwrap_or(0);
    Ok(text_at(row, 2, MAX_NAME_BYTES)?.map(|name| (order, name)))
}

/// A key of order and an integer: the columns 1 and 2 of a row.
fn ordered_int(row: &rusqlite::Row<'_>) -> rusqlite::Result<Option<(i64, i64)>> {
    let order = int_at(row, 1)?.unwrap_or(0);
    Ok(int_at(row, 2)?.map(|n| (order, n)))
}

/// Two names: the columns 1 and 2 of a row, in the order of the rows.
fn name_pair(row: &rusqlite::Row<'_>) -> rusqlite::Result<Option<(i64, (String, String))>> {
    let (Some(first), Some(second)) = (
        text_at(row, 1, MAX_NAME_BYTES)?,
        text_at(row, 2, MAX_NAME_BYTES)?,
    ) else {
        return Ok(None);
    };
    Ok(Some((0, (first, second))))
}

/// A key of order and two names: the columns 1, 2, and 3 of a row.
fn ordered_pair(row: &rusqlite::Row<'_>) -> rusqlite::Result<Option<(i64, (String, String))>> {
    let order = int_at(row, 1)?.unwrap_or(0);
    let (Some(first), Some(second)) = (
        text_at(row, 2, MAX_NAME_BYTES)?,
        text_at(row, 3, MAX_NAME_BYTES)?,
    ) else {
        return Ok(None);
    };
    Ok(Some((order, (first, second))))
}

/// The heap memory of an item of a pass, for [`MemoryBudget`]. The record is not in it.
trait Cost {
    fn cost(&self) -> usize;
}

impl Cost for String {
    fn cost(&self) -> usize {
        string_cost(self)
    }
}

impl Cost for (String, String) {
    fn cost(&self) -> usize {
        string_cost(&self.0) + string_cost(&self.1)
    }
}

impl Cost for i64 {
    fn cost(&self) -> usize {
        0
    }
}

/// The rows of one book in a pass, while the pass reads them.
struct Found<T> {
    items: Vec<(i64, T)>,
    /// The items of `items`, if the pass keeps each item once.
    seen: HashSet<T>,
}

/// A name of the key of the rows of `table` (its `rowid`) that no column of the table
/// takes: `rowid`, `_rowid_`, or `oid`. A column can take each of these names, and the
/// name then reads that column, which has no index. `None` if every name is taken, or if
/// the name of a column is not UTF-8: SQLite gives the authorizer ([`ReadRule`]) the name
/// of the column that `rowid` reads, if the table has one, and `rusqlite` panics on a name
/// that is not UTF-8.
fn rowid_name(conn: &Connection, table: &str) -> Option<&'static str> {
    let mut stmt = conn
        .prepare("SELECT name FROM pragma_table_info(?1)")
        .ok()?;
    let columns: Vec<String> = stmt
        .query_map([table], |r| r.get::<_, String>(0))
        .ok()?
        .map(|name| name.map(|name| name.to_ascii_lowercase()))
        .collect::<rusqlite::Result<_>>()
        .ok()?;
    ["rowid", "_rowid_", "oid"]
        .into_iter()
        .find(|name| !columns.iter().any(|column| column == name))
}

/// The scan of the tables about the books: each table in one pass, for the books of
/// `known`.
struct Scan<'a> {
    conn: &'a Connection,
    known: &'a HashSet<i64>,
    budget: &'a mut MemoryBudget,
    warnings: &'a mut Vec<String>,
    /// What the passes keep for each book, as [`MemoryBudget`] counts it: at most
    /// [`MAX_BOOK_BYTES`].
    per_book: HashMap<i64, u64>,
}

impl<'a> Scan<'a> {
    fn new(
        conn: &'a Connection,
        known: &'a HashSet<i64>,
        budget: &'a mut MemoryBudget,
        warnings: &'a mut Vec<String>,
    ) -> Scan<'a> {
        Scan {
            conn,
            known,
            budget,
            warnings,
            per_book: HashMap::new(),
        }
    }

    fn links(mut self) -> Result<Links, ImportError> {
        let comment_key = rowid_name(self.conn, "comments");
        let comments = match comment_key {
            Some(key) => self.pass(
                "comments",
                &format!("SELECT book, {key}, {key} FROM comments"),
                ordered_int,
                true,
            )?,
            None => {
                self.warnings
                    .push(text!("importer-table-skipped", table = "comments"));
                HashMap::new()
            }
        };
        Ok(Links {
            authors: self.pass(
                "books_authors_link",
                "SELECT l.book, l.id, a.name FROM books_authors_link l JOIN authors a ON a.id = l.author",
                ordered_name,
                true,
            )?,
            languages: self.pass(
                "books_languages_link",
                "SELECT l.book, l.item_order, g.lang_code FROM books_languages_link l
                 JOIN languages g ON g.id = l.lang_code",
                ordered_name,
                true,
            )?,
            tags: self.pass(
                "books_tags_link",
                "SELECT l.book, l.id, t.name FROM books_tags_link l JOIN tags t ON t.id = l.tag",
                ordered_name,
                true,
            )?,
            series: self.pass(
                "books_series_link",
                "SELECT l.book, l.id, s.name FROM books_series_link l JOIN series s ON s.id = l.series",
                ordered_name,
                true,
            )?,
            publishers: self.pass(
                "books_publishers_link",
                "SELECT l.book, l.id, p.name FROM books_publishers_link l
                 JOIN publishers p ON p.id = l.publisher",
                ordered_name,
                true,
            )?,
            ratings: self.pass(
                "books_ratings_link",
                "SELECT l.book, l.id, r.rating FROM books_ratings_link l JOIN ratings r ON r.id = l.rating",
                ordered_int,
                true,
            )?,
            identifiers: self.pass(
                "identifiers",
                "SELECT book, type, val FROM identifiers",
                name_pair,
                true,
            )?,
            // Each row of `data` is a file, also a row that repeats another.
            files: self.pass(
                "data",
                "SELECT book, id, format, name FROM data",
                ordered_pair,
                false,
            )?,
            comments,
            comment_key,
        })
    }

    /// The rows of the query `sql` on the table `table` ([`Scan::rows`]). A table that
    /// cannot be read (it is missing or is a view, it lacks a column, or a value is over
    /// [`MAX_VALUE_BYTES`]) gives no rows and a warning: the import goes on without it.
    fn pass<T: Clone + Eq + Hash + Cost>(
        &mut self,
        table: &str,
        sql: &str,
        read: Reader<T>,
        distinct: bool,
    ) -> Result<Lists<T>, ImportError> {
        match self.rows(sql, read, distinct) {
            Err(ImportError::Database(_)) => {
                self.warnings
                    .push(text!("importer-table-skipped", table = table));
                Ok(HashMap::new())
            }
            other => other,
        }
    }

    /// Reads `sql` once: the first column of each row is a book, and `read` reads the key
    /// of its order and its item. Keeps the items of the books of `known` in the order of
    /// the key; if `distinct`, each item of a book once. Each row costs
    /// [`ALLOCATION_BYTES`] of the budget, also a row that the scan drops, so a join that
    /// repeats rows stops at the budget. A kept item costs its record and its
    /// [`Cost`], twice if `distinct`, and what the passes keep for one book costs at most
    /// [`MAX_BOOK_BYTES`].
    fn rows<T: Clone + Eq + Hash + Cost>(
        &mut self,
        sql: &str,
        read: Reader<T>,
        distinct: bool,
    ) -> Result<Lists<T>, ImportError> {
        let conn = self.conn;
        let known = self.known;
        let mut stmt = conn.prepare(sql)?;
        let mut rows = stmt.query([])?;
        let mut found: HashMap<i64, Found<T>> = HashMap::new();
        while let Some(row) = rows.next()? {
            self.budget.take(ALLOCATION_BYTES)?;
            let Some(book) = int_at(row, 0)?.filter(|book| known.contains(book)) else {
                continue;
            };
            let Some((order, item)) = read(row)? else {
                continue;
            };
            let entry = found.entry(book).or_insert_with(|| Found {
                items: Vec::new(),
                seen: HashSet::new(),
            });
            if distinct && entry.seen.contains(&item) {
                continue;
            }
            let copies = if distinct { 2 } else { 1 };
            let bytes = copies * (std::mem::size_of::<(i64, T)>() + item.cost());
            self.budget.take(bytes)?;
            let kept = self.per_book.entry(book).or_default();
            *kept = kept.saturating_add(bytes as u64);
            if *kept > MAX_BOOK_BYTES {
                // Not UI text: an argument of `ImportError::TooLarge`, an error for developers.
                return Err(ImportError::TooLarge("one book", MAX_BOOK_BYTES / MIB));
            }
            if distinct {
                entry.seen.insert(item.clone());
            }
            entry.items.push((order, item));
        }
        Ok(found
            .into_iter()
            .map(|(book, found)| {
                let mut items = found.items;
                // A stable sort: rows with the same key keep the order of the table.
                items.sort_by_key(|&(order, _)| order);
                (book, items.into_iter().map(|(_, item)| item).collect())
            })
            .collect())
    }
}

/// The query of the description of one book: the row of `comments` whose key `key`
/// ([`rowid_name`]) is the parameter.
fn description_sql(key: &str) -> String {
    format!("SELECT text FROM comments WHERE {key} = ?1")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedBook {
    pub id: BookId,
    pub title: String,
    /// The formats of the book files that the import copies, in the order of calibre.
    pub formats: Vec<Format>,
    /// The bytes of the book files and the cover that the import copies.
    pub bytes: u64,
}

/// An open calibre library: a copy of its database, and the list of its books. The
/// import reads one book at a time, so the caller can store each book as it arrives.
pub struct CalibreLibrary {
    source: PathBuf,
    /// `source` with symbolic links resolved. The import copies no file from outside it.
    root: PathBuf,
    conn: ReadConnection,
    custom: HashMap<i64, Vec<(Column, Value)>>,
    links: Links,
    rows: Vec<BookRow>,
    books: Vec<ScannedBook>,
    /// The book files and covers that the scan found, by their path in the book folder. If
    /// one of them is gone when its book arrives, the import stops: the book never arrives
    /// without a file that the scan counted.
    found: HashSet<PathBuf>,
    warnings: Vec<String>,
}

impl CalibreLibrary {
    pub fn open(source: &Path) -> Result<CalibreLibrary, ImportError> {
        let root = std::fs::canonicalize(source)
            .map_err(|_| ImportError::NotALibrary(source.to_owned()))?;
        // `metadata.db` is a regular file inside the folder, as a book file is: a link
        // that leads out, a folder, or a pipe is no library (`docs/security.md`).
        let LibraryFile::File { path: db, .. } = library_file(&root, &source.join("metadata.db"))
        else {
            return Err(ImportError::NotALibrary(source.to_owned()));
        };
        let (conn, left_out) = open_read_only(&db)?;
        // Not UI text: an argument of `ImportError::TooLarge`, an error for developers.
        let mut budget = MemoryBudget::new(MAX_SCAN_BYTES, "the books");
        let mut warnings = Vec::new();
        let mut rows = book_rows(&conn, &mut budget)?;
        assign_book_ids(&mut rows, &mut warnings);
        let known: HashSet<i64> = rows.iter().map(|row| row.id).collect();
        let columns = custom_columns(&conn, &mut budget, &mut warnings)?;
        let custom = custom_values(&conn, &columns, &known, &mut budget, &mut warnings)?;
        let mut links = Scan::new(&conn, &known, &mut budget, &mut warnings).links()?;
        // The import reads a description for each book. The statement is prepared now, so
        // that the warnings of the scan name a generated column of `comments`. A statement
        // that fails gives no description, and one warning for all books.
        if let Some(key) = links.comment_key
            && !links.comments.is_empty()
            && conn.prepare_cached(&description_sql(key)).is_err()
        {
            warnings.push(text!("importer-table-skipped", table = "comments"));
            links.comments.clear();
        }
        warnings.extend(left_out_warnings(&left_out));
        let mut books = Vec::with_capacity(rows.len());
        let mut found = HashSet::new();
        // A path in the set of the files that the scan found: its record and its text.
        let found_cost = |path: &Path| std::mem::size_of::<PathBuf>() + path.as_os_str().len();
        for row in &rows {
            let folder = source.join(&row.path);
            let mut scanned = ScannedBook {
                id: row.book,
                title: row.title.clone(),
                formats: Vec::new(),
                bytes: 0,
            };
            // The scan counts each file of the folder once, as the import copies it once.
            let mut counted: HashSet<PathBuf> = HashSet::new();
            for file in book_files(&folder, of(&links.files, row.id)) {
                if let (Some(format), Some(path)) = (file.format, &file.path)
                    && let LibraryFile::File { path: real, size } = library_file(&root, path)
                    && counted.insert(real)
                {
                    scanned.formats.push(format);
                    scanned.bytes = scanned.bytes.saturating_add(size);
                    budget.item(0, 1, found_cost(path))?;
                    found.insert(path.clone());
                }
            }
            let cover = folder.join("cover.jpg");
            if row.has_cover
                && let LibraryFile::File { size, .. } = library_file(&root, &cover)
                && size <= MAX_COVER_BYTES
            {
                scanned.bytes = scanned.bytes.saturating_add(size);
                budget.item(0, 1, found_cost(&cover))?;
                found.insert(cover);
            }
            books.push(scanned);
        }
        Ok(CalibreLibrary {
            source: source.to_owned(),
            root,
            conn,
            custom,
            links,
            rows,
            books,
            found,
            warnings,
        })
    }

    /// The books of the library, in the order of their calibre IDs.
    pub fn books(&self) -> &[ScannedBook] {
        &self.books
    }

    pub fn bytes(&self) -> u64 {
        self.books
            .iter()
            .fold(0, |sum, b| sum.saturating_add(b.bytes))
    }

    /// The warnings of the scan, about the whole library: a table or a custom column that
    /// cannot be read, and a book that gets another ID. The import shows them with the
    /// warnings of the books.
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// The authors of the calibre book `id`, as the import stores them. calibre stores a
    /// comma of an author name as "|" in its table `authors` ("Miller| Madeline"): the
    /// name that calibre shows has the comma, and "Last, First" is stored as "First Last"
    /// ("Madeline Miller"; `docs/features.md`, row 1).
    fn authors(&self, id: i64) -> Vec<String> {
        let authors: Vec<String> = of(&self.links.authors, id)
            .iter()
            .map(|name| ryn_api::author_name::first_name_first(&name.replace('|', ",")))
            .collect();
        clean_names(&authors)
    }

    /// The books of [`CalibreLibrary::books`] with what the sheet "Import from calibre"
    /// lists and what a match reads. The estimate of each book is 0: the caller sets it.
    pub fn list(&self) -> Vec<ryn_api::CalibreBook> {
        let links = &self.links;
        self.rows
            .iter()
            .zip(&self.books)
            .map(|(row, scanned)| {
                let id = row.id;
                let mut identifiers = std::collections::BTreeMap::new();
                for (scheme, value) in of(&links.identifiers, id) {
                    let Some(scheme) = clean_value(scheme).map(|s| s.to_lowercase()) else {
                        continue;
                    };
                    if !MATCHED_IDENTIFIERS.contains(&scheme.as_str())
                        || identifiers.contains_key(&scheme)
                    {
                        continue;
                    }
                    if let Some(value) = clean_value(value) {
                        identifiers.insert(scheme, value);
                    }
                }
                let series = of(&links.series, id)
                    .first()
                    .map(String::as_str)
                    .and_then(clean_value)
                    .map(|name| (name, row.series_index));
                ryn_api::CalibreBook {
                    id: scanned.id,
                    title: row.title.clone(),
                    authors: self.authors(id),
                    language: clean_names(of(&links.languages, id)).into_iter().next(),
                    identifiers,
                    series,
                    comic: !scanned.formats.is_empty()
                        && scanned.formats.iter().all(|f| f.is_comic()),
                    uuid: row.uuid.clone().filter(|u| !u.is_empty()),
                    seconds: 0.0,
                }
            })
            .collect()
    }

    /// The description of the calibre book `id`: the text of its row of `comments`, cut
    /// to [`MAX_DESCRIPTION_BYTES`], and whether the cut took a part of it. `None` for a
    /// book without a description; a text that cannot be read is an error.
    fn description(&self, id: i64) -> rusqlite::Result<Option<(String, bool)>> {
        let (Some(key), Some(&row_key)) =
            (self.links.comment_key, of(&self.links.comments, id).first())
        else {
            return Ok(None);
        };
        let mut stmt = self.conn.prepare_cached(&description_sql(key))?;
        stmt.query_row([row_key], |row| {
            let cut = match row.get_ref(0)? {
                ValueRef::Text(bytes) | ValueRef::Blob(bytes) => {
                    bytes.len() > MAX_DESCRIPTION_BYTES
                }
                _ => false,
            };
            Ok(text_at(row, 0, MAX_DESCRIPTION_BYTES)?.map(|text| (text, cut)))
        })
    }

    /// The records of book `index` of [`CalibreLibrary::books`]. Its files and cover go
    /// to `blobs` first (step 1 of the write order); the caller appends the records. The
    /// book adds at most [`MAX_BOOK_WARNINGS`] warnings to `warnings`, and the count of
    /// the rest.
    pub fn book_events(
        &self,
        index: usize,
        blobs: &BlobStore,
        import_time: Timestamp,
        warnings: &mut Vec<String>,
    ) -> Result<Vec<Event>, ImportError> {
        let book = self.books[index].id;
        self.book_events_as(index, book, blobs, import_time, warnings)
    }

    /// [`CalibreLibrary::book_events`] for the book ID `book` in place of the ID of
    /// [`CalibreLibrary::books`]: an import into a library that had books gives each
    /// book a new ID (`docs/features.md`, row 1). A book with a new ID keeps its calibre
    /// ID in the extra field [`CALIBRE_ID`].
    pub fn book_events_as(
        &self,
        index: usize,
        book: BookId,
        blobs: &BlobStore,
        import_time: Timestamp,
        warnings: &mut Vec<String>,
    ) -> Result<Vec<Event>, ImportError> {
        let row = &self.rows[index];
        let links = &self.links;
        let id = row.id;
        // A warning names the title cut to `MAX_WARNING_NAME` characters.
        let title = warning_name(&row.title);
        let title = title.as_str();
        let mut warnings = BookWarnings::new(warnings);
        let added_at = row
            .timestamp
            .as_deref()
            .and_then(parse_calibre_datetime)
            .unwrap_or(import_time);
        let changed_at = row
            .last_modified
            .as_deref()
            .and_then(parse_calibre_datetime)
            .unwrap_or(added_at);
        let mut events = vec![Event::BookAdded {
            book,
            title: row.title.clone(),
            authors: self.authors(id),
            added_at,
        }];
        if let Some(uuid) = row.uuid.as_ref().filter(|u| !u.is_empty()) {
            events.push(Event::ExtraSet {
                book,
                key: CALIBRE_UUID.to_owned(),
                value: Some(uuid.clone()),
            });
        }
        if book != row.book {
            events.push(Event::ExtraSet {
                book,
                key: CALIBRE_ID.to_owned(),
                value: Some(row.book.0.to_string()),
            });
        }
        if let Some(series) = of(&links.series, id)
            .first()
            .map(String::as_str)
            .and_then(clean_value)
        {
            events.push(Event::SeriesSet {
                book,
                series: Some(SeriesRef {
                    name: series,
                    index: row.series_index,
                }),
            });
        }
        let languages = clean_names(of(&links.languages, id));
        if !languages.is_empty() {
            events.push(Event::LanguagesSet { book, languages });
        }
        // A book keeps one value for each scheme, the first in the order of the table:
        // calibre has one row for each scheme of a book, a crafted table has no such rule
        // (`docs/security.md`).
        let mut identifiers: BTreeMap<String, String> = BTreeMap::new();
        for (scheme, value) in of(&links.identifiers, id) {
            let Some(scheme) = clean_value(scheme).map(|scheme| scheme.to_lowercase()) else {
                continue;
            };
            if identifiers.contains_key(&scheme) {
                continue;
            }
            if let Some(value) = clean_value(value) {
                identifiers.insert(scheme, value);
            }
        }
        for (scheme, value) in identifiers {
            events.push(Event::IdentifierSet {
                book,
                scheme,
                value: Some(value),
            });
        }
        // A fault of the computer stops the import. Any other error is an error of the text
        // of this book (it is over `MAX_VALUE_BYTES`, its page is damaged).
        let description = match self.description(id).map_err(ImportError::Database) {
            Ok(description) => description,
            Err(error) if error.fault().is_some() => return Err(error),
            Err(_) => {
                warnings.push(|| text!("importer-description-skipped", title = title, id = row.id));
                None
            }
        };
        if let Some((description, cut)) = description {
            if cut {
                warnings.push(|| {
                    text!(
                        "importer-description-cut",
                        title = title,
                        id = row.id,
                        size = MAX_DESCRIPTION_BYTES as u64 / MIB
                    )
                });
            }
            events.push(Event::DescriptionSet {
                book,
                description: Some(description),
            });
        }
        if let Some(publisher) = of(&links.publishers, id)
            .first()
            .map(String::as_str)
            .and_then(clean_value)
        {
            events.push(Event::PublisherSet {
                book,
                publisher: Some(publisher),
            });
        }
        if let Some(pubdate) = row.pubdate.as_deref().and_then(parse_calibre_datetime) {
            events.push(Event::PubdateSet {
                book,
                pubdate: Some(pubdate.entered_date(ryn_api::local_offset)),
            });
        }
        let tags = clean_names(of(&links.tags, id));
        if !tags.is_empty() {
            events.push(Event::TagsSet { book, tags });
        }
        // calibre counts half stars; the library quarter stars.
        let rating = of(&links.ratings, id)
            .first()
            .copied()
            .filter(|r| (1..=10).contains(r))
            .map(|r| ryn_api::rating::from_half_stars(r as u8));
        if let Some(rating) = rating {
            events.push(Event::RatingSet {
                book,
                rating: Some(rating),
                at: changed_at,
            });
        }

        // Files. Each file becomes a blob before its record. Only a regular file inside the
        // library folder is copied (`docs/security.md`).
        let folder = self.source.join(&row.path);
        // A book keeps one file for each format, and reads each row of `data` that
        // repeats another once: calibre has one row for each format of a book, a crafted
        // table has no such rule (`docs/security.md`). calibre has formats that the app
        // reads as one (MOBI, AZW, AZW3, PRC, and PDB; ZIP and OEB): the first file of a
        // format stays, and each other file of it is a warning: the summary of the import
        // names it, and it stays in the calibre library only. `added` gives the file of each
        // format.
        let mut added: HashMap<Format, String> = HashMap::new();
        let mut tried: HashSet<(String, String)> = HashSet::new();
        let mut seen_files: HashSet<PathBuf> = HashSet::new();
        for file in book_files(&folder, of(&links.files, id)) {
            if !tried.insert((file.format_name.to_lowercase(), file.file_name.clone())) {
                continue;
            }
            let BookFile {
                format_name,
                file_name,
                format,
                path,
            } = file;
            let Some(format) = format else {
                // Formats outside the MVP stay in the extra fields, so nothing is lost
                // silently.
                warnings.push(|| {
                    text!(
                        "importer-format-skipped",
                        title = title,
                        id = row.id,
                        format = warning_name(&format_name)
                    )
                });
                continue;
            };
            if let Some(first) = added.get(&format) {
                warnings.push(|| {
                    text!(
                        "importer-format-same",
                        title = title,
                        id = row.id,
                        file = warning_name(&file_name),
                        kept = warning_name(first)
                    )
                });
                continue;
            }
            let Some(path) = path else {
                // A name with a separator names no file of the book folder.
                warnings.push(|| {
                    text!(
                        "importer-file-missing",
                        title = title,
                        id = row.id,
                        path = warning_name(&file_name)
                    )
                });
                continue;
            };
            let (real, size) = match library_file(&self.root, &path) {
                LibraryFile::File { path, size } => (path, size),
                LibraryFile::Outside => {
                    warnings.push(|| {
                        text!(
                            "importer-file-outside",
                            title = title,
                            id = row.id,
                            path = warning_name(&path.display().to_string())
                        )
                    });
                    continue;
                }
                // The scan found the file, and it went away during the import: the book
                // does not arrive without it (`docs/storage.md`, "Faults of the computer").
                LibraryFile::Missing if self.found.contains(&path) => {
                    return Err(ImportError::Fault(gone(&self.root, &folder)));
                }
                LibraryFile::Missing | LibraryFile::NotAFile => {
                    warnings.push(|| {
                        text!(
                            "importer-file-missing",
                            title = title,
                            id = row.id,
                            path = warning_name(&path.display().to_string())
                        )
                    });
                    continue;
                }
            };
            // One file of the folder is the file of one format: links can give one file
            // of 1 GiB under each format. A file without the signature of a book format
            // is no book: zeros are no book of any format (`docs/security.md`).
            if !seen_files.insert(real.clone()) {
                warnings.push(|| {
                    text!(
                        "importer-file-repeated",
                        title = title,
                        id = row.id,
                        path = warning_name(&file_name)
                    )
                });
                continue;
            }
            // A fault of the computer stops the import with the message of the fault: a book
            // never arrives without a format because the disk failed. A file that reads and has
            // no signature of a book format stays a warning (`importer-file-not-a-book`).
            let is_book = match ryn_formats::has_book_signature(&real) {
                Ok(is_book) => is_book,
                Err(e) => match Fault::of_io(&real, &e) {
                    Some(fault) => return Err(ImportError::Fault(fault)),
                    None => false,
                },
            };
            if !is_book {
                warnings.push(|| {
                    text!(
                        "importer-file-not-a-book",
                        title = title,
                        id = row.id,
                        path = warning_name(&file_name),
                        format = warning_name(&format_name)
                    )
                });
                continue;
            }
            let blob = blobs.put_file(&real, format.extension())?;
            added.insert(format, file_name.clone());
            events.push(Event::FormatAdded {
                book,
                format,
                blob,
                size,
                original_name: clean_value(&file_name),
            });
        }
        if row.has_cover {
            let skipped = |why: &str| {
                text!(
                    "importer-cover-skipped",
                    why = why,
                    title = title,
                    id = row.id,
                    size = MAX_COVER_BYTES / MIB
                )
            };
            let cover = folder.join("cover.jpg");
            match library_file(&self.root, &cover) {
                LibraryFile::File { path, size } if size <= MAX_COVER_BYTES => {
                    match read_capped(&path, MAX_COVER_BYTES) {
                        // A cover is kept only if it reads as the image that its signature names,
                        // within the size of a cover: the UI decodes it (`docs/security.md`).
                        Ok(Some(bytes)) => match ryn_formats::checked_image_extension(&bytes) {
                            Some(extension) => {
                                let blob = blobs.put_bytes(&bytes, extension)?;
                                // calibre does not tell where its cover comes from: the
                                // record has no origin, so a fetch may replace the cover.
                                events.push(Event::CoverSet {
                                    book,
                                    cover: Some(blob),
                                    origin: None,
                                });
                            }
                            None => warnings.push(|| skipped("not-image")),
                        },
                        // The file grew over the cap after the check.
                        Ok(None) => warnings.push(|| skipped("too-large")),
                        // A fault of the computer stops the import: the book does not
                        // arrive without its cover.
                        Err(e) => match Fault::of_io(&path, &e) {
                            Some(fault) => return Err(ImportError::Fault(fault)),
                            None => warnings.push(|| skipped("missing")),
                        },
                    }
                }
                LibraryFile::File { .. } => warnings.push(|| skipped("too-large")),
                // The scan found the cover, and it went away during the import.
                LibraryFile::Missing if self.found.contains(&cover) => {
                    return Err(ImportError::Fault(gone(&self.root, &folder)));
                }
                LibraryFile::Missing => warnings.push(|| skipped("missing")),
                LibraryFile::Outside => warnings.push(|| skipped("outside")),
                LibraryFile::NotAFile => warnings.push(|| skipped("not-a-file")),
            }
        }

        let custom_list: Vec<(&str, &Value)> = self
            .custom
            .get(&id)
            .map(|values| values.iter().map(|(c, v)| (c.label.as_str(), v)).collect())
            .unwrap_or_default();
        let custom: HashMap<&str, &Value> = custom_list.iter().copied().collect();
        let last_read = custom
            .get("kobo_last_read")
            .and_then(|v| parse_calibre_datetime(&v.render()));
        let progress_at = last_read.unwrap_or(changed_at);
        let has_progress = custom
            .get("kobo_percent_read")
            .is_some_and(|v| v.as_int().is_some());
        // The extra field `#<label>`: a value of a column without a native field, and a value
        // that the native field of its column cannot take ("1,024" pages, a list).
        let extra = |label: &str, value: &Value| Event::ExtraSet {
            book,
            key: format!("#{label}"),
            value: Some(value.render()),
        };
        let mut status = None;
        for (label, value) in &custom_list {
            match *label {
                "goodreads_shelves" => {
                    let shelves: Vec<String> = value
                        .texts()
                        .into_iter()
                        .map(|shelf| cut_text(&shelf, MAX_NAME_BYTES))
                        .collect();
                    status = STATUS_PRIORITY
                        .into_iter()
                        .find(|s| shelves.iter().any(|name| name == s.as_str()));
                    let exclusive: Vec<&String> = shelves
                        .iter()
                        .filter(|name| name.parse::<ReadingStatus>().is_ok())
                        .collect();
                    if exclusive.len() > 1 {
                        warnings.push(|| {
                            text!(
                                "importer-exclusive-shelves",
                                title = title,
                                id = row.id,
                                shelves = warning_name(&format!("{exclusive:?}")),
                                kept = status.map(ReadingStatus::as_str).unwrap_or_default()
                            )
                        });
                    }
                    if let Some(status) = status {
                        events.push(Event::StatusSet {
                            book,
                            status: Some(status),
                        });
                    }
                    let mut others: Vec<String> = clean_names(&shelves)
                        .into_iter()
                        .filter(|name| name.parse::<ReadingStatus>().is_err())
                        .collect();
                    others.sort();
                    others.dedup();
                    if others.len() > MAX_BOOK_SHELVES {
                        warnings.push(|| {
                            text!(
                                "importer-shelves-cut",
                                title = title,
                                id = row.id,
                                count = others.len(),
                                kept = MAX_BOOK_SHELVES
                            )
                        });
                        others.truncate(MAX_BOOK_SHELVES);
                    }
                    for shelf in others {
                        events.push(Event::ShelfAdded { book, shelf });
                    }
                }
                "goodreads_review" => {
                    let raw = value.render();
                    if raw.len() > ryn_api::MAX_REVIEW {
                        // The review goes into the append-only log (`ryn_api::MAX_REVIEW`).
                        warnings.push(|| {
                            text!(
                                "importer-review-skipped",
                                title = title,
                                id = row.id,
                                size = ryn_api::MAX_REVIEW as u64 / MIB
                            )
                        });
                        continue;
                    }
                    let text = html_to_text(&raw);
                    if !text.is_empty() {
                        events.push(Event::ReviewSet {
                            book,
                            review: Some(text.clone()),
                            at: changed_at,
                        });
                    }
                    if text != raw {
                        events.push(Event::ExtraSet {
                            book,
                            key: "#goodreads_review".into(),
                            value: Some(raw),
                        });
                    }
                }
                "kobo_percent_read" => events.push(match value.as_int() {
                    Some(percent) => Event::ProgressRecorded {
                        book,
                        percent: percent.clamp(0, 100) as f32,
                        at: progress_at,
                        source: None,
                    },
                    None => extra(label, value),
                }),
                "kobo_last_read" => {
                    // The date is the time of the progress record. Without that record, or if
                    // the value is no date, keep the value.
                    if !has_progress || last_read.is_none() {
                        events.push(extra(label, value));
                    }
                }
                "kobo_time_spent_reading" => events.push(match value.as_int() {
                    Some(seconds) => Event::TimeSpentRecorded {
                        book,
                        seconds: seconds.max(0) as u64,
                        at: progress_at,
                    },
                    None => extra(label, value),
                }),
                "kobo_rest_of_book_estimate" => events.push(match value.as_int() {
                    Some(seconds) => Event::RestEstimateRecorded {
                        book,
                        seconds: seconds.max(0) as u64,
                        at: progress_at,
                    },
                    None => extra(label, value),
                }),
                // A count out of the range of its field is no count: it does not wrap.
                "page_count" => {
                    events.push(match value.as_int().and_then(|n| u32::try_from(n).ok()) {
                        Some(pages) => Event::PageCountSet {
                            book,
                            pages: Some(pages),
                        },
                        None => extra(label, value),
                    })
                }
                "word_count" => {
                    events.push(match value.as_int().and_then(|n| u64::try_from(n).ok()) {
                        Some(words) => Event::WordCountSet {
                            book,
                            words: Some(words),
                        },
                        None => extra(label, value),
                    })
                }
                _ => events.push(extra(label, value)),
            }
        }
        // The read history: calibre has one last-read date and the shelf.
        let read = match status {
            Some(ReadingStatus::Read) => Some((ReadOutcome::Finished, last_read)),
            Some(ReadingStatus::DidNotFinish) => Some((ReadOutcome::Abandoned, last_read)),
            Some(ReadingStatus::CurrentlyReading) => Some((ReadOutcome::InProgress, None)),
            _ => None,
        };
        if let Some((outcome, finished)) = read {
            events.push(Event::ReadSet {
                book,
                read: 1,
                started: None,
                finished,
                outcome,
                rating: rating.filter(|_| outcome == ReadOutcome::Finished),
            });
        }
        // One append holds the whole book, and it refuses a record that is too long for the log.
        events.retain(|event| {
            let Event::ExtraSet { key, .. } = event else {
                return true;
            };
            let fits = ryn_store::log::fits_in_a_record(event);
            if !fits {
                warnings.push(|| {
                    text!(
                        "importer-column-value-skipped",
                        title = title,
                        id = row.id,
                        column = warning_name(key)
                    )
                });
            }
            fits
        });
        warnings.finish(title, id);
        // Keep the record order stable across runs.
        events[1..].sort_by_key(event_rank);
        Ok(events)
    }
}

/// The heap memory of a row of `books` and its [`ScannedBook`], for [`MemoryBudget`]: its
/// texts with an allocation each, and a second copy of the title. The records are not in
/// it.
fn row_cost(row: &BookRow) -> usize {
    let text = |t: &Option<String>| t.as_ref().map_or(0, |t| ALLOCATION_BYTES + t.len());
    2 * (ALLOCATION_BYTES + row.title.len())
        + ALLOCATION_BYTES
        + row.path.len()
        + text(&row.uuid)
        + text(&row.timestamp)
        + text(&row.pubdate)
        + text(&row.last_modified)
}

struct BookFile {
    /// The format as calibre names it, for example `EPUB`.
    format_name: String,
    /// The file name: `data.name` and the extension.
    file_name: String,
    /// The format that "Add books" reads the file as (`None` for a format outside the app).
    format: Option<Format>,
    /// The path in the book folder, or `None` if the file name is not one name of a file
    /// ([`one_file_name`]). [`library_file`] checks the path before a read.
    path: Option<PathBuf>,
}

/// True if `file_name` is one name of a file: no separator, and not `.` or `..`. A name of
/// `data` names a file of the book folder only; `../other/book` or `/etc/passwd` names
/// no file (`docs/security.md`).
fn one_file_name(file_name: &str) -> bool {
    let mut parts = Path::new(file_name).components();
    !file_name.contains(['/', '\\'])
        && matches!(
            (parts.next(), parts.next()),
            (Some(Component::Normal(part)), None) if part == std::ffi::OsStr::new(file_name)
        )
}

/// The files of a calibre book in the folder `folder`, from its rows of `data` (the format
/// and the name), in the order of calibre.
fn book_files(folder: &Path, files: &[(String, String)]) -> Vec<BookFile> {
    files
        .iter()
        .map(|(format_name, name)| {
            let extension = format_name.to_lowercase();
            let file_name = format!("{name}.{extension}");
            let path = one_file_name(&file_name).then(|| folder.join(&file_name));
            BookFile {
                format: Format::from_extension(&extension),
                format_name: format_name.clone(),
                file_name,
                path,
            }
        })
        .collect()
}

pub fn import_library(source: &Path, store: &mut Store) -> Result<ImportSummary, ImportError> {
    let library = CalibreLibrary::open(source)?;
    let mut summary = ImportSummary {
        books: 0,
        warnings: library.warnings().to_vec(),
    };
    let import_time = store.now();
    for index in 0..library.books().len() {
        let events =
            library.book_events(index, store.blobs(), import_time, &mut summary.warnings)?;
        store.append(events)?;
        summary.books += 1;
    }
    Ok(summary)
}

/// Orders the records of one book: metadata, files, then reading data.
fn event_rank(event: &Event) -> u8 {
    match event {
        Event::BookAdded { .. } => 0,
        Event::FormatAdded { .. } | Event::CoverSet { .. } => 2,
        Event::StatusSet { .. }
        | Event::ShelfAdded { .. }
        | Event::ReadSet { .. }
        | Event::ProgressRecorded { .. }
        | Event::TimeSpentRecorded { .. }
        | Event::RestEstimateRecorded { .. }
        | Event::RatingSet { .. }
        | Event::ReviewSet { .. } => 3,
        Event::ExtraSet { .. } => 4,
        _ => 1,
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "lib_webp_covers_and_series_numbers_tests.rs"]
mod webp_covers_and_series_numbers_tests;

#[cfg(test)]
#[path = "lib_library_files_and_value_limits_tests.rs"]
mod library_files_and_value_limits_tests;

#[cfg(test)]
#[path = "lib_scan_bytes_panic_tests.rs"]
mod scan_bytes_panic_tests;

#[cfg(test)]
#[path = "lib_source_faults_tests.rs"]
mod source_faults_tests;

#[cfg(test)]
#[path = "lib_clean_text_tests.rs"]
mod lib_clean_text_tests;

#[cfg(test)]
#[path = "lib_hostile_library_tests.rs"]
mod hostile_library_tests;

#[cfg(test)]
#[path = "lib_link_db_repeats_and_long_values_tests.rs"]
mod link_db_repeats_and_long_values_tests;

#[cfg(test)]
#[path = "lib_bounded_warnings_and_shared_files_tests.rs"]
mod bounded_warnings_and_shared_files_tests;

#[cfg(test)]
#[path = "lib_generated_columns_tests.rs"]
mod generated_columns_tests;

#[cfg(test)]
#[path = "lib_values_over_a_record_tests.rs"]
mod values_over_a_record_tests;

#[cfg(test)]
#[path = "lib_library_in_use_tests.rs"]
mod library_in_use_tests;
