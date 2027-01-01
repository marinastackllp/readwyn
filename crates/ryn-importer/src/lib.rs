//! The one-time calibre importer.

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
use ryn_device::database::{ReadConnection, ReadError, SUFFIXES};
use ryn_parse::clean::{clean_text, clean_value};
use ryn_parse::cut::{cut_bytes, cut_text};
use ryn_store::{BlobRef, BlobStore, Event, Store, StoreError};
use unicode_normalization::UnicodeNormalization as _;

pub const CALIBRE_UUID: &str = "calibre:uuid";

/// The calibre book ID of a book that got another ID. A book without this field has its calibre ID
/// as its ID.
pub const CALIBRE_ID: &str = "calibre:id";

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
    #[error("{}", text!("importer-library-unfinished"))]
    Unfinished,
    #[error("cannot copy the calibre database: {0}")]
    Copy(String),
    #[error("{}", fault_message(.0))]
    Fault(Fault),
}

fn fault_message(fault: &Fault) -> String {
    fault.message()
}

impl ImportError {
    pub fn fault(&self) -> Option<Fault> {
        match self {
            ImportError::Fault(fault) => Some(*fault),
            ImportError::Store(StoreError::Io { path, source }) => Some(read_fault(path, source)),
            ImportError::Store(error) => error.fault(),
            ImportError::Database(rusqlite::Error::SqliteFailure(error, _)) => {
                StoreError::Cache(rusqlite::Error::SqliteFailure(*error, None)).fault()
            }
            _ => None,
        }
    }
}

fn skippable(error: impl Into<ImportError>) -> Result<(), ImportError> {
    let error = error.into();
    match error {
        ImportError::Database(_) if error.fault().is_none() => Ok(()),
        _ => Err(error),
    }
}

impl From<DeviceError> for ImportError {
    fn from(error: DeviceError) -> ImportError {
        match error {
            DeviceError::Io { path, source, .. } => {
                ImportError::Store(StoreError::Io { path, source })
            }
            DeviceError::Invalid(reason) => ImportError::Copy(reason),
        }
    }
}

impl ReadError for ImportError {
    fn refused() -> ImportError {
        ImportError::Unfinished
    }

    fn of_copy_file(path: &Path, error: io::Error) -> ImportError {
        ImportError::Store(StoreError::io(path, error))
    }
}

impl From<ImportError> for ApiError {
    fn from(error: ImportError) -> ApiError {
        if let Some(fault) = error.fault() {
            return fault.error();
        }
        let kind = match error {
            ImportError::NotALibrary(_) => ErrorKind::NotFound,
            _ => ErrorKind::Other,
        };
        let message = match &error {
            ImportError::Store(error) => error.message(),
            _ => error.to_string(),
        };
        ApiError::new(kind, message)
    }
}

fn not_opened(source: &Path, error: &io::Error) -> ImportError {
    if is_absent(error) {
        ImportError::NotALibrary(source.to_owned())
    } else {
        ImportError::Fault(read_fault(source, error))
    }
}

fn gone(root: &Path, folder: &Path) -> Fault {
    if root.is_dir() && folder.is_dir() {
        Fault::FileGone
    } else {
        Fault::FolderGone
    }
}

const MIB: u64 = 1024 * 1024;

/// A real value has some kB. A crafted column default can give each row of a small file a value of
/// SQLite's own limit, 1,000,000,000 bytes.
const MAX_VALUE_BYTES: i32 = 64 * 1024 * 1024;

/// The largest database file that the import copies: a library of 60,000 books has some hundred MB,
/// and a sparse file could fill the disk.
const MAX_DATABASE_BYTES: u64 = 4 * 1024 * MIB;

/// The memory of the scan for all books: 60,000 books with ten custom columns need about 200 MB. A
/// join can repeat rows, so the file size is no bound.
const MAX_SCAN_BYTES: u64 = 1024 * MIB;

/// The memory of the scan for one book: a real book needs a few kB.
const MAX_BOOK_BYTES: u64 = 256 * MIB;

/// The longest text other than a description, a review, and a custom value. A crafted column
/// default can repeat a long name for each row, and the cache makes several copies of it.
const MAX_NAME_BYTES: usize = 256 * 1024;

/// The highest calibre ID that a book keeps. The IDs of the library end at 2^40, and a kept ID near
/// that end leaves no ID for new books.
const MAX_KEPT_BOOK_ID: i64 = 1 << 32;

/// The importer runs a query for each custom column. A real library has some ten.
const MAX_CUSTOM_COLUMNS: i64 = 1000;

/// An empty text must also cost memory: else a join that repeats empty rows has no bound.
const ALLOCATION_BYTES: usize = 32;

/// The largest cover that the import copies: a scan at 600 dpi is about 10 MB.
const MAX_COVER_BYTES: u64 = 64 * MIB;

use ryn_parse::markup::MAX_DESCRIPTION_BYTES;

use ryn_api::MAX_BOOK_SHELVES;

/// The most warnings of one book: a crafted table of 100,000 files gives a warning for each.
const MAX_BOOK_WARNINGS: usize = 100;

/// In characters. A title in a warning can have `MAX_NAME_BYTES`.
const MAX_WARNING_NAME: usize = 200;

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

    fn push(&mut self, warning: impl FnOnce() -> String) {
        if self.out.len().saturating_sub(self.start) < MAX_BOOK_WARNINGS {
            self.out.push(warning());
        } else {
            self.more += 1;
        }
    }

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
    File { path: PathBuf, size: u64 },
    Missing,
    Outside,
    NotAFile,
    Fault(Fault),
}

/// `InvalidInput`: a name of the calibre database can hold a NUL byte.
fn is_absent(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound
            | io::ErrorKind::NotADirectory
            | io::ErrorKind::InvalidFilename
            | io::ErrorKind::InvalidInput
    )
}

fn if_there<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if is_absent(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

fn read_fault(path: &Path, error: &io::Error) -> Fault {
    Fault::of_io(path, error).unwrap_or(Fault::DiskError)
}

fn library_file(root: &Path, path: &Path) -> LibraryFile {
    find_library_file(root, path)
        .unwrap_or_else(|error| LibraryFile::Fault(read_fault(path, &error)))
}

fn find_library_file(root: &Path, path: &Path) -> io::Result<LibraryFile> {
    let mut real = if_there(std::fs::canonicalize(path))?;
    if real.is_none()
        && let Some(other) = in_other_form(path)?
    {
        real = if_there(std::fs::canonicalize(other))?;
    }
    let Some(real) = real else {
        return Ok(LibraryFile::Missing);
    };
    if !real.starts_with(root) {
        return Ok(LibraryFile::Outside);
    }
    Ok(match if_there(std::fs::metadata(&real))? {
        Some(meta) if meta.is_file() => LibraryFile::File {
            path: real,
            size: meta.len(),
        },
        Some(_) => LibraryFile::NotAFile,
        None => LibraryFile::Missing,
    })
}

/// calibre makes a folder for the author and a folder for the book. A crafted `books.path` can have
/// 131,000 parts, and each part costs a call to the file system.
const MAX_PATH_PARTS: usize = 32;

/// calibre stores a name in NFC, but a library that a Mac copied can hold it in NFD, or the other
/// way.
fn in_other_form(path: &Path) -> io::Result<Option<PathBuf>> {
    let mut missing = Vec::new();
    let mut found = None;
    for part in path.ancestors().take(MAX_PATH_PARTS) {
        if if_there(std::fs::metadata(part))?.is_some() {
            found = Some(part.to_owned());
            break;
        }
        let Some(name) = part.file_name() else {
            return Ok(None);
        };
        missing.push(name);
    }
    let Some(mut found) = found else {
        return Ok(None);
    };
    for name in missing.into_iter().rev() {
        let Some(name) = name.to_str() else {
            return Ok(None);
        };
        let wanted: String = name.nfc().collect();
        let Some(entries) = if_there(std::fs::read_dir(&found))? else {
            return Ok(None);
        };
        let mut matching = None;
        for entry in entries {
            let name = entry?.file_name();
            if name
                .to_str()
                .is_some_and(|name| name.nfc().eq(wanted.chars()))
                && matching.replace(name).is_some()
            {
                return Ok(None);
            }
        }
        let Some(name) = matching else {
            return Ok(None);
        };
        found.push(name);
    }
    Ok(Some(found))
}

fn read_by_import<T>(path: &Path, read: io::Result<T>) -> Result<T, ImportError> {
    read.map_err(|error| ImportError::Fault(read_fault(path, &error)))
}

fn read_capped(path: &Path, cap: u64) -> io::Result<Option<Vec<u8>>> {
    let file = std::fs::File::open(path)?;
    let mut bytes = Vec::new();
    file.take(cap + 1).read_to_end(&mut bytes)?;
    Ok((bytes.len() as u64 <= cap).then_some(bytes))
}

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

const STATUS_PRIORITY: [ReadingStatus; 5] = [
    ReadingStatus::CurrentlyReading,
    ReadingStatus::Read,
    ReadingStatus::DidNotFinish,
    ReadingStatus::NextUp,
    ReadingStatus::ToRead,
];

/// calibre stores an unknown date as the year 101.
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

/// SQLite keeps the type of each value, not of its column: a text column can hold any type, and a
/// text any bytes.
fn text_at(row: &rusqlite::Row<'_>, index: usize, max: usize) -> rusqlite::Result<Option<String>> {
    Ok(match row.get_ref(index)? {
        ValueRef::Null => None,
        ValueRef::Integer(n) => Some(n.to_string()),
        ValueRef::Real(f) => Some(f.to_string()),
        ValueRef::Text(bytes) | ValueRef::Blob(bytes) => Some(cut_bytes(bytes, max)),
    })
}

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

fn flag_at(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<bool> {
    Ok(int_at(row, index)?.is_some_and(|n| n != 0))
}

fn value_at(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<Option<Value>> {
    Ok(match row.get_ref(index)? {
        ValueRef::Null | ValueRef::Blob(_) => None,
        ValueRef::Integer(n) => Some(Value::Int(n)),
        ValueRef::Real(f) => Some(Value::Float(f)),
        ValueRef::Text(bytes) => Some(Value::Text(cut_bytes(bytes, MAX_VALUE_BYTES as usize))),
    })
}

type LeftOut = Arc<Mutex<BTreeSet<(String, String)>>>;

/// The importer reads no generated column: its expression comes from the file, and a few bytes can
/// cost tens of milliseconds for each row.
struct ReadRule {
    generated: HashSet<(String, String)>,
    unchecked: HashSet<String>,
    left_out: LeftOut,
}

impl ReadRule {
    fn of(conn: &Connection) -> Result<ReadRule, ImportError> {
        let mut tables = conn.prepare("SELECT name FROM sqlite_master WHERE type = 'table'")?;
        let names: Vec<String> = tables
            .query_map([], |row| {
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
                Err(error) => {
                    skippable(error)?;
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

fn copy_database_file(from: &Path, to: &Path) -> Result<(), ImportError> {
    let failed = |error| ImportError::Store(StoreError::io(from, error));
    let file = ryn_device::files::open_device_file(from).map_err(failed)?;
    if file.metadata().map_err(failed)?.len() > MAX_DATABASE_BYTES {
        // Not UI text: an argument of `ImportError::TooLarge`, an error for developers.
        return Err(ImportError::TooLarge("its file", MAX_DATABASE_BYTES / MIB));
    }
    let mut out = std::fs::File::create(to).map_err(failed)?;
    // The file can grow during the copy.
    io::copy(&mut file.take(MAX_DATABASE_BYTES), &mut out).map_err(failed)?;
    Ok(())
}

fn open_read_only(path: &Path) -> Result<(ReadConnection, LeftOut), ImportError> {
    let conn = ryn_device::database::open_copy_for_reading(path, copy_database_file, || {
        ImportError::Fault(Fault::FileInUse)
    })?;
    // The database comes from outside: a view can be a query without end, and the schema can call
    // functions.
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
    let rule = ReadRule::of(&conn)?;
    let left_out = Arc::clone(&rule.left_out);
    conn.authorizer(Some(move |context: AuthContext<'_>| {
        rule.authorize(&context.action)
    }))?;
    Ok((conn, left_out))
}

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
        Err(error) => {
            skippable(error)?;
            warnings.push(text!("importer-table-skipped", table = "custom_columns"));
            Ok(Vec::new())
        }
        columns => columns,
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

fn column_cost(column: &Column) -> usize {
    2 * ALLOCATION_BYTES + column.label.len() + column.datatype.len()
}

fn value_cost(value: &Value) -> usize {
    match value {
        Value::Int(_) | Value::Float(_) => 0,
        Value::Text(text) => ALLOCATION_BYTES + text.len(),
        Value::Texts(texts) => {
            ALLOCATION_BYTES + texts.iter().map(|t| string_cost(t)).sum::<usize>()
        }
    }
}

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
            Err(error) => {
                skippable(error)?;
                warnings.push(text!(
                    "importer-column-skipped",
                    column = clean_value(&column.label).unwrap_or_default()
                ));
            }
        }
    }
    Ok(values)
}

/// A dropped row costs budget too, so a join that repeats rows stops.
fn column_values(
    conn: &Connection,
    column: &Column,
    known: &HashSet<i64>,
    budget: &mut MemoryBudget,
) -> Result<Vec<(i64, Value)>, ImportError> {
    let id = column.id;
    let mut found = Vec::new();
    if column.normalized {
        let series = column.datatype == "series";
        let extra = if series { "l.extra" } else { "NULL" };
        // In quotes, because an ID can be negative.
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
            budget.item(
                std::mem::size_of::<(i64, Value)>() + std::mem::size_of::<(i64, Vec<Value>)>(),
                0,
                value_cost(&value),
            )?;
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

fn series_number(number: f64) -> String {
    if number.fract() == 0.0 && number.abs() < 1e15 {
        format!("{}", number as i64)
    } else {
        number.to_string()
    }
}

pub fn html_to_text(html: &str) -> String {
    let html = ryn_api::details::without_code_and_comments(html);
    let mut text = String::new();
    let mut rest: &str = &html;
    while let Some(range) = ryn_parse::markup::next_tag(rest) {
        text.push_str(&rest[..range.start]);
        if ryn_api::details::tag_breaks_the_line(&rest[range.clone()])
            && !text.ends_with('\n')
            && !text.is_empty()
        {
            text.push('\n');
        }
        rest = &rest[range.end..];
    }
    text.push_str(rest);
    let decoded = ryn_parse::entities::decode_description(&text);
    let mut out = String::with_capacity(decoded.len());
    for (index, line) in decoded.lines().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        out.push_str(line.trim());
    }
    out.trim().to_owned()
}

fn book_title(title: &str) -> String {
    if title.trim().is_empty() {
        return title.to_owned();
    }
    clean_value(title)
        // Not UI text: the stored title of a book without a title, a value of the library.
        .unwrap_or_else(|| "Untitled".to_owned())
}

fn clean_names(texts: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    texts
        .iter()
        .map(String::as_str)
        .filter_map(clean_value)
        .filter(|name| seen.insert(name.clone()))
        .collect()
}

fn languages(codes: &[String]) -> Vec<String> {
    let mut languages = clean_names(codes);
    languages.retain(|code| !ryn_api::language_code::is_unknown(code));
    languages
}

struct BookRow {
    id: i64,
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

type Lists<T> = HashMap<i64, Vec<T>>;

type Reader<T> = for<'a, 'b> fn(&'a rusqlite::Row<'b>) -> rusqlite::Result<Option<(i64, T)>>;

fn of<T>(items: &Lists<T>, book: i64) -> &[T] {
    items.get(&book).map(Vec::as_slice).unwrap_or_default()
}

/// One pass for each table: a query for each book reads a table without an index once for each
/// book.
struct Links {
    authors: Lists<String>,
    languages: Lists<String>,
    tags: Lists<String>,
    series: Lists<String>,
    publishers: Lists<String>,
    ratings: Lists<i64>,
    identifiers: Lists<(String, String)>,
    files: Lists<(String, String)>,
    comment_row_keys: Lists<i64>,
    comment_key: Option<&'static str>,
}

fn ordered_name(row: &rusqlite::Row<'_>) -> rusqlite::Result<Option<(i64, String)>> {
    let order = int_at(row, 1)?.unwrap_or(0);
    Ok(text_at(row, 2, MAX_NAME_BYTES)?.map(|name| (order, name)))
}

fn ordered_int(row: &rusqlite::Row<'_>) -> rusqlite::Result<Option<(i64, i64)>> {
    let order = int_at(row, 1)?.unwrap_or(0);
    Ok(int_at(row, 2)?.map(|n| (order, n)))
}

fn name_pair(row: &rusqlite::Row<'_>) -> rusqlite::Result<Option<(i64, (String, String))>> {
    let (Some(first), Some(second)) = (
        text_at(row, 1, MAX_NAME_BYTES)?,
        text_at(row, 2, MAX_NAME_BYTES)?,
    ) else {
        return Ok(None);
    };
    Ok(Some((0, (first, second))))
}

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

struct Found<T> {
    items: Vec<(i64, T)>,
    seen: HashSet<T>,
}

/// A column can take the name `rowid`, `_rowid_`, or `oid`, and the name then reads that column,
/// which has no index.
/// `None` also if a column name is not UTF-8: `rusqlite` panics on such a name before it calls the
/// authorizer.
fn rowid_name(conn: &Connection, table: &str) -> Result<Option<&'static str>, ImportError> {
    let columns: rusqlite::Result<Vec<String>> = conn
        .prepare("SELECT name FROM pragma_table_info(?1)")
        .and_then(|mut stmt| {
            stmt.query_map([table], |r| r.get::<_, String>(0))?
                .map(|name| name.map(|name| name.to_ascii_lowercase()))
                .collect()
        });
    let columns = match columns {
        Ok(columns) => columns,
        Err(error) => {
            skippable(error)?;
            return Ok(None);
        }
    };
    Ok(["rowid", "_rowid_", "oid"]
        .into_iter()
        .find(|name| !columns.iter().any(|column| column == name)))
}

struct Scan<'a> {
    conn: &'a Connection,
    known: &'a HashSet<i64>,
    budget: &'a mut MemoryBudget,
    warnings: &'a mut Vec<String>,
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
        let comment_key = rowid_name(self.conn, "comments")?;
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
            files: self.pass(
                "data",
                "SELECT book, id, format, name FROM data",
                ordered_pair,
                false,
            )?,
            comment_row_keys: comments,
            comment_key,
        })
    }

    fn pass<T: Clone + Eq + Hash + Cost>(
        &mut self,
        table: &str,
        sql: &str,
        read: Reader<T>,
        distinct: bool,
    ) -> Result<Lists<T>, ImportError> {
        match self.rows(sql, read, distinct) {
            Err(error) => {
                skippable(error)?;
                self.warnings
                    .push(text!("importer-table-skipped", table = table));
                Ok(HashMap::new())
            }
            lists => lists,
        }
    }

    /// A dropped row costs budget too, so a join that repeats rows stops.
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

fn description_sql(key: &str) -> String {
    format!("SELECT text FROM comments WHERE {key} = ?1")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedBook {
    pub id: BookId,
    pub title: String,
    pub formats: Vec<Format>,
    pub bytes: u64,
}

pub struct CalibreLibrary {
    source: PathBuf,
    root: PathBuf,
    conn: ReadConnection,
    custom: HashMap<i64, Vec<(Column, Value)>>,
    links: Links,
    rows: Vec<BookRow>,
    books: Vec<ScannedBook>,
    found: HashSet<PathBuf>,
    warnings: Vec<String>,
}

impl CalibreLibrary {
    pub fn open(source: &Path) -> Result<CalibreLibrary, ImportError> {
        let root = std::fs::canonicalize(source).map_err(|error| not_opened(source, &error))?;
        let db = match library_file(&root, &source.join("metadata.db")) {
            LibraryFile::File { path, .. } => path,
            LibraryFile::Fault(fault) => return Err(ImportError::Fault(fault)),
            _ => return Err(ImportError::NotALibrary(source.to_owned())),
        };
        let (conn, left_out) = open_read_only(&db)?;
        CalibreLibrary::read(source, root, conn, &left_out)
    }

    fn read(
        source: &Path,
        root: PathBuf,
        conn: ReadConnection,
        left_out: &LeftOut,
    ) -> Result<CalibreLibrary, ImportError> {
        // Not UI text: an argument of `ImportError::TooLarge`, an error for developers.
        let mut budget = MemoryBudget::new(MAX_SCAN_BYTES, "the books");
        let mut warnings = Vec::new();
        let mut rows = book_rows(&conn, &mut budget)?;
        assign_book_ids(&mut rows, &mut warnings);
        let known: HashSet<i64> = rows.iter().map(|row| row.id).collect();
        let columns = custom_columns(&conn, &mut budget, &mut warnings)?;
        let custom = custom_values(&conn, &columns, &known, &mut budget, &mut warnings)?;
        let mut links = Scan::new(&conn, &known, &mut budget, &mut warnings).links()?;
        // Prepared now, so that the warnings below name a generated column of `comments`: the
        // authorizer finds it only at a prepare.
        if let Some(key) = links.comment_key
            && !links.comment_row_keys.is_empty()
            && let Err(error) = conn.prepare_cached(&description_sql(key))
        {
            skippable(error)?;
            warnings.push(text!("importer-table-skipped", table = "comments"));
            links.comment_row_keys.clear();
        }
        warnings.extend(left_out_warnings(left_out));
        let mut books = Vec::with_capacity(rows.len());
        let mut found = HashSet::new();
        let found_cost = |path: &Path| std::mem::size_of::<PathBuf>() + path.as_os_str().len();
        for row in &rows {
            let folder = source.join(&row.path);
            let mut scanned = ScannedBook {
                id: row.book,
                title: row.title.clone(),
                formats: Vec::new(),
                bytes: 0,
            };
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
        match library_file(&root, &source.join("metadata.db")) {
            LibraryFile::File { .. } => {}
            LibraryFile::Fault(fault) => return Err(ImportError::Fault(fault)),
            _ => return Err(ImportError::Fault(gone(&root, source))),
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

    /// From the path below the library to the real file: a name can be a link, or in another form.
    pub fn files(&self, skip: &[BookId]) -> Result<BTreeMap<PathBuf, PathBuf>, ImportError> {
        // Not UI text: the name of a file.
        let database = SUFFIXES.map(|suffix| self.source.join(format!("metadata.db{suffix}")));
        let skip: HashSet<&BookId> = skip.iter().collect();
        let books = self
            .rows
            .iter()
            .filter(|row| !skip.contains(&row.book))
            .flat_map(|row| {
                let folder = self.source.join(&row.path);
                let cover = row.has_cover.then(|| folder.join("cover.jpg"));
                book_files(&folder, of(&self.links.files, row.id))
                    .into_iter()
                    .filter(|file| file.format.is_some())
                    .filter_map(|file| file.path)
                    .chain(cover)
            });
        let mut files = BTreeMap::new();
        for path in database.into_iter().chain(books) {
            let real = match library_file(&self.root, &path) {
                LibraryFile::File { path, .. } => path,
                LibraryFile::Fault(fault) => return Err(ImportError::Fault(fault)),
                _ => continue,
            };
            if let Ok(relative) = path.strip_prefix(&self.source)
                && relative
                    .components()
                    .all(|part| matches!(part, Component::Normal(_)))
            {
                files.insert(relative.to_owned(), real);
            }
        }
        Ok(files)
    }

    pub fn books(&self) -> &[ScannedBook] {
        &self.books
    }

    pub fn bytes(&self) -> u64 {
        self.books
            .iter()
            .fold(0, |sum, b| sum.saturating_add(b.bytes))
    }

    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// calibre stores a comma of an author name as "|": "Miller| Madeline".
    fn authors(&self, id: i64) -> Vec<String> {
        let authors: Vec<String> = of(&self.links.authors, id)
            .iter()
            .map(|name| ryn_api::author_name::first_name_first(&name.replace('|', ",")))
            .collect();
        clean_names(&authors)
    }

    pub fn list(&self) -> Vec<ryn_api::CalibreBook> {
        let links = &self.links;
        self.rows
            .iter()
            .zip(&self.books)
            .map(|(row, scanned)| {
                let id = row.id;
                let mut identifiers = std::collections::BTreeMap::new();
                for (scheme, value) in of(&links.identifiers, id) {
                    let Some(scheme) =
                        clean_value(scheme).map(|s| ryn_api::details::identifier_key(&s))
                    else {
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
                    language: languages(of(&links.languages, id)).into_iter().next(),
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

    fn description(&self, id: i64) -> rusqlite::Result<Option<(String, bool)>> {
        let (Some(key), Some(&row_key)) = (
            self.links.comment_key,
            of(&self.links.comment_row_keys, id).first(),
        ) else {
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
        if i64::try_from(book.0) != Ok(id) {
            events.push(Event::ExtraSet {
                book,
                key: CALIBRE_ID.to_owned(),
                value: Some(id.to_string()),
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
        let languages = languages(of(&links.languages, id));
        if !languages.is_empty() {
            events.push(Event::LanguagesSet { book, languages });
        }
        let mut identifiers: BTreeMap<String, String> = BTreeMap::new();
        for (scheme, value) in of(&links.identifiers, id) {
            let Some(scheme) = clean_value(scheme).map(|s| ryn_api::details::identifier_key(&s))
            else {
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

        let folder = self.source.join(&row.path);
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
                LibraryFile::Missing if self.found.contains(&path) => {
                    return Err(ImportError::Fault(gone(&self.root, &folder)));
                }
                LibraryFile::Fault(fault) => return Err(ImportError::Fault(fault)),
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
            if !read_by_import(&real, ryn_formats::has_book_signature(&real))? {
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
                    match read_by_import(&path, read_capped(&path, MAX_COVER_BYTES))? {
                        Some(bytes) => match ryn_formats::checked_image_extension(&bytes) {
                            Some(extension) => {
                                let blob = blobs.put_bytes(&bytes, extension)?;
                                // calibre does not tell where its cover comes from. Without an
                                // origin, a fetch may replace the cover.
                                events.push(Event::CoverSet {
                                    book,
                                    cover: Some(blob),
                                    origin: None,
                                });
                            }
                            None => warnings.push(|| skipped("not-image")),
                        },
                        None => warnings.push(|| skipped("too-large")),
                    }
                }
                LibraryFile::File { .. } => warnings.push(|| skipped("too-large")),
                LibraryFile::Missing if self.found.contains(&cover) => {
                    return Err(ImportError::Fault(gone(&self.root, &folder)));
                }
                LibraryFile::Fault(fault) => return Err(ImportError::Fault(fault)),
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
                            at: None,
                        });
                    }
                    let mut others: Vec<String> = clean_names(&shelves)
                        .into_iter()
                        .map(|name| name.nfc().collect::<String>())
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
                        undated: false,
                    },
                    None => extra(label, value),
                }),
                "kobo_last_read" => {
                    if !has_progress || last_read.is_none() {
                        events.push(extra(label, value));
                    }
                }
                "kobo_time_spent_reading" => events.push(match value.as_int() {
                    Some(seconds) => Event::TimeSpentRecorded {
                        book,
                        seconds: seconds.max(0) as u64,
                        at: progress_at,
                        device: None,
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
                "page_count" => {
                    events.push(match value.as_int().and_then(|n| u32::try_from(n).ok()) {
                        Some(pages) => Event::PageCountSet {
                            book,
                            pages: Some(pages),
                            estimated: false,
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
        events[1..].sort_by_key(event_rank);
        Ok(events)
    }
}

/// `ScannedBook` holds a second copy of the title.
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
    format_name: String,
    file_name: String,
    format: Option<Format>,
    path: Option<PathBuf>,
}

fn one_file_name(file_name: &str) -> bool {
    let mut parts = Path::new(file_name).components();
    !file_name.contains(['/', '\\'])
        && matches!(
            (parts.next(), parts.next()),
            (Some(Component::Normal(part)), None) if part == std::ffi::OsStr::new(file_name)
        )
}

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

/// An identifier of one edition, or of the entry of a reading service. Two books with it would share
/// that entry.
const TEXT_IDENTIFIERS: [&str; 4] = ["isbn", "goodreads", "openlibrary", "openlibrary_work"];

fn event_of_comic(event: &Event, comic: BookId) -> Option<Event> {
    let mut event = event.clone();
    match &mut event {
        Event::IdentifierSet { scheme, .. } if TEXT_IDENTIFIERS.contains(&scheme.as_str()) => {
            return None;
        }
        Event::FormatAdded { format, .. } if !format.is_comic() => return None,
        Event::BookAdded { book, .. }
        | Event::SeriesSet { book, .. }
        | Event::LanguagesSet { book, .. }
        | Event::IdentifierSet { book, .. }
        | Event::DescriptionSet { book, .. }
        | Event::PublisherSet { book, .. }
        | Event::PubdateSet { book, .. }
        | Event::TagsSet { book, .. }
        | Event::FormatAdded { book, .. }
        | Event::CoverSet { book, .. }
        | Event::ShelfAdded { book, .. }
        | Event::ExtraSet { book, .. } => *book = comic,
        _ => return None,
    }
    Some(event)
}

pub struct ImportedBook {
    pub id: BookId,
    pub originals: Vec<(Format, BlobRef)>,
}

/// The reading data stays with the text: with a copy, the stats would count each read twice.
pub fn append_book(
    store: &mut Store,
    book: BookId,
    mut events: Vec<Event>,
) -> Result<Vec<ImportedBook>, StoreError> {
    let is_file = |event: &Event, comic: bool| matches!(event, Event::FormatAdded { format, .. } if format.is_comic() == comic);
    let has = |comic: bool| events.iter().any(|event| is_file(event, comic));
    let mut ids = vec![book];
    if has(true) && has(false) {
        let comic = store.next_book_id()?;
        let mut of_comic: Vec<Event> = events
            .iter()
            .filter_map(|event| event_of_comic(event, comic))
            .collect();
        let has_calibre_id =
            |event: &Event| matches!(event, Event::ExtraSet { key, .. } if key == CALIBRE_ID);
        if !of_comic.iter().any(has_calibre_id) {
            of_comic.push(Event::ExtraSet {
                book: comic,
                key: CALIBRE_ID.to_owned(),
                value: Some(book.0.to_string()),
            });
        }
        events.retain(|event| !is_file(event, true));
        events.extend(of_comic);
        ids.push(comic);
    }
    let books = ids
        .into_iter()
        .map(|id| ImportedBook {
            id,
            originals: events
                .iter()
                .filter_map(|event| match event {
                    Event::FormatAdded {
                        book, format, blob, ..
                    } if *book == id => Some((*format, blob.clone())),
                    _ => None,
                })
                .collect(),
        })
        .collect();
    store.append(events)?;
    Ok(books)
}

pub fn import_library(source: &Path, store: &mut Store) -> Result<ImportSummary, ImportError> {
    let library = CalibreLibrary::open(source)?;
    let mut summary = ImportSummary {
        books: 0,
        warnings: library.warnings().to_vec(),
    };
    let import_time = store.now();
    if let Some(highest) = library.books().iter().map(|book| book.id).max() {
        store.reserve_book_ids(highest);
    }
    for index in 0..library.books().len() {
        let events =
            library.book_events(index, store.blobs(), import_time, &mut summary.warnings)?;
        append_book(store, library.books()[index].id, events)?;
        summary.books += 1;
    }
    Ok(summary)
}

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

#[cfg(test)]
#[path = "lib_faults_during_the_scan_tests.rs"]
mod faults_during_the_scan_tests;

#[cfg(test)]
#[path = "lib_long_book_path_tests.rs"]
mod long_book_path_tests;

#[cfg(test)]
#[path = "lib_support_tests.rs"]
mod support;
