//! The MOBI of a Kindle send reads only the files that the book names: an entry that the
//! manifest does not list is not decompressed, and a broken entry of the manifest (a CRC or
//! a size that lies) is left out.

use std::io::Write;

use super::*;

const CONTAINER: &[u8] = br#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

const OPF: &[u8] = br#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:5f0c3a52-8f0e-4d5b-9a51-0c2e7b1d4e12</dc:identifier><dc:title>Ballast</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/><item id="c2" href="c2.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/><itemref idref="c2"/></spine></package>"#;

const CHAPTER: &[u8] = br#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title></head><body><p>ZOO-GOOD-CHAPTER</p></body></html>"#;

/// The bytes of a broken entry: a byte of it changes after its checksum is written.
const MARKER: &[u8] = b"BROKEN-ENTRY-MARKER-A";

/// An EPUB 3 book of the chapter `c1.xhtml` and the entry `broken`, which holds `MARKER`
/// and fails its read.
fn book(broken: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let entries: [(&str, &[u8]); 5] = [
        ("mimetype", b"application/epub+zip"),
        ("META-INF/container.xml", CONTAINER),
        ("OEBPS/content.opf", OPF),
        ("OEBPS/c1.xhtml", CHAPTER),
        (broken, MARKER),
    ];
    for (name, data) in entries {
        zip.start_file(name, stored).unwrap();
        zip.write_all(data).unwrap();
    }
    let mut bytes = zip.finish().unwrap().into_inner();
    let at = bytes
        .windows(MARKER.len())
        .position(|window| window == MARKER)
        .unwrap();
    bytes[at + MARKER.len() - 1] = b'B';
    bytes
}

fn meta() -> MobiMeta {
    MobiMeta {
        title: "Ballast".to_owned(),
        authors: vec!["Zoo Author".to_owned()],
        ..MobiMeta::default()
    }
}

#[test]
fn an_entry_that_the_manifest_does_not_list_is_not_read() {
    let output = epub_bytes_to_mobi6(&book("OEBPS/ballast/b1.bin"), &meta());
    assert!(output.is_ok(), "{:?}", output.err());
}

#[test]
fn a_chapter_that_does_not_read_is_left_out() {
    let output = epub_bytes_to_mobi6(&book("OEBPS/c2.xhtml"), &meta()).unwrap();
    let pdb = crate::pdb::Pdb::parse(&output.bytes).unwrap();
    let section = crate::mobi::Section::new(&pdb, 0, pdb.record_count()).unwrap();
    let text = String::from_utf8(section.text().unwrap()).unwrap();
    assert!(text.contains("ZOO-GOOD-CHAPTER"), "{text}");
}
