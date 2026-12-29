use ryn_host::library_file::write_library_file;

use super::*;

fn folder_with(library_file: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(LIBRARY_FILE), library_file).unwrap();
    dir
}

#[test]
fn an_import_of_a_process_that_does_not_run_is_a_stopped_import() {
    // No process has this ID: the largest of Linux is 4194304.
    #[cfg(unix)]
    let ended = folder_with(r#"{"id":"a","format":1,"importing":true,"importer":4194305}"#);
    #[cfg(unix)]
    assert!(import_stopped(ended.path()), "an ID that no process has");
    let old = folder_with(r#"{"id":"a","format":1,"importing":true}"#);
    assert!(import_stopped(old.path()), "a mark without a process");
}

#[test]
fn a_running_import_and_a_library_without_the_mark_are_no_stopped_import() {
    for importing in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        write_library_file(dir.path(), &LibraryId("a".into()), importing).unwrap();
        assert!(!import_stopped(dir.path()), "importing: {importing}");
    }
}
