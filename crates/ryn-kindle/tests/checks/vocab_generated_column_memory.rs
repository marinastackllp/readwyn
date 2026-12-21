//! The test uses one row of 16 MB, so that it does not fill the memory of the host.

use std::path::PathBuf;

use rusqlite::Connection;
use ryn_kindle::KindleDevice;
use ryn_kindle::vocab::VOCAB_DB;

fn scratch(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ryn-kindle-hardening-{}-{test}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create the scratch folder");
    dir
}

/// The longest word that a real Vocabulary Builder can hold is far below this.
const MAX_WORD: usize = 1 << 20;

#[test]
fn sec_vocab_generated_column_does_not_amplify_memory() {
    let root = scratch("sec_vocab_generated_column_does_not_amplify_memory");
    let mount = root.join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).expect("create documents");
    std::fs::create_dir_all(mount.join("system/vocabulary")).expect("create vocabulary");
    let db = mount.join(VOCAB_DB);
    {
        let conn = Connection::open(&db).expect("create vocab.db");
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS WORDS (id TEXT PRIMARY KEY,
                 word TEXT GENERATED ALWAYS AS (hex(zeroblob(8000000))) VIRTUAL,
                 stem TEXT, lang TEXT, category INTEGER, timestamp INTEGER, profileid TEXT);
             CREATE TABLE IF NOT EXISTS LOOKUPS (id TEXT PRIMARY KEY, word_key TEXT,
                 book_key TEXT, dict_key TEXT, pos TEXT, usage TEXT, timestamp INTEGER);
             CREATE TABLE IF NOT EXISTS BOOK_INFO (id TEXT PRIMARY KEY, asin TEXT, guid TEXT,
                 lang TEXT,
                 title TEXT GENERATED ALWAYS AS (hex(zeroblob(8000000))) VIRTUAL,
                 authors TEXT);
             INSERT OR REPLACE INTO WORDS (id, stem, lang, category, timestamp, profileid)
                 VALUES ('en:x', 'x', 'en', 0, 100, '');
             INSERT OR REPLACE INTO LOOKUPS VALUES ('l1', 'en:x', 'b1', 'd', '', 'u', 100);
             INSERT OR REPLACE INTO BOOK_INFO (id, asin, guid, lang, authors)
                 VALUES ('b1', 'A1', 'Book:0000ABCD', 'en', 'Someone');",
        )
        .expect("write vocab.db");
    }
    let size = std::fs::metadata(&db).expect("vocab.db").len();
    assert!(
        size < 64 * 1024,
        "vocab.db is small ({size} bytes): any large value comes from the generated column"
    );

    let device = KindleDevice::at(&mount).expect("the folder is a Kindle");
    match device.read_words() {
        // A safe reader refuses the database or the row.
        Err(_) | Ok(None) => {}
        Ok(Some(words)) => {
            for w in &words {
                assert!(
                    w.text.len() <= MAX_WORD,
                    "read_words returned a word of {} bytes from a vocab.db of {size} bytes: \
                     SQLite evaluated the generated column WORDS.word, so a crafted file \
                     can make each row about 1 GB and exhaust memory",
                    w.text.len()
                );
            }
        }
    }
}
