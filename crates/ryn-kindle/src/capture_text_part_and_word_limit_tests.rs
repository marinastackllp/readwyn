use super::*;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::kindle_mobi;

fn spec() -> BookSpec {
    let mut spec = BookSpec::new("Hollow", "Zoo Author");
    spec.chapters = vec![vec!["The harbor lights came on one by one.".into()]];
    spec
}

#[test]
fn the_text_of_a_sparse_book_of_a_gigabyte_reads_only_its_text_records() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("Hollow.mobi");
    std::fs::write(&path, kindle_mobi(&spec(), 7)).unwrap();
    let whole = KindleText::open(&path).unwrap();
    // The same book, with a hole of a gigabyte after its last record.
    let file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.set_len(1 << 30).unwrap();
    drop(file);
    let part = text_part(&path).unwrap();
    assert!(
        part.len() as u64 <= MAX_LAST_RECORD + (1 << 16),
        "{}",
        part.len()
    );
    let hollow = KindleText::open(&path).unwrap();
    assert_eq!(hollow.text.text, whole.text.text);
}

#[test]
fn a_file_that_is_not_a_book_has_no_text_part() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("Not.mobi");
    std::fs::write(&path, b"not a Palm database at all").unwrap();
    assert!(text_part(&path).is_none());
    assert!(KindleText::open(&root.path().join("Missing.mobi")).is_none());
}

#[test]
fn the_text_of_an_annotation_without_an_end_stops_after_the_search_window() {
    // A section of 100,000 letters without a space.
    let letters = "a".repeat(100_000);
    let html = format!("<html><body><p>{letters}</p></body></html>");
    let book = KindleText::new(ryn_convert::MobiText {
        text: html.as_bytes().to_vec(),
        utf8: true,
        text_length: html.len() as u32,
        unique_id: Some(1),
        title: None,
        authors: Vec::new(),
    });
    let at = html.find('a').unwrap() as u64 + 10;
    let text = book.text_at(at, Some(at)).unwrap();
    assert_eq!(text.chars().count(), SEARCH_WINDOW);
    let text = book.text_at(at, None).unwrap();
    assert_eq!(text.chars().count(), SEARCH_WINDOW);
}
