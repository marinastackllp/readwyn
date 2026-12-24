use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};

use super::*;

const CONTAINER: &str = r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

const DRAWING: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 9 9"><g id="tower"><image xlink:href="stone.png" width="9" height="9"/></g><text>Lighthouse</text></svg>"##;

pub(super) fn png(shade: u8) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    image::RgbImage::from_pixel(2, 2, image::Rgb([shade, shade, shade]))
        .write_to(&mut out, image::ImageFormat::Png)
        .unwrap();
    out.into_inner()
}

pub(super) fn page(title: &str, body: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>{title}</title></head><body><h1>{title}</h1>{body}</body></html>"#
    )
    .into_bytes()
}

pub(super) fn book(
    title: &str,
    manifest: &str,
    spine: &[&str],
    contents: &[(&str, &str)],
    files: &[(&str, Vec<u8>)],
) -> Vec<u8> {
    let spine: String = spine
        .iter()
        .map(|id| format!(r#"<itemref idref="{id}"/>"#))
        .collect();
    let contents: String = contents
        .iter()
        .map(|(href, label)| format!(r#"<li><a href="{href}">{label}</a></li>"#))
        .collect();
    let opf = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:{title}</dc:identifier><dc:title>{title}</dc:title><dc:language>en</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>{manifest}</manifest><spine>{spine}</spine></package>"#
    );
    let nav = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>Contents</title></head><body><nav epub:type="toc"><ol>{contents}</ol></nav></body></html>"#
    );
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut put = |name: &str, data: &[u8]| {
        zip.start_file(name, stored).unwrap();
        zip.write_all(data).unwrap();
    };
    put("mimetype", b"application/epub+zip");
    put("META-INF/container.xml", CONTAINER.as_bytes());
    put("OEBPS/content.opf", opf.as_bytes());
    put("OEBPS/nav.xhtml", nav.as_bytes());
    for (name, data) in files {
        put(&format!("OEBPS/{name}"), data);
    }
    zip.finish().unwrap().into_inner()
}

pub(super) fn files_of(epub: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut zip = zip::ZipArchive::new(Cursor::new(epub)).unwrap();
    (0..zip.len())
        .map(|i| {
            let mut entry = zip.by_index(i).unwrap();
            let mut data = Vec::new();
            entry.read_to_end(&mut data).unwrap();
            (entry.name().to_owned(), data)
        })
        .collect()
}

fn spine_of(epub: &[u8]) -> Vec<(String, String)> {
    let source = source::Source::read(epub).unwrap();
    source
        .spine_items()
        .into_iter()
        .map(|(_, item)| (item.full.clone(), item.media_type.clone()))
        .collect()
}

fn new_book(title: &str) -> NewBook {
    NewBook {
        title: title.into(),
        uid: format!("urn:uuid:{title}"),
        ..NewBook::default()
    }
}

pub(super) fn split_at(epub: &[u8], entries: &[usize]) -> Vec<Vec<u8>> {
    let parts = entries
        .iter()
        .map(|&entry| SplitPart {
            entry,
            book: new_book(&format!("part-{entry}")),
        })
        .collect();
    split(epub, &SplitOptions { parts }).unwrap()
}

pub(super) const XHTML: &str = "application/xhtml+xml";

#[test]
fn a_split_keeps_a_chapter_with_another_media_type() {
    for media_type in [
        r#"media-type="application/xml""#,
        r#"media-type="text/xhtml""#,
        r#"media-type="application/xhtml+xml; charset=utf-8""#,
        "",
    ] {
        let manifest = format!(
            r#"<item id="c1" href="ch1.xhtml" media-type="{XHTML}"/><item id="c2" href="ch2.xhtml" {media_type}/><item id="c3" href="ch3.xhtml" media-type="{XHTML}"/>"#
        );
        let source = book(
            "Three",
            &manifest,
            &["c1", "c2", "c3"],
            &[
                ("ch1.xhtml", "One"),
                ("ch2.xhtml", "Two"),
                ("ch3.xhtml", "Three"),
            ],
            &[
                ("ch1.xhtml", page("One", "<p>The first tale.</p>")),
                ("ch2.xhtml", page("Two", "<p>The second tale.</p>")),
                ("ch3.xhtml", page("Three", "<p>The third tale.</p>")),
            ],
        );
        let parts = split_at(&source, &[0, 2]);
        assert_eq!(
            spine_of(&parts[0]),
            [
                ("OEBPS/ch1.xhtml".to_owned(), XHTML.to_owned()),
                ("OEBPS/ch2.xhtml".to_owned(), XHTML.to_owned()),
            ],
            "{media_type}"
        );
        let text = String::from_utf8(files_of(&parts[0])["OEBPS/ch2.xhtml"].clone()).unwrap();
        assert!(text.contains("The second tale."), "{text}");

        let sheet = outline(&source).unwrap();
        assert!(sheet.entries[1].splittable, "{media_type}");
        assert_eq!(sheet.entries[1].words_before, 4);
        assert_eq!(sheet.entries[2].words_before, 8);
        assert_eq!(sheet.words, 12);
    }
}

fn illustrated() -> Vec<u8> {
    let manifest = format!(
        r#"<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/><item id="c1" href="ch1.xhtml" media-type="{XHTML}"/><item id="svg" href="drawing.svg" media-type="image/svg+xml"/><item id="stone" href="stone.png" media-type="image/png"/><item id="photo" href="photo.png" media-type="image/png" fallback="words"/><item id="words" href="words.xhtml" media-type="{XHTML}"/><item id="c2" href="ch2.xhtml" media-type="{XHTML}"/>"#
    );
    book(
        "Illustrated",
        &manifest,
        &["c1", "svg", "photo", "ncx", "svg", "c2"],
        &[
            ("ch1.xhtml", "One"),
            ("drawing.svg#tower", "The drawing"),
            ("ch2.xhtml", "Two"),
        ],
        &[
            (
                "toc.ncx",
                br#"<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/"/>"#.to_vec(),
            ),
            ("ch1.xhtml", page("One", "<p>The first tale.</p>")),
            ("drawing.svg", DRAWING.into()),
            ("stone.png", png(10)),
            ("photo.png", png(200)),
            ("words.xhtml", page("Words", "<p>A photo.</p>")),
            (
                "ch2.xhtml",
                page("Two", r#"<p><img src="drawing.svg" alt=""/></p>"#),
            ),
        ],
    )
}

fn names(spine: &[(String, String)]) -> Vec<&str> {
    spine.iter().map(|(name, _)| name.as_str()).collect()
}

#[test]
fn a_split_keeps_a_page_that_is_a_drawing_or_an_image() {
    let source = illustrated();
    let parts = split_at(&source, &[0, 2]);
    let spine = spine_of(&parts[0]);
    assert_eq!(
        names(&spine),
        [
            "OEBPS/ch1.xhtml",
            "OEBPS/drawing.svg",
            "OEBPS/photo.png",
            "OEBPS/drawing.svg"
        ]
    );
    let files = files_of(&parts[0]);
    assert_eq!(files["OEBPS/drawing.svg"], DRAWING.as_bytes());
    assert_eq!(files["OEBPS/stone.png"], png(10));
    assert_eq!(files["OEBPS/photo.png"], png(200));
    assert!(files.contains_key("OEBPS/words.xhtml"));
    let opf = String::from_utf8(files["OEBPS/content.opf"].clone()).unwrap();
    assert!(opf.contains(r#"fallback="words""#), "{opf}");
    let nav = String::from_utf8(files["OEBPS/nav.xhtml"].clone()).unwrap();
    assert!(nav.contains("drawing.svg#tower"), "{nav}");

    assert_eq!(names(&spine_of(&parts[1])), ["OEBPS/ch2.xhtml"]);
    let files = files_of(&parts[1]);
    assert_eq!(files["OEBPS/drawing.svg"], DRAWING.as_bytes());
    assert_eq!(files["OEBPS/stone.png"], png(10));
}

#[test]
fn a_new_book_can_start_at_a_drawing() {
    let source = illustrated();
    let sheet = outline(&source).unwrap();
    assert!(sheet.entries[1].splittable);
    assert_eq!(sheet.entries[1].words_before, 4);
    assert_eq!(sheet.entries[2].words_before, 4);

    let parts = split_at(&source, &[1]);
    assert_eq!(
        names(&spine_of(&parts[0])),
        [
            "OEBPS/drawing.svg",
            "OEBPS/photo.png",
            "OEBPS/drawing.svg",
            "OEBPS/ch2.xhtml"
        ]
    );
}

#[test]
fn a_split_keeps_the_reading_order_of_a_chapter_that_comes_twice() {
    let manifest = format!(
        r#"<item id="c1" href="ch1.xhtml" media-type="{XHTML}"/><item id="again" href="ch1.xhtml" media-type="{XHTML}"/><item id="c2" href="ch2.xhtml" media-type="{XHTML}"/>"#
    );
    let song = r#"<p>The first verse.</p><h2 id="b">B</h2><p>The second verse.</p>"#;
    for repeated in ["c1", "again"] {
        let source = book(
            "Song",
            &manifest,
            &["c1", "c2", repeated],
            &[
                ("ch1.xhtml", "One"),
                ("ch1.xhtml#b", "B"),
                ("ch2.xhtml", "Two"),
            ],
            &[
                ("ch1.xhtml", page("One", song)),
                ("ch2.xhtml", page("Two", "<p>The tale.</p>")),
            ],
        );
        let whole = &split_at(&source, &[0])[0];
        assert_eq!(
            names(&spine_of(whole)),
            ["OEBPS/ch1.xhtml", "OEBPS/ch2.xhtml", "OEBPS/ch1.xhtml"],
            "{repeated}"
        );

        let chapter =
            |part: &[u8]| String::from_utf8(files_of(part)["OEBPS/ch1.xhtml"].clone()).unwrap();
        let parts = split_at(&source, &[0, 2]);
        assert_eq!(names(&spine_of(&parts[0])), ["OEBPS/ch1.xhtml"]);
        assert_eq!(
            names(&spine_of(&parts[1])),
            ["OEBPS/ch2.xhtml", "OEBPS/ch1.xhtml"]
        );
        for part in &parts {
            let text = chapter(part);
            assert!(text.contains("first verse") && text.contains("second verse"));
        }

        let parts = split_at(&source, &[0, 1]);
        assert_eq!(
            names(&spine_of(&parts[1])),
            ["OEBPS/ch1.xhtml", "OEBPS/ch2.xhtml", "OEBPS/ch1.xhtml"]
        );
        assert!(!chapter(&parts[0]).contains("second verse"));
        assert!(!chapter(&parts[1]).contains("first verse"));
    }
}

#[test]
fn a_merge_finds_the_shared_image_of_a_chapter_with_another_media_type() {
    let books = ["First", "Second"].map(|title| {
        let manifest = r#"<item id="c1" href="ch1.xhtml" media-type="application/xml"/><item id="i" href="stone.png" media-type="image/png"/>"#;
        let body = format!(r#"<p>{title} tale.</p><p><img src="stone.png" alt=""/></p>"#);
        MergeBook {
            epub: book(
                title,
                manifest,
                &["c1"],
                &[("ch1.xhtml", "One")],
                &[("ch1.xhtml", page("One", &body)), ("stone.png", png(10))],
            ),
            title: title.into(),
            cover: None,
        }
    });
    let options = MergeOptions {
        book: new_book("both"),
        ..MergeOptions::default()
    };
    let merged = merge(&books, &options).unwrap();
    let files = files_of(&merged);
    assert!(!files.contains_key("book-2/OEBPS/stone.png"));
    let chapter = String::from_utf8(files["book-2/OEBPS/ch1.xhtml"].clone()).unwrap();
    assert!(
        chapter.contains(r#"src="../../book-1/OEBPS/stone.png""#),
        "{chapter}"
    );
}
