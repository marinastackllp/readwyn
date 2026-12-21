use std::io::Write;
use std::path::PathBuf;

use ryn_api::Format;
use ryn_formats::extract_text;

const CONTAINER: &[u8] = br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles><rootfile full-path="OPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#;

const DOCUMENT_TEXT: usize = 8 * 1024 * 1024;

const ITEMREFS: usize = 40;

/// The largest entry that the EPUB reader reads (`MAX_ENTRY_SIZE` of `epub.rs`). A text
/// of a whole book that is larger than this is not a book that the importer must keep.
const LIMIT: usize = 256 * 1024 * 1024;

fn write_crafted_epub() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ryn-hardening-sec_s12_0-{}-repeated_itemrefs",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("book.epub");

    let mut opf = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="id">urn:uuid:12345678-1234-1234-1234-123456789abc</dc:identifier>
    <dc:title>Repeated spine</dc:title>
    <dc:language>en</dc:language>
  </metadata>
  <manifest>
    <item id="x" href="x.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine>
"#,
    );
    for _ in 0..ITEMREFS {
        opf.push_str("    <itemref idref=\"x\"/>\n");
    }
    opf.push_str("  </spine>\n</package>\n");

    let mut document = String::with_capacity(DOCUMENT_TEXT + 64);
    document.push_str("<html><body><p>");
    for _ in 0..DOCUMENT_TEXT / 5 {
        document.push_str("word ");
    }
    document.push_str("</p></body></html>");

    let file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut zip = zip::ZipWriter::new(file);
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", deflated).unwrap();
    zip.write_all(CONTAINER).unwrap();
    zip.start_file("OPS/package.opf", deflated).unwrap();
    zip.write_all(opf.as_bytes()).unwrap();
    zip.start_file("OPS/x.xhtml", deflated).unwrap();
    zip.write_all(document.as_bytes()).unwrap();
    zip.finish().unwrap().flush().unwrap();
    path
}

/// An EPUB of about 40 KB with one document of 8 MiB of text and 40 spine `itemref`
/// elements that all refer to it. Without a limit, the text is about 320 MiB (the one
/// document 40 times), and `parts.join` holds it twice. The safe behavior: the
/// extraction rejects the file, or the text is at most 256 MiB (for example because each
/// spine document counts once, or because the total has a limit).
#[test]
fn sec_epub_text_of_repeated_spine_itemrefs_stays_bounded() {
    let path = write_crafted_epub();
    let size = std::fs::metadata(&path).unwrap().len();
    assert!(size < 1024 * 1024, "the crafted file is {size} bytes");

    match extract_text(&path, Format::Epub) {
        Err(_) => {}
        Ok(text) => assert!(
            text.len() <= LIMIT,
            "a file of {size} bytes gave {} bytes of text: the one spine document was read \
             once for each of its {ITEMREFS} itemrefs, with no limit for the total",
            text.len()
        ),
    }
}
