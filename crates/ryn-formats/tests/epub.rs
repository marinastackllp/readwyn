mod common;

use common::builders::{CONTAINER, PNG, epub3, zip_file};
use common::{full_spec, long_spec, tamil_spec, write_temp};
use ryn_api::{Format, SeriesRef};
use ryn_fixtures::books::epub;
use ryn_formats::{FormatError, extract_text, read_metadata, word_count};

#[test]
fn reads_epub2_metadata() {
    let spec = full_spec();
    let (_dir, path) = write_temp("book.epub", &epub(&spec));
    let meta = read_metadata(&path, Format::Epub).unwrap();
    assert_eq!(meta.title.as_deref(), Some("The Left Hand of Darkness"));
    assert_eq!(meta.authors, vec!["Ursula K. Le Guin", "Second Author"]);
    assert_eq!(meta.languages, vec!["en"]);
    assert_eq!(
        meta.identifiers.get("isbn").map(String::as_str),
        Some("9780306406157")
    );
    assert_eq!(
        meta.identifiers.get("uuid").map(String::as_str),
        Some("00000000-0000-4000-8000-000000000000")
    );
    assert_eq!(
        meta.description.as_deref(),
        Some("A story about Gethen & its people.")
    );
    assert_eq!(meta.publisher.as_deref(), Some("Ace Books"));
    assert_eq!(meta.pubdate.as_deref(), Some("1969-03-01"));
    assert_eq!(
        meta.series,
        Some(SeriesRef {
            name: "Hainish Cycle".into(),
            index: 4.5
        })
    );
    assert_eq!(meta.subjects, vec!["Science Fiction", "Classics"]);
    let cover = meta.cover.expect("a cover");
    assert_eq!(Some(cover.bytes), spec.cover);
    assert_eq!(cover.extension, "jpg");
}

#[test]
fn reads_epub2_without_optional_fields() {
    let spec = ryn_fixtures::BookSpec::new("Plain", "Someone");
    let (_dir, path) = write_temp("book.epub", &epub(&spec));
    let meta = read_metadata(&path, Format::Epub).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Plain"));
    assert_eq!(meta.authors, vec!["Someone"]);
    assert_eq!(meta.series, None);
    assert_eq!(meta.cover, None);
    assert_eq!(meta.pubdate, None);
    assert!(!meta.identifiers.contains_key("isbn"));
}

#[test]
fn extracts_epub_text_in_spine_order() {
    let (_dir, path) = write_temp("book.epub", &epub(&full_spec()));
    let text = extract_text(&path, Format::Epub).unwrap();
    assert_eq!(
        text,
        "Winter is a world.\nGenly Ai arrives.\nThe king is pregnant."
    );
}

#[test]
fn keeps_tamil_unicode_in_epub() {
    let spec = tamil_spec();
    let (_dir, path) = write_temp("book.epub", &epub(&spec));
    let meta = read_metadata(&path, Format::Epub).unwrap();
    assert_eq!(meta.title.as_deref(), Some("அறம்"));
    assert_eq!(meta.authors, vec!["ஜெயமோகன்"]);
    assert_eq!(meta.languages, vec!["ta"]);
    let text = extract_text(&path, Format::Epub).unwrap();
    let expected: Vec<&str> = spec.chapters.iter().flatten().map(String::as_str).collect();
    assert_eq!(text, expected.join("\n"));
    assert_eq!(word_count(&path, Format::Epub).unwrap(), spec.word_count());
}

#[test]
fn epub_word_count_matches_the_spec() {
    let spec = long_spec();
    assert!(spec.word_count() > 5000);
    let (_dir, path) = write_temp("book.epub", &epub(&spec));
    assert_eq!(word_count(&path, Format::Epub).unwrap(), spec.word_count());
}

#[test]
fn reads_epub3_metadata() {
    let (_dir, path) = write_temp("book.epub", &epub3());
    let meta = read_metadata(&path, Format::Epub).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Main Title"));
    assert_eq!(meta.authors, vec!["First Author", "Second Author"]);
    assert_eq!(meta.languages, vec!["fr"]);
    assert_eq!(
        meta.identifiers.get("isbn").map(String::as_str),
        Some("9780306406157")
    );
    assert_eq!(
        meta.identifiers.get("uuid").map(String::as_str),
        Some("11111111-2222-4333-8444-555555555555")
    );
    assert_eq!(meta.pubdate.as_deref(), Some("2012-05-17"));
    assert_eq!(meta.publisher.as_deref(), Some("Éditions & Co"));
    assert_eq!(
        meta.series,
        Some(SeriesRef {
            name: "The Series".into(),
            index: 3.0
        })
    );
    assert_eq!(meta.subjects, vec!["Fiction"]);
    let cover = meta.cover.expect("a cover");
    assert_eq!(cover.bytes, PNG);
    assert_eq!(cover.extension, "png");
}

#[test]
fn extracts_epub3_text_with_encoded_hrefs() {
    let (_dir, path) = write_temp("book.epub", &epub3());
    let text = extract_text(&path, Format::Epub).unwrap();
    assert_eq!(text, "First chapter.\nSecond\u{a0}chapter — end.");
}

#[test]
fn finds_a_cover_by_name_without_cover_metadata() {
    let opf = r#"<package version="2.0"><metadata><dc:title>X</dc:title></metadata>
<manifest>
  <item id="pic" href="../img/other.gif" media-type="image/gif"/>
  <item id="my-cover" href="../img/front.gif" media-type="image/gif"/>
  <item id="c" href="c.html" media-type="text/html"/>
</manifest><spine><itemref idref="c"/></spine></package>"#;
    // A GIF cover must decode its first frame: a GIF header alone is no cover.
    let mut cover = Vec::new();
    image::RgbImage::new(4, 6)
        .write_to(
            &mut std::io::Cursor::new(&mut cover),
            image::ImageFormat::Gif,
        )
        .unwrap();
    let bytes = zip_file(&[
        ("mimetype", b"application/epub+zip"),
        ("META-INF/container.xml", CONTAINER),
        ("OPS/package.opf", opf.as_bytes()),
        ("img/front.gif", cover.as_slice()),
        ("img/other.gif", b"GIF89a-other"),
        ("OPS/c.html", b"<p>Text</p>"),
    ]);
    let (_dir, path) = write_temp("book.epub", &bytes);
    let meta = read_metadata(&path, Format::Epub).unwrap();
    assert_eq!(meta.cover.expect("a cover").bytes, cover);
    assert_eq!(extract_text(&path, Format::Epub).unwrap(), "Text");
}

#[test]
fn an_epub_without_a_container_is_malformed() {
    let bytes = zip_file(&[("mimetype", b"application/epub+zip"), ("a.txt", b"x")]);
    let (_dir, path) = write_temp("book.epub", &bytes);
    assert!(matches!(
        read_metadata(&path, Format::Epub),
        Err(FormatError::Malformed(_))
    ));
    assert!(matches!(
        extract_text(&path, Format::Epub),
        Err(FormatError::Malformed(_))
    ));
}
