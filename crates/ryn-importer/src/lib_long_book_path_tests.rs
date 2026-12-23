//! The scan runs in a child process, so that an abort does not end the other tests of this binary.

use super::*;

use ryn_fixtures::calibre;

const CHILD_ENV: &str = "RYN_IMPORTER_LONG_BOOK_PATH";

#[test]
fn a_book_path_of_very_many_folders_is_a_missing_file() {
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "long_book_path_tests::long_book_path_child",
            "--nocapture",
        ])
        .env(CHILD_ENV, "1")
        .status()
        .unwrap();
    assert!(status.success(), "the scan ended the process: {status}");
}

#[test]
fn long_book_path_child() {
    if std::env::var_os(CHILD_ENV).is_none() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    Connection::open(source.join("metadata.db"))
        .unwrap()
        .execute(
            "UPDATE books SET path = ?1, has_cover = 1 WHERE id = 1",
            ["a/".repeat(MAX_NAME_BYTES / 2)],
        )
        .unwrap();
    let library = std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(move || CalibreLibrary::open(&source))
        .unwrap()
        .join()
        .unwrap()
        .unwrap();
    let dune = library.books().iter().find(|b| b.id == BookId(1)).unwrap();
    assert!(dune.formats.is_empty(), "{:?}", dune.formats);
    assert_eq!(dune.bytes, 0);
}
