use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_kindle::KindleDevice;
use ryn_kindle::vocab::VOCAB_DB;

/// A Kindle of firmware 5 whose `vocab.db` the SQL `sql` makes.
fn device_with_vocab(sql: &str) -> (tempfile::TempDir, KindleDevice) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).unwrap();
    std::fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    let conn = rusqlite::Connection::open(mount.join(VOCAB_DB)).unwrap();
    conn.execute_batch(sql).unwrap();
    drop(conn);
    let device = KindleDevice::at(&mount).unwrap();
    (root, device)
}

/// The tables of the Vocabulary Builder, with `word` a generated column whose value is
/// `expression`, and `rows` words, each with one lookup. The file is a few pages: a
/// generated column keeps only its expression in the schema, not its value.
fn generated_word_sql(expression: &str, rows: u32) -> String {
    format!(
        "CREATE TABLE WORDS (id TEXT PRIMARY KEY,
             word TEXT GENERATED ALWAYS AS ({expression}) VIRTUAL,
             timestamp INTEGER);
         CREATE TABLE LOOKUPS (id TEXT PRIMARY KEY, word_key TEXT, book_key TEXT,
             timestamp INTEGER);
         INSERT INTO WORDS (id, timestamp)
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {rows})
             SELECT 'w' || i, i FROM n;
         INSERT INTO LOOKUPS (id, word_key, book_key, timestamp)
             SELECT 'l' || id, id, 'b', timestamp FROM WORDS;"
    )
}

#[test]
fn fuzz_vocab_db_with_an_expensive_generated_word_ends_in_time() {
    let sql = generated_word_sql("substr(printf('%.*c', 400000000, 'x'), 1, 4)", 600);
    let (root, device) = device_with_vocab(&sql);
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        let result = device.read_words().map(|words| words.map(|w| w.len()));
        let _ = send.send(result.is_ok());
        drop(root);
    });
    assert!(
        receive.recv_timeout(Duration::from_secs(10)).is_ok(),
        "read_words did not end within 10 s on a vocab.db of a few kilobytes"
    );
}

#[test]
fn fuzz_vocab_db_with_a_huge_generated_word_is_bounded() {
    let sql = generated_word_sql("printf('%.*c', 100000000, 'x')", 1);
    let (_root, device) = device_with_vocab(&sql);
    match device.read_words() {
        Err(_) => {}
        Ok(None) => {}
        Ok(Some(words)) => {
            let longest = words.iter().map(|w| w.text.len()).max().unwrap_or(0);
            assert!(
                longest <= 1 << 20,
                "read_words kept a word of {longest} bytes from a vocab.db of a few kilobytes"
            );
        }
    }
}
