#![no_main]

use std::io::Write;

use flate2::Compression;
use flate2::write::DeflateEncoder;
use libfuzzer_sys::fuzz_target;
use rusqlite::{Connection, params};
use ryn_dict::Dictionary;
use ryn_dict::wordnet::{FORMAT, WordNet};

const RECORDS: usize = 16;

fn deflate(data: &[u8]) -> Vec<u8> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::fast());
    if encoder.write_all(data).is_err() {
        return Vec::new();
    }
    encoder.finish().unwrap_or_default()
}

fn write_index(path: &std::path::Path, data: &[u8]) -> rusqlite::Result<()> {
    let db = Connection::open(path)?;
    db.execute_batch(
        "PRAGMA journal_mode = OFF;
         PRAGMA synchronous = OFF;
         CREATE TABLE meta (name TEXT PRIMARY KEY, value TEXT NOT NULL);
         CREATE TABLE entries (key TEXT NOT NULL, class TEXT NOT NULL, data BLOB NOT NULL);
         CREATE TABLE forms (key TEXT NOT NULL, word TEXT NOT NULL);
         CREATE INDEX entries_key ON entries (key);
         CREATE INDEX forms_key ON forms (key);
         INSERT INTO forms (key, word) VALUES ('worded', 'word');",
    )?;
    db.execute(
        "INSERT INTO meta (name, value) VALUES ('format', ?1), ('entries', '1')",
        params![FORMAT],
    )?;
    for (n, line) in data.split(|b| *b == b'\n').take(RECORDS).enumerate() {
        let key = if n % 2 == 0 { "word" } else { "up" };
        let class = if n % 4 < 2 { "n" } else { "v" };
        db.execute(
            "INSERT INTO entries (key, class, data) VALUES (?1, ?2, ?3)",
            params![key, class, deflate(line)],
        )?;
    }
    db.execute(
        "INSERT INTO entries (key, class, data) VALUES ('word', 'n', ?1)",
        params![data],
    )?;
    Ok(())
}

fuzz_target!(|data: &[u8]| {
    let dir = std::env::temp_dir().join(format!(
        "ryn-dict-fuzz-{}-wordnet_record",
        std::process::id()
    ));
    let folder = dir.join("WordNet");
    if std::fs::create_dir_all(&folder).is_err() {
        return;
    }
    let file = folder.join("wordnet.db");
    // An empty file is a new SQLite database: this overwrites the index of the last run.
    if std::fs::write(&file, b"").is_err() {
        return;
    }
    if write_index(&file, data).is_err() {
        return;
    }
    let dictionary = WordNet::new(&dir);
    if !dictionary.available() {
        return;
    }
    let _ = dictionary.entry("word");
    let _ = dictionary.entry("Word");
    let _ = dictionary.entry("WORD");
    let _ = dictionary.entry("word up");
    let _ = dictionary.entry("word my up");
    let _ = dictionary.entry("worded");
    let _ = dictionary.entry("words");
    let paragraph = "They worded up their words, Word.";
    for position in [5, 12, 16, 22, 29, 33] {
        let _ = dictionary.look_up(paragraph, position);
    }
});
