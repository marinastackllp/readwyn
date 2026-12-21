use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::Timestamp;
use ryn_kindle::vocab::VOCAB_DB;
use ryn_kindle::{KindleDevice, KindleError};

const SCHEMA: &str = "CREATE TABLE WORDS (id TEXT PRIMARY KEY, word TEXT, stem TEXT, lang TEXT,
         category INTEGER, timestamp INTEGER, profileid TEXT);
     CREATE TABLE LOOKUPS (id TEXT PRIMARY KEY, word_key TEXT, book_key TEXT,
         dict_key TEXT, pos TEXT, usage TEXT, timestamp INTEGER);
     CREATE TABLE BOOK_INFO (id TEXT PRIMARY KEY, asin TEXT, guid TEXT, lang TEXT,
         title TEXT, authors TEXT);";

/// A Kindle of firmware 5 at `root/Kindle`, with an empty folder of the Vocabulary
/// Builder.
fn kindle(root: &Path) -> PathBuf {
    let mount = root.join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    mount
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn mut_words_without_lookups_are_no_vocabulary_builder() {
    let root = tempfile::tempdir().unwrap();
    let mount = kindle(root.path());
    let conn = rusqlite::Connection::open(mount.join(VOCAB_DB)).unwrap();
    conn.execute_batch(
        "CREATE TABLE WORDS (id TEXT PRIMARY KEY, word TEXT, timestamp INTEGER);
         INSERT INTO WORDS VALUES ('en:sere', 'sere', 100);",
    )
    .unwrap();
    drop(conn);
    let device = KindleDevice::at(&mount).unwrap();
    let result = device.read_words();
    assert!(matches!(result, Ok(None)), "{result:?}");
}

#[test]
fn mut_a_lookup_at_time_zero_has_no_time() {
    let root = tempfile::tempdir().unwrap();
    let mount = kindle(root.path());
    let conn = rusqlite::Connection::open(mount.join(VOCAB_DB)).unwrap();
    conn.execute_batch(SCHEMA).unwrap();
    conn.execute_batch(
        "INSERT INTO WORDS VALUES ('en:sere', 'sere', 'sere', 'en', 0, 0, '');
         INSERT INTO WORDS VALUES ('en:arid', 'arid', 'arid', 'en', 0, 100, '');
         INSERT INTO LOOKUPS VALUES ('l1', 'en:sere', 'b1', 'd', '', 'x', 0);
         INSERT INTO LOOKUPS VALUES ('l2', 'en:arid', 'b1', 'd', '', 'y', 100);",
    )
    .unwrap();
    drop(conn);
    let device = KindleDevice::at(&mount).unwrap();
    let words = device.read_words().unwrap().unwrap();
    assert_eq!(words.len(), 2);
    assert_eq!(words[0].text, "sere");
    assert_eq!(words[0].created, None);
    assert_eq!(words[1].text, "arid");
    assert_eq!(words[1].created, Some(Timestamp(100)));
}

/// A database in WAL mode is read with a connection that removes the `-wal` and `-shm`
/// files when it closes: the folder holds only the database afterwards.
#[test]
fn mut_a_database_in_wal_mode_leaves_no_files() {
    let root = tempfile::tempdir().unwrap();
    let mount = kindle(root.path());
    let path = mount.join(VOCAB_DB);
    let conn = rusqlite::Connection::open(&path).unwrap();
    let mode: String = conn
        .query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode.to_ascii_lowercase(), "wal");
    conn.execute_batch(SCHEMA).unwrap();
    conn.execute_batch(
        "INSERT INTO WORDS VALUES ('en:sere', 'sere', 'sere', 'en', 0, 100, '');
         INSERT INTO LOOKUPS VALUES ('l1', 'en:sere', 'b1', 'd', '', 'x', 100);",
    )
    .unwrap();
    drop(conn);
    let folder = path.parent().unwrap().to_owned();
    assert_eq!(names(&folder), ["vocab.db"]);
    let device = KindleDevice::at(&mount).unwrap();
    let words = device.read_words().unwrap().unwrap();
    assert_eq!(words.len(), 1);
    assert_eq!(words[0].text, "sere");
    assert_eq!(names(&folder), ["vocab.db"]);
}

#[test]
fn mut_a_file_that_is_not_a_database_gives_its_error() {
    let root = tempfile::tempdir().unwrap();
    let mount = kindle(root.path());
    fs::write(mount.join(VOCAB_DB), vec![b'x'; 4096]).unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    match device.read_words() {
        Err(KindleError::Database(rusqlite::Error::SqliteFailure(e, _))) => {
            assert_eq!(e.code, rusqlite::ErrorCode::NotADatabase, "{e:?}");
        }
        other => panic!("expected the error 'not a database', got {other:?}"),
    }
}
