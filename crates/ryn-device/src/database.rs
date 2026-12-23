//! The read of an SQLite database of a device: the database of a Kobo
//! (`KoboReader.sqlite`) and the Vocabulary Builder of a Kindle (`vocab.db`). A read writes
//! nothing to the device: no checkpoint of the WAL, no rollback of a journal, no removal of
//! a file, and no new file (`docs/devices/kobo.md`, "Reading the database";
//! `docs/devices/kindle.md`, "My Words").
//!
//! - A database without changes in a `-wal` or `-journal` file opens read-only and
//!   immutable (the URI parameters `mode=ro` and `immutable=1`): SQLite makes no `-wal` or
//!   `-shm` file, takes no lock, and reads only the database file.
//! - A database with changes in its `-wal` or `-journal` file is copied with these files to
//!   a temporary folder of this computer, and the connection reads the copy. SQLite folds
//!   the changes of the `-wal` file into the copy, or rolls the copy back with the
//!   `-journal` file, never the files of the device. So the read sees each committed change.
//!
//! A plain read-only connection is not enough: it makes `-wal` and `-shm` files beside a
//! database in WAL mode. A read-write connection with `query_only` is not enough either:
//! SQLite rolls back a hot journal before the first statement, and checkpoints the WAL
//! when the connection closes.
//!
//! A `-journal` file can name a super-journal at its end. After SQLite rolls such a
//! journal back, it deletes the file of that name, which can be any file of this computer.
//! So a read refuses a copied journal with that record ([`names_a_super_journal`]), and
//! a write to a device file checks the journal of the device before its open. A `-wal`
//! file names no file.
//!
//! The `metadata.db` of a calibre library is not a database of a device: calibre can change
//! it while the import reads it. [`open_copy_for_reading`] reads a copy of one state of it.

use std::fs;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use rusqlite::{Connection, OpenFlags};

use crate::DeviceError;

/// The 8 bytes at the start of a journal header of SQLite, and at the end of the record
/// that names a super-journal (`aJournalMagic` of `sqlite3.c`).
const JOURNAL_MAGIC: [u8; 8] = [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];

/// True if the journal file `journal` ends with the record that names a super-journal, as
/// SQLite reads it (`readSuperJournal` of `sqlite3.c`): the magic of a journal in the last
/// 8 bytes, and a name length over 0 in the 4 bytes 16 bytes before the end. SQLite writes
/// the record only for a transaction of more than one database. After a rollback of the
/// journal, SQLite deletes the file of that name. The check skips the checksum and the
/// limit of the length of the name, so it finds each record that SQLite reads a name
/// from. The file opens as a file of a device ([`crate::files::open_device_file`]).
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

/// An error if the `-journal` file beside the database file `database` names a
/// super-journal ([`names_a_super_journal`]): `refused` gives it. A write to a device
/// database calls it just before its open: SQLite rolls a hot journal back at the open. No
/// `-journal` file is no error. The check and SQLite read the journal of the device one
/// after the other, so a device that gives other bytes at the second read passes it; a
/// read checks its copy and has no such gap.
pub fn check_journal<E: From<DeviceError>>(
    database: &Path,
    refused: impl FnOnce() -> E,
) -> Result<(), E> {
    let journal = beside(database, "-journal");
    match names_a_super_journal(&journal) {
        Ok(false) => Ok(()),
        Ok(true) => Err(refused()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(E::from(crate::io_error(&journal)(error))),
    }
}

/// The errors that [`open_for_reading`] gives its caller. An error of SQLite or of a file
/// of the device converts with `From`. The other errors have their own methods, so each
/// caller gives its own message and fault.
pub trait ReadError: From<rusqlite::Error> + From<DeviceError> {
    /// The error of a database whose copied `-journal` file names a super-journal: the
    /// read refuses it ([`names_a_super_journal`]).
    fn refused() -> Self;

    /// An error of SQLite on the copy, a database of this computer: at its open, or at a
    /// read of a [`ReadConnection`] that [`ReadConnection::is_copy`]. By default, the error
    /// of SQLite.
    fn of_copy(error: rusqlite::Error) -> Self {
        Self::from(error)
    }

    /// An error of the file or the folder `path` of this computer in the copy. By default,
    /// the error of [`crate::mac_error`]: its message, without a fault.
    fn of_copy_file(path: &Path, error: io::Error) -> Self {
        Self::from(crate::mac_error(path)(error))
    }
}

/// The URI of SQLite that opens the database file `path` read-only and immutable: SQLite
/// reads the file only, and makes no `-wal` or `-shm` file beside it. Each byte of the
/// path that is not a letter, a digit, or one of `-._~/:` is percent-encoded. A path of
/// Windows gets `/` as its separator and before its drive.
pub fn immutable_uri(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut uri = String::from("file:");
    if text.as_bytes().get(1) == Some(&b':') {
        uri.push('/');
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

/// `database` with `suffix` after its name: `vocab.db-wal`.
fn beside(database: &Path, suffix: &str) -> PathBuf {
    let mut name = database.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// A connection of [`open_for_reading`], with the copy that it reads, if there is one. It
/// derefs to its [`Connection`]. The connection closes before the copy goes.
#[derive(Debug)]
pub struct ReadConnection {
    // Declared first, so that it drops first.
    conn: Connection,
    _copy: Option<tempfile::TempDir>,
}

impl ReadConnection {
    /// True if the connection reads a copy on this computer: an error of SQLite is then an
    /// error of this computer ([`ReadError::of_copy`]).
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

/// A connection that reads the database file `database` of a device and changes no file of
/// the device (see the module). `flags` adds flags to the open of the device file, for
/// example `SQLITE_OPEN_NOFOLLOW`; the open of a copy never gets them, because the
/// temporary folder can be below a link (`/var` on macOS). `copy` copies one file of the
/// device to a file of the temporary folder, with the limits of its caller.
///
/// The connection of a copy is a read-write connection with `query_only`: it runs no SQL
/// write, and SQLite can still fold the changes into the copy. A copied `-journal` file
/// that names a super-journal gives [`ReadError::refused`], and SQLite does not open the
/// copy. A `-wal` or `-journal` file whose state does not read gives its error.
pub fn open_for_reading<E: ReadError>(
    database: &Path,
    flags: OpenFlags,
    mut copy: impl FnMut(&Path, &Path) -> Result<(), E>,
) -> Result<ReadConnection, E> {
    // The state of each file beside the database. A state that does not read is an error:
    // the read cannot know whether the file holds changes.
    let state = |suffix: &str| -> Result<Option<u64>, E> {
        let path = beside(database, suffix);
        match fs::symlink_metadata(&path) {
            Ok(meta) => Ok(Some(meta.len())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(E::from(crate::io_error(&path)(error))),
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
        )?;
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

/// The ends of the names of the files of a database: the database file, its `-wal` file,
/// and its `-journal` file. A copy takes them in this order. SQLite writes the old content
/// of a page into the `-journal` file before it changes the page in the database file, so a
/// `-journal` file that is copied later has the old content of each changed page of the
/// copied database file.
const SUFFIXES: [&str; 3] = ["", "-wal", "-journal"];

/// A copy of a database in a temporary folder of this computer. The folder goes with it.
struct DatabaseCopy {
    folder: tempfile::TempDir,
    database: PathBuf,
}

impl DatabaseCopy {
    /// Copies the files of `database` that are `there` (in the order of [`SUFFIXES`]) with
    /// `copy`.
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

    /// True if the copied `-journal` file names a super-journal. The check reads the copy,
    /// which SQLite opens next: no other program changes it between the check and the open.
    fn names_a_super_journal<E: ReadError>(&self) -> Result<bool, E> {
        let journal = beside(&self.database, "-journal");
        match names_a_super_journal(&journal) {
            Ok(named) => Ok(named),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(E::of_copy_file(&journal, error)),
        }
    }

    /// A read-write connection of the copy with `query_only`.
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

/// The most tries of [`open_copy_for_reading`], and the pause between two of them: 5
/// seconds in all. A change of a database takes some milliseconds. The tests of this crate
/// make each change themselves, so they pause for 1 millisecond.
const COPY_TRIES: u32 = 20;
const COPY_PAUSE: Duration = Duration::from_millis(if cfg!(test) { 1 } else { 250 });

/// The bytes at the start of a file that [`FileState`] keeps: the header of a database file
/// with its change counter, or the header of a `-wal` or `-journal` file with its random
/// numbers.
const HEADER_BYTES: u64 = 100;

/// What shows a change of a file of a database. The time alone is not enough: a file system
/// can give two changes the same time.
#[derive(PartialEq, Eq)]
struct FileState {
    size: u64,
    modified: Option<SystemTime>,
    header: Vec<u8>,
}

impl FileState {
    /// The state of the file `path`: `None` if there is no such file.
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

    /// The state of each file of `database`, in the order of [`SUFFIXES`].
    fn of_all<E: ReadError>(database: &Path) -> Result<[Option<FileState>; 3], E> {
        let mut states = [None, None, None];
        for (state, suffix) in states.iter_mut().zip(SUFFIXES) {
            let path = beside(database, suffix);
            *state = FileState::of(&path).map_err(|error| crate::io_error(&path)(error))?;
        }
        Ok(states)
    }
}

/// A connection that reads a copy of the database file `database` of another program of
/// this computer, which can change the database at any time. The connection reads one
/// committed state, also if the program changes the database later or stopped in the middle
/// of a change: SQLite folds a copied `-wal` file into the copy, and rolls the copy back
/// with a copied `-journal` file. It changes no file of the program and takes no lock.
///
/// `copy` copies one file, with the limits of its caller. If a file of the database changes
/// during the copy, or if the copied `-journal` file names a super-journal (a program
/// writes that name at the end of a change), the function pauses and copies again, at most
/// [`COPY_TRIES`] times. After the last try, a database that still changes gives `in_use`,
/// and a `-journal` file that still names a super-journal gives [`ReadError::refused`].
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
