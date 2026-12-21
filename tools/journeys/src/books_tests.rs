use super::*;

fn book(json: &str) -> Book {
    serde_json::from_str(json).unwrap()
}

/// With `headings`, each chapter starts with a heading of its title in the contents.
#[test]
fn a_book_with_headings_starts_each_chapter_with_its_title() {
    let with =
        book(r#"{"file": "a.epub", "title": "A", "author": "B", "chapters": 3, "headings": true}"#);
    let spec = spec_of(&with);
    assert_eq!(spec.blocks.len(), 3);
    assert_eq!(spec.blocks[1], (1, 0, "<h1>Chapter 2</h1>".to_owned()));
    let without = book(r#"{"file": "a.epub", "title": "A", "author": "B", "chapters": 3}"#);
    assert!(spec_of(&without).blocks.is_empty());
}

#[test]
fn each_format_is_written_with_its_own_bytes() {
    let folder = tempfile::tempdir().unwrap();
    let books = [
        book(r#"{"file": "a.epub", "title": "A", "author": "B"}"#),
        book(r#"{"file": "a.kepub.epub", "format": "kepub", "title": "A", "author": "B"}"#),
        book(r#"{"file": "a.mobi", "format": "mobi", "title": "A", "author": "B"}"#),
        book(r#"{"file": "a.pdf", "format": "pdf", "title": "A", "author": "B"}"#),
        book(r#"{"file": "a.cbz", "format": "cbz", "title": "A", "author": "B", "chapters": 3}"#),
        book(r#"{"file": "broken.epub", "format": "broken"}"#),
        book(r#"{"file": "a copy.epub", "copy_of": "a.epub"}"#),
    ];
    write(&books, folder.path()).unwrap();
    let read = |name: &str| std::fs::read(folder.path().join(name)).unwrap();
    assert_eq!(&read("a.epub")[..2], b"PK");
    assert_eq!(&read("a.kepub.epub")[..2], b"PK");
    assert_eq!(&read("a.mobi")[60..68], b"BOOKMOBI");
    assert!(read("a.pdf").starts_with(b"%PDF"));
    assert_eq!(&read("a.cbz")[..2], b"PK");
    assert_eq!(read("broken.epub"), BROKEN);
    assert_eq!(read("a copy.epub"), read("a.epub"));
}

#[test]
fn the_files_of_an_earlier_run_go_before_the_books() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("harbour-notes.md"), b"an export").unwrap();
    std::fs::create_dir(folder.path().join("old")).unwrap();
    std::fs::write(folder.path().join("old/a.epub"), b"PK").unwrap();
    write(
        &[book(r#"{"file": "a.epub", "title": "A", "author": "B"}"#)],
        folder.path(),
    )
    .unwrap();
    let mut names: Vec<_> = std::fs::read_dir(folder.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["a.epub"]);
}

/// The calibre library of a journey is the standard library of `crates/ryn-fixtures`, in a
/// folder that is not there yet.
#[test]
fn the_calibre_library_is_the_standard_library_in_a_new_folder() {
    let downloads = tempfile::tempdir().unwrap();
    let folder = downloads.path().join("Calibre Library");
    let titles = write_calibre(&folder).unwrap();
    assert_eq!(titles.len(), 8);
    assert!(titles.contains(&"Dune".to_owned()));
    assert!(folder.join("metadata.db").is_file());
    assert!(folder.join("Frank Herbert/Dune (1)").is_dir());
    let again = write_calibre(&folder).unwrap_err();
    assert!(again.contains("is there already"), "{again}");
}
