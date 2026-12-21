//! A path on an e-reader that looks the same as the path of another book
//! (`docs/storage.md`, "Names of files"): FAT and APFS fold case, APFS folds the two forms
//! of an accented letter, and a long title is cut at the same place.

use super::*;

#[test]
fn paths_that_differ_in_case_or_form_look_the_same() {
    assert_eq!(
        path_key("Books/Ann Lee - The River.epub"),
        path_key("Books/ann lee - the river.EPUB")
    );
    assert_eq!(
        path_key("Books/Ann Lee - Caf\u{e9}.epub"),
        path_key("Books/Ann Lee - Cafe\u{301}.epub")
    );
    assert_ne!(
        path_key("Books/Ann Lee - Cafe.epub"),
        path_key("Books/Ann Lee - Caf\u{e9}.epub")
    );
}

#[test]
fn a_free_path_stays() {
    assert_eq!(
        free_path("Books/A - B.kepub.epub", &|_| false),
        "Books/A - B.kepub.epub"
    );
}

#[test]
fn a_taken_path_gets_the_next_number_before_its_extension() {
    let taken = [
        path_key("Books/A - B.kepub.epub"),
        path_key("Books/A - B (2).kepub.epub"),
    ];
    let is_taken = |p: &str| taken.contains(&path_key(p));
    assert_eq!(
        free_path("Books/a - b.kepub.epub", &is_taken),
        "Books/a - b (3).kepub.epub"
    );
    assert_eq!(
        free_path("documents/Mr. Smith - A.mobi", &|p| p.ends_with("A.mobi")),
        "documents/Mr. Smith - A (2).mobi"
    );
}
