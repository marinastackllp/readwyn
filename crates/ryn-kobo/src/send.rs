//! The Kobo reads the details from the package document only when it adds a book. If the size of a
//! file differs from `___FileSize` of its row (not for a PDF), it adds the book again, without its
//! reading state, highlights, and collections: the file and the row must change together.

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

#[derive(Debug, Clone, PartialEq)]
pub struct DetailsChange {
    pub content_id: String,
    pub details: PackageDetails,
    pub file_size: u64,
}

/// A detail that the library does not have becomes NULL; without a language, the column `Language`
/// is left out.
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

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NewFile {
    pub on_card: bool,
    pub path: String,
    pub size: u64,
}

/// The write-back of a send on another Mac puts this copy on the Kobo before the new files. The
/// Kobo compares no size of 0, so a stop at any file leaves no row with the size of a file that did
/// not come. A row with another size stays: the content changed, and the Kobo adds that book again.
/// `database` is a copy on the Mac, alone in its folder.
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
    // The database file alone goes to the Kobo, so it must hold each change.
    conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| {
        r.get::<_, i64>(0)
    })?;
    Ok(true)
}

type Entries = Vec<(String, Vec<u8>)>;

/// A fault of the disk is an error, never `None`.
fn entries<R: Read + std::io::Seek>(reader: R) -> std::io::Result<Option<Entries>> {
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

fn is_file_at(target: &Path) -> Result<bool, KoboError> {
    match fs::symlink_metadata(target) {
        Ok(meta) => Ok(meta.is_file()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(io_error(target)(error)),
    }
}

/// The Kobo adds the files of this send only after it leaves USB mode, so they have no row, and
/// they must not stop the update of a book that it has added.
/// One list of the books serves the whole send: the send adds no row and changes no row key.
#[derive(Debug, Default)]
pub struct SentFiles {
    new: HashSet<String>,
    finder: FileFinder,
    listed: Option<Listed>,
}

#[derive(Debug)]
struct Listed {
    rows: HashMap<String, Vec<String>>,
    without_row: Vec<String>,
    stopped: HashSet<String>,
}

impl SentFiles {
    fn wrote(&mut self, relative: &str) {
        self.new.insert(fat_form(relative));
    }

    fn holds(&self, key: &str) -> bool {
        self.new.contains(&fat_form(key))
    }

    /// The Kobo keeps two names apart that differ only in their Unicode form. A row in another form
    /// is the row of `target` only if the volume finds the same file at its path.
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
            self.listed = Some(Listed {
                rows,
                without_row,
                stopped: device.stopped_sends()?,
            });
        }
        let Some(rows) = self
            .listed
            .as_ref()
            .and_then(|listed| listed.rows.get(&fat_form(relative)))
        else {
            return Ok(None);
        };
        let (root, relative) = device.storage_of(relative)?;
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

    fn stopped(&self, content_id: &str) -> bool {
        self.listed
            .as_ref()
            .is_some_and(|listed| listed.stopped.contains(content_id))
    }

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
    /// Gives `false` if the file on the Kobo has the same bytes already.
    /// The row, with the reading state, stays only if the new file differs in its package document
    /// alone: the chapter rows (`ContentType` 9) are valid only for the same chapters. The Kobo
    /// adds a file with other content again as a new book.
    /// If the second guarded write fails, the row keeps the size 0 until the next send of the book.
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
        let size = fs::symlink_metadata(&target)
            .map_err(io_error(&target))?
            .len();
        let unchanged = size == bytes.len() as u64
            && ryn_device::files::read_whole_device_file(&target).map_err(io_error(&target))?
                == bytes;
        let row = sent.row_of(self, relative, &target)?;
        let only_package = !unchanged && row.is_some() && only_package_differs(&target, bytes)?;
        let Some(content_id) = row.filter(|id| only_package || sent.stopped(id)) else {
            if unchanged {
                return Ok(false);
            }
            return self.write_book_with(bytes, relative, &mut sent.finder);
        };
        self.check_layout()?;
        let adding = sent.still_adding();
        if !adding.is_empty() {
            return Err(crate::write::still_adding(&adding, false));
        }
        let write = |file_size: u64| DeviceWrite {
            details: vec![DetailsChange {
                content_id: content_id.clone(),
                details: details.clone(),
                file_size,
            }],
            ..DeviceWrite::default()
        };
        if !only_package {
            // With the size of the file that is there, the Kobo sees that other content came.
            self.write_after_checks(&write(size), backup_root, now)?;
            return self.write_book_with(bytes, relative, &mut sent.finder);
        }
        let _write = ryn_device::facts::begin_write(&self.mount);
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
        // The file and the row cannot change in one step. With `___FileSize` 0, the Kobo compares
        // no size and keeps the book with the old or the new file. After the rename, a second write
        // gives the row the new size.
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

    /// The rows with `___FileSize` 0, the mark of a send that stopped between its two writes.
    fn stopped_sends(&self) -> Result<HashSet<String>, KoboError> {
        let (conn, _) = self.open_checked()?;
        if !Layout::read(&conn)?.has("content", "___FileSize") {
            return Ok(HashSet::new());
        }
        let mut rows = conn.prepare(
            "SELECT ContentID FROM content
             WHERE ContentType = 6 AND ___FileSize = 0 AND octet_length(ContentID) <= ?1",
        )?;
        let mut rows = rows.query([crate::MAX_TEXT_BYTES])?;
        let mut ids = HashSet::new();
        while let Some(row) = rows.next()? {
            ids.extend(crate::schema::exact(row.get_ref(0)?));
        }
        Ok(ids)
    }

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
