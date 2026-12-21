//! A merged book holds no file name that hides letters or breaks a line: the source reader
//! gives such a file a clean name, and the references follow (`clean_names` of
//! `source.rs`).

use std::io::{Cursor, Read, Write};

use super::*;

const CONTAINER: &str = r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

fn png(shade: u8) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    image::RgbImage::from_pixel(2, 2, image::Rgb([shade, shade, shade]))
        .write_to(&mut out, image::ImageFormat::Png)
        .unwrap();
    out.into_inner()
}

/// An EPUB 3 book of one chapter that shows the image `image` (an entry name) through
/// the reference `src`.
fn book(title: &str, image: &str, href: &str, shade: u8) -> Vec<u8> {
    let opf = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:{title}</dc:identifier><dc:title>{title}</dc:title><dc:language>en</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="c1" href="text/ch1.xhtml" media-type="application/xhtml+xml"/><item id="i1" href="{href}" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#
    );
    let nav = r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>Contents</title></head><body><nav epub:type="toc"><ol><li><a href="text/ch1.xhtml">One</a></li></ol></nav></body></html>"#;
    let chapter = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title></head><body><p>Before the picture.</p><p><img src="../{href}" alt="A picture"/></p><p>After the picture.</p></body></html>"#
    );
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let entries: [(&str, Vec<u8>); 6] = [
        ("mimetype", b"application/epub+zip".to_vec()),
        ("META-INF/container.xml", CONTAINER.as_bytes().to_vec()),
        ("OEBPS/content.opf", opf.into_bytes()),
        ("OEBPS/nav.xhtml", nav.as_bytes().to_vec()),
        ("OEBPS/text/ch1.xhtml", chapter.into_bytes()),
        (image, png(shade)),
    ];
    for (name, data) in entries {
        zip.start_file(name, stored).unwrap();
        zip.write_all(&data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn a_merged_book_gives_an_image_a_clean_name() {
    let books = [
        book(
            "Payment Picture",
            "OEBPS/images/Payment\u{202E}gpj.exe\u{200B}.png",
            "images/Payment%E2%80%AEgpj.exe%E2%80%8B.png",
            10,
        ),
        book(
            "Broken Lines",
            "OEBPS/images/line\nbreak\rtab\t.png",
            "images/line%0Abreak%0Dtab%09.png",
            200,
        ),
    ];
    let books = books.map(|epub| MergeBook {
        epub,
        title: "A book".into(),
        cover: None,
    });
    let options = MergeOptions {
        book: NewBook {
            title: "Merged".into(),
            authors: vec!["An Author".into()],
            series: None,
            uid: "urn:uuid:merged".into(),
        },
        cover: None,
        cover_pages: false,
    };
    let merged = merge(&books, &options).unwrap();
    let mut zip = zip::ZipArchive::new(Cursor::new(merged)).unwrap();
    let names: Vec<String> = zip.file_names().map(str::to_owned).collect();
    for name in &names {
        assert!(ryn_parse::clean::is_clean(name), "{name:?}");
    }
    assert!(
        names
            .iter()
            .any(|n| n == "book-1/OEBPS/images/Paymentgpj.exe.png"),
        "{names:?}"
    );
    assert!(
        names
            .iter()
            .any(|n| n == "book-2/OEBPS/images/line break tab .png"),
        "{names:?}"
    );
    let mut texts = Vec::new();
    for name in &names {
        let mut data = Vec::new();
        zip.by_name(name).unwrap().read_to_end(&mut data).unwrap();
        texts.push((name.clone(), String::from_utf8_lossy(&data).into_owned()));
    }
    for (name, text) in &texts {
        for hidden in ['\u{202E}', '\u{200B}'] {
            assert!(!text.contains(hidden), "{hidden:?} in {name}");
        }
        assert!(!text.contains("line\nbreak"), "a line break in {name}");
    }
    let first = &texts
        .iter()
        .find(|(name, _)| name == "book-1/OEBPS/text/ch1.xhtml")
        .unwrap()
        .1;
    assert!(
        first.contains("src=\"../images/Paymentgpj.exe.png\""),
        "{first}"
    );
    let second = &texts
        .iter()
        .find(|(name, _)| name == "book-2/OEBPS/text/ch1.xhtml")
        .unwrap()
        .1;
    assert!(
        second.contains("src=\"../images/line%20break%20tab%20.png\""),
        "{second}"
    );
}
