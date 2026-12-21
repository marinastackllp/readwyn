use super::*;
use serde_json::json;

/// A Kobo volume with a database in WAL mode, a sent book, and a book folder.
fn kobo() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join(".kobo")).unwrap();
    std::fs::create_dir_all(root.path().join("Readwyn")).unwrap();
    std::fs::write(
        root.path().join("Readwyn/The Quiet Harbour.kepub.epub"),
        b"book",
    )
    .unwrap();
    let db = Connection::open(root.path().join(KOBO_DATABASE)).unwrap();
    db.execute_batch(
        "PRAGMA journal_mode=WAL;
         CREATE TABLE content(ContentID TEXT, Title TEXT, ContentType INTEGER);
         INSERT INTO content VALUES ('file:///mnt/onboard/Readwyn/The Quiet Harbour.kepub.epub', 'The Quiet Harbour', 6);",
    )
    .unwrap();
    drop(db);
    root
}

#[test]
fn the_sql_of_a_journey_reads_the_kobo_database_and_the_files() {
    let root = kobo();
    let seen = check(
        root.path(),
        Kind::Kobo,
        "SELECT Title FROM content WHERE ContentType = 6",
        &json!([["The Quiet Harbour"]]),
    )
    .unwrap();
    assert!(seen.contains("main: integrity ok"), "{seen}");
    let sizes = check(
        root.path(),
        Kind::Kobo,
        "SELECT path, size FROM files WHERE path LIKE 'Readwyn/%'",
        &json!([["Readwyn/The Quiet Harbour.kepub.epub", 4]]),
    );
    assert!(sizes.is_ok(), "{sizes:?}");
    // The check wrote nothing beside the database.
    let names: Vec<String> = std::fs::read_dir(root.path().join(".kobo"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["KoboReader.sqlite"]);
}

#[test]
fn other_rows_are_a_fault_of_the_app_with_both_values() {
    let root = kobo();
    let wrong = check(
        root.path(),
        Kind::Kobo,
        "SELECT count(*) FROM content",
        &json!([[2]]),
    );
    assert_eq!(
        wrong,
        Err(Wrong::App(
            "\"SELECT count(*) FROM content\" gave [[1]], not [[2]]".into()
        ))
    );
}

#[test]
fn a_kobo_without_its_database_and_a_statement_that_writes_fail() {
    let root = kobo();
    let write = check(root.path(), Kind::Kobo, "DELETE FROM content", &json!([]));
    assert!(
        matches!(&write, Err(Wrong::App(e)) if e.contains("only reads")),
        "{write:?}"
    );
    let empty = tempfile::tempdir().unwrap();
    let none = check(empty.path(), Kind::Kobo, "SELECT 1", &json!([[1]]));
    assert!(
        matches!(&none, Err(Wrong::App(e)) if e.contains("no .kobo")),
        "{none:?}"
    );
}

#[test]
fn a_broken_database_fails_its_integrity_check() {
    let root = kobo();
    let path = root.path().join(KOBO_DATABASE);
    let db = Connection::open(&path).unwrap();
    db.execute_batch("PRAGMA journal_mode=DELETE; CREATE INDEX titles ON content(Title);")
        .unwrap();
    let pages: i64 = db.query_row("PRAGMA page_count", [], |r| r.get(0)).unwrap();
    drop(db);
    // The last page holds the index: zeros in its middle break it.
    let mut bytes = std::fs::read(&path).unwrap();
    let page = bytes.len() / usize::try_from(pages).unwrap();
    let last = bytes.len() - page;
    bytes[last + 8..last + page / 2].fill(0xff);
    std::fs::write(&path, bytes).unwrap();
    let broken = check(root.path(), Kind::Kobo, "SELECT 1", &json!([[1]]));
    assert!(
        matches!(&broken, Err(Wrong::App(e)) if e.contains("integrity_check")),
        "{broken:?}"
    );
}

#[test]
fn a_kindle_has_its_files_and_its_words_as_the_schema_main() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("documents")).unwrap();
    std::fs::write(root.path().join("documents/Emma.mobi"), b"mobi").unwrap();
    let files_only = check(
        root.path(),
        Kind::Kindle,
        "SELECT path FROM files",
        &json!([["documents/Emma.mobi"]]),
    );
    assert!(files_only.is_ok(), "{files_only:?}");
    std::fs::create_dir_all(root.path().join("system/vocabulary")).unwrap();
    let words = Connection::open(root.path().join(KINDLE_WORDS)).unwrap();
    words
        .execute_batch("CREATE TABLE WORDS(word TEXT); INSERT INTO WORDS VALUES ('harbour');")
        .unwrap();
    drop(words);
    let seen = check(
        root.path(),
        Kind::Kindle,
        "SELECT word FROM WORDS",
        &json!([["harbour"]]),
    )
    .unwrap();
    assert!(seen.contains("main: integrity ok"), "{seen}");
}

#[test]
fn the_changes_of_a_leftover_wal_count_and_the_e_reader_keeps_its_files() {
    let root = kobo();
    let path = root.path().join(KOBO_DATABASE);
    // A writer that keeps its connection open leaves its changes in the -wal file.
    let writer = Connection::open(&path).unwrap();
    writer
        .execute_batch(
            "PRAGMA wal_autocheckpoint=0;
             INSERT INTO content VALUES ('file:///mnt/onboard/Readwyn/Emma.kepub.epub', 'Emma', 6);",
        )
        .unwrap();
    let volume = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(volume.path().join(".kobo")).unwrap();
    for name in ["KoboReader.sqlite", "KoboReader.sqlite-wal"] {
        std::fs::copy(
            root.path().join(".kobo").join(name),
            volume.path().join(".kobo").join(name),
        )
        .unwrap();
    }
    drop(writer);
    let wal = volume.path().join(".kobo/KoboReader.sqlite-wal");
    let before = std::fs::read(&wal).unwrap();
    assert!(!before.is_empty());
    let seen = check(
        volume.path(),
        Kind::Kobo,
        "SELECT count(*) FROM content WHERE ContentType = 6",
        &json!([[2]]),
    );
    assert!(seen.is_ok(), "{seen:?}");
    // The read went through a copy: the files of the e-reader are as they were.
    assert_eq!(std::fs::read(&wal).unwrap(), before);
    let mut names: Vec<String> = std::fs::read_dir(volume.path().join(".kobo"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["KoboReader.sqlite", "KoboReader.sqlite-wal"]);
}

#[test]
fn a_leftover_rollback_journal_rolls_back_in_the_copy_and_the_e_reader_keeps_its_files() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join(".kobo")).unwrap();
    let path = root.path().join(KOBO_DATABASE);
    let db = Connection::open(&path).unwrap();
    db.execute_batch(
        "PRAGMA journal_mode=DELETE;
         CREATE TABLE content(ContentID TEXT, Title TEXT, ContentType INTEGER);
         INSERT INTO content VALUES ('file:///mnt/onboard/Readwyn/A.kepub.epub', 'A', 6);",
    )
    .unwrap();
    let committed = std::fs::read(&path).unwrap();
    // A writer that stops in a transaction: a small cache writes the changed pages into the
    // database file, after the old pages went into the -journal file. The rows of a second
    // table push the root page of `content` out of the cache, so the database file alone
    // does not give the committed rows.
    db.execute_batch(
        "PRAGMA cache_size=1;
         BEGIN;
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20000)
         INSERT INTO content SELECT 'file:///mnt/onboard/Readwyn/' || i, 'Book ' || i || printf('%.200c', 'x'), 6 FROM n;
         CREATE TABLE other(x TEXT);
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20000)
         INSERT INTO other SELECT printf('%.200c', 'y') FROM n;",
    )
    .unwrap();
    let volume = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(volume.path().join(".kobo")).unwrap();
    for name in ["KoboReader.sqlite", "KoboReader.sqlite-journal"] {
        std::fs::copy(
            root.path().join(".kobo").join(name),
            volume.path().join(".kobo").join(name),
        )
        .unwrap();
    }
    drop(db);
    let journal = volume.path().join(".kobo/KoboReader.sqlite-journal");
    let before = (
        std::fs::read(volume.path().join(KOBO_DATABASE)).unwrap(),
        std::fs::read(&journal).unwrap(),
    );
    assert!(!before.1.is_empty());
    // A rollback changes the rows only if SQLite spilled pages of the transaction into the
    // database file: else the check sees one book also without a rollback.
    assert!(before.0 != committed, "no page was spilled");
    let alone = tempfile::tempdir().unwrap();
    std::fs::write(alone.path().join("KoboReader.sqlite"), &before.0).unwrap();
    let alone = Connection::open(alone.path().join("KoboReader.sqlite")).unwrap();
    let books = alone.query_row(
        "SELECT count(*) FROM content WHERE ContentType = 6",
        [],
        |row| row.get::<_, i64>(0),
    );
    assert!(
        !matches!(books, Ok(1)),
        "the database file alone gives the committed rows"
    );
    // The e-reader rolls the transaction back at its next start: the check sees one book.
    let seen = check(
        volume.path(),
        Kind::Kobo,
        "SELECT count(*) FROM content WHERE ContentType = 6",
        &json!([[1]]),
    );
    assert!(seen.is_ok(), "{seen:?}");
    // The rollback happened in the copy: the files of the e-reader are as they were.
    let after = (
        std::fs::read(volume.path().join(KOBO_DATABASE)).unwrap(),
        std::fs::read(&journal).unwrap(),
    );
    assert!(after == before, "the files of the e-reader changed");
}

/// A ZIP file with one stored entry of `text`.
fn zip_of(text: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut out = std::io::Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut out);
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    writer.start_file("mimetype", stored).unwrap();
    writer.write_all(text).unwrap();
    writer.finish().unwrap();
    out.into_inner()
}

/// A Palm database of a PalmDOC book with `texts` text records.
fn palm_of(texts: usize) -> Vec<u8> {
    // Record 0 (a PalmDOC header without compression), `texts` text records of 100 bytes,
    // and the end-of-file record.
    let mut record0 = vec![0u8; 16];
    record0[..2].copy_from_slice(&1u16.to_be_bytes());
    record0[4..8].copy_from_slice(&u32::try_from(texts * 100).unwrap().to_be_bytes());
    record0[8..10].copy_from_slice(&u16::try_from(texts).unwrap().to_be_bytes());
    record0[10..12].copy_from_slice(&4096u16.to_be_bytes());
    let mut records = vec![record0];
    records.extend((0..texts).map(|_| vec![b'a'; 100]));
    records.push(b"\xe9\x8e\r\n".to_vec());
    let header = 78 + records.len() * 8 + 2;
    let mut bytes = vec![0u8; header];
    bytes[..5].copy_from_slice(b"Quiet");
    bytes[60..68].copy_from_slice(b"BOOKMOBI");
    bytes[76..78].copy_from_slice(&u16::try_from(records.len()).unwrap().to_be_bytes());
    for (index, record) in records.iter().enumerate() {
        let start = u32::try_from(bytes.len()).unwrap();
        bytes[78 + index * 8..82 + index * 8].copy_from_slice(&start.to_be_bytes());
        bytes.extend_from_slice(record);
    }
    bytes
}

#[test]
fn a_whole_book_is_ok_and_a_cut_or_changed_book_names_its_fault() {
    let root = tempfile::tempdir().unwrap();
    let whole = zip_of(b"application/epub+zip");
    std::fs::write(root.path().join("a.kepub.epub"), &whole).unwrap();
    assert_eq!(whole_book(root.path(), "a.kepub.epub"), "ok");
    // The first half of the bytes, as a send that stopped.
    std::fs::write(root.path().join("half.epub"), &whole[..whole.len() / 2]).unwrap();
    assert!(whole_book(root.path(), "half.epub").contains("ZIP directory"));
    // One changed byte of the stored entry: its CRC-32 does not hold.
    let mut changed = whole.clone();
    let at = changed.windows(4).position(|w| w == b"appl").unwrap();
    changed[at] = b'A';
    std::fs::write(root.path().join("changed.epub"), &changed).unwrap();
    assert!(whole_book(root.path(), "changed.epub").contains("mimetype"));

    let mobi = palm_of(2);
    std::fs::write(root.path().join("b.mobi"), &mobi).unwrap();
    assert_eq!(whole_book(root.path(), "b.mobi"), "ok");
    std::fs::write(root.path().join("half.mobi"), &mobi[..mobi.len() / 2]).unwrap();
    assert!(whole_book(root.path(), "half.mobi").contains("BadRecord"));
    // The right length, and the last 150 bytes are zero: a send that wrote only a part.
    let mut zeroed = mobi.clone();
    let tail = zeroed.len() - 150;
    zeroed[tail..].fill(0);
    std::fs::write(root.path().join("zeroed.mobi"), &zeroed).unwrap();
    assert!(whole_book(root.path(), "zeroed.mobi").contains("end-of-file record"));
    // Record 0 names more text than the text records give.
    let mut long = mobi.clone();
    let at = 78 + 4 * 8 + 2 + 4;
    long[at..at + 4].copy_from_slice(&500u32.to_be_bytes());
    std::fs::write(root.path().join("long.mobi"), &long).unwrap();
    assert_eq!(
        whole_book(root.path(), "long.mobi"),
        "the text records give 200 bytes, and record 0 names 500"
    );

    assert!(whole_book(root.path(), "missing.epub").contains("missing.epub"));
    assert!(whole_book(root.path(), "notes.txt").contains("no check"));
    assert!(whole_book(root.path(), "../a.kepub.epub").contains("no path"));
}

#[test]
fn the_sql_of_a_journey_calls_whole_book() {
    let root = kobo();
    std::fs::write(
        root.path().join("Readwyn/The Quiet Harbour.kepub.epub"),
        zip_of(b"application/epub+zip"),
    )
    .unwrap();
    let seen = check(
        root.path(),
        Kind::Kobo,
        "SELECT whole_book(path) FROM files WHERE path LIKE '%.epub'",
        &json!([["ok"]]),
    );
    assert!(seen.is_ok(), "{seen:?}");
}

#[test]
fn a_left_temp_file_names_itself() {
    let root = kobo();
    let sql = "SELECT path FROM files WHERE path LIKE '%.tmp'";
    assert!(check(root.path(), Kind::Kobo, sql, &json!([])).is_ok());
    std::fs::write(root.path().join("Readwyn/book.kepub.epub.tmp"), b"half").unwrap();
    let seen = format!("{:?}", check(root.path(), Kind::Kobo, sql, &json!([])));
    assert!(seen.contains("Readwyn/book.kepub.epub.tmp"), "{seen}");
}

/// `file_text` gives the text of a file of the volume, `NULL` for a missing file, and an
/// error for a path out of the volume or bytes that are no text. The JSON functions of
/// SQLite read a JSON file from it.
#[test]
fn the_sql_of_a_journey_reads_the_text_of_a_file() {
    let root = kobo();
    std::fs::create_dir_all(root.path().join("system")).unwrap();
    std::fs::write(
        root.path().join("system/collections.json"),
        r##"{"Tamil@en-US": {"items": ["#a", "#b"], "lastAccess": 1}}"##,
    )
    .unwrap();
    let seen = check(
        root.path(),
        Kind::Kobo,
        "SELECT json_array_length(json_extract(file_text('system/collections.json'), '$.\"Tamil@en-US\".items')), file_text('system/none.json') IS NULL",
        &json!([[2, 1]]),
    );
    assert!(seen.is_ok(), "{seen:?}");
    for wrong in ["../outside", "/etc/passwd", ""] {
        let error = file_text(root.path(), wrong).unwrap_err();
        assert!(
            error.contains("is no path in the volume"),
            "{wrong}: {error}"
        );
    }
    std::fs::write(root.path().join("system/bytes"), [0xff, 0xfe, 0x00]).unwrap();
    let error = check(
        root.path(),
        Kind::Kobo,
        "SELECT file_text('system/bytes')",
        &json!([[null]]),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("is not UTF-8 text"),
        "{error:?}"
    );
}
