//! The spine image of a book file (`docs/library/3d.md`, "Real covers and spines"): an
//! image item of the EPUB manifest whose file name or id holds the word "spine".

mod common;

use std::path::{Path, PathBuf};

use common::builders::{CONTAINER, zip_file};
use common::write_temp;
use ryn_api::Format;
use ryn_formats::read_spine;

/// The folder `corpus` of the private files (`ryn_test_rules::private`), or `None` after a
/// skip if the private files are absent. The caller returns.
fn corpus() -> Option<PathBuf> {
    ryn_test_rules::private::file("corpus")
}

/// Every EPUB file of the folder `corpus`, in a stable order.
fn corpus_epubs(corpus: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut folders = vec![corpus.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("epub"))
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let image = image::RgbImage::from_pixel(width, height, image::Rgb([90, 40, 20]));
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

/// An EPUB with the manifest `items` (inside `<manifest>`), the metadata `metadata`, and
/// the other `entries` under `OPS/`.
fn epub(metadata: &str, items: &str, entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let opf = format!(
        r#"<?xml version="1.0"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>T</dc:title>{metadata}</metadata>
<manifest>{items}</manifest><spine/></package>"#
    );
    let names: Vec<String> = entries.iter().map(|(n, _)| format!("OPS/{n}")).collect();
    let mut all: Vec<(&str, &[u8])> = vec![
        ("mimetype", b"application/epub+zip".as_slice()),
        ("META-INF/container.xml", CONTAINER),
        ("OPS/package.opf", opf.as_bytes()),
    ];
    for (name, (_, bytes)) in names.iter().zip(entries) {
        all.push((name.as_str(), bytes.as_slice()));
    }
    zip_file(&all)
}

fn spine_of(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let (_dir, path) = write_temp("book.epub", bytes);
    read_spine(&path, Format::Epub)
        .unwrap()
        .map(|s| (s.width, s.height, s.bytes))
}

#[test]
fn the_two_corpus_books_with_a_spine_scan_give_it() {
    let Some(corpus) = corpus() else {
        return;
    };
    let tom = corpus.join("epub2.0/the-adventures-of-tom-sawyer-pg74wb20090325.epub");
    let spine = read_spine(&tom, Format::Epub).unwrap().expect("Tom Sawyer");
    assert_eq!((spine.width, spine.height), (95, 480));
    assert_eq!(spine.extension, "jpg");
    let alice = corpus.join("source-epubs/alices-adventures-in-wonderland-rackham-pg28885.epub");
    let spine = read_spine(&alice, Format::Epub).unwrap().expect("Alice");
    assert_eq!((spine.width, spine.height), (65, 500));
    assert_eq!(spine.extension, "jpg");
}

#[test]
fn every_other_corpus_epub_gives_no_spine() {
    let Some(corpus) = corpus() else {
        return;
    };
    let with_spine = [
        "the-adventures-of-tom-sawyer-pg74wb20090325.epub",
        "alices-adventures-in-wonderland-rackham-pg28885.epub",
    ];
    let epubs = corpus_epubs(&corpus);
    assert!(epubs.len() >= 60, "{} EPUB files", epubs.len());
    for path in epubs {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let found = read_spine(&path, Format::Epub).ok().flatten().is_some();
        assert_eq!(found, with_spine.contains(&name.as_str()), "{name}");
    }
}

#[test]
fn the_word_spine_must_stand_alone_in_the_name() {
    let tall = png(20, 100);
    for href in ["spines-of-history.png", "inspine.png", "backspine.png"] {
        let items = format!(r#"<item id="x" href="{href}" media-type="image/png"/>"#);
        assert_eq!(
            spine_of(&epub("", &items, &[(href, tall.clone())])),
            None,
            "{href}"
        );
    }
    for (id, href) in [
        ("x", "images/Spine.png"),
        ("x", "book_spine-2.png"),
        ("SPINE", "picture.png"),
        ("img-spine", "picture.png"),
    ] {
        let name = href.rsplit('/').next().unwrap();
        let items = format!(r#"<item id="{id}" href="{href}" media-type="image/png"/>"#);
        let entry = if href.contains('/') {
            href.to_owned()
        } else {
            name.to_owned()
        };
        let found = spine_of(&epub("", &items, &[(entry.as_str(), tall.clone())]));
        assert_eq!(
            found.map(|(w, h, _)| (w, h)),
            Some((20, 100)),
            "{id} {href}"
        );
    }
}

#[test]
fn a_spine_must_be_three_times_as_high_as_wide() {
    let items = r#"<item id="s" href="spine.png" media-type="image/png"/>"#;
    assert_eq!(
        spine_of(&epub("", items, &[("spine.png", png(40, 100))])),
        None
    );
    assert_eq!(
        spine_of(&epub("", items, &[("spine.png", png(100, 40))])),
        None
    );
    assert_eq!(
        spine_of(&epub("", items, &[("spine.png", png(40, 120))])).map(|(w, h, _)| (w, h)),
        Some((40, 120))
    );
}

#[test]
fn the_cover_is_never_the_spine() {
    let tall = png(20, 100);
    // The cover named by the metadata, and the cover-image item.
    let items = r#"<item id="spine" href="spine.png" media-type="image/png"/>"#;
    let meta = r#"<meta name="cover" content="spine"/>"#;
    assert_eq!(
        spine_of(&epub(meta, items, &[("spine.png", tall.clone())])),
        None
    );
    let items =
        r#"<item id="s" href="spine.png" media-type="image/png" properties="cover-image"/>"#;
    assert_eq!(
        spine_of(&epub("", items, &[("spine.png", tall.clone())])),
        None
    );
    // An image named for the cover and the spine.
    let items = r#"<item id="s" href="cover-spine.png" media-type="image/png"/>"#;
    assert_eq!(
        spine_of(&epub("", items, &[("cover-spine.png", tall)])),
        None
    );
}

#[test]
fn the_first_spine_that_decodes_wins_in_manifest_order() {
    let items = r#"<item id="a" href="a-spine.png" media-type="image/png"/>
<item id="b" href="b-spine.png" media-type="image/png"/>
<item id="c" href="c-spine.png" media-type="image/png"/>
<item id="t" href="text-spine.xhtml" media-type="application/xhtml+xml"/>"#;
    let broken = b"\x89PNG\r\n\x1a\nnot a real image".to_vec();
    let first = png(20, 100);
    let second = png(30, 120);
    let found = spine_of(&epub(
        "",
        items,
        &[
            ("a-spine.png", broken),
            ("b-spine.png", first.clone()),
            ("c-spine.png", second),
            ("text-spine.xhtml", b"<html/>".to_vec()),
        ],
    ));
    assert_eq!(found, Some((20, 100, first)));
}

#[test]
fn a_file_of_another_format_gives_no_spine() {
    let (_dir, path) = write_temp("book.pdf", b"%PDF-1.4\n%%EOF\n");
    assert!(read_spine(&path, Format::Pdf).unwrap().is_none());
}
