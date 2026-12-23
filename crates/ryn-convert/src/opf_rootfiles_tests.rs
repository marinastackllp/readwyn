use std::io::{Cursor, Write};

fn book(version: &str) -> Vec<u8> {
    let opf = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="{version}" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">zoo</dc:identifier><dc:title>Zoo</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#
    );
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, data) in [
        ("mimetype", "application/epub+zip"),
        (
            "META-INF/container.xml",
            r#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="book.pdf" media-type="application/pdf"/><rootfile full-path="100%25/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
        ),
        ("book.pdf", "%PDF-1.4"),
        ("100%/content.opf", &opf),
        (
            "100%/c1.xhtml",
            r#"<html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title></head><body><p>Zoo text.</p></body></html>"#,
        ),
    ] {
        zip.start_file(name, stored).unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn a_send_to_a_kindle_takes_the_package_after_a_pdf_rendition() {
    let epub = book("3.0");
    assert_eq!(crate::classify(&epub).unwrap(), crate::SourceKind::Epub3);

    let output = crate::epub_bytes_to_mobi6(&epub, &crate::MobiMeta::default()).unwrap();

    let pdb = crate::pdb::Pdb::parse(&output.bytes).unwrap();
    let section = crate::mobi::Section::new(&pdb, 0, pdb.record_count()).unwrap();
    let text = String::from_utf8(section.text().unwrap()).unwrap();
    assert!(text.contains("Zoo text."), "{text}");
}

#[test]
fn an_epub_2_converts_from_the_package_after_a_pdf_rendition() {
    let epub = crate::convert(&book("2.0")).unwrap().epub;

    let mut converted = ryn_formats::Epub::from_bytes(epub).unwrap();
    let documents = converted.spine_documents();
    let chapter = converted.read_entry(&documents[0]).unwrap().unwrap();
    assert!(String::from_utf8(chapter).unwrap().contains("Zoo text."));
}
