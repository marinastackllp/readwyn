#![no_main]

//! The bytes are the chapter of a small EPUB: the reader opens the book, builds the
//! chapter with its links, footnotes, and style sheet, places highlights in it, and
//! makes a bookmark. The book lists the chapter twice in its spine, and its navigation
//! document links into the chapter.

use std::io::Write;

use libfuzzer_sys::fuzz_target;
use ryn_api::{
    Annotation, AnnotationAnchor, AnnotationKind, HighlightColor, ReadingPosition, Timestamp,
};
use ryn_reader::ReaderDoc;
use zip::write::SimpleFileOptions;

const CONTAINER: &str = "<?xml version=\"1.0\"?><container version=\"1.0\" \
     xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles>\
     <rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/>\
     </rootfiles></container>";

const PACKAGE: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
     <package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\">\
     <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
     <dc:identifier id=\"uid\">urn:uuid:00000000-0000-4000-8000-000000000009</dc:identifier>\
     <dc:title>Fuzz</dc:title><dc:language>en</dc:language></metadata><manifest>\
     <item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\
     <item id=\"c\" href=\"text/c.xhtml\" media-type=\"application/xhtml+xml\"/>\
     <item id=\"n\" href=\"text/notes.xhtml\" media-type=\"application/xhtml+xml\"/>\
     <item id=\"s\" href=\"styles/book.css\" media-type=\"text/css\"/>\
     </manifest><spine><itemref idref=\"c\"/><itemref idref=\"n\"/><itemref idref=\"c\"/>\
     </spine></package>";

const NAV: &str = "<html xmlns=\"http://www.w3.org/1999/xhtml\" \
     xmlns:epub=\"http://www.idpf.org/2007/ops\"><body><nav epub:type=\"toc\"><ol>\
     <li><a href=\"text/c.xhtml\">One</a><ol><li><a href=\"text/c.xhtml#a\">Two</a></li>\
     </ol></li><li><span>Part</span><ol><li><a href=\"text/notes.xhtml#n1\">Notes</a></li>\
     </ol></li></ol></nav></body></html>";

const NOTES: &str = "<html xmlns=\"http://www.w3.org/1999/xhtml\" \
     xmlns:epub=\"http://www.idpf.org/2007/ops\"><body>\
     <aside epub:type=\"footnote\" id=\"n1\"><p>The first note.</p></aside>\
     <aside epub:type=\"footnote\" id=\"a\"><p>Another note <a href=\"c.xhtml#a\">back</a>.</p></aside>\
     </body></html>";

fn epub(chapter: &[u8]) -> Option<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let entries: [(&str, &[u8]); 7] = [
        ("mimetype", b"application/epub+zip"),
        ("META-INF/container.xml", CONTAINER.as_bytes()),
        ("OEBPS/content.opf", PACKAGE.as_bytes()),
        ("OEBPS/nav.xhtml", NAV.as_bytes()),
        ("OEBPS/text/c.xhtml", chapter),
        ("OEBPS/text/notes.xhtml", NOTES.as_bytes()),
        // The chapter is also the style sheet, so the CSS parser gets the bytes too.
        ("OEBPS/styles/book.css", chapter),
    ];
    for (name, bytes) in entries {
        zip.start_file(name, stored).ok()?;
        zip.write_all(bytes).ok()?;
    }
    Some(zip.finish().ok()?.into_inner())
}

fn highlight(id: &str, text: String, anchor: AnnotationAnchor) -> Annotation {
    Annotation {
        id: id.to_owned(),
        source: "mac".to_owned(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Yellow,
        text,
        note: None,
        chapter_title: None,
        chapter_index: Some(0),
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: Some(anchor),
        location: None,
        page: None,
    }
}

fuzz_target!(|data: &[u8]| {
    let dir = std::env::temp_dir().join(format!("ryn-fuzz-{}-lib_chapter", std::process::id()));
    let path = dir.join("book.epub");
    let Some(book) = epub(data) else {
        return;
    };
    if std::fs::create_dir_all(&dir).is_err() || std::fs::write(&path, book).is_err() {
        return;
    }
    let Ok(doc) = ReaderDoc::open(&path, &dir.join("images")) else {
        return;
    };
    let _ = doc.toc();
    for index in 0..doc.chapters().len() {
        let _ = doc.chapter(index);
    }
    if let Some(text) = doc.chapter_text(0) {
        let len = text.len();
        let range = len / 4..len / 2;
        let quote = text.shown_slice(range.clone());
        let path = doc.chapters()[0].clone();
        let mut anchor = ryn_reader::fuzz_api::make_anchor(&path, text, range.clone(), "a");
        let stored = highlight("stored", quote.clone(), anchor.clone());
        // An anchor of another edition, at another place: the reader searches for it.
        anchor.book_hash = "b".to_owned();
        anchor.start = anchor.start.wrapping_add(len as u32 / 3);
        anchor.end = anchor.end.wrapping_add(1);
        let moved = highlight("moved", quote, anchor);
        let _ = doc.place_highlights(0, &["a"], &[stored, moved]);
        let _ = doc.capture(0, range.clone());
        let _ = doc.chapter_title(0, range.start as u32);
        let position = ReadingPosition {
            chapter: path,
            offset: range.start as u32,
        };
        let _ = doc.bookmark(&position, "m".to_owned(), Timestamp(0));
    }
    // The images of a run do not fill the disk over a long run.
    let _ = std::fs::remove_dir_all(dir.join("images"));
});
