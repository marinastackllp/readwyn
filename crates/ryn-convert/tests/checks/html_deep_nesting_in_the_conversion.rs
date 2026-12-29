use std::io::Write;

/// A level takes some KB of the 512 MB of stack of the conversion, so without a limit of the
/// depth, the stack ends.
const LEVELS: usize = 150_000;

fn epub2_with_document(document: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", stored).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    zip.start_file("OPS/c.xhtml", deflated).unwrap();
    zip.write_all(document.as_bytes()).unwrap();
    zip.start_file("OPS/package.opf", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">x</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c"/></spine></package>"#,
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

#[test]
fn sec_deeply_nested_html_does_not_abort_the_conversion() {
    let document = format!(
        r#"<html xmlns="http://www.w3.org/1999/xhtml"><head><title>c</title></head><body>{}deep</body></html>"#,
        "<b>".repeat(LEVELS)
    );
    let conversion = ryn_convert::convert(&epub2_with_document(&document)).expect("a book");
    assert!(matches!(conversion.kind, ryn_convert::SourceKind::Epub2(_)));
    assert_eq!(crate::support::text_of(&conversion.epub), "deep");
}
