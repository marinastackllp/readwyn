use rusqlite::Connection;

use super::*;

const TABLES: &str = "
    CREATE TABLE WORDS (id TEXT PRIMARY KEY NOT NULL, word TEXT, stem TEXT, lang TEXT,
        category INTEGER DEFAULT 0, timestamp INTEGER DEFAULT 0, profileid TEXT);
    CREATE TABLE LOOKUPS (id TEXT PRIMARY KEY NOT NULL, word_key TEXT, book_key TEXT,
        dict_key TEXT, pos TEXT, usage TEXT, timestamp INTEGER DEFAULT 0);
    CREATE TABLE BOOK_INFO (id TEXT PRIMARY KEY NOT NULL, asin TEXT, guid TEXT, lang TEXT,
        title TEXT, authors TEXT);";

fn device_with(sql: &str) -> (tempfile::TempDir, KindleDevice) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).unwrap();
    std::fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    let conn = Connection::open(mount.join(VOCAB_DB)).unwrap();
    conn.execute_batch(TABLES).unwrap();
    conn.execute_batch(sql).unwrap();
    drop(conn);
    let device = KindleDevice::at(&mount).unwrap();
    (root, device)
}

#[test]
fn a_word_that_is_not_utf8_is_left_out_and_the_others_stay() {
    let (_root, device) = device_with(
        "INSERT INTO WORDS (id, word, timestamp) VALUES
            ('en:cut', CAST(X'7469646Fc3' AS TEXT), 1700000000000),
            ('en:over', CAST(X'73C0AF6C617368' AS TEXT), 1700000000001),
            ('en:fine', 'harbor', 1700000000002);
         INSERT INTO LOOKUPS (id, word_key, book_key, timestamp) VALUES
            ('l1', 'en:cut', 'b1', 1700000000000),
            ('l2', 'en:over', 'b1', 1700000000001),
            ('l3', 'en:fine', CAST(X'6231EDA080' AS TEXT), 1700000000002);",
    );
    let words = device.read_words().unwrap().unwrap();
    let texts: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
    assert_eq!(texts, ["harbor"]);
}

#[test]
fn a_time_that_is_no_integer_of_a_real_date_is_unknown() {
    let (_root, device) = device_with(
        "INSERT INTO WORDS (id, word, timestamp) VALUES
            ('en:max', 'max', 9223372036854775807), ('en:min', 'min', -9223372036854775808),
            ('en:zero', 'zero', 0), ('en:null', 'null', NULL), ('en:real', 'real', 1.5e300),
            ('en:soon', 'soon', 'soon'), ('en:fine', 'fine', 1700000000000);
         INSERT INTO LOOKUPS (id, word_key, book_key, timestamp) VALUES
            ('l1', 'en:max', 'b1', 9223372036854775807),
            ('l2', 'en:min', 'b1', -9223372036854775808),
            ('l3', 'en:zero', 'b1', 0), ('l4', 'en:null', 'b1', NULL),
            ('l5', 'en:real', 'b1', 1.5e300),
            ('l6', 'en:soon', 'b1', 'soon'), ('l7', 'en:fine', 'b1', 1700000000000);
         INSERT INTO BOOK_INFO (id, asin, guid, title) VALUES
            ('b1', 'B000000000', 'CR!X:ffffffffff', 'Harbor');",
    );
    let words = device.read_words().unwrap().unwrap();
    assert_eq!(words.len(), 7);
    for word in &words {
        let expected = (word.text == "fine").then_some(Timestamp(1_700_000_000_000));
        assert_eq!(word.created, expected, "{}", word.text);
    }
}

#[test]
fn a_table_with_a_generated_column_is_an_error_and_computes_nothing() {
    let (_root, device) = device_with(
        "DROP TABLE WORDS;
         CREATE TABLE WORDS (id TEXT PRIMARY KEY NOT NULL, word TEXT, timestamp INTEGER,
            heavy INTEGER GENERATED ALWAYS AS (length(hex(zeroblob(100000000)))) VIRTUAL);
         INSERT INTO WORDS (id, word, timestamp) VALUES ('en:tide', 'tide', 1);
         INSERT INTO LOOKUPS (id, word_key, book_key, timestamp)
            VALUES ('l1', 'en:tide', 'b1', 1);",
    );
    assert!(device.read_words().is_err());
}

#[test]
fn a_file_that_is_not_sqlite_is_an_error_and_keeps_its_bytes() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).unwrap();
    std::fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    let json = br#"{"WORDS":[{"id":"en:tide","word":"tide"}],"LOOKUPS":[],"BOOK_INFO":[]}"#;
    std::fs::write(mount.join(VOCAB_DB), json).unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    assert!(device.read_words().is_err());
    assert_eq!(std::fs::read(mount.join(VOCAB_DB)).unwrap(), json);
}

#[test]
fn a_damaged_database_is_an_error() {
    let (root, device) = device_with(
        "INSERT INTO WORDS (id, word, timestamp) VALUES ('en:tide', 'tide', 1);
         INSERT INTO LOOKUPS (id, word_key, book_key, timestamp)
            VALUES ('l1', 'en:tide', 'b1', 1);",
    );
    let path = root.path().join("Kindle").join(VOCAB_DB);
    let mut bytes = std::fs::read(&path).unwrap();
    for byte in bytes.iter_mut().skip(4_096).take(100) {
        *byte = 0xFF;
    }
    std::fs::write(&path, bytes).unwrap();
    assert!(device.read_words().is_err());
}

#[cfg(unix)]
#[test]
fn a_database_behind_a_link_is_not_read() {
    let (root, device) = device_with(
        "INSERT INTO WORDS (id, word, timestamp) VALUES ('en:zephyrous', 'zephyrous', 1);
         INSERT INTO LOOKUPS (id, word_key, book_key, timestamp)
            VALUES ('l1', 'en:zephyrous', 'b1', 1);",
    );
    let outside = root.path().join("outside.db");
    let path = device.mount.join(VOCAB_DB);
    std::fs::rename(&path, &outside).unwrap();
    std::os::unix::fs::symlink(&outside, &path).unwrap();
    assert!(device.read_words().is_err());
}
