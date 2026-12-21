//! The metadata of a book file gets the clean text rule (`docs/security.md`, "Clean
//! text"): a title, an author, a series, a publisher, and a tag hold no control
//! character, no character that sets the direction of the text, and no invisible
//! character.

mod common;

use common::builders::build_pdf;
use common::write_temp;
use ryn_api::Format;
use ryn_fixtures::books::{BookSpec, MobiCompression, epub, mobi};
use ryn_formats::read_metadata;

#[test]
fn the_controls_of_a_pdf_title_go() {
    let objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [] /Count 0 >>".to_vec(),
        b"<< /Title (Zoo\\007\\033[2J Book\\010\\010\\015\\012Second line\\177) /Author (Zoo\\000 Author\\033[31m) >>"
            .to_vec(),
    ];
    let bytes = build_pdf(&objects, "<< /Size 4 /Root 1 0 R /Info 3 0 R >>");
    let (_dir, path) = write_temp("book.pdf", &bytes);
    let meta = read_metadata(&path, Format::Pdf).unwrap();
    let title = meta.title.unwrap();
    assert!(!title.chars().any(char::is_control), "{title:?}");
    assert!(title.starts_with("Zoo"), "{title:?}");
    assert!(title.ends_with("Book Second line"), "{title:?}");
    for author in &meta.authors {
        assert!(!author.chars().any(char::is_control), "{author:?}");
    }
}

#[test]
fn the_direction_controls_of_an_epub_go() {
    let mut spec = BookSpec::new(
        "Zoo Tale \u{202e}exe.txt\u{202c}",
        "\u{2067}Zoo Author\u{2069}",
    );
    spec.authors.push("\u{200b}\u{200b}".to_owned());
    spec.publisher = Some("Zoo \u{61c}Press".to_owned());
    spec.series = Some(("\u{202b}Edge\u{202c} Series".to_owned(), 2.0));
    spec.subjects = vec!["Fiction\u{202e}noitcif".to_owned(), "\u{feff}".to_owned()];
    let (_dir, path) = write_temp("book.epub", &epub(&spec));
    let meta = read_metadata(&path, Format::Epub).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Zoo Tale exe.txt"));
    assert_eq!(meta.authors, ["Zoo Author"]);
    assert_eq!(meta.publisher.as_deref(), Some("Zoo Press"));
    assert_eq!(meta.series.map(|s| s.name).as_deref(), Some("Edge Series"));
    assert_eq!(meta.subjects, ["Fictionnoitcif"]);
}

#[test]
fn a_title_of_only_hidden_characters_is_no_title() {
    let spec = BookSpec::new("\u{200b}\u{2060}\u{feff}", "Zoo Author");
    let (_dir, path) = write_temp("book.mobi", &mobi(&spec, MobiCompression::None));
    let meta = read_metadata(&path, Format::Mobi).unwrap();
    assert_eq!(meta.title, None);
    assert_eq!(meta.authors, ["Zoo Author"]);
}
