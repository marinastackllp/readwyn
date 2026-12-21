#![no_main]

// The target puts the chapter HTML of the input into a small EPUB, opens it as
// `BookText`, and builds the highlight from the other fields. The input is fields
// separated by NUL bytes:
//
// 0. the chapter HTML of the KEPUB (also the chapter file for the points),
// 1. the chapter HTML of the library's EPUB (empty: no library EPUB),
// 2. the start span ID, 3. the start offset,
// 4. the end span ID, 5. the end offset,
// 6. the highlight text,
// 7. the chapter entry (empty: the chapter of the EPUB),
// 8. the start point, 9. the end point (an empty start point: no points).

use std::io::Write;

use libfuzzer_sys::fuzz_target;
use ryn_api::{AnnotationKind, HighlightColor};
use ryn_device::DeviceAnnotation;
use ryn_formats::BookText;
use zip::write::SimpleFileOptions;

const CHAPTER: &str = "OEBPS/text/c.xhtml";

const CONTAINER: &str = "<?xml version=\"1.0\"?>\
<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\
<rootfiles><rootfile full-path=\"OEBPS/content.opf\" \
media-type=\"application/oebps-package+xml\"/></rootfiles></container>";

const OPF: &str = "<?xml version=\"1.0\"?>\
<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"2.0\"><metadata/>\
<manifest><item id=\"c\" href=\"text/c.xhtml\" media-type=\"application/xhtml+xml\"/></manifest>\
<spine><itemref idref=\"c\"/></spine></package>";

fn epub(html: &str) -> Option<Vec<u8>> {
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let files: [(&str, &str); 4] = [
        ("mimetype", "application/epub+zip"),
        ("META-INF/container.xml", CONTAINER),
        ("OEBPS/content.opf", OPF),
        (CHAPTER, html),
    ];
    for (name, body) in files {
        writer.start_file(name, stored).ok()?;
        writer.write_all(body.as_bytes()).ok()?;
    }
    Some(writer.finish().ok()?.into_inner())
}

fn open(name: &str, html: &str) -> Option<BookText> {
    let path = std::env::temp_dir().join(format!(
        "ryn-kobo-fuzz-kepub_capture-{}-{name}.epub",
        std::process::id()
    ));
    std::fs::write(&path, epub(html)?).ok()?;
    BookText::open(&path).ok()
}

fn number(field: &str) -> u32 {
    field.trim().parse().unwrap_or(0)
}

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let mut fields = text.split('\0');
    let mut next = || fields.next().unwrap_or("");
    let kepub_html = next();
    let library_html = next();
    let start_id = next();
    let start_offset = number(next());
    let end_id = next();
    let end_offset = number(next());
    let quote = next();
    let entry = next();
    let start_point = next();
    let end_point = next();

    let Some(kepub) = open("kepub", kepub_html) else {
        return;
    };
    let library_book = if library_html.is_empty() {
        None
    } else {
        open("library", library_html)
    };
    let annotation = DeviceAnnotation {
        id: "h".into(),
        book_path: "Book.kepub.epub".into(),
        on_card: false,
        kind: AnnotationKind::Highlight,
        text: quote.to_owned(),
        note: None,
        chapter_title: None,
        chapter_index: Some(0),
        chapter_progress: 0.0,
        position: String::new(),
        created: None,
        modified: None,
        chapter_entry: Some(if entry.is_empty() {
            CHAPTER.to_owned()
        } else {
            entry.to_owned()
        }),
        start: Some((start_id.to_owned(), start_offset)),
        end: Some((end_id.to_owned(), end_offset)),
        color: Some(HighlightColor::Yellow),
        points: (!start_point.is_empty()).then(|| (start_point.to_owned(), end_point.to_owned())),
    };
    let library = library_book.as_ref().map(|book| (book, "0000"));
    let _ = ryn_kobo::kepub::capture(&kepub, library, &annotation, Some(kepub_html));
    let _ = ryn_kobo::kepub::capture(&kepub, library, &annotation, None);
});
