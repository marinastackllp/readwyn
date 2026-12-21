use super::*;

#[test]
fn epub_starts_with_stored_mimetype() {
    let bytes = epub(&BookSpec::new("T", "A"));
    assert_eq!(&bytes[..2], b"PK");
    assert_eq!(&bytes[30..38], b"mimetype");
    assert_eq!(&bytes[38..58], b"application/epub+zip");
}

#[test]
fn cbz_has_its_info_and_its_pages_in_order() {
    let bytes = cbz("Night Tram", "Ines Okafor", 3);
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let names: Vec<String> = archive.file_names().map(str::to_owned).collect();
    assert_eq!(names, ["ComicInfo.xml", "001.jpg", "002.jpg", "003.jpg"]);
    let mut info = String::new();
    std::io::Read::read_to_string(&mut archive.by_name("ComicInfo.xml").unwrap(), &mut info)
        .unwrap();
    assert!(info.contains("<Title>Night Tram</Title>"), "{info}");
    assert!(info.contains("<Writer>Ines Okafor</Writer>"), "{info}");
    let mut page = Vec::new();
    std::io::Read::read_to_end(&mut archive.by_name("002.jpg").unwrap(), &mut page).unwrap();
    assert_eq!(&page[..2], [0xFF, 0xD8]);
}

#[test]
fn mobi_has_palm_header() {
    let bytes = mobi(&BookSpec::new("T", "A"), MobiCompression::PalmDoc);
    assert_eq!(&bytes[60..68], b"BOOKMOBI");
}

#[test]
fn pdf_has_trailer() {
    let bytes = pdf(&BookSpec::new("T", "A"));
    assert!(bytes.starts_with(b"%PDF-1.4"));
    assert!(bytes.ends_with(b"%%EOF\n"));
}

#[test]
fn cover_is_jpeg() {
    let bytes = cover_jpeg([200, 0, 0], [0, 0, 200]);
    assert_eq!(&bytes[..2], &[0xFF, 0xD8]);
}

#[test]
fn word_count_counts_whitespace_words() {
    let mut spec = BookSpec::new("T", "A");
    spec.chapters = vec![paragraphs(3, 10, "word"), vec!["அறம் ஒரு கதை".into()]];
    assert_eq!(spec.word_count(), 33);
}
