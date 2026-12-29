use super::*;
use ryn_fixtures::kobo::{KoboBook, write_device};

fn sqlite_error(code: i32) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None)
}

#[test]
fn the_message_of_a_kobo_that_is_still_adding_books_names_the_files() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, &[KoboBook::new("Books/A - B.kepub.epub", "B", "A")]);
    fs::create_dir_all(mount.join("Books")).unwrap();
    fs::write(mount.join("Books/Not Added Yet.epub"), b"x").unwrap();
    fs::write(mount.join("Books/Also New.kepub.epub"), b"x").unwrap();
    let device = crate::detect(root.path()).remove(0);
    assert_eq!(
        device.books_being_added().unwrap(),
        ["Books/Also New.kepub.epub", "Books/Not Added Yet.epub"]
    );
    let write = DeviceWrite {
        word_deletes: vec!["word".into()],
        ..DeviceWrite::default()
    };
    let error = device
        .write_annotations(&write, &root.path().join("backups"), Timestamp(0))
        .unwrap_err()
        .to_string();
    assert!(error.contains("Books/Not Added Yet.epub"), "{error}");
    assert!(error.contains("Books/Also New.kepub.epub"), "{error}");
}

#[test]
fn a_message_names_at_most_some_files_and_counts_them_all() {
    let files: Vec<String> = (1..=12).map(|i| format!("Books/{i:02}.epub")).collect();
    let text = still_adding("Kobo", &files, false).to_string();
    assert!(text.contains("Books/01.epub"), "{text}");
    assert!(!text.contains("Books/12.epub"), "{text}");
    assert!(text.contains(", …"), "{text}");
    assert!(text.contains("12"), "{text}");
    let text = still_adding("Kobo", &files[..5], false).to_string();
    assert!(
        text.contains("Books/05.epub") && !text.contains('…'),
        "{text}"
    );
}

#[test]
fn only_a_check_that_finds_damage_says_damaged() {
    let damaged = text!("kobo-damaged-write");
    assert!(pages_check(Ok(Some("ok".into()))).is_ok());
    for found in [
        Ok(Some(
            "*** in database main ***\nPage 3 is never used".into(),
        )),
        Ok(None),
        Err(sqlite_error(rusqlite::ffi::SQLITE_CORRUPT)),
        Err(sqlite_error(rusqlite::ffi::SQLITE_NOTADB)),
    ] {
        assert_eq!(pages_check(found).unwrap_err().to_string(), damaged);
    }
    let disk = pages_check(Err(sqlite_error(rusqlite::ffi::SQLITE_IOERR))).unwrap_err();
    assert_ne!(disk.to_string(), damaged);
    assert_eq!(disk.fault(), Some(ryn_api::fault::Fault::DeviceGone));
    let time = pages_check(Err(sqlite_error(rusqlite::ffi::SQLITE_INTERRUPT))).unwrap_err();
    assert_ne!(time.to_string(), damaged);
}

fn device_and_file() -> (tempfile::TempDir, KoboDevice, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    ryn_fixtures::kobo::write_device_at(
        &root.path().join("KOBOeReader"),
        &[KoboBook::new("Books/A - B.kepub.epub", "B", "A")],
        &ryn_fixtures::kobo::KoboLayout::owners_libra_colour(),
    );
    let device = crate::detect(root.path()).remove(0);
    let file = root.path().join("a file of the computer");
    fs::write(&file, "kept").unwrap();
    (root, device, file)
}

fn plan_super_journal(device: &KoboDevice, step: Step, file: &Path) {
    let database = device.database();
    let file = file.to_owned();
    crate::stops::plan_change(step, move || {
        ryn_fixtures::sqlite::write_hot_journal(&database, "");
        let journal = database.with_extension("sqlite-journal");
        ryn_fixtures::sqlite::name_super_journal(&journal, &file);
    });
}

fn rating_write() -> DeviceWrite {
    DeviceWrite {
        books: vec![BookChange {
            content_id: "file:///mnt/onboard/Books/A - B.kepub.epub".into(),
            rating: Some(4),
            ..BookChange::default()
        }],
        ..DeviceWrite::default()
    }
}

#[test]
fn a_journal_that_names_a_super_journal_at_the_open_of_the_write_is_refused() {
    let (root, device, file) = device_and_file();
    plan_super_journal(&device, Step::BackedUp, &file);
    let result =
        device.write_annotations(&rating_write(), &root.path().join("backups"), Timestamp(0));
    crate::stops::plan(&[]);
    assert!(
        file.exists(),
        "the write deleted the file that the journal names"
    );
    assert_eq!(result.unwrap_err().to_string(), text!("kobo-damaged-write"));
}

#[test]
fn a_journal_that_names_a_super_journal_at_the_check_after_the_commit_is_refused() {
    let (root, device, file) = device_and_file();
    plan_super_journal(&device, Step::CheckedOut, &file);
    let result =
        device.write_annotations(&rating_write(), &root.path().join("backups"), Timestamp(0));
    crate::stops::plan(&[]);
    assert!(
        file.exists(),
        "the check deleted the file that the journal names"
    );
    match result {
        Err(KoboError::AfterCommit(inner)) => {
            assert_eq!(inner.to_string(), text!("kobo-damaged-write"));
        }
        other => panic!("{other:?}"),
    }
}

/// Some seconds of work, so that the test ends also if the limit does not work.
const LONG_QUERY: &str = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n
    WHERE i < 20000000) SELECT count(*) FROM n";

fn assert_the_limit_stops(conn: &Connection) {
    let result = conn.query_row(LONG_QUERY, [], |r| r.get::<_, i64>(0));
    assert_eq!(
        result.unwrap_err().sqlite_error_code(),
        Some(rusqlite::ErrorCode::OperationInterrupted)
    );
}

#[test]
fn sec_a_statement_past_the_time_limit_of_a_write_stops() {
    let conn = Connection::open_in_memory().unwrap();
    let _deadline = Deadline::start(&conn, Duration::from_millis(1));
    assert_the_limit_stops(&conn);
}

#[test]
fn sec_a_statement_past_the_time_limit_of_a_read_stops() {
    let (_root, device, _file) = device_and_file();
    TEST_TIME_LIMIT.set(Some(Duration::from_millis(1)));
    let conn = device.open_for_reading().unwrap();
    assert_the_limit_stops(&conn);
}
