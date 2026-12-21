// The safe behavior: the converter never inflates the entries that the package does not
// list, so an archive whose extra entries inflate to more than a total limit converts
// without them. The test uses 5 entries of 256 MB (1.25 GB in total, at a deflate ratio
// of about 1000:1) that the package does not list.

use std::io::Write;

/// The limit of one entry in `read_zip` (`MAX_ENTRY`).
const ENTRY: usize = 256 * 1024 * 1024;

fn epub2(bombs: usize) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    zip.start_file("OEBPS/content.opf", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:7d1c1f0e-5b0a-4c55-9d0e-3c1d8f1b2a77</dc:identifier><dc:title>Bomb</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
    )
    .unwrap();
    zip.start_file("OEBPS/c1.xhtml", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title></head><body><p>The only chapter.</p></body></html>"#,
    )
    .unwrap();
    let fast = deflated.compression_level(Some(1));
    let chunk = vec![0u8; 1024 * 1024];
    for n in 0..bombs {
        zip.start_file(format!("OEBPS/x{n}"), fast).unwrap();
        for _ in 0..ENTRY / chunk.len() {
            zip.write_all(&chunk).unwrap();
        }
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn sec_zip_bomb_epub_converts_without_its_unlisted_entries() {
    // The control: the same book without the extra entries converts.
    let plain = epub2(0);
    assert!(
        ryn_convert::convert(&plain).is_ok(),
        "the control EPUB 2 does not convert: {:?}",
        ryn_convert::convert(&plain).err()
    );

    let bombs = 5;
    let bomb = epub2(bombs);
    // The path of `ryn-host/src/convert.rs`: classify, then convert. The safe
    // behavior: the converter reads only the files that the book names
    // (`read_listed`), so the extra entries are never inflated, and the book converts
    // without them. A refusal is safe too.
    let classified = ryn_convert::classify(&bomb);
    let Ok(kind) = &classified else {
        return;
    };
    assert!(kind.needs_conversion(), "classify gave {classified:?}");
    let Ok(conversion) = ryn_convert::convert(&bomb) else {
        return;
    };
    let archive = zip::ZipArchive::new(std::io::Cursor::new(conversion.epub)).unwrap();
    let extra: Vec<&str> = archive
        .file_names()
        .filter(|name| name.contains("OEBPS/x"))
        .collect();
    assert!(
        extra.is_empty(),
        "the converted book holds the entries that the book does not name: {extra:?}"
    );
}
