use std::io::Write;

use super::*;

/// An EPUB 2 with the package `OPS/package.opf`, one spine document `OPS/text.xhtml`,
/// the manifest items `(id, href, media-type)` (each with a file), and
/// `<meta name="cover" content="{cover}">`.
fn epub2(items: &[(&str, &str, &str)], cover: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", stored).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    zip.start_file("OPS/text.xhtml", stored).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>T</title></head><body><p>Text.</p></body></html>"#,
    )
    .unwrap();
    let mut manifest =
        String::from(r#"<item id="t" href="text.xhtml" media-type="application/xhtml+xml"/>"#);
    for (id, href, media) in items {
        manifest.push_str(&format!(
            r#"<item id="{id}" href="{href}" media-type="{media}"/>"#
        ));
        zip.start_file(format!("OPS/{href}"), stored).unwrap();
        zip.write_all(b"bytes").unwrap();
    }
    zip.start_file("OPS/package.opf", stored).unwrap();
    write!(
        zip,
        r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">x</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language><meta name="cover" content="{cover}"/></metadata><manifest>{manifest}</manifest><spine><itemref idref="t"/></spine></package>"#
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

fn cover_of(items: &[(&str, &str, &str)], cover: &str) -> Option<String> {
    Package::read(&epub2(items, cover)).unwrap().cover_path()
}

#[test]
fn the_path_fallback_matches_only_a_whole_file_name() {
    // `back-cover.jpg` ends with `cover.jpg`, but it is another file.
    let both = [
        ("a", "images/back-cover.jpg", "image/jpeg"),
        ("b", "images/cover.jpg", "image/jpeg"),
    ];
    assert_eq!(
        cover_of(&both, "cover.jpg").as_deref(),
        Some("OPS/images/cover.jpg")
    );
    assert_eq!(
        cover_of(&both[..1], "cover.jpg"),
        None,
        "no item has the file name cover.jpg"
    );
    // A match at the start of the path is a match.
    assert_eq!(
        cover_of(&both, "OPS/images/cover.jpg").as_deref(),
        Some("OPS/images/cover.jpg")
    );
}

#[test]
fn the_path_fallback_takes_only_an_image() {
    let items = [
        ("a", "text/cover.jpg", "application/xhtml+xml"),
        ("b", "images/cover.jpg", "image/jpeg"),
    ];
    assert_eq!(
        cover_of(&items, "cover.jpg").as_deref(),
        Some("OPS/images/cover.jpg")
    );
    assert_eq!(
        cover_of(&items[..1], "cover.jpg"),
        None,
        "the only match is not an image"
    );
}
