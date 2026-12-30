//! Kobo device support.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use ryn_text::text;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};
use ryn_api::fault::Access;
use ryn_api::{AnnotationKind, DeviceKind, Timestamp};
use ryn_device::calibre::{
    CalibreEntry, CalibreIndex, read_calibre_list, read_calibre_list_checked,
};
use ryn_device::files::{
    FileFinder, device_file, read_device_file, sanitize_component, stays_inside,
};
use ryn_device::{
    CARD_PREFIX, CONTENT_PREFIX, DeviceAnnotation, DeviceBook, DeviceError, FileHeading, nfc,
};

pub mod collections;
pub mod color;
mod facts;
pub mod files;
mod headings;
pub mod identity;
pub mod kepub;
pub mod kepubify;
pub mod layout;
pub mod position;
mod scan;
pub mod schema;
pub mod send;
mod stops;
pub mod store_books;
pub mod words;
pub mod write;

use headings::{Headings, Titles};

pub const DEVICE_KIND: &str = "kobo";

pub const TOLINO_DEVICE_KIND: &str = "kobo-tolino";

#[derive(Debug, thiserror::Error)]
pub enum KoboError {
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: io::Error,
        access: Access,
    },
    /// The text of SQLite is not shown: it can hold a statement, a line break, or bytes of the
    /// device.
    #[error("{}", database_text())]
    Database(#[from] rusqlite::Error),
    #[error("{0}")]
    Invalid(String),
    #[error("{0} (after the commit)")]
    AfterCommit(Box<KoboError>),
    #[error("{}", .problem.reason(.maker))]
    UnknownLayout {
        problem: layout::LayoutProblem,
        maker: &'static str,
    },
}

impl KoboError {
    pub fn fault(&self) -> Option<ryn_api::fault::Fault> {
        match self {
            KoboError::Io { source, access, .. } => {
                ryn_api::fault::Fault::of_device_io(source, *access)
            }
            KoboError::AfterCommit(inner) => inner.fault(),
            KoboError::Database(rusqlite::Error::SqliteFailure(error, _)) => {
                use rusqlite::ErrorCode;
                use ryn_api::fault::Fault;
                match error.code {
                    ErrorCode::DiskFull => Some(Fault::DiskFull),
                    ErrorCode::SystemIoFailure | ErrorCode::CannotOpen => Some(Fault::DeviceGone),
                    ErrorCode::ReadOnly | ErrorCode::PermissionDenied => {
                        Some(Fault::DeviceReadOnly)
                    }
                    ErrorCode::OutOfMemory => Some(Fault::LowMemory),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// For the user: [`std::fmt::Display`] of an `Io` gives the path and the words of the system.
    pub fn message(&self) -> String {
        match self {
            KoboError::Io {
                path,
                source,
                access,
            } => ryn_api::fault::device_io_error(path, source, *access).message,
            KoboError::AfterCommit(inner) => inner.message(),
            _ => self.to_string(),
        }
    }

    pub fn is_conflict(&self) -> bool {
        matches!(
            self,
            KoboError::Database(rusqlite::Error::SqliteFailure(error, _))
                if error.code == rusqlite::ErrorCode::ConstraintViolation
        )
    }
}

/// As the device reads it: an integer and NULL are false. `BOOL` columns have numeric affinity, so
/// SQLite stores a written `1` as an integer: write only the texts `true` and `false`.
pub fn device_flag(value: &rusqlite::types::Value) -> bool {
    match value {
        rusqlite::types::Value::Text(text) => {
            let starts_false = text
                .get(..5)
                .is_some_and(|start| start.eq_ignore_ascii_case("false"));
            text != "0" && !starts_false
        }
        _ => false,
    }
}

pub(crate) fn device_flag_of(value: rusqlite::types::ValueRef<'_>) -> bool {
    let text = schema::lossy(value);
    device_flag(&text.map_or(rusqlite::types::Value::Null, rusqlite::types::Value::Text))
}

pub(crate) fn device_flag_sql(column: &str) -> String {
    format!(
        // Not UI text: a part of a statement of SQL.
        "(typeof({column}) = 'text' AND {column} <> '0' AND lower(substr({column}, 1, 5)) <> 'false')"
    )
}

fn database_text() -> &'static str {
    text!("kobo-database-unreadable")
}

impl ryn_device::database::ReadError for KoboError {
    fn refused() -> KoboError {
        KoboError::Invalid(database_text().to_owned())
    }
}

impl From<DeviceError> for KoboError {
    fn from(error: DeviceError) -> KoboError {
        match error {
            DeviceError::Io {
                path,
                source,
                access,
            } => KoboError::Io {
                path,
                source,
                access,
            },
            DeviceError::Invalid(reason) => KoboError::Invalid(reason),
        }
    }
}

pub fn read_error(path: &Path) -> impl FnOnce(io::Error) -> KoboError + '_ {
    move |source| ryn_device::read_error(path)(source).into()
}

pub fn write_error(path: &Path) -> impl FnOnce(io::Error) -> KoboError + '_ {
    move |source| ryn_device::write_error(path)(source).into()
}

fn opened<T>(
    opened: Result<T, ryn_formats::FormatError>,
    file: &Path,
) -> Result<Option<T>, KoboError> {
    match opened {
        Ok(book) => Ok(Some(book)),
        Err(ryn_formats::FormatError::Io(e)) => Err(read_error(file)(e)),
        Err(_) => Ok(None),
    }
}

/// For a file of the Mac: its fault is one of the computer, not of the e-reader.
fn source_error(path: &Path) -> impl FnOnce(io::Error) -> KoboError + '_ {
    move |error| KoboError::Invalid(ryn_api::fault::io_error(path, &error).message)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KoboDevice {
    pub mount: PathBuf,
    pub name: String,
    pub card: Option<PathBuf>,
}

/// A view or a table of a prepared database can make a read run without end. A real read takes well
/// under a second, also over USB.
pub const READ_TIME_LIMIT: std::time::Duration = std::time::Duration::from_secs(20);

/// The longest text value that the app reads. A real highlight is some sentences; a crafted value
/// of hundreds of MB costs no memory.
pub const MAX_TEXT_BYTES: i64 = 1 << 20;

pub struct DeviceConnection {
    // Declared first, so that it drops first: the deadline ends before the connection closes.
    _deadline: write::Deadline,
    conn: ryn_device::database::ReadConnection,
}

impl std::ops::Deref for DeviceConnection {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        &self.conn
    }
}

impl std::fmt::Debug for DeviceConnection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeviceConnection")
            .field("conn", &self.conn)
            .finish_non_exhaustive()
    }
}

/// The file also holds the serial number, which this code never reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceVersion {
    pub product_id: Option<u32>,
    pub firmware: Option<String>,
}

/// 692 is a Tolino without a product name yet. 695 is taken as the Tolino of the Kobo 395: no
/// device confirmed it.
// Not UI text: the names of the models of Kobo: names of products.
const MODELS: [(u32, &str); 34] = [
    (310, "Kobo Touch A/B"),
    (320, "Kobo Touch C"),
    (330, "Kobo Glo"),
    (340, "Kobo Mini"),
    (350, "Kobo Aura HD"),
    (360, "Kobo Aura"),
    (370, "Kobo Aura H2O"),
    (371, "Kobo Glo HD"),
    (372, "Kobo Touch 2.0"),
    (373, "Kobo Aura ONE"),
    (374, "Kobo Aura H2O Edition 2"),
    (375, "Kobo Aura Edition 2"),
    (376, "Kobo Clara HD"),
    (377, "Kobo Forma"),
    (378, "Kobo Aura H2O Edition 2"),
    (379, "Kobo Aura Edition 2"),
    (380, "Kobo Forma"),
    (381, "Kobo Aura ONE Limited Edition"),
    (382, "Kobo Nia"),
    (383, "Kobo Sage"),
    (384, "Kobo Libra H2O"),
    (386, "Kobo Clara 2E"),
    (387, "Kobo Elipsa"),
    (388, "Kobo Libra 2"),
    (389, "Kobo Elipsa 2E"),
    (390, "Kobo Libra Colour"),
    (391, "Kobo Clara BW"),
    (393, "Kobo Clara Colour"),
    (395, "Kobo Clara BW"),
    (690, "Tolino Vision Color"),
    (691, "Tolino Shine 5"),
    (692, "Tolino"),
    (693, "Tolino Shine Color"),
    (695, "Tolino Shine 5"),
];

pub fn model_name(product_id: u32) -> Option<&'static str> {
    MODELS
        .iter()
        .find(|(id, _)| *id == product_id)
        .map(|(_, name)| *name)
}

pub fn is_tolino(product_id: u32) -> bool {
    matches!(product_id, 690..=693 | 695)
}

/// A Tolino of firmware 5.x has the hardware of the Kobo of its ID minus 300. 395 is the second
/// hardware revision of the Clara BW (391).
pub fn drawing_product(product_id: u32) -> u32 {
    let kobo = if is_tolino(product_id) {
        product_id - 300
    } else {
        product_id
    };
    match kobo {
        377 => 380,
        395 => 391,
        _ => kobo,
    }
}

pub fn product_id(model: &str) -> Option<u32> {
    MODELS
        .iter()
        .find(|(_, name)| *name == model)
        .map(|(id, _)| *id)
}

/// The largest `.kobo/version` and `driveinfo.calibre` that the app reads. The real files are under
/// 1 KB.
pub const MAX_SMALL_DEVICE_FILE: u64 = 64 << 10;

/// `<serial>,<kernel>,<firmware>,<...>,<...>,<product GUID>`, seen on firmware 4.38.23852. The
/// product ID is the last part of the GUID, for example `...-000000000390`.
fn read_version(mount: &Path) -> Option<DeviceVersion> {
    read_version_checked(mount).ok().flatten()
}

fn read_version_checked(mount: &Path) -> Result<Option<DeviceVersion>, KoboError> {
    let file = mount.join(files::VERSION);
    let Some(bytes) = ryn_device::files::read_device_file_checked(&file, MAX_SMALL_DEVICE_FILE)
        .map_err(read_error(&file))?
    else {
        return Ok(None);
    };
    Ok(version_of(bytes))
}

fn version_of(bytes: Vec<u8>) -> Option<DeviceVersion> {
    let text = String::from_utf8(bytes).ok()?;
    let fields: Vec<&str> = text.trim().split(',').map(str::trim).collect();
    let product_id = (fields.len() >= 6)
        .then(|| fields[fields.len() - 1].rsplit('-').next()?.parse().ok())
        .flatten();
    let firmware = fields
        .get(2)
        .filter(|f| fields.len() >= 6 && f.split('.').all(|p| p.parse::<u32>().is_ok()))
        .map(|f| (*f).to_owned());
    Some(DeviceVersion {
        product_id,
        firmware,
    })
}

fn location_code(root: &Path) -> Option<String> {
    let text = read_device_file(
        &root.join(ryn_device::calibre::DRIVE_INFO_FILE),
        MAX_SMALL_DEVICE_FILE,
    )?;
    let json: serde_json::Value = serde_json::from_slice(&text).ok()?;
    json.get("location_code")?.as_str().map(str::to_owned)
}

pub fn detect(mount_root: &Path) -> Vec<KoboDevice> {
    detect_in(&[mount_root.to_owned()])
}

pub fn detect_in(mount_roots: &[PathBuf]) -> Vec<KoboDevice> {
    let volumes = ryn_device::drives::mounts(mount_roots);
    let mounts: Vec<PathBuf> = volumes.iter().map(|v| v.path.clone()).collect();
    let mut devices: Vec<KoboDevice> = volumes
        .iter()
        .filter(|v| v.path.join(files::DATABASE).is_file())
        .map(|volume| KoboDevice {
            name: volume
                .label
                .clone()
                // Not UI text: the name of a device: the name of a product.
                .unwrap_or_else(|| "Kobo".to_owned()),
            mount: volume.path.clone(),
            card: None,
        })
        .collect();
    devices.sort_by(|a, b| a.mount.cmp(&b.mount));
    // The card mounts as its own volume, and only calibre marks it, with the location code `A`.
    // With two devices or two cards, nothing says which belong together.
    let cards: Vec<&PathBuf> = mounts
        .iter()
        .filter(|p| !p.join(files::FOLDER).exists() && location_code(p).as_deref() == Some("A"))
        .collect();
    if let ([device], [card]) = (devices.as_mut_slice(), cards.as_slice()) {
        device.card = Some((*card).clone());
    }
    devices
}

/// Kobo dates are UTC, also without a zone. One device can have both forms in `DateLastRead`, and
/// old `WordList` rows have the form `2017-12-01 08:05:09`.
pub fn parse_kobo_date(text: &str) -> Option<Timestamp> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let mut normalized = text.replacen(' ', "T", 1);
    if normalized.len() == 10 {
        normalized.push_str("T00:00:00");
    }
    let time = normalized.get(10..).unwrap_or("");
    let has_zone = normalized.ends_with('Z') || time.contains('+') || time.contains('-');
    if !has_zone {
        normalized.push('Z');
    }
    Timestamp::parse_rfc3339(&normalized)
}

impl KoboDevice {
    fn database(&self) -> PathBuf {
        self.mount.join(files::DATABASE)
    }

    /// SQLite follows a symbolic link and writes and removes the `-wal` and `-shm` files, so a link
    /// on a prepared volume could change a file of the Mac. The FAT volume of a real Kobo has no
    /// links.
    pub fn checked_database(&self) -> Result<PathBuf, KoboError> {
        let folder = self.mount.join(files::FOLDER);
        let meta = fs::symlink_metadata(&folder).map_err(read_error(&folder))?;
        if !meta.is_dir() {
            return Err(KoboError::Invalid(text!(
                "kobo-not-a-folder-open",
                path = folder.display().to_string()
            )));
        }
        let database = self.database();
        for (i, suffix) in ["", "-wal", "-shm", "-journal"].into_iter().enumerate() {
            let mut name = database.clone().into_os_string();
            name.push(suffix);
            let path = PathBuf::from(name);
            match fs::symlink_metadata(&path) {
                // SQLite writes into the `-shm` file at the first read: with a hard link, that
                // changes the file under its other name.
                Ok(meta) if meta.is_file() && ryn_device::files::has_other_names(&meta) => {
                    return Err(KoboError::Invalid(text!(
                        "kobo-linked-file-open",
                        path = path.display().to_string()
                    )));
                }
                Ok(meta) if meta.is_file() => {}
                Err(e) if i > 0 && e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(read_error(&path)(e)),
                Ok(_) => {
                    return Err(KoboError::Invalid(text!(
                        "kobo-not-a-file-open",
                        path = path.display().to_string()
                    )));
                }
            }
        }
        Ok(database)
    }

    pub fn open_for_reading(&self) -> Result<DeviceConnection, KoboError> {
        let database = self.checked_database()?;
        let conn =
            ryn_device::database::open_for_reading(&database, OpenFlags::empty(), |from, to| {
                write::copy_durably(from, to)
            })?;
        Ok(DeviceConnection {
            _deadline: write::Deadline::start(&conn, READ_TIME_LIMIT),
            conn,
        })
    }

    pub(crate) fn open_checked(&self) -> Result<(DeviceConnection, schema::Schema), KoboError> {
        let conn = self.open_for_reading()?;
        let schema = schema::Schema::read(&conn)?;
        schema.require_content()?;
        Ok((conn, schema))
    }

    pub fn left_out(&self) -> Result<schema::LeftOut, KoboError> {
        Ok(self.open_checked()?.1.left_out())
    }

    pub fn layout(&self) -> Result<layout::Layout, KoboError> {
        let conn = self.open_for_reading()?;
        Ok(layout::Layout::read(&conn)?)
    }

    pub fn check_layout(&self) -> Result<layout::Layout, KoboError> {
        let layout = self.layout()?;
        layout.check().map_err(|problem| KoboError::UnknownLayout {
            problem,
            maker: self.maker(),
        })?;
        Ok(layout)
    }

    pub fn read_books(&self) -> Result<Vec<DeviceBook>, KoboError> {
        let (conn, schema) = self.open_checked()?;
        let layout = layout::Layout::read(&conn)?;
        let column = |name: &'static str| {
            if layout.has("content", name) {
                // Not UI text: a part of a statement of SQL.
                bounded(&format!("c.{name}"))
            } else {
                // Not UI text: a part of a statement of SQL.
                "NULL".to_owned()
            }
        };
        let (rating, join) = if schema.ratings.readable {
            (
                format!("{}, {}", bounded("r.Rating"), bounded("r.DateModified")),
                // Not UI text: a part of a statement of SQL.
                "LEFT JOIN ratings r ON r.ContentID = c.ContentID",
            )
        } else {
            // Not UI text: a part of a statement of SQL.
            ("NULL, NULL".to_owned(), "")
        };
        let mut stmt = conn.prepare(&format!(
            "SELECT c.ContentID, {}, {}, {}, {}, {}, {}, {}, {rating}
             FROM content c {join}
             WHERE c.ContentType = 6 AND c.BookID IS NULL
               AND octet_length(c.ContentID) <= ?1
               AND (c.ContentID LIKE 'file:///mnt/onboard/%' OR c.ContentID LIKE 'file:///mnt/sd/%')
             ORDER BY c.ContentID",
            bounded("c.Title"),
            bounded("c.Attribution"),
            column("ReadStatus"),
            column("___PercentRead"),
            bounded("c.DateLastRead"),
            column("TimeSpentReading"),
            column("RestOfBookEstimate"),
        ))?;
        let mut rows = stmt.query([MAX_TEXT_BYTES])?;
        let mut found = Vec::new();
        while let Some(r) = rows.next()? {
            let Some(content_id) = schema::exact(r.get_ref(0)?) else {
                continue;
            };
            found.push(BookRow {
                content_id,
                title: schema::lossy(r.get_ref(1)?),
                attribution: schema::lossy(r.get_ref(2)?),
                status: schema::integer(r.get_ref(3)?),
                percent: schema::real(r.get_ref(4)?),
                last_read: schema::lossy(r.get_ref(5)?),
                spent: schema::integer(r.get_ref(6)?),
                rest: schema::integer(r.get_ref(7)?),
                rating: schema::integer(r.get_ref(8)?),
                rated_at: schema::lossy(r.get_ref(9)?),
            });
        }
        let twins = twin_paths(found.iter().map(|row| row.content_id.as_str()));
        let mut books = Vec::new();
        for row in found {
            // `LIKE` ignores case, so a row can match the query without either prefix.
            let Some((path, on_card)) = book_place(&row.content_id, &twins) else {
                continue;
            };
            if !stays_inside(&path) {
                continue;
            }
            let BookRow {
                content_id,
                title,
                attribution,
                status,
                percent,
                last_read,
                spent,
                rest,
                rating,
                rated_at,
            } = row;
            let read_status = status.unwrap_or(0);
            let percent_read = match read_status {
                2 => Some(100.0),
                1 => percent.map(|p| p.clamp(0.0, 100.0) as f32),
                _ => None,
            };
            books.push(DeviceBook {
                content_id,
                title: title.unwrap_or_else(|| path.clone()),
                path,
                on_card,
                attribution: attribution.filter(|a| !a.is_empty()),
                read_status,
                percent_read,
                last_read: last_read.as_deref().and_then(parse_kobo_date),
                time_spent_seconds: spent.filter(|s| *s > 0).map(|s| s as u64),
                rest_estimate_seconds: rest.filter(|s| *s > 0).map(|s| s as u64),
                rating: rating
                    .filter(|r| (1..=5).contains(r))
                    .map(|r| ((r * 2) as u8, rated_at.as_deref().and_then(parse_kobo_date))),
                in_database: true,
            });
        }
        Ok(books)
    }

    /// The row of a text, HTML, RTF, or FB2 file can belong to its converted file: such a file has
    /// a row if a row has its path without the extension.
    pub fn list_books(&self) -> Result<Vec<DeviceBook>, KoboError> {
        self.books(false)
    }

    /// A write is safe only if each book file has a row, and a folder that does not read can hold a
    /// file without one.
    pub fn list_books_checked(&self) -> Result<Vec<DeviceBook>, KoboError> {
        self.books(true)
    }

    fn books(&self, checked: bool) -> Result<Vec<DeviceBook>, KoboError> {
        let mut books = self.read_books()?;
        let known: std::collections::HashSet<(bool, String)> =
            books.iter().map(|b| (b.on_card, b.path.clone())).collect();
        let stems: std::collections::HashSet<(bool, String)> = books
            .iter()
            .map(|b| {
                let lower = b.path.to_lowercase();
                let stem = lower.rsplit_once('.').map_or(lower.as_str(), |(s, _)| s);
                (b.on_card, stem.to_owned())
            })
            .collect();
        let entries = self.calibre_books();
        let calibre = CalibreIndex::new(&entries);
        let mut roots = vec![(self.mount.clone(), false)];
        if let Some(card) = &self.card {
            roots.push((card.clone(), true));
        }
        for (root, on_card) in roots {
            let files = if checked {
                scan::book_files_checked(&root, on_card)?
            } else {
                scan::book_files(&root, on_card)
            };
            for path in files {
                if known.contains(&(on_card, path.clone())) {
                    continue;
                }
                if scan::converted_stem(&path).is_some_and(|stem| stems.contains(&(on_card, stem)))
                {
                    continue;
                }
                let title = calibre
                    .get(on_card, &path)
                    .map(|e| e.title.as_str())
                    .filter(|t| !t.is_empty())
                    .map_or_else(|| file_stem(&path), str::to_owned);
                books.push(DeviceBook {
                    path,
                    on_card,
                    title,
                    attribution: None,
                    read_status: 0,
                    percent_read: None,
                    last_read: None,
                    time_spent_seconds: None,
                    rest_estimate_seconds: None,
                    rating: None,
                    in_database: false,
                    content_id: String::new(),
                });
            }
        }
        Ok(books)
    }

    pub fn calibre_books(&self) -> Vec<CalibreEntry> {
        let mut entries = read_calibre_list(&self.mount, false);
        if let Some(card) = &self.card {
            entries.extend(read_calibre_list(card, true));
        }
        entries
    }

    /// A sync that matched the books without the list would plan other changes, so a fault of the
    /// disk is an error.
    pub fn calibre_books_checked(&self) -> Result<Vec<CalibreEntry>, KoboError> {
        let mut entries = read_calibre_list_checked(&self.mount, false)?;
        if let Some(card) = &self.card {
            entries.extend(read_calibre_list_checked(card, true)?);
        }
        Ok(entries)
    }

    pub fn contains(&self, relative: &str) -> bool {
        device_file(&self.mount, relative).is_ok_and(|file| file.is_file())
    }

    /// `false`: the same content is there already, and nothing is written.
    pub fn write_book(&self, bytes: &[u8], relative: &str) -> Result<bool, KoboError> {
        self.write_book_with(bytes, relative, &mut FileFinder::new())
    }

    pub(crate) fn write_book_with(
        &self,
        bytes: &[u8],
        relative: &str,
        finder: &mut FileFinder,
    ) -> Result<bool, KoboError> {
        let target = self.device_file_with(relative, finder)?;
        let unchanged = fs::symlink_metadata(&target)
            .is_ok_and(|meta| meta.is_file() && meta.len() == bytes.len() as u64)
            && ryn_device::files::read_device_file(&target, bytes.len() as u64).as_deref()
                == Some(bytes);
        if unchanged {
            return Ok(false);
        }
        let _write = ryn_device::facts::begin_write(&self.mount);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(write_error(parent))?;
        }
        let temp = ryn_device::files::temp_file_of(&target);
        ryn_device::files::write_through(&temp, &target, |out| {
            use std::io::Write;
            out.write_all(bytes)
        })?;
        self.learn(relative, &target, finder);
        Ok(true)
    }

    pub fn copy_book(&self, source: &Path, relative: &str) -> Result<bool, KoboError> {
        self.copy_book_with(source, relative, &mut FileFinder::new())
    }

    pub(crate) fn copy_book_with(
        &self,
        source: &Path,
        relative: &str,
        finder: &mut FileFinder,
    ) -> Result<bool, KoboError> {
        let target = self.device_file_with(relative, finder)?;
        let mut input = write::Watched::new(fs::File::open(source).map_err(source_error(source))?);
        let there = fs::symlink_metadata(&target).is_ok_and(|m| m.is_file());
        if there && same_content(source, &target)? {
            return Ok(false);
        }
        let _write = ryn_device::facts::begin_write(&self.mount);
        let parent = target.parent().expect("a device path is below the mount");
        fs::create_dir_all(parent).map_err(write_error(parent))?;
        let temp = ryn_device::files::temp_file_of(&target);
        let written = ryn_device::files::write_through(&temp, &target, |out| {
            io::copy(&mut input, out).map(|_| ())
        });
        match written {
            Err(DeviceError::Io { source: error, .. }) if input.failed => {
                return Err(source_error(source)(error));
            }
            written => written?,
        }
        self.learn(relative, &target, finder);
        Ok(true)
    }
}

// Not UI text: the extensions of book files.
const BOOK_EXTENSIONS: [&str; 11] = [
    "epub", "kepub", "pdf", "mobi", "cbz", "cbr", "txt", "rtf", "fb2", "html", "htm",
];

pub fn is_book_file(relative: &str) -> bool {
    scan::takes(relative)
}

pub fn book_files(root: &Path) -> Vec<String> {
    scan::book_files(root, false)
}

fn file_stem(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    let mut stem = name;
    while let Some((head, ext)) = stem.rsplit_once('.') {
        if BOOK_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()) && !head.is_empty() {
            stem = head;
        } else {
            break;
        }
    }
    stem.to_owned()
}

pub fn same_content(on_computer: &Path, on_device: &Path) -> Result<bool, KoboError> {
    use std::io::Read;
    let computer = fs::metadata(on_computer).map_err(source_error(on_computer))?;
    let mut device = match ryn_device::files::open_device_file(on_device) {
        Ok(file) => file,
        Err(_) if fs::symlink_metadata(on_device).is_ok_and(|m| !m.is_file()) => return Ok(false),
        Err(e) if e.kind() == io::ErrorKind::InvalidInput => return Ok(false),
        Err(e) => return Err(read_error(on_device)(e)),
    };
    if computer.len() != device.metadata().map_err(read_error(on_device))?.len() {
        return Ok(false);
    }
    let mut bytes = Vec::new();
    device
        .read_to_end(&mut bytes)
        .map_err(read_error(on_device))?;
    Ok(fs::read(on_computer).map_err(source_error(on_computer))? == bytes)
}

/// From a container path such as `span#kobo\.282\.1`.
fn kobo_span(path: Option<&str>, offset: Option<i64>) -> Option<(String, u32)> {
    let (_, id) = path?.split_once('#')?;
    let id = id.replace("\\.", ".");
    let offset = u32::try_from(offset?).ok()?;
    id.starts_with("kobo.").then_some((id, offset))
}

// Not UI text: the names of the columns of the device database.
const BOOKMARK_CHECKED: &str = concat!(
    "BookmarkID VolumeID ContentID Text Annotation ChapterProgress DateCreated DateModified ",
    "Hidden StartContainerPath StartOffset EndContainerPath EndOffset StartContainerChildIndex"
);

struct BookRow {
    content_id: String,
    title: Option<String>,
    attribution: Option<String>,
    status: Option<i64>,
    percent: Option<f64>,
    last_read: Option<String>,
    spent: Option<i64>,
    rest: Option<i64>,
    rating: Option<i64>,
    rated_at: Option<String>,
}

/// `?1` of the statement must be [`MAX_TEXT_BYTES`]. SQLite gets the length without loading the
/// value.
fn bounded(column: &str) -> String {
    // Not UI text: a part of a statement of SQL.
    format!("CASE WHEN octet_length({column}) <= ?1 THEN {column} END")
}

/// The `Text` of a stylus markup row of firmware 4.28.17623 to 4.28.18220.
const MARKUP_TEXT: &str = "###MARKUP###";

/// The rule of the device and its order, for a row without a `Type` (database versions before 164,
/// or NULL).
fn kind_without_type(
    text: Option<&str>,
    has_note: bool,
    start: (Option<&str>, Option<i64>),
    end: (Option<&str>, Option<i64>),
) -> Option<&'static str> {
    if start == end {
        // Not UI text: a kind of a row of the device database.
        Some("dogear")
    } else if text.is_some_and(|t| t != MARKUP_TEXT) && !has_note {
        // Not UI text: a kind of a row of the device database.
        Some("highlight")
    } else if has_note {
        // Not UI text: a kind of a row of the device database.
        Some("note")
    } else if text == Some(MARKUP_TEXT) {
        // Not UI text: a kind of a row of the device database.
        Some("markup")
    } else {
        None
    }
}

pub(crate) fn raw_place(id: &str) -> Option<(&str, bool)> {
    if let Some(path) = id.strip_prefix(CONTENT_PREFIX) {
        Some((path, false))
    } else {
        id.strip_prefix(CARD_PREFIX).map(|path| (path, true))
    }
}

/// The file system of a Kobo keeps two names apart that differ only in their Unicode form, so they
/// are two books.
fn twin_paths<'a>(ids: impl Iterator<Item = &'a str>) -> HashSet<(bool, String)> {
    let mut first: HashMap<(bool, String), &str> = HashMap::new();
    let mut twins = HashSet::new();
    for id in ids {
        let Some((raw, on_card)) = raw_place(id) else {
            continue;
        };
        let key = (on_card, nfc(raw));
        match first.get(&key) {
            Some(seen) if *seen != raw => {
                twins.insert(key);
            }
            Some(_) => {}
            None => {
                first.insert(key, raw);
            }
        }
    }
    twins
}

fn book_place(id: &str, twins: &HashSet<(bool, String)>) -> Option<(String, bool)> {
    let (raw, on_card) = raw_place(id)?;
    let key = (on_card, nfc(raw));
    if key.1 != raw && twins.contains(&key) {
        Some((raw.to_owned(), on_card))
    } else {
        Some((key.1, on_card))
    }
}

impl KoboDevice {
    pub fn read_annotations(&self) -> Result<Vec<DeviceAnnotation>, KoboError> {
        let (conn, schema) = self.open_checked()?;
        if !schema.bookmark.readable {
            return Ok(Vec::new());
        }
        let columns: Vec<String> = conn
            .prepare("SELECT name FROM pragma_table_info('Bookmark')")?
            .query_map([], |r| Ok(schema::lossy(r.get_ref(0)?)))?
            .filter_map(Result::transpose)
            .collect::<Result<_, _>>()?;
        // Not UI text: a part of a statement of SQL.
        let type_column = if columns.iter().any(|c| c == "Type") {
            // Not UI text: a part of a statement of SQL.
            "Type"
        } else {
            "NULL"
        };
        // No `Color` column before database version 175: the highlights give no colour, and the
        // library keeps its own.
        // Not UI text: a part of a statement of SQL.
        let has_color = columns.iter().any(|c| c == "Color");
        let color_column = if has_color {
            // Not UI text: a part of a statement of SQL.
            "CAST(Color AS INTEGER)"
        } else {
            "NULL"
        };
        let mut checked = BOOKMARK_CHECKED.to_owned();
        // Not UI text: the names of the columns of the device database.
        for (column, name) in [(type_column, " Type"), (color_column, " Color")] {
            if column != "NULL" {
                checked.push_str(name);
            }
        }
        let short: Vec<String> = checked
            .split_whitespace()
            .map(|column| format!("IFNULL(octet_length({column}), 0) <= ?1"))
            .collect();
        let short = short.join(" AND ");

        let twins = {
            let mut stmt = conn.prepare(
                "SELECT ContentID FROM content
                 WHERE ContentType = 6 AND BookID IS NULL AND octet_length(ContentID) <= ?1",
            )?;
            let ids: Vec<String> = stmt
                .query_map([MAX_TEXT_BYTES], |r| Ok(schema::exact(r.get_ref(0)?)))?
                .filter_map(Result::transpose)
                .collect::<Result<_, _>>()?;
            twin_paths(ids.iter().map(String::as_str))
        };

        let mut chapter_index: HashMap<String, i64> = HashMap::new();
        let mut heading_rows = Vec::new();
        {
            let mut stmt = conn.prepare(&format!(
                "SELECT ContentID, CAST(ContentType AS INTEGER), BookID,
                        CAST(VolumeIndex AS INTEGER), {}
                 FROM content
                 WHERE octet_length(ContentType) <= ?1 AND octet_length(VolumeIndex) <= ?1
                   AND octet_length(ContentID) <= ?1 AND octet_length(BookID) <= ?1
                   AND ContentType IN (9, 899) AND BookID IS NOT NULL
                   AND VolumeIndex IS NOT NULL",
                // Not UI text: a column of the device database.
                bounded("Title")
            ))?;
            let mut rows = stmt.query([MAX_TEXT_BYTES])?;
            while let Some(r) = rows.next()? {
                let content_id = schema::lossy(r.get_ref(0)?).unwrap_or_default();
                let kind = schema::integer(r.get_ref(1)?);
                let Some(volume) = schema::lossy(r.get_ref(2)?) else {
                    continue;
                };
                let Some(index) = schema::integer(r.get_ref(3)?) else {
                    continue;
                };
                let title = schema::lossy(r.get_ref(4)?);
                if kind == Some(9) {
                    chapter_index.insert(nfc(&content_id), index);
                } else if let Some(title) = title.filter(|t| !t.trim().is_empty())
                    && let Some(book) = book_place(&volume, &twins)
                    && let Some((file, anchor)) = headings::target(&volume, &content_id)
                {
                    let anchor = anchor.map(str::to_owned);
                    heading_rows.push((book, nfc(file), index, title, anchor));
                }
            }
        }
        let mut headings: HashMap<(String, bool), Headings> = HashMap::new();
        for (book, file, contents_index, title, anchor) in heading_rows {
            if let Some(&chapter) = chapter_index.get(&file) {
                let of_book = headings.entry(book).or_default();
                of_book.add(chapter, contents_index, FileHeading { anchor, title });
            }
        }
        let headings: HashMap<(String, bool), Titles> = headings
            .into_iter()
            .map(|(book, of_book)| (book, of_book.titles()))
            .collect();

        let mut stmt = conn.prepare(&format!(
            "SELECT BookmarkID, VolumeID, ContentID, Text, Annotation, ChapterProgress,
                    DateCreated, DateModified, Hidden, StartContainerPath, StartOffset,
                    EndContainerPath, EndOffset, StartContainerChildIndex, {type_column},
                    {color_column}
             FROM Bookmark
             WHERE {short}
               AND (VolumeID LIKE 'file:///mnt/onboard/%' OR VolumeID LIKE 'file:///mnt/sd/%')"
        ))?;
        let mut rows = stmt.query([MAX_TEXT_BYTES])?;
        let mut found = Vec::new();
        while let Some(r) = rows.next()? {
            let Some(id) = schema::exact(r.get_ref(0)?) else {
                continue;
            };
            let Some(volume) = schema::exact(r.get_ref(1)?) else {
                continue;
            };
            let content_id = schema::lossy(r.get_ref(2)?).unwrap_or_default();
            let text = schema::lossy(r.get_ref(3)?);
            let note = schema::lossy(r.get_ref(4)?);
            let progress = schema::real(r.get_ref(5)?);
            let created = schema::lossy(r.get_ref(6)?);
            let modified = schema::lossy(r.get_ref(7)?);
            let hidden = device_flag_of(r.get_ref(8)?);
            let start_path = schema::lossy(r.get_ref(9)?);
            let start_offset = schema::integer(r.get_ref(10)?);
            let end_path = schema::lossy(r.get_ref(11)?);
            let end_offset = schema::integer(r.get_ref(12)?);
            let kind = schema::lossy(r.get_ref(14)?);
            let color = schema::integer(r.get_ref(15)?);
            // A hidden row reads as deleted: the plan then adds the library highlight again.
            if hidden {
                continue;
            }
            let text = text.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty());
            let note = note.filter(|n| !n.trim().is_empty());
            let kind = match kind.as_deref() {
                Some(kind) => Some(kind),
                None => kind_without_type(
                    text.as_deref(),
                    note.is_some(),
                    (start_path.as_deref(), start_offset),
                    (end_path.as_deref(), end_offset),
                ),
            };
            if !matches!(kind, Some("highlight" | "note")) {
                continue;
            }
            let Some(text) = text.filter(|t| t != MARKUP_TEXT) else {
                continue;
            };
            let Some((book_path, on_card)) = book_place(&volume, &twins) else {
                continue;
            };
            let chapter = nfc(kepub::without_anchor(&volume, &content_id));
            let index = chapter_index.get(&chapter).copied();
            let (chapter_title, headings) = index
                .and_then(|index| {
                    let of_book = headings.get(&(book_path.clone(), on_card))?;
                    Some(of_book.of_file(index))
                })
                .unwrap_or_default();
            let mut chapter_entry =
                kepub::chapter_entry(volume.trim_start_matches("file://"), &content_id);
            let start = kobo_span(start_path.as_deref(), start_offset);
            let end = kobo_span(end_path.as_deref(), end_offset);
            let points = match (
                start_path
                    .as_deref()
                    .and_then(ryn_formats::split_container_path),
                end_path
                    .as_deref()
                    .and_then(ryn_formats::split_container_path),
            ) {
                (Some((file, start)), Some((_, end))) => {
                    chapter_entry = Some(file.to_owned());
                    Some((start.to_owned(), end.to_owned()))
                }
                _ => None,
            };
            found.push(DeviceAnnotation {
                chapter_entry,
                start,
                end,
                points,
                headings,
                color: has_color.then(|| color::from_kobo(color)),
                id,
                book_path,
                on_card,
                kind: if note.is_some() {
                    AnnotationKind::Note
                } else {
                    AnnotationKind::Highlight
                },
                text,
                note,
                chapter_title,
                chapter_index: index.map(|i| u32::try_from(i.max(0)).unwrap_or(u32::MAX)),
                chapter_progress: progress.unwrap_or(0.0).clamp(0.0, 1.0) as f32,
                position: format!(
                    "{}:{}|{}:{}",
                    start_path.unwrap_or_default(),
                    start_offset.unwrap_or(0),
                    end_path.unwrap_or_default(),
                    end_offset.unwrap_or(0)
                ),
                created: created.as_deref().and_then(parse_kobo_date),
                modified: modified.as_deref().and_then(parse_kobo_date),
            });
        }
        Ok(found)
    }
}

impl KoboDevice {
    pub fn book_file(&self, book: &DeviceBook) -> Option<PathBuf> {
        self.find_book_file(book, &mut FileFinder::new())
    }

    pub fn find_book_file(&self, book: &DeviceBook, finder: &mut FileFinder) -> Option<PathBuf> {
        self.find_book_file_checked(book.on_card, &book.path, finder)
            .ok()
            .flatten()
    }

    fn find_book_file_checked(
        &self,
        on_card: bool,
        path: &str,
        finder: &mut FileFinder,
    ) -> Result<Option<PathBuf>, KoboError> {
        let root = if on_card {
            self.card.as_deref()
        } else {
            Some(self.mount.as_path())
        };
        match root {
            Some(root) => Ok(finder.find_checked(root, path)?),
            None => Ok(None),
        }
    }

    pub fn book_version(&self, book: &DeviceBook) -> Option<String> {
        self.book_version_with(book, &mut FileFinder::new())
    }

    pub fn book_version_with(&self, book: &DeviceBook, finder: &mut FileFinder) -> Option<String> {
        ryn_formats::epub_version(&self.find_book_file(book, finder)?)
    }

    pub fn book_version_checked(&self, book: &DeviceBook) -> Result<Option<String>, KoboError> {
        self.book_version_checked_with(book, &mut FileFinder::new())
    }

    pub fn book_version_checked_with(
        &self,
        book: &DeviceBook,
        finder: &mut FileFinder,
    ) -> Result<Option<String>, KoboError> {
        let Some(file) = self.find_book_file_checked(book.on_card, &book.path, finder)? else {
            return Ok(None);
        };
        match ryn_formats::epub_version_checked(&file) {
            Ok(version) => Ok(version),
            Err(ryn_formats::FormatError::Io(error)) => Err(read_error(&file)(error)),
            Err(_) => Ok(None),
        }
    }
}

impl KoboDevice {
    pub fn version(&self) -> Option<DeviceVersion> {
        read_version(&self.mount)
    }

    pub fn maker(&self) -> &'static str {
        let product = self.version().and_then(|version| version.product_id);
        DeviceKind::Kobo.maker_of(product.and_then(model_name))
    }

    pub fn device_kind(&self) -> &'static str {
        if self.maker() == DeviceKind::Kobo.maker() {
            DEVICE_KIND
        } else {
            TOLINO_DEVICE_KIND
        }
    }

    pub fn version_checked(&self) -> Result<Option<DeviceVersion>, KoboError> {
        read_version_checked(&self.mount)
    }

    pub fn capture(
        &self,
        annotations: &[&DeviceAnnotation],
        library_epub: Option<(&Path, &str)>,
    ) -> HashMap<String, ryn_device::Capture> {
        self.capture_checked(annotations, library_epub)
            .unwrap_or_default()
    }

    pub fn capture_with(
        &self,
        annotations: &[&DeviceAnnotation],
        library_epub: Option<(&Path, &str)>,
        finder: &mut FileFinder,
    ) -> HashMap<String, ryn_device::Capture> {
        self.capture_checked_with(annotations, library_epub, finder)
            .unwrap_or_default()
    }

    /// A fault of the disk is an error: a sync would keep a highlight without its anchor or with
    /// the anchor of another file.
    pub fn capture_checked(
        &self,
        annotations: &[&DeviceAnnotation],
        library_epub: Option<(&Path, &str)>,
    ) -> Result<HashMap<String, ryn_device::Capture>, KoboError> {
        self.capture_checked_with(annotations, library_epub, &mut FileFinder::new())
    }

    pub fn capture_checked_with(
        &self,
        annotations: &[&DeviceAnnotation],
        library_epub: Option<(&Path, &str)>,
        finder: &mut FileFinder,
    ) -> Result<HashMap<String, ryn_device::Capture>, KoboError> {
        let mut by_book: HashMap<(bool, &str), Vec<&DeviceAnnotation>> = HashMap::new();
        for annotation in annotations {
            by_book
                .entry((annotation.on_card, annotation.book_path.as_str()))
                .or_default()
                .push(annotation);
        }
        let mut captures = HashMap::new();
        let mut library = None;
        for ((on_card, book_path), list) in by_book {
            let Some(file) = self.find_book_file_checked(on_card, book_path, finder)? else {
                continue;
            };
            let Some(kepub_book) = opened(ryn_formats::BookText::open(&file), &file)? else {
                continue;
            };
            if library.is_none() {
                library = Some(match library_epub {
                    Some((path, hash)) => match ryn_formats::BookText::open(path) {
                        Ok(text) => Some((text, hash)),
                        Err(ryn_formats::FormatError::Io(e)) => return Err(source_error(path)(e)),
                        Err(_) => None,
                    },
                    None => None,
                });
            }
            let library = library
                .as_ref()
                .and_then(Option::as_ref)
                .map(|(text, hash)| (text, *hash));
            let points = epub_points(&file, &kepub_book, &list)?;
            let mut headings = kepub::PlacedHeadings::default();
            for (annotation, points) in list.iter().zip(points) {
                let capture =
                    kepub::capture_at(&kepub_book, library, annotation, points, &mut headings);
                if let Some(capture) = capture {
                    captures.insert(annotation.id.clone(), capture);
                }
            }
        }
        Ok(captures)
    }
}

fn epub_points(
    file: &Path,
    book: &ryn_formats::BookText,
    list: &[&DeviceAnnotation],
) -> Result<Vec<Option<kepub::PointPositions>>, KoboError> {
    let mut found: Vec<Option<kepub::PointPositions>> = vec![None; list.len()];
    let mut by_entry: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, annotation) in list.iter().enumerate() {
        if let (Some(_), Some(entry)) = (&annotation.points, &annotation.chapter_entry)
            && let Some(path) = kepub::chapter_path(book, entry)
        {
            by_entry.entry(path).or_default().push(at);
        }
    }
    if by_entry.is_empty() {
        return Ok(found);
    }
    let Some(mut epub) = opened(ryn_formats::Epub::open(file), file)? else {
        return Ok(found);
    };
    for (entry, places) in by_entry {
        let bytes = match epub.read_entry(entry) {
            Ok(bytes) => bytes,
            Err(ryn_formats::FormatError::Io(e)) => return Err(read_error(file)(e)),
            Err(_) => None,
        };
        let Some(html) = bytes.map(|bytes| ryn_formats::decode_text_file(&bytes)) else {
            continue;
        };
        let mut points = Vec::with_capacity(places.len() * 2);
        let mut placed = Vec::with_capacity(places.len());
        for &at in &places {
            if let Some(Some((start, end))) = list.get(at).map(|a| &a.points) {
                points.push(start.as_str());
                points.push(end.as_str());
                placed.push(at);
            }
        }
        let positions = ryn_formats::positions_for_points(&html, &points);
        for (at, pair) in placed.into_iter().zip(positions.chunks(2)) {
            if let (Some(slot), [start, end]) = (found.get_mut(at), pair) {
                *slot = Some((*start, *end));
            }
        }
    }
    Ok(found)
}

pub fn device_path(title: &str, authors: &[String], kepub: bool) -> String {
    books_path(title, authors, book_extension(kepub))
}

pub fn comic_device_path(title: &str, authors: &[String]) -> String {
    books_path(title, authors, "cbz")
}

fn book_extension(kepub: bool) -> &'static str {
    if kepub { "kepub.epub" } else { "epub" }
}

fn books_path(title: &str, authors: &[String], extension: &str) -> String {
    // Not UI text: the name of a book without an author in the database of the device.
    let author = authors.first().map(String::as_str).unwrap_or("Unknown");
    format!(
        "Books/{}.{extension}",
        sanitize_component(&format!("{author} - {title}"))
    )
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "lib_device_files_stay_on_the_device_tests.rs"]
mod device_files_stay_on_the_device_tests;

#[cfg(test)]
#[path = "lib_conflict_tests.rs"]
mod conflict_tests;

#[cfg(test)]
#[path = "lib_source_faults_of_the_computer_tests.rs"]
mod source_faults_of_the_computer_tests;

#[cfg(test)]
#[path = "lib_after_commit_tests.rs"]
mod after_commit_tests;

#[cfg(test)]
#[path = "lib_read_only_tests.rs"]
mod read_only_tests;

#[cfg(test)]
#[path = "test_state_tests.rs"]
mod test_state;
