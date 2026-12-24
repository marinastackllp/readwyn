//! A read of a database of a device writes nothing to the device.
//! A plain read-only connection makes `-wal` and `-shm` files beside a database in WAL mode. A
//! read-write connection with `query_only` rolls back a hot journal before the first statement and
//! checkpoints the WAL when it closes. So a database with changes in these files is copied, and any
//! other opens with `immutable=1`.

use std::fs;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use rusqlite::{Connection, OpenFlags};

use crate::DeviceError;

const JOURNAL_MAGIC: [u8; 8] = [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];

/// After SQLite rolls a journal back, it deletes the file that this record names, which can be any
/// file of this computer. The check skips the checksum and the limit of the name length, so it
/// finds each record that SQLite reads.
pub fn names_a_super_journal(journal: &Path) -> io::Result<bool> {
    let mut file = crate::files::open_device_file(journal)?;
    let size = file.metadata()?.len();
    if size < 16 {
        return Ok(false);
    }
    let mut tail = [0u8; 16];
    file.seek(SeekFrom::Start(size - 16))?;
    file.read_exact(&mut tail)?;
    let len = u32::from_be_bytes([tail[0], tail[1], tail[2], tail[3]]);
    Ok(tail[8..] == JOURNAL_MAGIC && len > 0)
}

/// Call it just before the open for a write: SQLite rolls a hot journal back at the open.
pub fn check_journal<E: From<DeviceError>>(
    database: &Path,
    refused: impl FnOnce() -> E,
) -> Result<(), E> {
    let journal = beside(database, "-journal");
    match names_a_super_journal(&journal) {
        Ok(false) => Ok(()),
        Ok(true) => Err(refused()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(E::from(crate::read_error(&journal)(error))),
    }
}

pub trait ReadError: From<rusqlite::Error> + From<DeviceError> {
    fn refused() -> Self;

    fn of_copy(error: rusqlite::Error) -> Self {
        Self::from(error)
    }

    fn of_copy_file(path: &Path, error: io::Error) -> Self {
        Self::from(crate::mac_error(path)(error))
    }
}

pub fn immutable_uri(path: &Path) -> String {
    let is_drive = |text: &str| text.as_bytes().get(1) == Some(&b':');
    let text = path.to_string_lossy();
    let text = if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{share}")
    } else {
        let short = text.strip_prefix(r"\\?\").filter(|rest| is_drive(rest));
        short.unwrap_or(&text).to_owned()
    };
    let text = text.replace('\\', "/");
    let mut uri = String::from("file:");
    if is_drive(&text) {
        uri.push('/');
    } else if text.starts_with("//") {
        // SQLite refuses an authority other than `localhost`: an empty one keeps the server in the path.
        uri.push_str("//");
    }
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/:".contains(&byte) {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    // Not UI text: the parameters of a URI of SQLite.
    uri.push_str("?mode=ro&immutable=1");
    uri
}

fn beside(database: &Path, suffix: &str) -> PathBuf {
    let mut name = database.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

#[derive(Debug)]
pub struct ReadConnection {
    // Declared first, so that it drops first.
    conn: Connection,
    _copy: Option<tempfile::TempDir>,
}

impl ReadConnection {
    pub fn is_copy(&self) -> bool {
        self._copy.is_some()
    }
}

impl std::ops::Deref for ReadConnection {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        &self.conn
    }
}

/// The open of a copy never gets `flags`: with `SQLITE_OPEN_NOFOLLOW` it fails, because the
/// temporary folder can be below a link (`/var` on macOS).
pub fn open_for_reading<E: ReadError>(
    database: &Path,
    flags: OpenFlags,
    mut copy: impl FnMut(&Path, &Path) -> Result<(), E>,
) -> Result<ReadConnection, E> {
    let state = |suffix: &str| -> Result<Option<u64>, E> {
        let path = beside(database, suffix);
        match fs::symlink_metadata(&path) {
            Ok(meta) => Ok(Some(meta.len())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(E::from(crate::read_error(&path)(error))),
        }
    };
    let wal = state("-wal")?;
    let journal = state("-journal")?;
    if wal.unwrap_or(0) == 0 && journal.unwrap_or(0) == 0 {
        let conn = Connection::open_with_flags(
            immutable_uri(database),
            OpenFlags::SQLITE_OPEN_READ_ONLY
                | OpenFlags::SQLITE_OPEN_URI
                | OpenFlags::SQLITE_OPEN_NO_MUTEX
                | flags,
        )
        .map_err(|error| refused_read(database).unwrap_or_else(|| E::from(error)))?;
        return Ok(ReadConnection { conn, _copy: None });
    }
    let copied = DatabaseCopy::of(
        database,
        [true, wal.is_some(), journal.is_some()],
        &mut copy,
    )?;
    if copied.names_a_super_journal::<E>()? {
        return Err(E::refused());
    }
    copied.open()
}

/// SQLite gives the same error for a file that the system does not let it read and for a file that
/// is gone.
fn refused_read<E: ReadError>(database: &Path) -> Option<E> {
    let error = crate::files::open_device_file(database).err()?;
    (error.kind() == io::ErrorKind::PermissionDenied)
        .then(|| E::from(crate::read_error(database)(error)))
}

/// A copy takes the files in this order. SQLite writes the old content of a page to the `-journal`
/// file before it changes the database file, so the `-journal` file must be copied after it.
pub const SUFFIXES: [&str; 3] = ["", "-wal", "-journal"];

struct DatabaseCopy {
    folder: tempfile::TempDir,
    database: PathBuf,
}

impl DatabaseCopy {
    fn of<E: ReadError>(
        database: &Path,
        there: [bool; 3],
        copy: &mut impl FnMut(&Path, &Path) -> Result<(), E>,
    ) -> Result<DatabaseCopy, E> {
        let temp = std::env::temp_dir();
        let folder = tempfile::tempdir().map_err(|error| E::of_copy_file(&temp, error))?;
        let copied = folder.path().join(database.file_name().unwrap_or_default());
        for (suffix, there) in SUFFIXES.into_iter().zip(there) {
            if there {
                copy(&beside(database, suffix), &beside(&copied, suffix))?;
            }
        }
        Ok(DatabaseCopy {
            folder,
            database: copied,
        })
    }

    /// The check reads the copy, which no other program changes before SQLite opens it.
    fn names_a_super_journal<E: ReadError>(&self) -> Result<bool, E> {
        let journal = beside(&self.database, "-journal");
        match names_a_super_journal(&journal) {
            Ok(named) => Ok(named),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(E::of_copy_file(&journal, error)),
        }
    }

    fn open<E: ReadError>(self) -> Result<ReadConnection, E> {
        let conn = Connection::open_with_flags(
            &self.database,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(E::of_copy)?;
        conn.pragma_update(None, "query_only", true)
            .map_err(E::of_copy)?;
        Ok(ReadConnection {
            conn,
            _copy: Some(self.folder),
        })
    }
}

const COPY_TRIES: u32 = 20;
const COPY_PAUSE: Duration = Duration::from_millis(if cfg!(test) { 1 } else { 250 });

/// Holds the change counter of a database file, and the random numbers of a `-wal` or `-journal`
/// header.
const HEADER_BYTES: u64 = 100;

/// The time alone is not enough: a file system can give two changes the same time.
#[derive(PartialEq, Eq)]
struct FileState {
    size: u64,
    modified: Option<SystemTime>,
    header: Vec<u8>,
}

impl FileState {
    fn of(path: &Path) -> io::Result<Option<FileState>> {
        let file = match crate::files::open_device_file(path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let meta = file.metadata()?;
        let mut header = Vec::new();
        file.take(HEADER_BYTES).read_to_end(&mut header)?;
        Ok(Some(FileState {
            size: meta.len(),
            modified: meta.modified().ok(),
            header,
        }))
    }

    fn of_all<E: ReadError>(database: &Path) -> Result<[Option<FileState>; 3], E> {
        let mut states = [None, None, None];
        for (state, suffix) in states.iter_mut().zip(SUFFIXES) {
            let path = beside(database, suffix);
            *state = FileState::of(&path).map_err(|error| crate::read_error(&path)(error))?;
        }
        Ok(states)
    }
}

/// For a database that another program of this computer can change at any time, such as the
/// `metadata.db` of calibre.
pub fn open_copy_for_reading<E: ReadError>(
    database: &Path,
    mut copy: impl FnMut(&Path, &Path) -> Result<(), E>,
    in_use: impl FnOnce() -> E,
) -> Result<ReadConnection, E> {
    let mut refused = false;
    for attempt in 0..COPY_TRIES {
        if attempt > 0 {
            std::thread::sleep(COPY_PAUSE);
        }
        let before = FileState::of_all::<E>(database)?;
        let there = [true, before[1].is_some(), before[2].is_some()];
        let copied = DatabaseCopy::of(database, there, &mut copy);
        if FileState::of_all::<E>(database)? != before {
            // An error of this copy can come from the change: a `-journal` file that went.
            refused = false;
            continue;
        }
        let copied = copied?;
        refused = copied.names_a_super_journal::<E>()?;
        if !refused {
            return copied.open();
        }
    }
    Err(if refused { E::refused() } else { in_use() })
}

#[cfg(test)]
#[path = "database_tests.rs"]
mod tests;
