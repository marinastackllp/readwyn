use std::fs;
use std::path::{Path, PathBuf};

use ryn_kindle::KindleDevice;
use ryn_kindle::vocab::VOCAB_DB;

fn kindle(root: &Path) -> PathBuf {
    let mount = root.join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    mount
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
