//! Kobo device support. The parts that every e-reader shares are in `ryn-device`.
//!
//! A Kobo appears as a mounted folder that holds `.kobo/KoboReader.sqlite`. The app
//! copies books to the device, reads progress, time spent, ratings, and highlights from
//! the device database, and writes them in a guarded write ([`write`]).

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use ryn_text::text;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};
use ryn_api::{AnnotationKind, Timestamp};
use ryn_device::calibre::{
    CalibreEntry, CalibreIndex, read_calibre_list, read_calibre_list_checked,
};
use ryn_device::files::{
    FileFinder, device_file, read_device_file, sanitize_component, stays_inside,
};
use ryn_device::{CARD_PREFIX, CONTENT_PREFIX, DeviceAnnotation, DeviceBook, DeviceError, nfc};

pub mod collections;
pub mod color;
mod facts;
pub mod files;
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

pub const DEVICE_KIND: &str = "kobo";

#[derive(Debug, thiserror::Error)]
pub enum KoboError {
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    /// An error of SQLite. The user reads a message of `locales/en/`, not the text of
    /// SQLite: that text can hold a statement, a line break, or bytes of the device.
    #[error("{}", database_text())]
    Database(#[from] rusqlite::Error),
    #[error("{0}")]
    Invalid(String),
    /// The read-back check after the commit failed: the write puts the backup back. The
    /// error of the check stays, with its fault.
    #[error("{0} (after the commit)")]
    AfterCommit(Box<KoboError>),
    /// Readwyn does not know the layout of the device database, so it writes nothing to
    /// it (`docs/devices/kobo.md`, "Supported database versions").
    #[error("{}", .0.reason())]
    UnknownLayout(layout::LayoutProblem),
}

impl KoboError {
    /// The fault of the computer that gave this error, if one did: the e-reader left, its
    /// disk became read-only or full (`docs/storage.md`, "Faults of the computer"). An error
    /// of SQLite of the database of the Kobo is a fault of the e-reader.
    pub fn fault(&self) -> Option<ryn_api::fault::Fault> {
        match self {
            KoboError::Io { source, .. } => ryn_api::fault::Fault::of_device_io(source),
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

    /// True if a row of a write is in the database already (a constraint of the
    /// database): another write reached the Kobo after the plan of the sync, so the plan
    /// is out of date.
    pub fn is_conflict(&self) -> bool {
        matches!(
            self,
            KoboError::Database(rusqlite::Error::SqliteFailure(error, _))
                if error.code == rusqlite::ErrorCode::ConstraintViolation
        )
    }
}

/// True if a flag of the device database (`Bookmark.Hidden`, `content.FirstTimeReading`,
/// the flags of the collections) is true as the device reads it: a text is false if it is
/// `0` or starts with `false` in any case, and true otherwise. An integer and NULL keep the
/// default of the device, false. The device writes the text forms only. `BOOL` columns have
/// numeric affinity, so SQLite stores a written `1` as an integer, which reads as false:
/// Readwyn writes the text forms `true` and `false` only. A hidden `Bookmark` row reads as
/// deleted.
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

/// [`device_flag`] for a value as a row gives it ([`rusqlite::Row::get_ref`]). A text that
/// is not UTF-8 reads with replacement characters ([`schema::lossy`]): its bytes of ASCII
/// stay, so `0` and a start `false` read as before, and the read does not fail
/// (`docs/security.md`).
pub(crate) fn device_flag_of(value: rusqlite::types::ValueRef<'_>) -> bool {
    let text = schema::lossy(value);
    device_flag(&text.map_or(rusqlite::types::Value::Null, rusqlite::types::Value::Text))
}

/// [`device_flag`] as an expression of SQL for the column `column`.
pub(crate) fn device_flag_sql(column: &str) -> String {
    format!(
        // Not UI text: a part of a statement of SQL.
        "(typeof({column}) = 'text' AND {column} <> '0' AND lower(substr({column}, 1, 5)) <> 'false')"
    )
}

fn database_text() -> &'static str {
    text!("kobo-database-unreadable")
}

/// A copied `-journal` file that names a super-journal is a database that does not read
/// (`kobo-database-unreadable`). An error of the copy keeps the conversion of an error of
/// SQLite and of `ryn_device::mac_error`: the message, and the fault of the device for an
/// error of SQLite.
impl ryn_device::database::ReadError for KoboError {
    fn refused() -> KoboError {
        KoboError::Invalid(database_text().to_owned())
    }
}

impl From<DeviceError> for KoboError {
    fn from(error: DeviceError) -> KoboError {
        match error {
            DeviceError::Io { path, source } => KoboError::Io { path, source },
            DeviceError::Invalid(reason) => KoboError::Invalid(reason),
        }
    }
}

pub fn io_error(path: &Path) -> impl FnOnce(io::Error) -> KoboError + '_ {
    move |source| KoboError::Io {
        path: path.to_owned(),
        source,
    }
}

/// The book of `opened`, from the file `file` of the Kobo: `None` for a book that does not
/// parse, and the fault of the Kobo for an error of its disk.
fn opened<T>(
    opened: Result<T, ryn_formats::FormatError>,
    file: &Path,
) -> Result<Option<T>, KoboError> {
    match opened {
        Ok(book) => Ok(Some(book)),
        Err(ryn_formats::FormatError::Io(e)) => Err(io_error(file)(e)),
        Err(_) => Ok(None),
    }
}

/// The error of a file of the Mac that a send reads (a book of the library): the message of
/// its fault of the computer, not of the e-reader (`ryn_api::fault::io_error`).
fn source_error(path: &Path) -> impl FnOnce(io::Error) -> KoboError + '_ {
    move |error| KoboError::Invalid(ryn_api::fault::io_error(path, &error).message)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KoboDevice {
    pub mount: PathBuf,
    pub name: String,
    /// The mounted SD card of the device, if calibre marked one.
    pub card: Option<PathBuf>,
}

/// The longest time that a connection for reading the device database may run its
/// statements, counted from its open: 20 seconds. A real read (every book, highlight,
/// word, or collection row of a device with thousands of books) takes well under a
/// second, also over USB: the database of a real Kobo is a few MB (6 MB on a Kobo with
/// highlights in colour). A view or a table of a prepared device database can make a
/// read run without end; the deadline interrupts it, and the read ends with an error
/// (`docs/security.md`). The callers open a connection, read, and drop it at once.
pub const READ_TIME_LIMIT: std::time::Duration = std::time::Duration::from_secs(20);

/// The longest text value of a row of the device database that the app reads: 1 MiB. A
/// highlight holds some sentences and a note some lines, a title or a path some hundred
/// bytes. A row whose key or highlight is longer is left out, and a longer title, author,
/// or date is no value. SQLite gets the length from the record without loading the value,
/// so a crafted value of hundreds of MB costs no memory (`docs/security.md`).
pub const MAX_TEXT_BYTES: i64 = 1 << 20;

/// A connection for reading the device database ([`KoboDevice::open_for_reading`]). It
/// derefs to its [`Connection`]. Each statement that runs after [`READ_TIME_LIMIT`] is
/// interrupted and fails.
pub struct DeviceConnection {
    // Declared first, so that it drops first: the deadline ends before the connection
    // closes.
    _deadline: write::Deadline,
    /// The connection, with the copy of the database on the Mac that it reads if the device
    /// database has changes in its `-wal` or `-journal` file.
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

/// What `.kobo/version` says about a device: the model and the firmware of a Kobo come
/// from this file. The product ID at the end of the file names the model ([`model_name`]).
/// The file also holds the serial number, which this code never reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceVersion {
    /// The model's product ID, for example 390 for the Libra Colour.
    pub product_id: Option<u32>,
    pub firmware: Option<String>,
}

/// The Kobo models by product ID, from the device list of pgaskin's Kobo firmware page,
/// and the Kobo-made Tolino models of firmware 5.x. 692 is a Tolino without a product name
/// yet, so it reads as the brand only. Readwyn takes 695 as the Tolino of the Kobo 395, a
/// second hardware revision of the Clara BW and the Shine 5: no device confirmed it.
// Not UI text: the names of the models of Kobo: names of products.
const MODELS: [(u32, &str); 33] = [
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

/// True for the device IDs of the Kobo-made Tolinos of firmware 5.x: 690, 691, 692, 693,
/// and 695.
pub fn is_tolino(product_id: u32) -> bool {
    matches!(product_id, 690..=693 | 695)
}

/// The product ID whose drawing shows the device of `product_id`. A Tolino of firmware
/// 5.x has the hardware of the Kobo of its ID minus 300 (690 is the Libra Colour 390). The
/// Clara BW of the second hardware revision (395) has the drawing of the Clara BW (391).
pub fn drawing_product(product_id: u32) -> u32 {
    let kobo = if is_tolino(product_id) {
        product_id - 300
    } else {
        product_id
    };
    if kobo == 395 { 391 } else { kobo }
}

/// The product ID of the Kobo model with this name, if it is known. Two product IDs of
/// one name give the first.
pub fn product_id(model: &str) -> Option<u32> {
    MODELS
        .iter()
        .find(|(_, name)| *name == model)
        .map(|(id, _)| *id)
}

/// The largest `.kobo/version` and `driveinfo.calibre` that the app reads: 64 KiB. A real
/// `.kobo/version` is one line of about 100 bytes, and a real `driveinfo.calibre` is
/// under 1 KB. The limit keeps a huge or endless file of a device from taking all memory
/// (`docs/security.md`).
pub const MAX_SMALL_DEVICE_FILE: u64 = 64 << 10;

/// Reads `.kobo/version`: `<serial>,<kernel>,<firmware>,<...>,<...>,<product GUID>`. The
/// product ID is the last part of the GUID, for example `...-000000000390`. The device ID
/// in the last field and the firmware in field 3 are seen on firmware 4.38.23852; for the
/// other versions, no device confirmed them. A file that the disk cannot read counts as no
/// version: [`read_version_checked`] tells it apart.
fn read_version(mount: &Path) -> Option<DeviceVersion> {
    read_version_checked(mount).ok().flatten()
}

/// As [`read_version`], but a fault of the disk is an error: the registration of the Kobo
/// would keep no model (`docs/devices/kobo.md`, "A sync that stops").
fn read_version_checked(mount: &Path) -> Result<Option<DeviceVersion>, KoboError> {
    let file = mount.join(files::VERSION);
    let Some(bytes) = ryn_device::files::read_device_file_checked(&file, MAX_SMALL_DEVICE_FILE)
        .map_err(io_error(&file))?
    else {
        return Ok(None);
    };
    Ok(version_of(bytes))
}

/// The version in the bytes of `.kobo/version`; `None` if they are not one.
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

/// The `location_code` in calibre's `driveinfo.calibre`: `main` or `A` for the card.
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

/// Finds every mounted Kobo under the folders of `mount_roots`, for example `/media/sid`
/// and `/run/media/sid` on Linux, and on Windows on each removable drive
/// (`ryn_device::drives`). The name of a Kobo is the name of its volume.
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
    // The card mounts as its own volume. calibre marks it with location code `A`. The
    // card can be assigned only if one device and one card are mounted.
    let cards: Vec<&PathBuf> = mounts
        .iter()
        .filter(|p| !p.join(files::FOLDER).exists() && location_code(p).as_deref() == Some("A"))
        .collect();
    if let ([device], [card]) = (devices.as_mut_slice(), cards.as_slice()) {
        device.card = Some((*card).clone());
    }
    devices
}

/// Parses a Kobo date: `2024-07-01T09:30:00Z`, `2024-07-01T09:30:00.123`,
/// `2024-07-01T09:30:00+00:00`, `2024-07-01 09:30:00`, or `2024-07-01`. Kobo dates are
/// UTC: the SQLite form `2017-12-01 08:05:09` of old `WordList` rows too. On the device
/// studied, `DateLastRead` has both the first and the second form. Another text (for
/// example `2024-07` or `0`) and an empty text give no date, and the read goes on.
pub fn parse_kobo_date(text: &str) -> Option<Timestamp> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let mut normalized = text.replacen(' ', "T", 1);
    if normalized.len() == 10 {
        normalized.push_str("T00:00:00");
    }
    // The part after the date. A text shorter than a date, or with another character at
    // the end of the date, has none, and does not parse below.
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

    /// The device database, checked before SQLite opens it: `.kobo` must be a real
    /// folder, the database a regular file, and its `-wal`, `-shm`, and `-journal` files
    /// regular files or missing. SQLite follows a symbolic link, writes the `-wal` and
    /// `-shm` files, and removes them when it closes, and a guarded write copies the
    /// backup back over the database: a link on a prepared volume would let the device
    /// pick a file of the Mac to change (`docs/security.md`). The FAT volume of a real
    /// Kobo has no links. The copy of a device for the server of another Mac makes the
    /// same check before it reads a file of the device (`ryn_client::device`).
    pub fn checked_database(&self) -> Result<PathBuf, KoboError> {
        let folder = self.mount.join(files::FOLDER);
        let meta = fs::symlink_metadata(&folder).map_err(io_error(&folder))?;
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
                // A file with another name (a hard link) is refused: SQLite writes into
                // the `-shm` file at the first read, and the write would change the file
                // under its other name, for example a book of the device.
                Ok(meta) if meta.is_file() && ryn_device::files::has_other_names(&meta) => {
                    return Err(KoboError::Invalid(text!(
                        "kobo-linked-file-open",
                        path = path.display().to_string()
                    )));
                }
                Ok(meta) if meta.is_file() => {}
                // Only the database itself must be there.
                Err(e) if i > 0 && e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(io_error(&path)(e)),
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

    /// A connection for reading the device database. It writes nothing to the device: no
    /// checkpoint of the WAL, no rollback of a journal, no removal of a file, and no new
    /// file (`docs/devices/kobo.md`, "Reading the database"; `ryn_device::database`):
    ///
    /// - A database without changes in a `-wal` or `-journal` file (the state after an
    ///   eject, and after each guarded write) opens read-only and immutable: SQLite makes
    ///   no `-wal` or `-shm` file, and takes no lock.
    /// - A database with changes in its `-wal` file (a Kobo that left USB mode without a
    ///   clean close) or in its `-journal` file is copied with these files to a temporary
    ///   folder of the Mac, and the connection reads the copy. SQLite folds the changes
    ///   into the copy, never into the device database.
    ///
    /// The connection cannot write (`query_only`, or a read-only open). The database files
    /// must pass the check of `checked_database`, and the statements of the connection stop
    /// after [`READ_TIME_LIMIT`].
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

    /// A connection for reading, with the tables of the database ([`schema::Schema`]). An
    /// error if the `content` table does not read: a view, a virtual table, a table with a
    /// generated column, or a table without the columns of the book rows. Such a table
    /// works out its values at each read, so a database of some KB could give rows
    /// without end or values of a gigabyte (`docs/security.md`).
    pub(crate) fn open_checked(&self) -> Result<(DeviceConnection, schema::Schema), KoboError> {
        let conn = self.open_for_reading()?;
        let schema = schema::Schema::read(&conn)?;
        schema.require_content()?;
        Ok((conn, schema))
    }

    /// The parts of the device state that a sync leaves out, because their tables do not
    /// read or take no write ([`schema::LeftOut`]).
    pub fn left_out(&self) -> Result<schema::LeftOut, KoboError> {
        Ok(self.open_checked()?.1.left_out())
    }

    /// The layout of the device database: its version and the columns of the tables that
    /// Readwyn uses ([`layout::Layout`]).
    pub fn layout(&self) -> Result<layout::Layout, KoboError> {
        let conn = self.open_for_reading()?;
        Ok(layout::Layout::read(&conn)?)
    }

    /// The layout of the device database if Readwyn knows it, else
    /// [`KoboError::UnknownLayout`]: a write then writes nothing.
    pub fn check_layout(&self) -> Result<layout::Layout, KoboError> {
        let layout = self.layout()?;
        layout.check().map_err(KoboError::UnknownLayout)?;
        Ok(layout)
    }

    /// Reads every sideloaded book row of the device database. A column that the layout
    /// of the database lacks gives no value: `TimeSpentReading` is missing on a Kobo that
    /// ran firmware 3.19 (`docs/devices/kobo.md`, "Compatibility with each firmware"). A value of
    /// another type is no value, a text that is not UTF-8 gets replacement characters,
    /// and a text longer than [`MAX_TEXT_BYTES`] is no value. A row whose `ContentID` is
    /// not UTF-8 or is longer than the limit is left out (`docs/security.md`).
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
            // A `ratings` table that does not read gives no rating.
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
            // The `ContentID` is the key of the row in a write: one that is not UTF-8
            // leaves out its row.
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
            // A `ContentID` such as `file:///mnt/onboard/../x` or `file:///mnt/onboard//x`
            // names no place on the device. The Kobo never writes one; skip it, so that it
            // never becomes a recorded device path (`docs/security.md`).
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
            // A finished book of the device studied has `ReadStatus` 2 and `___PercentRead`
            // 100: a book of `ReadStatus` 2 reads as 100 %, and `___PercentRead` counts only
            // for `ReadStatus` 1.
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

    /// Every book on the device: the rows of the device database, and the book files that
    /// the Kobo has not imported yet. A file without a row gets its title from calibre's
    /// device book list, else from its file name.
    ///
    /// The files are the ones that the Kobo imports ([`scan`]). The row of a text, HTML,
    /// RTF, or FB2 file can belong to its converted file: such a file has a row if a row
    /// has its path without the extension.
    pub fn list_books(&self) -> Result<Vec<DeviceBook>, KoboError> {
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
            for path in scan::book_files(&root, on_card) {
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

    /// As [`KoboDevice::calibre_books`], but a fault of the disk is an error, not "no
    /// entries": a sync that matched the books without the list would plan other changes
    /// (`ryn_device::calibre::read_calibre_list_checked`).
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

    /// Writes `bytes` to the device at the device key `relative`: a path on the main
    /// storage, or `card:<path>` on the card ([`KoboDevice::file_of`]).
    /// Returns `false` if a file with the same content is already there. The bytes go to
    /// a temporary name first, so a removed device never holds a partial book under the
    /// real name.
    pub fn write_book(&self, bytes: &[u8], relative: &str) -> Result<bool, KoboError> {
        self.write_book_with(bytes, relative, &mut FileFinder::new())
    }

    /// [`KoboDevice::write_book`] through `finder`, which learns the file that it writes: a
    /// send of many books reads each folder of the device once (`docs/security.md`).
    pub(crate) fn write_book_with(
        &self,
        bytes: &[u8],
        relative: &str,
        finder: &mut FileFinder,
    ) -> Result<bool, KoboError> {
        let target = self.device_file_with(relative, finder)?;
        // The read of the file there does not follow a link or wait for a pipe
        // (`ryn_device::files::read_device_file`).
        let unchanged = fs::symlink_metadata(&target)
            .is_ok_and(|meta| meta.is_file() && meta.len() == bytes.len() as u64)
            && ryn_device::files::read_device_file(&target, bytes.len() as u64).as_deref()
                == Some(bytes);
        if unchanged {
            return Ok(false);
        }
        let _write = ryn_device::facts::begin_write(&self.mount);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(io_error(parent))?;
        }
        // The temporary name holds the ID of the process: a write that stops leaves a file
        // that the next start of the app removes (`ryn_device::files::sweep_device`).
        let temp = ryn_device::files::temp_file_of(&target);
        ryn_device::files::write_through(&temp, &target, |out| {
            use std::io::Write;
            out.write_all(bytes)
        })?;
        self.learn(relative, &target, finder);
        Ok(true)
    }

    /// Copies a book file to the device key `relative` ([`KoboDevice::write_book`]). If the same
    /// content is already there, nothing is written. The copy goes to a temporary name
    /// first, so a removed device never holds a partial book under the real name.
    pub fn copy_book(&self, source: &Path, relative: &str) -> Result<bool, KoboError> {
        self.copy_book_with(source, relative, &mut FileFinder::new())
    }

    /// [`KoboDevice::copy_book`] through `finder`, which learns the file that it writes.
    pub(crate) fn copy_book_with(
        &self,
        source: &Path,
        relative: &str,
        finder: &mut FileFinder,
    ) -> Result<bool, KoboError> {
        let target = self.device_file_with(relative, finder)?;
        // The book of the library is a file of the Mac: a fault of it (a folder that is
        // gone) gives the message of a fault of the Mac, not of the e-reader.
        let mut input = fs::File::open(source).map_err(source_error(source))?;
        // A file there, not a link (`same_content` does not follow one either).
        let there = fs::symlink_metadata(&target).is_ok_and(|m| m.is_file());
        if there && same_content(source, &target)? {
            return Ok(false);
        }
        let _write = ryn_device::facts::begin_write(&self.mount);
        let parent = target.parent().expect("a device path is below the mount");
        fs::create_dir_all(parent).map_err(io_error(parent))?;
        // The temporary name holds the ID of the process ([`KoboDevice::write_book`]).
        let temp = ryn_device::files::temp_file_of(&target);
        ryn_device::files::write_through(&temp, &target, |out| {
            io::copy(&mut input, out).map(|_| ())
        })?;
        self.learn(relative, &target, finder);
        Ok(true)
    }
}

/// The extensions that a file title drops ([`file_stem`]).
// Not UI text: the extensions of book files.
const BOOK_EXTENSIONS: [&str; 11] = [
    "epub", "kepub", "pdf", "mobi", "cbz", "cbr", "txt", "rtf", "fb2", "html", "htm",
];

/// True if the Kobo imports the file at `relative` (a `/`-separated path from the root of
/// a storage) as a book, by its name: a book type of every firmware, and not a hidden
/// file or a cover ([`scan`]).
pub fn is_book_file(relative: &str) -> bool {
    scan::takes(relative)
}

/// The book files on the internal storage of a Kobo at `root` that the Kobo imports
/// ([`scan`]).
pub fn book_files(root: &Path) -> Vec<String> {
    scan::book_files(root, false)
}

/// The file name without its book extensions, for example `Dune` from
/// `Books/Dune.kepub.epub`.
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

/// True if the file `a` of the Mac and the file `b` of a device hold the same bytes. The
/// read of `b` does not follow a link and does not wait for a pipe
/// (`ryn_device::files::open_device_file`). If `b` is another entry than a regular file, the
/// result is `false`.
pub fn same_content(a: &Path, b: &Path) -> Result<bool, KoboError> {
    use std::io::Read;
    let ma = fs::metadata(a).map_err(io_error(a))?;
    let mut device = match ryn_device::files::open_device_file(b) {
        Ok(file) => file,
        Err(_) if fs::symlink_metadata(b).is_ok_and(|m| !m.is_file()) => return Ok(false),
        Err(e) if e.kind() == io::ErrorKind::InvalidInput => return Ok(false),
        Err(e) => return Err(io_error(b)(e)),
    };
    if ma.len() != device.metadata().map_err(io_error(b))?.len() {
        return Ok(false);
    }
    let mut bytes = Vec::new();
    device.read_to_end(&mut bytes).map_err(io_error(b))?;
    Ok(fs::read(a).map_err(io_error(a))? == bytes)
}

/// The `kobo.*` span of a container path such as `span#kobo\.282\.1`.
fn kobo_span(path: Option<&str>, offset: Option<i64>) -> Option<(String, u32)> {
    let (_, id) = path?.split_once('#')?;
    let id = id.replace("\\.", ".");
    let offset = u32::try_from(offset?).ok()?;
    id.starts_with("kobo.").then_some((id, offset))
}

/// The columns of a `Bookmark` row whose values the read checks for their length.
// Not UI text: the names of the columns of the device database.
const BOOKMARK_CHECKED: &str = concat!(
    "BookmarkID VolumeID ContentID Text Annotation ChapterProgress DateCreated DateModified ",
    "Hidden StartContainerPath StartOffset EndContainerPath EndOffset StartContainerChildIndex"
);

/// One book row of the `content` table, with each value as [`KoboDevice::read_books`]
/// reads it.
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

/// The value of `column`, or NULL if it is longer than [`MAX_TEXT_BYTES`] (the parameter
/// `?1` of the statement). SQLite gets the length from the record without loading the
/// value.
fn bounded(column: &str) -> String {
    // Not UI text: a part of a statement of SQL.
    format!("CASE WHEN octet_length({column}) <= ?1 THEN {column} END")
}

/// The `Text` of a stylus markup row of firmware 4.28.17623 to 4.28.18220. A row with this
/// text is never a highlight or a note.
const MARKUP_TEXT: &str = "###MARKUP###";

/// The kind of a `Bookmark` row without a `Type` (a firmware before database version 164,
/// or a row whose `Type` is NULL), by the rule of the device, in this order:
///
/// 1. The same start and end (path and offset): a dog-ear.
/// 2. Text that is not the markup text, and no note: a highlight.
/// 3. A note: a note.
/// 4. The markup text: a stylus markup.
///
/// A row that fits no rule has no kind. `text` is the trimmed text, `None` if empty.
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

/// The path of a book `ContentID` as the database has it, and true for the card.
pub(crate) fn raw_place(id: &str) -> Option<(&str, bool)> {
    if let Some(path) = id.strip_prefix(CONTENT_PREFIX) {
        Some((path, false))
    } else {
        id.strip_prefix(CARD_PREFIX).map(|path| (path, true))
    }
}

/// The storage and the NFC form of each book path that two different `ContentID`s share:
/// two files whose names differ only in their Unicode form, for example `é` and `e` with
/// a combining accent. The file system of a Kobo keeps such names apart, so they are two
/// books.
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

/// The book path and storage of a `file:///mnt/...` ID: its path in NFC, as calibre and
/// the file system of a Mac give it. A path that is not in NFC and whose NFC form is a
/// twin ([`twin_paths`]) keeps its own form, so each of the two rows stays its own book,
/// with only its own highlights (`docs/security.md`).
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
    /// Reads the highlights and notes of sideloaded books. Dog-ears, stylus drawings,
    /// and rows that the device hid are skipped. A highlight's chapter title is the
    /// nearest table-of-contents heading at or before its chapter in reading order.
    pub fn read_annotations(&self) -> Result<Vec<DeviceAnnotation>, KoboError> {
        let (conn, schema) = self.open_checked()?;
        // A `Bookmark` table that does not read (a view, a table that computes its values
        // or lacks columns) gives no highlights: the sync leaves them out with a note
        // (`KoboDevice::left_out`), and syncs the rest (`docs/security.md`).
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
        // A firmware before database version 175 (the 4.38 line and older) has no Color
        // column: its highlights give no colour, and the library keeps its own.
        // Not UI text: a part of a statement of SQL.
        let has_color = columns.iter().any(|c| c == "Color");
        let color_column = if has_color {
            // Not UI text: a part of a statement of SQL.
            "CAST(Color AS INTEGER)"
        } else {
            "NULL"
        };
        // Each value of a row has at most `MAX_TEXT_BYTES` bytes; a longer one leaves out
        // the row. SQLite gets the length from the record without loading the value.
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

        // The book rows, for the paths of twin files ([`twin_paths`]).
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

        // The chapter index and the headings keep the 64 bits of `VolumeIndex`, so a value
        // past `u32::MAX` keeps its order (`docs/security.md`).
        let mut chapter_index: HashMap<String, i64> = HashMap::new();
        let mut headings: HashMap<(String, bool), Vec<(i64, String)>> = HashMap::new();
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
                    && let Some(place) = book_place(&volume, &twins)
                {
                    headings.entry(place).or_default().push((index, title));
                }
            }
        }
        for list in headings.values_mut() {
            list.sort_by_key(|(index, _)| *index);
        }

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
            // The ID and the book are the keys of the row in a write: one that is not
            // UTF-8 leaves out the row. A value of another type is no value, and a text
            // that is not UTF-8 gets replacement characters (`docs/security.md`).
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
            // `Hidden` is bounded by `short`, so its copy is small.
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
                // A firmware before database version 164 has no `Type` column, and a row
                // can have none: the kind comes from the other values, as the device's own
                // rule gives it ([`kind_without_type`]).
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
            let chapter = nfc(content_id.split('#').next().unwrap_or(&content_id));
            let index = chapter_index.get(&chapter).copied();
            // The last heading at or before the chapter, by a binary search of the sorted
            // headings: a book of many headings and many highlights costs no walk of the
            // headings for each highlight (`docs/security.md`).
            let chapter_title = index.and_then(|index| {
                let list = headings.get(&(book_path.clone(), on_card))?;
                let after = list.partition_point(|(heading, _)| *heading <= index);
                list.get(after.checked_sub(1)?)
                    .map(|(_, title)| title.clone())
            });
            let mut chapter_entry =
                kepub::chapter_entry(volume.trim_start_matches("file://"), &content_id);
            let start = kobo_span(start_path.as_deref(), start_offset);
            let end = kobo_span(end_path.as_deref(), end_offset);
            // An EPUB highlight names its chapter file in its container paths.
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

    /// [`KoboDevice::book_file`] through `finder`: a step that looks up the files of many
    /// books reads each folder of the device once (`docs/security.md`).
    pub fn find_book_file(&self, book: &DeviceBook, finder: &mut FileFinder) -> Option<PathBuf> {
        let root = if book.on_card {
            self.card.as_deref()?
        } else {
            self.mount.as_path()
        };
        finder.find(root, &book.path)
    }

    /// The `version` of the package of a book on the device: `2.0` for a KEPUB made from
    /// an EPUB 2, `3.0` for one made from an EPUB 3.
    pub fn book_version(&self, book: &DeviceBook) -> Option<String> {
        self.book_version_with(book, &mut FileFinder::new())
    }

    /// [`KoboDevice::book_version`] with the file of the book found through `finder`: a
    /// sync of many books reads each folder of the device once (`docs/security.md`).
    pub fn book_version_with(&self, book: &DeviceBook, finder: &mut FileFinder) -> Option<String> {
        ryn_formats::epub_version(&self.find_book_file(book, finder)?)
    }

    /// As [`KoboDevice::book_version`], but a fault of the disk at the read of the book file
    /// is an error of the Kobo: a sync never takes another file of the library because one
    /// read failed (`docs/devices/kobo.md`, "A sync that stops"). A book that is missing or that is
    /// no EPUB has no version.
    pub fn book_version_checked(&self, book: &DeviceBook) -> Result<Option<String>, KoboError> {
        self.book_version_checked_with(book, &mut FileFinder::new())
    }

    /// [`KoboDevice::book_version_checked`] with the file of the book found through
    /// `finder` ([`KoboDevice::book_version_with`]).
    pub fn book_version_checked_with(
        &self,
        book: &DeviceBook,
        finder: &mut FileFinder,
    ) -> Result<Option<String>, KoboError> {
        let Some(file) = self.find_book_file(book, finder) else {
            return Ok(None);
        };
        match ryn_formats::epub_version_checked(&file) {
            Ok(version) => Ok(version),
            Err(ryn_formats::FormatError::Io(error)) => Err(io_error(&file)(error)),
            Err(_) => Ok(None),
        }
    }
}

impl KoboDevice {
    pub fn version(&self) -> Option<DeviceVersion> {
        read_version(&self.mount)
    }

    /// As [`KoboDevice::version`], but a fault of the disk at the read of `.kobo/version`
    /// is an error. A missing or malformed file is no version.
    pub fn version_checked(&self) -> Result<Option<DeviceVersion>, KoboError> {
        read_version_checked(&self.mount)
    }

    /// The capture (context, footnotes, page, and anchor) of each highlight, read from
    /// the book's KEPUB on the device. The annotations belong to one book, and
    /// `library_epub` is that book's EPUB in the library, with its content hash. Each book
    /// file opens once. A highlight gets a capture only if the text at its exact position
    /// equals its stored text. The map key is the annotation ID. A file that the disk
    /// cannot read gives no captures: [`KoboDevice::capture_checked`] tells it apart.
    pub fn capture(
        &self,
        annotations: &[&DeviceAnnotation],
        library_epub: Option<(&Path, &str)>,
    ) -> HashMap<String, ryn_device::Capture> {
        self.capture_checked(annotations, library_epub)
            .unwrap_or_default()
    }

    /// [`KoboDevice::capture`] with the files of the books found through `finder`: a sync
    /// that captures the highlights of many books reads each folder of the device once
    /// (`docs/security.md`). A file that the disk cannot read gives no captures:
    /// [`KoboDevice::capture_checked_with`] tells it apart.
    pub fn capture_with(
        &self,
        annotations: &[&DeviceAnnotation],
        library_epub: Option<(&Path, &str)>,
        finder: &mut FileFinder,
    ) -> HashMap<String, ryn_device::Capture> {
        self.capture_checked_with(annotations, library_epub, finder)
            .unwrap_or_default()
    }

    /// As [`KoboDevice::capture`], but a fault of the disk at a read of a book file is an
    /// error: a sync would keep a highlight without its anchor or with the anchor of
    /// another file (`docs/devices/kobo.md`, "A sync that stops"). A fault of the book on the
    /// Kobo is a fault of the Kobo; a fault of `library_epub` is a fault of the Mac. A
    /// book that is missing or that does not parse gives no captures.
    pub fn capture_checked(
        &self,
        annotations: &[&DeviceAnnotation],
        library_epub: Option<(&Path, &str)>,
    ) -> Result<HashMap<String, ryn_device::Capture>, KoboError> {
        self.capture_checked_with(annotations, library_epub, &mut FileFinder::new())
    }

    /// [`KoboDevice::capture_checked`] with the files of the books found through `finder`
    /// ([`KoboDevice::capture_with`]).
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
            let root = if on_card {
                self.card.as_deref()
            } else {
                Some(self.mount.as_path())
            };
            let Some(file) = root.and_then(|root| finder.find(root, book_path)) else {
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
            // EPUB highlights need the chapter files as the book has them. Each chapter
            // file is read once, and the points of all its highlights come from one walk
            // of it: a book with many highlights in a large chapter stays fast.
            let points = epub_points(&file, &list)?;
            for (annotation, points) in list.iter().zip(points) {
                if let Some(capture) = kepub::capture_at(&kepub_book, library, annotation, points) {
                    captures.insert(annotation.id.clone(), capture);
                }
            }
        }
        Ok(captures)
    }
}

/// The canonical-text positions of the start and the end point of each EPUB highlight of
/// `list` in the book `file`, in the order of `list`: `None` for a highlight without points
/// or whose chapter file does not read. Each chapter file is read and walked once for all
/// its highlights ([`ryn_formats::positions_for_points`]): a book of many highlights in a
/// large chapter costs one read of the chapter, not one read and two walks for each
/// highlight (`docs/security.md`). A fault of the disk at a read of the book is an error
/// ([`opened`]): a sync would keep a highlight without its anchor (`docs/devices/kobo.md`, "A sync
/// that stops").
fn epub_points(
    file: &Path,
    list: &[&DeviceAnnotation],
) -> Result<Vec<Option<kepub::PointPositions>>, KoboError> {
    let mut found: Vec<Option<kepub::PointPositions>> = vec![None; list.len()];
    let mut by_entry: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, annotation) in list.iter().enumerate() {
        if let (Some(_), Some(entry)) = (&annotation.points, &annotation.chapter_entry) {
            by_entry.entry(entry.as_str()).or_default().push(at);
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
            Err(ryn_formats::FormatError::Io(e)) => return Err(io_error(file)(e)),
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

/// The device path for a book: `Books/<first author> - <title>.epub`, or
/// `.kepub.epub` for a KEPUB.
pub fn device_path(title: &str, authors: &[String], kepub: bool) -> String {
    books_path(title, authors, book_extension(kepub))
}

/// The path of a comic on the device: `Books/<first author> - <title>.cbz`. A Kobo reads
/// a CBZ as it is (`docs/reading/comics.md`).
pub fn comic_device_path(title: &str, authors: &[String]) -> String {
    books_path(title, authors, "cbz")
}

fn book_extension(kepub: bool) -> &'static str {
    if kepub { "kepub.epub" } else { "epub" }
}

/// `Books/<first author> - <title>.<extension>`.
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
#[path = "lib_after_commit_tests.rs"]
mod after_commit_tests;

#[cfg(test)]
#[path = "lib_many_rows_files_and_highlights_tests.rs"]
mod many_rows_files_and_highlights_tests;

#[cfg(test)]
#[path = "lib_read_only_tests.rs"]
mod read_only_tests;

#[cfg(test)]
#[path = "test_state_tests.rs"]
mod test_state;
