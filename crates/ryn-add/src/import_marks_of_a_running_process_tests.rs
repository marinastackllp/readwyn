use ryn_host::library_file::write_library_file;

use super::*;

#[test]
fn an_import_of_this_process_is_no_stopped_import() {
    let dir = tempfile::tempdir().unwrap();
    write_library_file(dir.path(), &LibraryId("a".into()), true).unwrap();
    assert!(!import_stopped(dir.path()));
}

#[cfg(unix)]
#[test]
fn an_import_of_a_process_that_stopped_is_a_stopped_import() {
    let dir = tempfile::tempdir().unwrap();
    // No process has this ID: the largest of Linux is 4194304.
    let file = LibraryFile {
        id: LibraryId("a".into()),
        format: 1,
        importing: true,
        importer: Some(4_194_305),
    };
    fs::write(
        dir.path().join(LIBRARY_FILE),
        serde_json::to_vec(&file).unwrap(),
    )
    .unwrap();
    assert!(import_stopped(dir.path()));
}

#[test]
fn an_old_mark_without_a_process_is_a_stopped_import() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join(LIBRARY_FILE),
        br#"{"id":"a","format":1,"importing":true}"#,
    )
    .unwrap();
    assert!(import_stopped(dir.path()));
}

#[test]
fn a_library_without_the_mark_is_no_stopped_import() {
    let dir = tempfile::tempdir().unwrap();
    write_library_file(dir.path(), &LibraryId("a".into()), false).unwrap();
    assert!(!import_stopped(dir.path()));
}
