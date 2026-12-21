//! The converted book holds no file that a link entry names, and no file name that hides
//! letters or breaks a line.

use super::*;

use std::io::{Cursor, Write};

const CONTAINER: &[u8] = br#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

/// The name of an image with a direction override and a space of zero width.
const DECEIVING: &str = "OEBPS/images/Payment\u{202E}gpj.exe\u{200B}.png";

/// The name of an image with a line feed, a carriage return, and a tab.
const BROKEN_LINES: &str = "OEBPS/images/line\nbreak\rtab\t.png";

fn png() -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    image::RgbImage::new(2, 2)
        .write_to(&mut out, image::ImageFormat::Png)
        .unwrap();
    out.into_inner()
}

fn package(manifest: &str, spine: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:5f0c3a52-8f0e-4d5b-9a51-0c2e7b1d4e12</dc:identifier><dc:title>Names</dc:title><dc:language>en</dc:language><meta name="cover" content="cover"/></metadata><manifest>{manifest}</manifest><spine>{spine}</spine></package>"#
    )
    .into_bytes()
}

fn chapter(body: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title></head><body>{body}</body></html>"#
    )
    .into_bytes()
}

/// A ZIP archive of `files`, and of a symbolic link for each pair of `links`.
fn archive(files: &[(&str, Vec<u8>)], links: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, data) in files {
        zip.start_file(*name, stored).unwrap();
        zip.write_all(data).unwrap();
    }
    for (name, target) in links {
        zip.add_symlink(*name, *target, stored).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn a_link_entry_is_no_file_of_the_converted_book() {
    let manifest = r#"<item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/><item id="c2" href="c2.xhtml" media-type="application/xhtml+xml"/><item id="cover" href="images/cover.jpg" media-type="image/jpeg"/>"#;
    let bytes = archive(
        &[
            ("mimetype", b"application/epub+zip".to_vec()),
            ("META-INF/container.xml", CONTAINER.to_vec()),
            (
                "OEBPS/content.opf",
                package(manifest, r#"<itemref idref="c1"/><itemref idref="c2"/>"#),
            ),
            (
                "OEBPS/c1.xhtml",
                chapter(r#"<p>Zoo chapter one.</p><img src="images/cover.jpg" alt=""/>"#),
            ),
        ],
        &[
            ("OEBPS/c2.xhtml", "/etc/passwd"),
            ("OEBPS/images/cover.jpg", "../../../../etc/hosts"),
        ],
    );
    let converted = convert(&bytes, Kind::Epub2).unwrap();
    let mut chapter_one = false;
    for item in &converted.items {
        let text = String::from_utf8_lossy(&item.data);
        assert!(
            !text.contains("/etc/passwd") && !text.contains("etc/hosts"),
            "{}: {text}",
            item.href
        );
        chapter_one |= text.contains("Zoo chapter one.");
    }
    assert!(chapter_one, "the first chapter stays");
    assert!(
        converted
            .items
            .iter()
            .all(|i| !i.href.contains("cover.jpg")),
        "the link of the cover is no item"
    );
}

#[test]
fn an_image_name_that_is_not_clean_gets_a_clean_name() {
    let manifest = r#"<item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/><item id="i1" href="images/Payment%E2%80%AEgpj.exe%E2%80%8B.png" media-type="image/png"/><item id="i2" href="images/line%0Abreak%0Dtab%09.png" media-type="image/png"/>"#;
    let bytes = archive(
        &[
            ("mimetype", b"application/epub+zip".to_vec()),
            ("META-INF/container.xml", CONTAINER.to_vec()),
            (
                "OEBPS/content.opf",
                package(manifest, r#"<itemref idref="c1"/>"#),
            ),
            (
                "OEBPS/c1.xhtml",
                chapter(
                    r#"<p>Before the picture.</p><p><img src="images/Payment%E2%80%AEgpj.exe%E2%80%8B.png" alt="A receipt"/><img src="images/line%0Abreak%0Dtab%09.png" alt="lines"/></p><p>After the picture.</p>"#,
                ),
            ),
            (DECEIVING, png()),
            (BROKEN_LINES, png()),
        ],
        &[],
    );
    let converted = convert(&bytes, Kind::Epub2).unwrap();
    let hrefs: Vec<&str> = converted.items.iter().map(|i| i.href.as_str()).collect();
    for href in &hrefs {
        assert!(ryn_parse::clean::is_clean(href), "{href:?}");
    }
    assert!(hrefs.contains(&"images/Paymentgpj.exe.png"), "{hrefs:?}");
    assert!(hrefs.contains(&"images/line break tab .png"), "{hrefs:?}");
    let chapter = converted
        .items
        .iter()
        .map(|i| String::from_utf8_lossy(&i.data).into_owned())
        .find(|text| text.contains("Before the picture."))
        .unwrap();
    assert!(
        chapter.contains("src=\"images/Paymentgpj.exe.png\""),
        "{chapter}"
    );
    assert!(
        chapter.contains("src=\"images/line%20break%20tab%20.png\""),
        "{chapter}"
    );
    assert!(!chapter.contains('\u{202E}') && !chapter.contains('\u{200B}'));
}
