use super::*;

#[test]
fn the_sample_book_starts_with_its_stored_mimetype() {
    let bytes = epub();
    assert_eq!(&bytes[30..38], b"mimetype");
    assert_eq!(&bytes[38..58], b"application/epub+zip");
}

#[test]
fn the_sample_book_has_three_chapters_and_a_navigation_document() {
    let names: Vec<String> = files().into_iter().map(|(name, _)| name).collect();
    for name in [
        "OEBPS/nav.xhtml",
        "OEBPS/text/chapter1.xhtml",
        "OEBPS/text/chapter2.xhtml",
        "OEBPS/text/chapter3.xhtml",
    ] {
        assert!(names.iter().any(|n| n == name), "{name}");
    }
}
