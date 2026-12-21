//! A chapter file with Windows line ends (CR LF). The Kobo counts the offsets of a
//! highlight in the text of the span as its XML or HTML parser gives it, and both parsers
//! turn each CR LF into one LF (XML 1.0, section 2.11 "End-of-Line Handling"; HTML
//! Standard, "normalize newlines"). So Readwyn counts a CR LF as one unit too.

use std::io::Write;
use std::path::Path;

use ryn_api::{Annotation, AnnotationKind, HighlightColor, Timestamp};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};
use ryn_formats::BookText;
use ryn_kobo::KoboDevice;
use ryn_kobo::position::Placer;

/// The paragraph as the file has it: one line end of Windows inside the sentence.
const PARAGRAPH: &str = "The house had more halls\r\nthan anyone had counted.";
const QUOTE: &str = "counted.";

fn chapter() -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\">\r\n\
         <head><title>One</title></head>\r\n\
         <body>\r\n<p>{PARAGRAPH}</p>\r\n</body>\r\n</html>\r\n"
    )
}

/// An EPUB 2 with one chapter, `OEBPS/text/chapter1.xhtml`, with CR LF line ends.
fn epub() -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default();
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#,
    )
    .unwrap();
    zip.start_file("OEBPS/content.opf", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="uid">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>B</dc:title><dc:creator>A</dc:creator><dc:language>en</dc:language>
    <dc:identifier id="uid">urn:uuid:00000000-0000-4000-8000-0000000000c1</dc:identifier>
  </metadata>
  <manifest><item id="c1" href="text/chapter1.xhtml" media-type="application/xhtml+xml"/></manifest>
  <spine><itemref idref="c1"/></spine>
</package>"#,
    )
    .unwrap();
    zip.start_file("OEBPS/text/chapter1.xhtml", deflated)
        .unwrap();
    zip.write_all(chapter().as_bytes()).unwrap();
    zip.finish().unwrap().into_inner()
}

/// The offsets that the Kobo uses for `QUOTE` in the span `kobo.1.1`: UTF-16 units of
/// the text of the span after the parser turned CR LF into LF.
fn device_offsets() -> (u32, u32) {
    let dom = PARAGRAPH.replace("\r\n", "\n");
    let start = dom[..dom.find(QUOTE).unwrap()].encode_utf16().count() as u32;
    (start, start + QUOTE.encode_utf16().count() as u32)
}

/// A Kobo with the KEPUB that "Send to device" makes of the EPUB (the conversion of
/// Readwyn), and the library EPUB beside it.
fn setup(highlights: Vec<KoboHighlight>) -> (tempfile::TempDir, KoboDevice, std::path::PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let library = root.path().join("library.epub");
    std::fs::write(&library, epub()).unwrap();
    let kepub = ryn_kobo::kepubify::convert(&library).unwrap();
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.opf_folder = Some("OEBPS".into());
    book.chapters = vec![("text/chapter1.xhtml".into(), Some("One".into()))];
    book.file = Some(kepub);
    book.highlights = highlights;
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = ryn_kobo::detect(root.path()).remove(0);
    (root, device, library)
}

fn library_highlight(library: &Path) -> Annotation {
    let text = BookText::open(library).unwrap();
    let chapter = text.chapter("OEBPS/text/chapter1.xhtml").unwrap();
    let at = chapter.text().find(QUOTE).unwrap();
    let start = chapter.text()[..at].chars().count();
    let anchor = ryn_formats::make_anchor(
        "OEBPS/text/chapter1.xhtml",
        chapter,
        start..start + QUOTE.chars().count(),
        "hash",
    );
    Annotation {
        id: "0f6b2c1e-8d0a-4b8e-9a51-2f3c4d5e6fc1".into(),
        source: "mac".into(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Yellow,
        text: QUOTE.into(),
        note: None,
        chapter_title: None,
        chapter_index: Some(0),
        chapter_progress: 0.0,
        created: Some(Timestamp(1_790_000_000_000)),
        modified: None,
        context: None,
        anchor: Some(anchor),
        location: None,
        page: None,
    }
}

/// Readwyn → Device: the row that the sync writes must put the highlight on "counted."
/// as the Kobo counts the span, not one unit further on ("ounted." and the next letter).
#[test]
fn a_mac_highlight_after_a_crlf_lands_on_its_words_on_the_kobo() {
    let (_root, device, library) = setup(Vec::new());
    let books = device.read_books().unwrap();
    let mut placer = Placer::open(&device, &books[0], (&library, &["hash"][..])).unwrap();
    let row = placer.bookmark(&library_highlight(&library)).unwrap();
    let (start, end) = device_offsets();
    assert_eq!(
        (row.start, row.end),
        (
            ("span#kobo\\.1\\.1".to_owned(), start),
            ("span#kobo\\.1\\.1".to_owned(), end)
        ),
        "the Bookmark row counts the CR of a CR LF line end as a UTF-16 unit, but the \
         Kobo's parser turns CR LF into LF: the highlight shows on the wrong words"
    );
}

/// Device → Readwyn: a highlight that the Kobo made on "counted." must get its anchor
/// (and so its context and page) in the library.
#[test]
fn a_kobo_highlight_after_a_crlf_gets_its_anchor() {
    let (start, end) = device_offsets();
    let mut highlight = KoboHighlight::new(
        "5c0ffee0-0000-4000-8000-0000000000c1",
        "text/chapter1.xhtml",
        QUOTE,
        None,
    );
    highlight.start = Some(("kobo.1.1".into(), start));
    highlight.end = Some(("kobo.1.1".into(), end));
    let (_root, device, library) = setup(vec![highlight]);
    let found = device.read_annotations().unwrap();
    assert_eq!(found.len(), 1);
    let captured = device.capture(&[&found[0]], Some((&library, "hash")));
    let anchor = captured
        .get(&found[0].id)
        .and_then(|c| c.anchor.clone())
        .expect(
            "a Kobo highlight after a CR LF line end gets no capture: Readwyn counts the CR \
             in the span offsets, so the text at the Kobo's offsets is not the highlight",
        );
    let text = BookText::open(&library).unwrap();
    let chapter = text.chapter(&anchor.chapter).unwrap();
    assert_eq!(
        chapter.slice(anchor.start as usize..anchor.end as usize),
        QUOTE
    );
}
