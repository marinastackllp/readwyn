use ryn_kindle::KindleDevice;
use ryn_kindle::vocab::VOCAB_DB;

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

#[test]
fn mut_final_the_same_plain_table_without_a_generated_column_is_read() {
    let sql = "CREATE TABLE WORDS (id TEXT PRIMARY KEY, word TEXT, timestamp INTEGER);
         CREATE TABLE LOOKUPS (id TEXT PRIMARY KEY, word_key TEXT, book_key TEXT,
             timestamp INTEGER);
         INSERT INTO WORDS VALUES ('1', 'w1', 100);
         INSERT INTO LOOKUPS VALUES ('l1', '1', 'b', 100);";
    let (_root, device) = device_with_vocab(sql);
    let words = device
        .read_words()
        .expect("the database is valid")
        .expect("the tables are there");
    assert_eq!(words.len(), 1);
    assert_eq!(words[0].text, "w1");
}
