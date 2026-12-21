//! The conversion of an EPUB 2 package reads only the files that the book names
//! (`read_listed`): an entry that the manifest does not list is not decompressed.

use super::*;

use std::io::Write;

const CONTAINER: &[u8] = br#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

const OPF: &[u8] = br#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:5f0c3a52-8f0e-4d5b-9a51-0c2e7b1d4e11</dc:identifier><dc:title>Ballast</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#;

const CHAPTER: &[u8] = br#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title></head><body><p>The only chapter.</p></body></html>"#;

/// The bytes of the entry that the manifest does not list. A byte of it changes after
/// its checksum is written, so a read of it fails.
const MARKER: &[u8] = b"UNLISTED-BALLAST-MARKER-A";

/// An EPUB 2 book of one chapter, with the extra entry `extra` that holds `MARKER`.
fn book(extra: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let entries: [(&str, &[u8]); 5] = [
        ("mimetype", b"application/epub+zip"),
        ("META-INF/container.xml", CONTAINER),
        ("OEBPS/content.opf", OPF),
        ("OEBPS/c1.xhtml", CHAPTER),
        (extra, MARKER),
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

#[test]
fn an_entry_that_the_manifest_does_not_list_is_not_read() {
    let bytes = book("OEBPS/ballast/b1.bin");
    // The control: a read of every entry reads the broken one and fails.
    assert!(read_zip(&bytes).is_err());
    let package = convert(&bytes, Kind::Epub2).unwrap();
    assert!(
        package
            .items
            .iter()
            .all(|item| !item.href.contains("ballast")),
        "the unlisted entry is no item of the converted book"
    );
}

#[test]
fn an_entry_of_meta_inf_is_still_read() {
    // The files of META-INF/ hold the encryption and the rights of the book, which the
    // conversion checks, so they are read whether the manifest lists them or not.
    let bytes = book("META-INF/extra.xml");
    assert!(convert(&bytes, Kind::Epub2).is_err());
}
