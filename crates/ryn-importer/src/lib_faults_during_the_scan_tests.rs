use super::*;

use rusqlite::functions::FunctionFlags;
use ryn_fixtures::calibre;

fn library() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    (dir, source)
}

fn read(source: &Path, conn: ReadConnection, left_out: &LeftOut) -> Result<(), ImportError> {
    let root = std::fs::canonicalize(source).unwrap();
    CalibreLibrary::read(source, root, conn, left_out).map(|_| ())
}

fn fail_reads_of(conn: &Connection, table: &str) {
    conn.create_scalar_function(
        "disk_error",
        0,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_INNOCUOUS,
        |_| -> rusqlite::Result<i64> {
            Err(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_IOERR_READ),
                None,
            ))
        },
    )
    .unwrap();
    conn.pragma_update(None, "query_only", false).unwrap();
    // SQLite looks for a name in the temporary database first.
    conn.execute_batch(&format!(
        "CREATE TEMP VIEW \"{table}\" AS SELECT * FROM main.\"{table}\" WHERE disk_error();"
    ))
    .unwrap();
}

#[test]
fn a_disk_error_in_a_table_stops_the_scan() {
    let (_dir, source) = library();
    let faults: Vec<(&str, Option<Fault>)> = [
        "custom_columns",
        "custom_column_5",
        "authors",
        "tags",
        "ratings",
        "identifiers",
        "data",
    ]
    .into_iter()
    .map(|table| {
        let (conn, left_out) = open_read_only(&source.join("metadata.db")).unwrap();
        fail_reads_of(&conn, table);
        let result = read(&source, conn, &left_out);
        (table, result.err().and_then(|error| error.fault()))
    })
    .collect();
    assert!(
        faults
            .iter()
            .all(|(_, fault)| *fault == Some(Fault::DiskError)),
        "{faults:?}"
    );
}

#[test]
fn a_library_that_goes_away_during_the_scan_stops_it() {
    let (dir, source) = library();
    let root = std::fs::canonicalize(&source).unwrap();
    let (conn, left_out) = open_read_only(&source.join("metadata.db")).unwrap();
    std::fs::rename(&source, dir.path().join("moved")).unwrap();
    let error = CalibreLibrary::read(&source, root, conn, &left_out)
        .err()
        .expect("the scan found books without their files");
    assert_eq!(error.fault(), Some(Fault::FolderGone), "{error}");
}
