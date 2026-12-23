//! A tool on Windows can write `\` in the paths of a book: in the names of the ZIP entries,
//! in the manifest, and in the references of the documents.

use std::io::{Cursor, Write};

use super::*;

fn png() -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    image::RgbImage::from_pixel(2, 2, image::Rgb([9, 9, 9]))
        .write_to(&mut out, image::ImageFormat::Png)
        .unwrap();
    out.into_inner()
}

fn chapter(body: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>T</title><link rel="stylesheet" href="..\styles\main.css"/></head><body>{body}</body></html>"#
    )
    .into_bytes()
}

/// An EPUB 3 of the chapters `text\c1.xhtml` and `text\c2.xhtml`, the picture
/// `images\pic.png`, which is the cover, and the style sheet `styles\main.css`. Only the
/// entries of `files` are in the archive.
fn book(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let package: [(&str, &[u8]); 3] = [
        ("mimetype", b"application/epub+zip"),
        (
            "META-INF/container.xml",
            br#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
        ),
        (
            "content.opf",
            br#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">zoo</dc:identifier><dc:title>Zoo</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c1" href="text\c1.xhtml" media-type="application/xhtml+xml"/><item id="c2" href="text\c2.xhtml" media-type="application/xhtml+xml"/><item id="css" href="styles\main.css" media-type="text/css"/><item id="pic" href="images\pic.png" media-type="image/png" properties="cover-image"/></manifest><spine><itemref idref="c1"/><itemref idref="c2"/></spine></package>"#,
        ),
    ];
    for (name, data) in package {
        zip.start_file(name, stored).unwrap();
        zip.write_all(data).unwrap();
    }
    for (name, data) in files {
        zip.start_file(*name, stored).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn a_book_with_backslashes_in_its_paths_keeps_its_text_links_styles_and_pictures() {
    let first = chapter(
        r#"<p>Zoo text.</p><p class="loud">Roar.</p><p><a href="c2.xhtml">Next</a></p><p><img src="..\images\pic.png" alt=""/></p>"#,
    );
    let epub = book(&[
        (r"text\c1.xhtml", first),
        (r"text\c2.xhtml", chapter("<p>The end.</p>")),
        (r"images\pic.png", png()),
        (r"styles\main.css", b".loud { font-weight: bold }".to_vec()),
    ]);
    let spine: Vec<String> = ryn_formats::Epub::from_bytes(epub.clone())
        .unwrap()
        .spine_documents();

    let output = epub_bytes_to_mobi6(&epub, &MobiMeta::default()).unwrap();

    let pdb = crate::pdb::Pdb::parse(&output.bytes).unwrap();
    let section = crate::mobi::Section::new(&pdb, 0, pdb.record_count()).unwrap();
    let text = String::from_utf8(section.text().unwrap()).unwrap();
    let [one, two] = &output.sections[..] else {
        panic!("{:?}", output.sections);
    };
    let of = |s: &MobiSection| &text[s.start as usize..s.end as usize];
    assert!(of(one).contains("Zoo text."), "{text}");
    assert!(of(one).contains("<b>Roar.</b>"), "{text}");
    assert!(
        of(one).contains(&format!("<a filepos={:010}>Next</a>", two.start)),
        "{text}"
    );
    assert!(of(one).contains("<img recindex=\"00001\"/>"), "{text}");
    assert!(of(two).contains("The end."), "{text}");
    assert_eq!(
        Package::read(&epub).unwrap().cover_path().as_deref(),
        Some("images/pic.png")
    );
    assert_eq!([&one.chapter, &two.chapter], [&spine[0], &spine[1]]);
}

#[test]
fn a_book_without_one_file_of_its_spine_gives_no_empty_mobi() {
    let output = epub_bytes_to_mobi6(&book(&[(r"images\pic.png", png())]), &MobiMeta::default());
    assert!(
        matches!(output, Err(ConvertError::Corrupt(_))),
        "{:?}",
        output.map(|o| o.sections)
    );
}
