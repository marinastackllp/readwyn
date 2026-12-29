use super::support::{library_with, scanned};
use super::*;

/// A stack overflow ends the whole process.
#[test]
fn a_book_path_of_very_many_folders_is_a_missing_file() {
    ryn_test_rules::own_process!();
    let (_dir, source) = library_with(&format!(
        "UPDATE books SET path = '{}', has_cover = 1 WHERE id = 1",
        "a/".repeat(MAX_NAME_BYTES / 2)
    ));
    let library = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(1),
        "the scan of a library with a book path of 131,000 folders",
        move || CalibreLibrary::open(&source),
    )
    .unwrap();
    let dune = scanned(&library, 1);
    assert!(dune.formats.is_empty(), "{:?}", dune.formats);
    assert_eq!(dune.bytes, 0);
}
