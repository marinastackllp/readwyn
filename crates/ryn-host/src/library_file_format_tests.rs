//! The bytes of `library.json` stay the same: a library that an older version wrote opens,
//! and the mark of an import reads in each version (`docs/storage.md`).

use super::*;

fn written(importing: bool) -> String {
    let folder = tempfile::tempdir().unwrap();
    write_library_file(folder.path(), &LibraryId("lib-1".into()), importing).unwrap();
    std::fs::read_to_string(folder.path().join(LIBRARY_FILE)).unwrap()
}

#[test]
fn the_identity_file_without_the_mark_has_only_the_id_and_the_format() {
    assert_eq!(
        written(false),
        "{\n  \"id\": \"lib-1\",\n  \"format\": 1\n}"
    );
}

#[test]
fn the_identity_file_with_the_mark_names_the_process_that_imports() {
    let expected = format!(
        "{{\n  \"id\": \"lib-1\",\n  \"format\": 1,\n  \"importing\": true,\n  \"importer\": {}\n}}",
        std::process::id()
    );
    assert_eq!(written(true), expected);
}
