use std::collections::HashMap;

use ryn_device::{Capture, DeviceAnnotation};
use ryn_fixtures::books::{BookSpec, epub};
use ryn_formats::BookText;
use ryn_kindle::capture::{capture_by_text, capture_by_text_near};

const UNIQUE: &str = "The long unique sentence stands here.";

fn clipping(id: &str, position: &str, text: &str) -> DeviceAnnotation {
    DeviceAnnotation {
        id: id.into(),
        book_path: "documents/Roses.kfx".into(),
        on_card: false,
        kind: ryn_api::AnnotationKind::Highlight,
        text: text.into(),
        note: None,
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        position: position.into(),
        created: None,
        modified: None,
        chapter_entry: None,
        start: None,
        end: None,
        color: None,
        points: None,
        headings: None,
    }
}

fn open(bytes: Vec<u8>) -> BookText {
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), bytes).unwrap();
    BookText::open(file.path()).unwrap()
}

fn library(paragraphs: &[&str]) -> BookText {
    let mut spec = BookSpec::new("Roses", "Anna Berg");
    spec.chapters = vec![paragraphs.iter().map(|p| (*p).to_owned()).collect()];
    open(epub(&spec))
}

#[track_caller]
fn assert_place(library: &BookText, (capture, text): &(Capture, String), at: usize, quote: &str) {
    assert_eq!(text, quote);
    let anchor = capture.anchor.as_ref().expect("the capture has an anchor");
    let chapter = library.chapter(&anchor.chapter).unwrap();
    let range = anchor.start as usize..anchor.end as usize;
    assert_eq!(chapter.slice(range.clone()), quote);
    assert_eq!(chapter.slice(0..range.start).len(), at);
}

fn text_of(library: &BookText) -> String {
    library
        .chapter(&library.spine()[0])
        .unwrap()
        .text()
        .to_owned()
}

#[test]
fn a_clipped_word_gets_the_whole_word_and_not_letters_of_other_words() {
    for (sentence, word) in [
        ("She gave the rose to the hero.", "hero"),
        ("The heart of the matter is art.", "art"),
        ("It may be so, or maybe not.", "maybe"),
    ] {
        let library = library(&[UNIQUE, sentence]);
        let at = text_of(&library).rfind(word).unwrap();
        let sentence = clipping("sentence", "loc:100-100", UNIQUE);
        let clipped = clipping("word", "loc:100-100", word);
        let found = capture_by_text(&library, "e0e0", &[&sentence, &clipped]);
        assert_place(&library, &found["word"], at, word);
        let found = capture_by_text(&library, "e0e0", &[&clipped]);
        let alone = found
            .get("word")
            .unwrap_or_else(|| panic!("the book has the word `{word}` once"));
        assert_place(&library, alone, at, word);
    }
}

#[test]
fn a_highlight_shortened_to_one_word_gets_the_whole_word() {
    let library = library(&[
        UNIQUE,
        "She gave the rose to the hero.",
        "A hero is a hero.",
    ]);
    let text = text_of(&library);
    let phrase = "the rose to the hero";
    let start = text.find(phrase).unwrap();
    let clipped = clipping("word", "loc:100-100", "hero");
    let path = library.spine()[0].as_str();
    let earlier = HashMap::from([("word", (path, start..start + phrase.len()))]);
    let found = capture_by_text_near(&library, "e0e0", (&[&clipped], &[]), &earlier);
    assert_place(&library, &found["word"], text.find("hero").unwrap(), "hero");
}

#[test]
fn the_location_decides_in_a_script_without_spaces() {
    let filler = "\u{5929}\u{5730}\u{7384}\u{9ec4}\u{3002}".repeat(40);
    let library = library(&[
        "\u{4eba}\u{3002}",
        &filler,
        UNIQUE,
        "\u{4ed6}\u{662f}\u{4eba}\u{95f4}\u{7684}\u{5149}\u{3002}",
    ]);
    let at = text_of(&library).rfind('\u{4eba}').unwrap();
    let sentence = clipping("sentence", "loc:100-100", UNIQUE);
    let clipped = clipping("word", "loc:115-115", "\u{4eba}");
    let found = capture_by_text(&library, "e0e0", &[&sentence, &clipped]);
    assert_place(&library, &found["word"], at, "\u{4eba}");
}

#[test]
fn a_word_inside_a_longer_one_keeps_its_place_when_the_word_stands_alone_far_away() {
    let filler = "The rain fell on the old town all night. ".repeat(220);
    for (sentence, word) in [
        ("Der alte Hausarzt kam.", "Haus"),
        (
            "\u{ed55} \u{c0ac}\u{b78c}\u{c774} \u{c654}\u{b2e4}.",
            "\u{c0ac}\u{b78c}",
        ),
        (
            "\u{65b0}\u{578b}\u{30ed}\u{30dc}\u{30c3}\u{30c8}\u{30a2}\u{30fc}\u{30e0}\u{3002}",
            "\u{30ed}\u{30dc}\u{30c3}\u{30c8}",
        ),
    ] {
        let alone = format!("{word}.");
        let library = library(&[UNIQUE, sentence, &filler, &alone]);
        let text = text_of(&library);
        let at = text.find(word).unwrap();
        assert_ne!(at, text.rfind(word).unwrap());
        let unique = clipping("sentence", "loc:100-100", UNIQUE);
        let clipped = clipping("word", "loc:100-100", word);
        let found = capture_by_text(&library, "e0e0", &[&unique, &clipped]);
        assert_place(&library, &found["word"], at, word);

        let start = text[..at].chars().count();
        let was = start..start + word.chars().count();
        let earlier = HashMap::from([("word", (library.spine()[0].as_str(), was))]);
        let found = capture_by_text_near(&library, "e0e0", (&[&clipped], &[]), &earlier);
        assert_place(&library, &found["word"], at, word);
    }
}

#[test]
fn a_word_before_the_number_of_a_footnote_is_a_whole_word() {
    let library = library(&[
        UNIQUE,
        "They spoke of climate change1 at the table.",
        "Then they spoke of climate changes and of climate change.",
    ]);
    let at = text_of(&library).find("climate change").unwrap();
    let unique = clipping("sentence", "loc:100-100", UNIQUE);
    let clipped = clipping("word", "loc:100-100", "climate change");
    let found = capture_by_text(&library, "e0e0", &[&unique, &clipped]);
    assert_place(&library, &found["word"], at, "climate change");
    assert!(capture_by_text(&library, "e0e0", &[&clipped]).is_empty());
}

#[test]
fn a_word_next_to_a_character_that_is_no_letter_is_a_whole_word() {
    for (sentence, other, word) in [
        ("C'est l'amour qui passe.", "Son amour.", "amour"),
        ("C\u{2019}est l\u{2019}amour.", "Son amour.", "amour"),
        ("She met the _hero_ here.", "A hero.", "hero"),
        ("The hero\u{2060}\u{2014}a man.", "A hero.", "hero"),
        ("The \u{FEFF}hero\u{FEFF} came.", "A hero.", "hero"),
        ("The hero\u{202F}! He came.", "A hero.", "hero"),
        ("Verse 1In those days.", "It was In.", "In"),
        (
            "\u{5d0}\u{5de}\u{5e8} \u{5e9}\u{5dc}\u{5d5}\u{5dd}\u{200F}.",
            "\u{5e9}\u{5dc}\u{5d5}\u{5dd}.",
            "\u{5e9}\u{5dc}\u{5d5}\u{5dd}",
        ),
    ] {
        let library = library(&[UNIQUE, sentence, other]);
        let at = text_of(&library).find(word).unwrap();
        let unique = clipping("sentence", "loc:100-100", UNIQUE);
        let clipped = clipping("word", "loc:100-100", word);
        let found = capture_by_text(&library, "e0e0", &[&unique, &clipped]);
        assert_place(&library, &found["word"], at, word);
        assert!(capture_by_text(&library, "e0e0", &[&clipped]).is_empty());
    }
}

#[test]
fn a_part_of_a_word_with_a_soft_hyphen_or_a_mark_is_no_whole_word() {
    for (sentence, word) in [
        ("The hero\u{AD}ic man is a hero.", "hero"),
        (
            "\u{915}\u{92e}\u{932}\u{93e} \u{915}\u{92e}\u{932}.",
            "\u{915}\u{92e}\u{932}",
        ),
    ] {
        let library = library(&[UNIQUE, sentence]);
        let at = text_of(&library).rfind(word).unwrap();
        let clipped = clipping("word", "loc:100-100", word);
        let found = capture_by_text(&library, "e0e0", &[&clipped]);
        assert_place(&library, &found["word"], at, word);
    }
}

fn book_that_names_its_document_twice() -> BookText {
    let spine = r#"<itemref idref="c"/>"#.repeat(2);
    let files = [
        ("mimetype", "application/epub+zip".to_owned()),
        (
            "META-INF/container.xml",
            r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#.to_owned(),
        ),
        (
            "package.opf",
            format!(
                r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">x</dc:identifier><dc:title>Roses</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest><spine>{spine}</spine></package>"#
            ),
        ),
        (
            "c.xhtml",
            format!(
                r#"<html xmlns="http://www.w3.org/1999/xhtml"><head><title>c</title></head><body><p>{UNIQUE}</p></body></html>"#
            ),
        ),
    ];
    let files = files.map(|(path, text)| (path.to_owned(), text.into_bytes()));
    open(ryn_fixtures::structure::archive(files.into()))
}

#[test]
fn a_document_that_the_spine_names_twice_has_each_text_once() {
    let library = book_that_names_its_document_twice();
    assert_eq!(library.spine().len(), 2);
    let highlight = clipping("page", "tolino-page:3", UNIQUE);
    let found = capture_by_text(&library, "e0e0", &[&highlight]);
    let place = found.get("page").expect("the book has the sentence once");
    assert_place(&library, place, 0, UNIQUE);
}
