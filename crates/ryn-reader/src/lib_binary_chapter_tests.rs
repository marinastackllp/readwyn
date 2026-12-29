use crate::test_book::Book;

#[test]
fn a_chapter_that_is_a_mobi_file_shows_nothing() {
    let mut mobi = vec![0u8; 60];
    mobi[..11].copy_from_slice(b"Hidden Mobi");
    mobi.extend_from_slice(b"BOOKMOBI");
    mobi.extend_from_slice(&[0, 0, 0, 1]);
    let book = Book::open(&[
        (
            "a.xhtml",
            b"<html><body><p>Text</p></body></html>".as_slice(),
        ),
        ("b.xhtml", &mobi),
    ]);
    let doc = &book.doc;
    assert!(!doc.chapter(0).unwrap().blocks.is_empty());
    assert!(doc.chapter(1).unwrap().blocks.is_empty());
    assert!(
        doc.chapter_text(1)
            .is_none_or(|text| !text.text().contains("BOOKMOBI"))
    );
}
