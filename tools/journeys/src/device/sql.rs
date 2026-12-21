//! The check `device_sql` on the files of an e-reader: its database read-only, the
//! integrity of each database, and the files of the volume as a table.
//!
//! The SQL of a journey runs on one connection:
//!
//! - A Kobo: the schema `main` is `.kobo/KoboReader.sqlite` (`ryn_kobo::files::DATABASE`).
//! - A Kindle: the schema `main` is `system/vocabulary/vocab.db`
//!   (`ryn_kindle::vocab::VOCAB_DB`) if the Kindle has it, else an empty database.
//! - Both: the table `files(path, size)` holds each file of the volume: its path from the
//!   root of the volume with `/`, and its size in bytes.
//! - Both: the function `whole_book(path)` gives `ok` if the book file at `path` is whole,
//!   or the text of its fault ([`whole_book`]). A size check passes a cut file.
//! - Both: the function `file_text(path)` gives the text of the file at `path`, for
//!   example `system/collections.json`, or `NULL` if the volume has no such file
//!   ([`file_text`]). SQLite's JSON functions read a JSON file from it.
//!
//! Each database opens with `ryn_device::database::open_for_reading`, the one read of a
//! database of a device: it changes no file of the e-reader. A database with changes in a
//! leftover `-wal` or `-journal` file is read from a copy with these files, so the check
//! sees what the e-reader reads at its next start. The check does not refuse such a file:
//! a Kobo keeps its database in WAL mode, and a `-wal` file after an eject is not a fault.

use std::io::Read;
use std::path::{Component, Path};

use rusqlite::functions::FunctionFlags;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags};
use ryn_device::DeviceError;
use ryn_device::database::{ReadConnection, ReadError, open_for_reading};
use ryn_formats::palm::{Header, Pdb, is_book, is_end_of_file};
use ryn_kindle::vocab::VOCAB_DB as KINDLE_WORDS;
use ryn_kobo::files::DATABASE as KOBO_DATABASE;
use serde_json::Value;

use super::{Kind, Wrong};

/// Runs the check on the volume at `root`: `PRAGMA integrity_check` gives `ok` for each
/// database, and `sql` gives the rows `expect`: an array of rows, each an array of its
/// values (an integer or a real is a number, a text a string, a null `null`, and a blob
/// the string of its bytes in hexadecimal). The text names what it read.
pub fn check(root: &Path, kind: Kind, sql: &str, expect: &Value) -> Result<String, Wrong> {
    let files = files(root).map_err(Wrong::Machine)?;
    let (database, databases) = open(root, kind)?;
    let connection = database.connection();
    for schema in &databases {
        integrity(connection, schema)?;
    }
    table(&database, &files).map_err(Wrong::Machine)?;
    let volume = root.to_path_buf();
    connection
        .create_scalar_function(
            "whole_book",
            1,
            FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
            move |context| Ok(whole_book(&volume, &context.get::<String>(0)?)),
        )
        .map_err(|e| Wrong::Machine(format!("the function whole_book: {e}")))?;
    let volume = root.to_path_buf();
    connection
        .create_scalar_function(
            "file_text",
            1,
            FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
            move |context| {
                file_text(&volume, &context.get::<String>(0)?)
                    .map_err(|e| rusqlite::Error::UserFunctionError(e.into()))
            },
        )
        .map_err(|e| Wrong::Machine(format!("the function file_text: {e}")))?;
    let rows = rows(connection, sql).map_err(Wrong::App)?;
    let got = Value::Array(rows);
    if &got != expect {
        return Err(Wrong::App(format!("{sql:?} gave {got}, not {expect}")));
    }
    Ok(format!(
        "{}{} files; {got}",
        databases
            .iter()
            .map(|d| format!("{d}: integrity ok; "))
            .collect::<String>(),
        files.len()
    ))
}

/// Each file under `root`, not a link, with its path from `root` and its size, in the
/// order of the paths.
pub fn files(root: &Path) -> Result<Vec<(String, u64)>, String> {
    let mut found = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let entries =
            std::fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: {e}", folder.display()))?;
            let kind = entry
                .file_type()
                .map_err(|e| format!("{}: {e}", entry.path().display()))?;
            let path = entry.path();
            if kind.is_dir() {
                folders.push(path);
            } else if kind.is_file() {
                let size = entry
                    .metadata()
                    .map_err(|e| format!("{}: {e}", path.display()))?
                    .len();
                let relative = path
                    .strip_prefix(root)
                    .map_err(|e| e.to_string())?
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/");
                found.push((relative, size));
            }
        }
    }
    found.sort();
    Ok(found)
}

/// The largest file that `file_text` reads: 4 MiB. A collections file of a Kindle has some
/// KB.
const FILE_TEXT_LIMIT: u64 = 4 * 1024 * 1024;

/// The text of the file `relative` of the volume at `root`, or `None` if the volume has no
/// such file. A path out of the volume, a file over [`FILE_TEXT_LIMIT`], or a file that is
/// not UTF-8 is an error: the check names no file that it cannot read.
pub fn file_text(root: &Path, relative: &str) -> Result<Option<String>, String> {
    let leaves = Path::new(relative)
        .components()
        .any(|c| !matches!(c, Component::Normal(_)));
    if relative.is_empty() || leaves {
        return Err(format!("{relative:?} is no path in the volume"));
    }
    let path = root.join(relative);
    let meta = match std::fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{relative}: {e}")),
        Ok(meta) => meta,
    };
    if !meta.is_file() {
        return Err(format!("{relative} is no file"));
    }
    if meta.len() > FILE_TEXT_LIMIT {
        return Err(format!("{relative} has {} bytes, over 4 MiB", meta.len()));
    }
    let bytes = std::fs::read(&path).map_err(|e| format!("{relative}: {e}"))?;
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| format!("{relative} is not UTF-8 text"))
}

/// `ok` if the book file `relative` of the volume at `root` is whole, else the text of its
/// fault. A cut copy has the right name and a size over 0, so the check reads the
/// structure of the file:
///
/// - EPUB and KEPUB (`.epub`): the end of the central directory of the ZIP reads, and each
///   entry reads to its end with the CRC-32 of the directory (the `zip` crate).
/// - MOBI, AZW, AZW3, and PRC: the Palm database header has the type of a book, each
///   record starts and ends inside the file, the last record is the end-of-file record,
///   and the text records decompress to the text length of record 0 (`ryn_formats::palm`,
///   the one reader of a Palm database, and `ryn_formats::mobi_text_bytes`). A copy of
///   the right length with a zeroed tail has no end-of-file record.
///
/// Another file type is a fault: the check names no file that it cannot judge.
pub fn whole_book(root: &Path, relative: &str) -> String {
    let leaves = Path::new(relative)
        .components()
        .any(|c| !matches!(c, Component::Normal(_)));
    if relative.is_empty() || leaves {
        return format!("{relative:?} is no path in the volume");
    }
    let path = root.join(relative);
    let lower = relative.to_ascii_lowercase();
    let fault = if lower.ends_with(".epub") {
        zip_fault(&path)
    } else if [".mobi", ".azw", ".azw3", ".prc"]
        .iter()
        .any(|end| lower.ends_with(end))
    {
        palm_fault(&path)
    } else {
        Some(format!(
            "{relative}: no check of the whole file of this type"
        ))
    };
    fault.unwrap_or_else(|| "ok".to_owned())
}

/// The fault of a ZIP file, if it has one.
fn zip_fault(path: &Path) -> Option<String> {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) => return Some(format!("{}: {e}", path.display())),
    };
    let mut archive = match zip::ZipArchive::new(std::io::BufReader::new(file)) {
        Ok(archive) => archive,
        Err(e) => return Some(format!("the ZIP directory does not read: {e}")),
    };
    for index in 0..archive.len() {
        let mut entry = match archive.by_index(index) {
            Ok(entry) => entry,
            Err(e) => return Some(format!("ZIP entry {index}: {e}")),
        };
        let name = entry.name().to_owned();
        let mut sink = std::io::sink();
        if let Err(e) = std::io::copy(&mut entry, &mut sink) {
            return Some(format!("ZIP entry {name}: {e}"));
        }
    }
    None
}

/// The fault of a Palm database file, if it has one.
fn palm_fault(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    if let Err(e) = std::fs::File::open(path).and_then(|mut f| f.read_to_end(&mut bytes)) {
        return Some(format!("{}: {e}", path.display()));
    }
    if !is_book(&bytes) {
        return Some("the Palm database header has no type of a book".to_owned());
    }
    let pdb = match Pdb::parse(&bytes) {
        Ok(pdb) => pdb,
        Err(e) => return Some(format!("the Palm database does not read: {e:?}")),
    };
    let last = pdb
        .record_count()
        .checked_sub(1)
        .and_then(|i| pdb.record(i));
    if !last.is_some_and(is_end_of_file) {
        return Some("the last record is not the end-of-file record (e9 8e 0d 0a)".to_owned());
    }
    let length = match Header::parse(pdb.record(0).unwrap_or_default()) {
        Ok(header) => header.text_length,
        Err(e) => return Some(format!("record 0 does not read: {e:?}")),
    };
    match ryn_formats::mobi_text_bytes(&bytes) {
        Ok(text) if text.len() == length => None,
        Ok(text) => Some(format!(
            "the text records give {} bytes, and record 0 names {length}",
            text.len()
        )),
        Err(e) => Some(format!("the text records do not read: {e}")),
    }
}

/// The database of the check: a database of the e-reader, or an empty one.
enum Database {
    Device(ReadConnection),
    Empty(Connection),
}

impl Database {
    fn connection(&self) -> &Connection {
        match self {
            Database::Device(read) => read,
            Database::Empty(connection) => connection,
        }
    }
}

/// An error of [`open_for_reading`]: an error of a file or a database of the e-reader is a
/// fault of the app, an error of the copy on this computer a wrong machine.
struct ReadWrong(Wrong);

impl From<rusqlite::Error> for ReadWrong {
    fn from(error: rusqlite::Error) -> Self {
        ReadWrong(Wrong::App(error.to_string()))
    }
}

impl From<DeviceError> for ReadWrong {
    fn from(error: DeviceError) -> Self {
        ReadWrong(Wrong::App(error.to_string()))
    }
}

impl ReadError for ReadWrong {
    fn refused() -> Self {
        ReadWrong(Wrong::App(
            "the -journal file of the database names a super-journal".to_owned(),
        ))
    }

    fn of_copy(error: rusqlite::Error) -> Self {
        ReadWrong(Wrong::Machine(format!("the copy of the database: {error}")))
    }

    fn of_copy_file(path: &Path, error: std::io::Error) -> Self {
        ReadWrong(Wrong::Machine(format!("{}: {error}", path.display())))
    }
}

/// Reads the database `relative` of the volume at `root` ([`open_for_reading`]).
fn read_database(root: &Path, relative: &str) -> Result<Database, Wrong> {
    let copy = |from: &Path, to: &Path| {
        std::fs::copy(from, to)
            .map(|_| ())
            .map_err(|e| ReadWrong(Wrong::App(format!("{}: {e}", from.display()))))
    };
    open_for_reading(&root.join(relative), OpenFlags::empty(), copy)
        .map(Database::Device)
        .map_err(|ReadWrong(wrong)| match wrong {
            Wrong::App(e) => Wrong::App(format!("{relative}: {e}")),
            Wrong::Machine(e) => Wrong::Machine(format!("{relative}: {e}")),
        })
}

/// The database of the check and the schemas of the databases of the e-reader.
fn open(root: &Path, kind: Kind) -> Result<(Database, Vec<&'static str>), Wrong> {
    match kind {
        Kind::Kobo => {
            if !root.join(KOBO_DATABASE).is_file() {
                return Err(Wrong::App(format!("the Kobo has no {KOBO_DATABASE}")));
            }
            Ok((read_database(root, KOBO_DATABASE)?, vec!["main"]))
        }
        Kind::Kindle => {
            if root.join(KINDLE_WORDS).is_file() {
                return Ok((read_database(root, KINDLE_WORDS)?, vec!["main"]));
            }
            let connection = Connection::open_in_memory()
                .map_err(|e| Wrong::Machine(format!("a database in memory: {e}")))?;
            Ok((Database::Empty(connection), Vec::new()))
        }
    }
}

/// `PRAGMA <schema>.integrity_check` gives the one row `ok`.
fn integrity(connection: &Connection, schema: &str) -> Result<(), Wrong> {
    let pragma = format!("PRAGMA {schema}.integrity_check");
    let rows = rows(connection, &pragma).map_err(Wrong::App)?;
    if rows == [Value::Array(vec![Value::from("ok")])] {
        Ok(())
    } else {
        Err(Wrong::App(format!("{pragma} gave {}", Value::Array(rows))))
    }
}

/// The temporary table `files` with each file of the volume. The connection of a copy
/// runs no write (`query_only`), so it writes the table with `query_only` off, and turns
/// it on again: only the copy on this computer gets the table.
fn table(database: &Database, files: &[(String, u64)]) -> Result<(), String> {
    let connection = database.connection();
    let copy = matches!(database, Database::Device(read) if read.is_copy());
    let query_only = |on: bool| {
        connection
            .pragma_update(None, "query_only", on)
            .map_err(|e| format!("query_only of the copy: {e}"))
    };
    if copy {
        query_only(false)?;
    }
    let made = fill(connection, files);
    if copy {
        query_only(true)?;
    }
    made
}

fn fill(connection: &Connection, files: &[(String, u64)]) -> Result<(), String> {
    connection
        .execute_batch("CREATE TEMP TABLE files(path TEXT PRIMARY KEY, size INTEGER NOT NULL)")
        .map_err(|e| format!("the table files: {e}"))?;
    let mut insert = connection
        .prepare("INSERT INTO temp.files(path, size) VALUES (?1, ?2)")
        .map_err(|e| format!("the table files: {e}"))?;
    for (path, size) in files {
        let size = i64::try_from(*size).map_err(|e| format!("the size of {path}: {e}"))?;
        insert
            .execute(rusqlite::params![path, size])
            .map_err(|e| format!("the table files: {path}: {e}"))?;
    }
    Ok(())
}

/// The rows of `sql` as JSON. A statement that writes is refused: the check only reads.
fn rows(connection: &Connection, sql: &str) -> Result<Vec<Value>, String> {
    let mut statement = connection
        .prepare(sql)
        .map_err(|e| format!("{sql:?}: {e}"))?;
    if !statement.readonly() {
        return Err(format!("{sql:?} writes: the check only reads"));
    }
    let columns = statement.column_count();
    let mut rows = statement.query([]).map_err(|e| format!("{sql:?}: {e}"))?;
    let mut found = Vec::new();
    while let Some(row) = rows.next().map_err(|e| format!("{sql:?}: {e}"))? {
        let mut values = Vec::with_capacity(columns);
        for index in 0..columns {
            let value = row.get_ref(index).map_err(|e| format!("{sql:?}: {e}"))?;
            values.push(json(value));
        }
        found.push(Value::Array(values));
    }
    Ok(found)
}

fn json(value: ValueRef<'_>) -> Value {
    match value {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(n) => Value::from(n),
        ValueRef::Real(n) => Value::from(n),
        ValueRef::Text(text) => Value::from(String::from_utf8_lossy(text).into_owned()),
        ValueRef::Blob(bytes) => {
            Value::from(bytes.iter().map(|b| format!("{b:02x}")).collect::<String>())
        }
    }
}

#[cfg(test)]
#[path = "sql_tests.rs"]
mod tests;
