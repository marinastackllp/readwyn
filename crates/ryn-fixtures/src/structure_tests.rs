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

#[test]
fn an_archive_is_the_same_at_each_time_and_on_each_system() {
    const UNIX: u8 = 3;
    let bytes = epub();
    let headers: Vec<&[u8]> = bytes
        .windows(4)
        .enumerate()
        .filter(|(_, sign)| sign == b"PK\x01\x02")
        .map(|(at, _)| &bytes[at..])
        .collect();
    assert_eq!(headers.len(), files().len());
    for header in headers {
        assert_eq!(header[5], UNIX, "the system that made the entry");
        assert_eq!(&header[12..16], [0, 0, 0x21, 0], "1980-01-01 at 00:00");
    }
}
