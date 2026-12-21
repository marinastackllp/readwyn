use super::*;
use std::path::Path;

#[test]
fn the_default_folder_names_the_home_folder_as_a_tilde() {
    let home = Some(Path::new("/Users/sid"));
    assert_eq!(
        home_relative(Path::new("/Users/sid/Calibre Library"), home),
        "~/Calibre Library"
    );
    assert_eq!(home_relative(Path::new("/Users/sid"), home), "~");
    assert_eq!(
        home_relative(Path::new("/Volumes/Shelf/Calibre"), home),
        "/Volumes/Shelf/Calibre"
    );
    assert_eq!(home_relative(Path::new("/x"), None), "/x");
}

#[test]
fn what_comes_over_names_the_titles_authors_series_and_tags_first() {
    assert_eq!(keep_list(false)[0], "Titles, authors, series, and tags");
}

#[test]
fn a_library_with_books_gets_the_identifiers_without_the_book_ids() {
    assert_eq!(keep_list(false)[2], "Book IDs and identifiers");
    assert_eq!(keep_list(true)[2], "Identifiers");
}

#[test]
fn the_note_of_the_sandbox_names_finder_only_on_macos() {
    let note = ryn_text::text!("import-sandbox-note", default = "~/Calibre Library");
    if ryn_text::SYSTEM == "mac" {
        assert!(note.ends_with("Finder opens at ~/Calibre Library."));
    } else {
        assert!(!note.contains("Finder"), "{note}");
        assert!(note.ends_with("opens at ~/Calibre Library."), "{note}");
    }
}
