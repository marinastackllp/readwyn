use super::*;

#[test]
fn the_data_folders_are_skipped_on_each_storage_by_its_own_root() {
    assert!(!scans(".kobo/kepub", false));
    assert!(scans(".kobo/kepub", true));
    assert!(!scans("koboExtStorage/images", true));
    assert!(scans("koboExtStorage/images", false));
    // The entry matches the whole path only.
    assert!(scans(".kobo/kepub/sub", false));
    assert!(scans(".adds", false));
    assert!(!scans(".add", false));
}

#[test]
fn the_trash_folders_and_the_image_folders_are_skipped() {
    assert!(!scans(".Trash-1000", false));
    assert!(scans(".Trash-", false));
    assert!(scans(".Trash-x1", false));
    assert!(!scans("$RECYCLE.BIN", false));
    assert!(!scans("Books/.kobo-images", false));
    assert!(!scans("trashcan", true));
    assert!(scans("trashcan", false));
}

#[test]
fn only_the_top_folder_of_digital_editions_is_scanned() {
    assert!(scans("Digital Editions", false));
    assert!(!scans("Digital Editions/Thumbnails", false));
    assert!(!scans("Books/Digital Editions/Old", false));
    assert!(scans("My Digital Editions/Old", false));
}

#[test]
fn the_book_types_and_the_skipped_names() {
    for taken in [
        "a.kepub.epub",
        "B/a.EPUB",
        "a.pdf",
        "a.mobi",
        "a.cbz",
        "a.fb2",
        "a.htm",
    ] {
        assert!(takes(taken), "{taken}");
    }
    for skipped in [
        "a.kepub",
        "a.prc",
        "a.azw",
        "a.jpg",
        ".a.epub",
        "B/cover.epub",
        "x/Folder.pdf",
    ] {
        assert!(!takes(skipped), "{skipped}");
    }
    assert!(takes("B/covers.epub"));
}

#[test]
fn a_converted_type_has_its_stem() {
    assert_eq!(
        converted_stem("Books/Notes.TXT").as_deref(),
        Some("books/notes")
    );
    assert_eq!(converted_stem("Books/Notes.epub"), None);
}
