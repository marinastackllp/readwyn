//! The read of a database of a device ([`open_for_reading`]).

use super::*;

#[derive(Debug)]
enum TestError {
    Sqlite,
    /// An error of a file of the device ([`DeviceError::Io`]).
    DeviceIo,
    DeviceInvalid,
    Refused,
    Copy,
}

impl ReadError for TestError {
    fn refused() -> TestError {
        TestError::Refused
    }

    fn of_copy(_: rusqlite::Error) -> TestError {
        TestError::Copy
    }
}

impl From<rusqlite::Error> for TestError {
    fn from(_: rusqlite::Error) -> TestError {
        TestError::Sqlite
    }
}

impl From<DeviceError> for TestError {
    fn from(error: DeviceError) -> TestError {
        match error {
            DeviceError::Io { .. } => TestError::DeviceIo,
            DeviceError::Invalid(_) => TestError::DeviceInvalid,
        }
    }
}

/// A `-journal` file whose state does not read: here its name is too long for the file
/// system, and its database name is not. The read cannot know whether the journal holds
/// changes, so it gives the error and reads nothing.
#[cfg(unix)]
#[test]
fn a_journal_whose_state_does_not_read_is_an_error() {
    let folder = tempfile::tempdir().unwrap();
    // 250 bytes: `-wal` gives a name of 254 bytes, and `-journal` one of 258, over the
    // limit of 255 bytes of the file systems of Linux and macOS.
    let database = folder.path().join("d".repeat(250));
    // An empty file is an empty database.
    fs::write(&database, b"").unwrap();
    let result = open_for_reading(&database, OpenFlags::empty(), |_, _| {
        Err::<(), _>(TestError::DeviceInvalid)
    });
    assert!(matches!(result, Err(TestError::DeviceIo)), "{result:?}");
}

/// A journal of `body` bytes, then the record that names the super-journal `name` with the
/// length `len`, as SQLite writes it.
fn journal_with(folder: &Path, body: &[u8], name: &[u8], len: u32) -> PathBuf {
    let path = folder.join("test.db-journal");
    let sum = name
        .iter()
        .fold(0u32, |sum, &b| sum.wrapping_add(u32::from(b)));
    let mut bytes = body.to_vec();
    bytes.extend_from_slice(name);
    bytes.extend_from_slice(&len.to_be_bytes());
    bytes.extend_from_slice(&sum.to_be_bytes());
    bytes.extend_from_slice(&JOURNAL_MAGIC);
    fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn only_a_journal_that_ends_with_a_name_of_a_super_journal_names_one() {
    let folder = tempfile::tempdir().unwrap();
    let body = [7u8; 512];
    let named = journal_with(folder.path(), &body, b"/tmp/x", 6);
    assert!(names_a_super_journal(&named).unwrap());
    // A length that SQLite does not read a name with is refused too: the check does not
    // copy the other rules of SQLite.
    let long = journal_with(folder.path(), &body, b"/tmp/x", 100_000);
    assert!(names_a_super_journal(&long).unwrap());
    let empty_name = journal_with(folder.path(), &body, b"", 0);
    assert!(!names_a_super_journal(&empty_name).unwrap());
    let plain = folder.path().join("plain.db-journal");
    fs::write(&plain, body).unwrap();
    assert!(!names_a_super_journal(&plain).unwrap());
    let short = folder.path().join("short.db-journal");
    fs::write(&short, JOURNAL_MAGIC).unwrap();
    assert!(!names_a_super_journal(&short).unwrap());
}

/// An error of SQLite at the open of the copy is an error of this computer: the caller
/// gets it through [`ReadError::of_copy`].
#[test]
fn an_error_of_sqlite_on_the_copy_is_an_error_of_the_copy() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("test.db");
    fs::write(&database, b"").unwrap();
    fs::write(beside(&database, "-wal"), [1u8; 32]).unwrap();
    // The copy of the database file is a folder: SQLite cannot open it.
    let result = open_for_reading(&database, OpenFlags::empty(), |from, to| {
        if from == database {
            fs::create_dir(to).unwrap();
        } else {
            fs::copy(from, to).unwrap();
        }
        Ok::<(), TestError>(())
    });
    assert!(matches!(result, Err(TestError::Copy)), "{result:?}");
}

/// A copy of one file for [`open_copy_for_reading`].
fn copied(from: &Path, to: &Path) -> Result<(), TestError> {
    fs::copy(from, to).map(drop).map_err(|_| TestError::Copy)
}

/// A database in the folder `folder` with one row, `first`.
fn database_with_a_row(folder: &Path) -> PathBuf {
    let database = folder.join("test.db");
    let conn = Connection::open(&database).unwrap();
    conn.execute_batch("CREATE TABLE t (word TEXT); INSERT INTO t VALUES ('first');")
        .unwrap();
    database
}

fn word(conn: &Connection) -> String {
    conn.query_row("SELECT word FROM t", [], |r| r.get(0))
        .unwrap()
}

/// Another program changes the database while the copy runs: the copy starts again, and
/// the connection reads the state after the change. A later change does not reach it.
#[test]
fn a_database_that_changes_during_the_copy_is_copied_again() {
    let folder = tempfile::tempdir().unwrap();
    let database = database_with_a_row(folder.path());
    let change = |word: &str| {
        let conn = Connection::open(&database).unwrap();
        conn.execute("UPDATE t SET word = ?1", [word]).unwrap();
    };
    let mut copies = 0;
    let conn = open_copy_for_reading(
        &database,
        |from, to| {
            copied(from, to)?;
            copies += 1;
            if copies == 1 {
                change("second");
            }
            Ok(())
        },
        || TestError::DeviceInvalid,
    )
    .unwrap();
    change("third");
    assert_eq!(word(&conn), "second");
    assert_eq!(copies, 2);
}

/// A program writes the name of a super-journal just before the end of a change, and its
/// journal goes with the change: the copy waits for it. A journal that stays is refused.
#[test]
fn a_copy_waits_for_a_journal_that_names_a_super_journal() {
    let folder = tempfile::tempdir().unwrap();
    let database = database_with_a_row(folder.path());
    let journal = journal_with(folder.path(), &[0u8; 512], b"/tmp/x", 6);
    assert_eq!(journal, beside(&database, "-journal"));
    let mut copies = 0;
    let conn = open_copy_for_reading(
        &database,
        |from, to| {
            copies += 1;
            // The program ends its change before the third copy of the database file.
            if copies == 5 {
                fs::remove_file(&journal).unwrap();
            }
            copied(from, to)
        },
        || TestError::DeviceInvalid,
    )
    .unwrap();
    assert_eq!(word(&conn), "first");

    journal_with(folder.path(), &[0u8; 512], b"/tmp/x", 6);
    let result = open_copy_for_reading(&database, copied, || TestError::DeviceInvalid);
    assert!(matches!(result, Err(TestError::Refused)), "{result:?}");
}

/// An error of the copy of a database that does not change is the error of the call, at
/// once.
#[test]
fn an_error_of_the_copy_is_not_tried_again() {
    let folder = tempfile::tempdir().unwrap();
    let database = database_with_a_row(folder.path());
    let mut copies = 0;
    let result = open_copy_for_reading(
        &database,
        |_, _| {
            copies += 1;
            Err(TestError::Copy)
        },
        || TestError::DeviceInvalid,
    );
    assert!(matches!(result, Err(TestError::Copy)), "{result:?}");
    assert_eq!(copies, 1);
}
