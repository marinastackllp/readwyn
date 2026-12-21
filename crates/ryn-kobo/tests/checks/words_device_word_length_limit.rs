use std::fs;

use ryn_kobo::KoboDevice;

/// A bound far above a real word or phrase of My Words.
const MAX_WORD_BYTES: usize = 64 * 1024;

#[test]
fn sec_read_words_limits_the_length_of_a_device_word() {
    let root = std::env::temp_dir().join(format!(
        "ryn-kobo-sec-s30-1-{}-read-words",
        std::process::id()
    ));
    let mount = root.join("KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    let database = mount.join(".kobo/KoboReader.sqlite");
    let _ = fs::remove_file(&database);
    {
        let conn = rusqlite::Connection::open(&database).unwrap();
        // A database without a `content` table that reads is no database of a Kobo: the
        // app refuses it (`docs/security.md`, "A connected Kobo or Kindle").
        conn.execute_batch(
            "CREATE TABLE content (
                 ContentID TEXT NOT NULL,
                 ContentType TEXT NOT NULL,
                 BookID TEXT,
                 Title TEXT,
                 Attribution TEXT,
                 DateLastRead TEXT,
                 ReadStatus INT,
                 ___PercentRead INTEGER,
                 TimeSpentReading INT,
                 RestOfBookEstimate INT,
                 VolumeIndex INTEGER,
                 FirstTimeReading BOOL,
                 PRIMARY KEY(ContentID)
             );
             CREATE TABLE WordList (
                 Text TEXT NOT NULL,
                 VolumeId TEXT,
                 DictSuffix TEXT,
                 DateCreated TEXT,
                 PRIMARY KEY(Text)
             );",
        )
        .unwrap();
        let volume = "file:///mnt/onboard/Books/A - B.kepub.epub";
        conn.execute(
            "INSERT INTO WordList (Text, VolumeId, DictSuffix, DateCreated)
             VALUES (?1, ?2, '-en', '2026-01-09T20:47:22Z')",
            rusqlite::params!["perfunctory", volume],
        )
        .unwrap();
        // 8 MB of text in one row: SQLite allows up to 1,000,000,000 bytes.
        let huge = "w".repeat(8 * 1024 * 1024);
        conn.execute(
            "INSERT INTO WordList (Text, VolumeId, DictSuffix, DateCreated)
             VALUES (?1, ?2, '-en', '2026-01-09T20:48:00Z')",
            rusqlite::params![huge, volume],
        )
        .unwrap();
    }
    let kobo = KoboDevice {
        mount,
        name: "Kobo".to_owned(),
        card: None,
    };

    let words = kobo
        .read_words()
        .expect("read_words failed")
        .expect("the WordList table exists");

    assert!(
        words.iter().any(|w| w.text == "perfunctory"),
        "read_words lost the normal word: {:?}",
        words.iter().map(|w| w.text.len()).collect::<Vec<_>>()
    );
    for word in &words {
        assert!(
            word.text.len() <= MAX_WORD_BYTES,
            "read_words returned a device word of {} bytes; Device -> Readwyn would save \
             it in full in the words log",
            word.text.len()
        );
    }
}
