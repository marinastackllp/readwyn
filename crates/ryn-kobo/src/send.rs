//! "Send to device" of a book that is on the Kobo already: the new file carries the
//! details of the library, and the `content` row of the book gets them too, with the size
//! of the new file (`docs/devices/kobo.md`, "The details of a sent book").
//!
//! The Kobo reads the details of a book (the title, the authors, the series and its number,
//! the publisher, the language, and the description) from the package document of its file
//! only when it adds the book, and it uses the values of the database that it reads after it
//! leaves USB mode. It adds a book again, as a new book without its reading state, its
//! highlights, and its collections, if the size of the file differs from `___FileSize` of
//! its row (not for a PDF). So the send of a changed file writes the row in the guarded write of
//! [`KoboDevice::write_annotations`], and the file and the row change together. A send through
//! another Mac brings the new files and the new database to the Kobo in separate steps, so
//! a database without the new sizes ([`clear_new_sizes`]) goes to the Kobo before the files.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension};
use ryn_api::Timestamp;
use ryn_device::MAX_BOOK_SIZE;
use ryn_device::files::{FileFinder, fat_form};
use ryn_formats::{PackageDetails, series_number_text};

use crate::kepubify::MAX_ENTRY_SIZE;
use crate::layout::Layout;
use crate::schema::Schema;
use crate::stops::{self, Step};
use crate::write::{Deadline, DeviceWrite, pages_check};
use crate::{KoboDevice, KoboError, io_error};

/// The details of a book on the Kobo, with the size of its new file.
#[derive(Debug, Clone, PartialEq)]
pub struct DetailsChange {
    /// The book's `ContentID`, for example `file:///mnt/onboard/Books/A - B.kepub.epub`.
    pub content_id: String,
    pub details: PackageDetails,
    /// The size of the new book file in bytes, as `___FileSize`.
    pub file_size: u64,
}

/// The columns of the `content` row of a book that hold `change`, with their values:
/// `Attribution` is the authors joined with ", ", and `SeriesNumber` is the number as text
/// (`2` or `2.5`). A detail that the library does not have becomes NULL.
/// A column that the layout lacks is left out (`Language` from database version 23,
/// `Series` and `SeriesNumber` from 64, `SeriesNumberFloat` from 136). `Language` is left
/// out too when the details give no language.
fn values(layout: &Layout, change: &DetailsChange) -> Vec<(&'static str, Value)> {
    let text = |value: &Option<String>| value.clone().map_or(Value::Null, Value::Text);
    let details = &change.details;
    let attribution = (!details.authors.is_empty()).then(|| details.authors.join(", "));
    // Not UI text: the names of the columns of the device database.
    let all: Vec<(&'static str, Option<Value>)> = vec![
        ("Title", Some(Value::Text(details.title.clone()))),
        ("Attribution", Some(text(&attribution))),
        ("Description", Some(text(&details.description))),
        ("Publisher", Some(text(&details.publisher))),
        ("Language", details.language.clone().map(Value::Text)),
        (
            "Series",
            Some(text(&details.series.as_ref().map(|s| s.name.clone()))),
        ),
        (
            "SeriesNumber",
            Some(text(
                &details.series.as_ref().map(|s| series_number_text(s.index)),
            )),
        ),
        (
            "SeriesNumberFloat",
            Some(
                details
                    .series
                    .as_ref()
                    .map_or(Value::Null, |s| Value::Real(s.index)),
            ),
        ),
        (
            "___FileSize",
            Some(Value::Integer(
                i64::try_from(change.file_size).unwrap_or(i64::MAX),
            )),
        ),
    ];
    all.into_iter()
        .filter(|(column, _)| layout.has("content", column))
        .filter_map(|(column, value)| value.map(|v| (column, v)))
        .collect()
}

/// Writes the details of `change` into the row of the book, in the transaction of a
/// guarded write.
pub(crate) fn write_details(
    tx: &rusqlite::Transaction,
    layout: &Layout,
    change: &DetailsChange,
) -> Result<(), KoboError> {
    let values = values(layout, change);
    let set: Vec<String> = values
        .iter()
        .zip(2..)
        .map(|((column, _), n)| format!("{column} = ?{n}"))
        .collect();
    let mut params: Vec<&dyn rusqlite::ToSql> = vec![&change.content_id];
    params.extend(values.iter().map(|(_, v)| v as &dyn rusqlite::ToSql));
    let rows = tx.execute(
        &format!(
            "UPDATE content SET {} WHERE ContentID = ?1 AND ContentType = 6",
            set.join(", ")
        ),
        params.as_slice(),
    )?;
    if rows != 1 {
        // Not UI text: an error for developers: it names the key of the book on the device.
        return Err(KoboError::Invalid(format!(
            "{} is not on the Kobo",
            change.content_id
        )));
    }
    Ok(())
}

/// True if the row of the book holds the details of `change`.
pub(crate) fn details_as_written(
    conn: &Connection,
    layout: &Layout,
    change: &DetailsChange,
) -> Result<bool, KoboError> {
    let values = values(layout, change);
    let columns: Vec<&str> = values.iter().map(|(column, _)| *column).collect();
    let row: Option<Vec<Value>> = conn
        .query_row(
            &format!(
                "SELECT {} FROM content WHERE ContentID = ?1 AND ContentType = 6",
                columns.join(", ")
            ),
            [&change.content_id],
            |r| (0..columns.len()).map(|i| r.get::<_, Value>(i)).collect(),
        )
        .optional()?;
    Ok(row.is_some_and(|row| {
        row.iter()
            .zip(&values)
            .all(|(read, (_, value))| read == value)
    }))
}

/// A new book file that goes to the Kobo in place of a file there ([`clear_new_sizes`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NewFile {
    pub on_card: bool,
    /// The path relative to the storage root.
    pub path: String,
    /// The size of the new file in bytes.
    pub size: u64,
}

/// Sets `___FileSize` to 0 in each row of the Kobo database `database` that has the size of
/// the new file of its book in `files` already. It returns `false` if no row changed.
///
/// `database` is a copy on the Mac of the database that a send on another Mac wrote, alone
/// in its folder. The write-back of that send (`ryn_client::device`) puts this copy on the
/// Kobo before the new files, and the database of the send after them, as
/// [`KoboDevice::send_book`] does with its two guarded writes: the Kobo compares no size of
/// 0, so a stop at any file leaves no row with the size of a file that did not come.
///
/// The paths compare in their [`fat_form`]. A second row in another Unicode form with the
/// same new size loses its size too, until the database of the send comes. A row with
/// another size stays: the send wrote a file of another content, and the Kobo adds that
/// book again.
///
/// A `content` table that takes no write ([`Schema`]) has no size of a send.
pub fn clear_new_sizes(database: &Path, files: &[NewFile]) -> Result<bool, KoboError> {
    let new: HashSet<(bool, String, i64)> = files
        .iter()
        .filter_map(|file| {
            let size = i64::try_from(file.size).ok()?;
            Some((file.on_card, fat_form(&file.path), size))
        })
        .collect();
    let mut conn = Connection::open(database)?;
    let _deadline = Deadline::start(&conn, crate::READ_TIME_LIMIT);
    pages_check(conn.query_row("PRAGMA quick_check(1)", [], |r| {
        Ok(crate::schema::lossy(r.get_ref(0)?))
    }))?;
    let schema = Schema::read(&conn)?;
    if !schema.content.writable || !Layout::read(&conn)?.has("content", "___FileSize") {
        return Ok(false);
    }
    let mut ids = Vec::new();
    {
        let mut rows = conn.prepare(
            "SELECT ContentID, ___FileSize FROM content
             WHERE ContentType = 6 AND octet_length(ContentID) <= ?1",
        )?;
        let mut rows = rows.query([crate::MAX_TEXT_BYTES])?;
        while let Some(row) = rows.next()? {
            let (Some(id), Some(size)) = (
                crate::schema::exact(row.get_ref(0)?),
                crate::schema::integer(row.get_ref(1)?),
            ) else {
                continue;
            };
            let named = crate::raw_place(&id)
                .is_some_and(|(path, on_card)| new.contains(&(on_card, fat_form(path), size)));
            if named {
                ids.push(id);
            }
        }
    }
    if ids.is_empty() {
        return Ok(false);
    }
    let tx = conn.transaction()?;
    for id in &ids {
        tx.execute(
            "UPDATE content SET ___FileSize = 0 WHERE ContentID = ?1 AND ContentType = 6",
            [id],
        )?;
    }
    tx.commit()?;
    // The database file alone goes to the Kobo: it holds each change.
    conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| {
        r.get::<_, i64>(0)
    })?;
    Ok(true)
}

/// The entries of an archive ([`entries`]): the name and the bytes of each.
type Entries = Vec<(String, Vec<u8>)>;

/// The file entries of a ZIP archive: the name and the bytes after decompression, sorted
/// by name. `None` if the archive does not open, or if an entry is larger
/// than [`MAX_ENTRY_SIZE`], or all entries larger than [`MAX_BOOK_SIZE`] together. An error
/// of the reader that is a fault of the disk ([`ryn_api::fault::Fault::of_device_io`]) is
/// the error: a file that the disk cannot read is never a file that is no EPUB
/// (`docs/devices/kobo.md`, "The details of a sent book"). A damaged archive is no EPUB.
fn entries<R: Read + std::io::Seek>(reader: R) -> std::io::Result<Option<Entries>> {
    /// The fault of the disk in the error of the archive, if any.
    fn fault(error: zip::result::ZipError) -> std::io::Result<()> {
        match error {
            zip::result::ZipError::Io(error)
                if ryn_api::fault::Fault::of_device_io(&error).is_some() =>
            {
                Err(error)
            }
            _ => Ok(()),
        }
    }
    let mut archive = match zip::ZipArchive::new(reader) {
        Ok(archive) => archive,
        Err(error) => return fault(error).map(|()| None),
    };
    let mut out = Vec::with_capacity(archive.len());
    let mut total = 0u64;
    for index in 0..archive.len() {
        let mut entry = match archive.by_index(index) {
            Ok(entry) => entry,
            Err(error) => return fault(error).map(|()| None),
        };
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().to_owned();
        let mut bytes = Vec::new();
        if let Err(error) = entry
            .by_ref()
            .take(MAX_ENTRY_SIZE + 1)
            .read_to_end(&mut bytes)
        {
            return fault(zip::result::ZipError::Io(error)).map(|()| None);
        }
        total += bytes.len() as u64;
        if bytes.len() as u64 > MAX_ENTRY_SIZE || total > MAX_BOOK_SIZE {
            return Ok(None);
        }
        out.push((name, bytes));
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(Some(out))
}

/// True if the EPUB at `old` and the EPUB `new` have the same entries with the same bytes,
/// except the package document of `old`. A file that does not open as an EPUB is not
/// such a file. An error of the disk of the Kobo is the error, not another file
/// (`docs/storage.md`, "Faults of the computer").
fn only_package_differs(old: &Path, new: &[u8]) -> Result<bool, KoboError> {
    let Some(book) = crate::opened(ryn_formats::Epub::open(old), old)? else {
        return Ok(false);
    };
    let package = book.package_path().to_owned();
    drop(book);
    let path = old;
    let file = ryn_device::files::open_device_file(path).map_err(io_error(path))?;
    let Some(old) = entries(file).map_err(io_error(path))? else {
        return Ok(false);
    };
    // The new book is in memory: its read has no fault of the disk.
    let Some(new) = entries(Cursor::new(new)).map_err(io_error(path))? else {
        return Ok(false);
    };
    Ok(old.len() == new.len()
        && old
            .iter()
            .zip(&new)
            .all(|((old_name, old_bytes), (new_name, new_bytes))| {
                old_name == new_name
                    && (old_bytes == new_bytes || old_name.eq_ignore_ascii_case(&package))
            }))
}

/// True if a regular file is at `target` on the device. A missing entry is no file; an
/// error of the disk of the Kobo is the error, not a missing file (`docs/storage.md`,
/// "Faults of the computer").
fn is_file_at(target: &Path) -> Result<bool, KoboError> {
    match fs::symlink_metadata(target) {
        Ok(meta) => Ok(meta.is_file()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(io_error(target)(error)),
    }
}

/// The state of one "Send to device" over many books.
///
/// - The book files that the send wrote where the Kobo had no file. The Kobo adds them
///   only after it leaves USB mode, so they have no row during the send. They do not stop
///   the update of a book that the Kobo has added ("Safe writes", rule 4): a send of a new
///   book and of an edited book updates the edited book in any order.
/// - The files of the device, found through one read of each folder for the whole send
///   ([`FileFinder`]). The finder learns each file that the send writes, so the lookups
///   after a write find the files as the FAT volume does.
/// - The books of the device, listed once for the send, at the first book that the Kobo
///   has already ([`KoboDevice::list_books`]). The send changes no row key and adds no
///   row. A list for each book would give the same rows, and as files without a row also
///   the files that the send wrote where the Kobo had no file, which the check of the
///   files without a row leaves out. So one list gives the same answers.
///
/// A loop over the books of a send then stays linear in the number of books of the device
/// (`docs/security.md`, "A lookup in a list of the data uses a map or an index").
#[derive(Debug, Default)]
pub struct SentFiles {
    /// The device keys, in the form of [`ryn_device::files::fat_form`].
    new: HashSet<String>,
    finder: FileFinder,
    listed: Option<Listed>,
}

/// The books of the device at the first list of a send ([`SentFiles`]).
#[derive(Debug)]
struct Listed {
    /// The `ContentID`s of the rows of each device key in the form of [`fat_form`]: more
    /// than one for files whose names differ only in their Unicode form.
    rows: HashMap<String, Vec<String>>,
    /// The keys of the book files that have no row.
    without_row: Vec<String>,
}

impl SentFiles {
    fn wrote(&mut self, relative: &str) {
        self.new.insert(fat_form(relative));
    }

    fn holds(&self, key: &str) -> bool {
        self.new.contains(&fat_form(key))
    }

    /// The `ContentID` of the row of the file `target`, which the finder found at the device
    /// key `relative`, from the books of `device` that the send listed once. The keys compare
    /// in their [`fat_form`], as the row and the recorded path can write a letter and its
    /// accent in two ways (NFC and NFD). Without the row, the send would write the new file
    /// without the new size in the row.
    ///
    /// The Kobo keeps two names apart that differ only in their Unicode form. So the row
    /// with the path of `target` wins, then the row with that path in another letter case. A
    /// row in another Unicode form is the row of `target` only if the volume finds the same
    /// file at its path: else it is the row of another book.
    fn row_of(
        &mut self,
        device: &KoboDevice,
        relative: &str,
        target: &Path,
    ) -> Result<Option<String>, KoboError> {
        if self.listed.is_none() {
            let mut rows: HashMap<String, Vec<String>> = HashMap::new();
            let mut without_row = Vec::new();
            for book in device.list_books()? {
                if book.in_database {
                    rows.entry(fat_form(&book.key()))
                        .or_default()
                        .push(book.content_id);
                } else {
                    without_row.push(book.key());
                }
            }
            self.listed = Some(Listed { rows, without_row });
        }
        let Some(rows) = self
            .listed
            .as_ref()
            .and_then(|listed| listed.rows.get(&fat_form(relative)))
        else {
            return Ok(None);
        };
        let (root, relative) = device.storage_of(relative)?;
        // The rows of one key are on one storage: the key of a book on the card has a prefix.
        let rows: Vec<(&String, &str)> = rows
            .iter()
            .filter_map(|id| Some((id, crate::raw_place(id)?.0)))
            .collect();
        let lower = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
        let lower_target = lower(target);
        let own = rows
            .iter()
            .find(|(_, path)| root.join(path) == target)
            .or_else(|| {
                rows.iter()
                    .find(|(_, path)| lower(&root.join(path)) == lower_target)
            });
        if let Some((id, _)) = own {
            return Ok(Some((*id).clone()));
        }
        let stored = self.finder.stored_checked(root, relative)?;
        for (id, path) in rows {
            if stored.is_some() && self.finder.stored_checked(root, path)? == stored {
                return Ok(Some(id.clone()));
            }
        }
        Ok(None)
    }

    /// The book files without a row that this send did not write, in the order of their
    /// keys: while there is one, the Kobo is still adding books.
    fn still_adding(&self) -> Vec<String> {
        let mut keys: Vec<String> = self
            .listed
            .as_ref()
            .map(|listed| {
                listed
                    .without_row
                    .iter()
                    .filter(|key| !self.holds(key))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        keys.sort();
        keys
    }
}

impl KoboDevice {
    /// Sends the book file `bytes` with the details `details` to the device key
    /// `relative`. Returns `false` if a file with the same bytes is already there.
    ///
    /// If the Kobo has not added the book yet (the file has no row), the new file takes the
    /// place of the old file, and the Kobo reads the new details when it adds the book.
    ///
    /// If the Kobo has added the book at `relative` (it has a row), and the new file
    /// differs from it only in its package document, the guarded write puts `details`
    /// and the size of the new file into the row before the new file takes the place of
    /// the old one. The row keeps its place in the database, so `ReadStatus`,
    /// `___PercentRead`, `DateLastRead`, the `Bookmark` rows, and the collections of the
    /// book stay. The chapter rows (`ContentType` 9) stay valid only if the chapters stay:
    /// hence the rule of the package document. If the second guarded write (the size)
    /// fails, the send fails with its error, and the row keeps the size 0 until the next
    /// send of the book.
    /// While the Kobo is still adding other books, the send of such a book fails and the
    /// file stays. The files in `sent`, which the same send wrote, do not count: the Kobo
    /// adds nothing in USB mode, so a send of a new book and of an edited book updates the
    /// edited book in any order of the selection. A file of
    /// another content (the library file changed) is written as before: the Kobo adds it
    /// again as a new book. A file at a path where the Kobo had no file goes into `sent`.
    pub fn send_book(
        &self,
        bytes: &[u8],
        relative: &str,
        details: &PackageDetails,
        backup_root: &Path,
        now: Timestamp,
        sent: &mut SentFiles,
    ) -> Result<bool, KoboError> {
        let target = self.device_file_with(relative, &mut sent.finder)?;
        if !is_file_at(&target)? {
            let wrote = self.write_book_with(bytes, relative, &mut sent.finder)?;
            sent.wrote(relative);
            return Ok(wrote);
        }
        // The file is read as the copy of the device reads it: never through a link. An
        // error of the disk is the error, not a changed file.
        let size = fs::symlink_metadata(&target)
            .map_err(io_error(&target))?
            .len();
        let unchanged = size == bytes.len() as u64
            && ryn_device::files::read_whole_device_file(&target).map_err(io_error(&target))?
                == bytes;
        if unchanged {
            return Ok(false);
        }
        let Some(content_id) = sent.row_of(self, relative, &target)? else {
            return self.write_book_with(bytes, relative, &mut sent.finder);
        };
        if !only_package_differs(&target, bytes)? {
            return self.write_book_with(bytes, relative, &mut sent.finder);
        }
        self.check_layout()?;
        let adding = sent.still_adding();
        if !adding.is_empty() {
            return Err(crate::write::still_adding(&adding, false));
        }
        let _write = ryn_device::facts::begin_write(&self.mount);
        // The temporary name holds the ID of the process: a send that stops leaves a file
        // that the next write to the folder or the next start removes
        // (`ryn_device::files::temp_file_of`, `docs/storage.md`, "Faults of the computer").
        let temp = ryn_device::files::temp_file_of(&target);
        let filled = ryn_device::files::new_temp_file(&temp).and_then(|mut out| {
            use std::io::Write;
            // The new file is whole on the disk before its row changes.
            out.write_all(bytes)
                .and_then(|()| out.sync_all())
                .map_err(ryn_device::io_error(&temp))
        });
        let filled = filled
            .map_err(KoboError::from)
            .and_then(|()| stops::reached(Step::SendFileWritten));
        if let Err(error) = filled {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        // The file and the row cannot change in one step. So the row first takes the
        // details without a size (`___FileSize` 0): the Kobo compares no size then, and
        // keeps the book with the old file or with the new one. After the rename, a second
        // guarded write gives the row the size of the new file. A stop at any step leaves the
        // old file or the new file, each whole, and a row whose size is the size of the file,
        // or no size.
        let write = |file_size: u64| DeviceWrite {
            details: vec![DetailsChange {
                content_id: content_id.clone(),
                details: details.clone(),
                file_size,
            }],
            ..DeviceWrite::default()
        };
        let report = match self.write_after_checks(&write(0), backup_root, now) {
            Ok(report) => report,
            Err(error) => {
                let _ = fs::remove_file(&temp);
                return Err(error);
            }
        };
        let renamed = stops::reached(Step::SendRowWritten)
            .and_then(|()| fs::rename(&temp, &target).map_err(io_error(&target)));
        if let Err(error) = renamed {
            // The old file stays, and the row gets its old details and size back from the
            // backup.
            let _ = fs::remove_file(&temp);
            self.restore(&report.backup)?;
            return Err(error);
        }
        stops::reached(Step::SendRenamed)?;
        // The new name reaches the disk before the row gets the size of the new file.
        ryn_device::files::sync_renamed(&target)?;
        self.write_after_checks(&write(bytes.len() as u64), backup_root, now)?;
        Ok(true)
    }

    /// Copies the book file `source` to the device key `relative`, as
    /// [`KoboDevice::copy_book`] does, in the send of `sent`. A file at a path where the
    /// Kobo had no file goes into `sent`.
    pub fn send_file(
        &self,
        source: &Path,
        relative: &str,
        sent: &mut SentFiles,
    ) -> Result<bool, KoboError> {
        let target = self.device_file_with(relative, &mut sent.finder)?;
        let present = is_file_at(&target)?;
        let wrote = self.copy_book_with(source, relative, &mut sent.finder)?;
        if !present {
            sent.wrote(relative);
        }
        Ok(wrote)
    }
}

#[cfg(test)]
#[path = "send_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "send_read_faults_tests.rs"]
mod read_faults_tests;

#[cfg(all(test, not(target_os = "macos")))]
#[path = "send_twin_paths_tests.rs"]
mod twin_paths_tests;

#[cfg(test)]
#[path = "send_clears_only_new_sizes_tests.rs"]
mod clears_only_new_sizes_tests;
