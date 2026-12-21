use ryn_device::DeviceAnnotation;
use ryn_formats::BookText;
use ryn_kindle::capture::{KindleText, capture, capture_by_text};

const BOOK: &str = "<html><head></head><body><p>The first paragraph.</p>\
    <mbp:pagebreak/><p>I must not fear. Fear is the mind-killer.</p>\
    <p>Fear is the mind-killer. Again.</p><mbp:pagebreak/><p>The end.</p></body></html>";

const QUOTE: &str = "Fear is the mind-killer.";

fn mobi(text: Vec<u8>, utf8: bool) -> KindleText {
    let length = text.len() as u32;
    KindleText::new(ryn_convert::MobiText {
        text,
        utf8,
        text_length: length,
        unique_id: Some(1),
        title: None,
        authors: Vec::new(),
    })
}

fn book(html: &str) -> KindleText {
    mobi(html.as_bytes().to_vec(), true)
}

fn annotation(id: &str, position: String, text: &str) -> DeviceAnnotation {
    DeviceAnnotation {
        id: id.into(),
        book_path: "documents/Dune.mobi".into(),
        on_card: false,
        kind: ryn_api::AnnotationKind::Highlight,
        text: text.into(),
        note: None,
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        position,
        created: None,
        modified: None,
        chapter_entry: None,
        start: None,
        end: None,
        color: None,
        points: None,
    }
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> usize {
    haystack
        .windows(needle.len())
        .position(|w| w == needle)
        .expect("the bytes are in the text")
}

#[test]
fn mut_section_of_the_first_and_last_sections_and_the_end() {
    let text = book(BOOK);
    assert_eq!(text.section_of(0), Some(0));
    let end = BOOK.find("The end.").unwrap() as u64;
    assert_eq!(text.section_of(end), Some(2));
    assert_eq!(text.section_of(BOOK.len() as u64), Some(2));
    assert_eq!(text.section_of(BOOK.len() as u64 + 1), None);
}

#[test]
fn mut_a_cp1252_book_counts_each_byte_as_one_character() {
    let bytes = b"<html><head></head><body><p>Caf\xe9 one.</p><mbp:pagebreak/>\
        <p>Fianc\xe9e must not fear.</p></body></html>"
        .to_vec();
    let at = find_bytes(&bytes, b"must") as u64;
    let text = mobi(bytes, false);
    assert_eq!(text.section_of(at), Some(1));
    assert_eq!(text.text_at(at, Some(at + 8)).as_deref(), Some("must not"));
    assert_eq!(text.text_at(at, None).as_deref(), Some("must"));
}

const DECOMPOSED: &str = "<html><head></head><body><p>Un cafe\u{301} noir.</p>\
    <mbp:pagebreak/><p>Le cafe\u{301} est bon. Fin.</p></body></html>";

#[test]
fn mut_the_kindle_range_finds_a_decomposed_text_with_an_exact_or_inclusive_end() {
    let text = book(DECOMPOSED);
    let word = "cafe\u{301}";
    let start = DECOMPOSED.rfind(word).unwrap();
    assert_eq!(text.section_of(start as u64), Some(1));
    let (chapter, range) = text.section(1).unwrap();
    // The Kindle stored the highlight text in composed form.
    let quote = "caf\u{e9}";
    let exact = text.locate(
        chapter,
        &range,
        start as u64,
        Some((start + word.len()) as u64),
        quote,
    );
    assert_eq!(exact.map(|r| chapter.slice(r)), Some(word.to_owned()));
    // An inclusive end: the first byte of the last character (the combining accent).
    let inclusive = text.locate(
        chapter,
        &range,
        start as u64,
        Some((start + word.len() - 2) as u64),
        quote,
    );
    assert_eq!(inclusive.map(|r| chapter.slice(r)), Some(word.to_owned()));
}

#[test]
fn mut_suspect_without_an_end_a_decomposed_text_is_found() {
    let text = book(DECOMPOSED);
    let word = "cafe\u{301}";
    let start = DECOMPOSED.rfind(word).unwrap();
    let (chapter, range) = text.section(1).unwrap();
    let found = text.locate(chapter, &range, start as u64, None, "caf\u{e9}");
    assert_eq!(found.map(|r| chapter.slice(r)), Some(word.to_owned()));
}

#[test]
fn mut_without_an_end_a_quote_as_long_as_the_section_is_found() {
    let text = book(BOOK);
    let start = BOOK.find("The end.").unwrap() as u64;
    let (chapter, range) = text.section(2).unwrap();
    assert_eq!(chapter.text(), "The end.");
    let found = text
        .locate(chapter, &range, start, None, "The end.")
        .expect("the whole section is the quote");
    assert_eq!(chapter.slice(found), "The end.");
}

#[test]
fn mut_without_an_end_a_quote_longer_than_the_section_is_not_found() {
    let text = book(BOOK);
    let start = BOOK.find("The end.").unwrap() as u64;
    let (chapter, range) = text.section(2).unwrap();
    let long = "The end. And then many more words that the section does not have.";
    assert!(long.chars().count() > chapter.len());
    assert_eq!(text.locate(chapter, &range, start, None, long), None);
}

#[test]
fn mut_without_an_end_at_the_start_of_a_section_the_window_reaches_forward() {
    let text = book(BOOK);
    let start = BOOK.find("I must").unwrap() as u64;
    let (chapter, range) = text.section(1).unwrap();
    let found = text
        .locate(chapter, &range, start, None, QUOTE)
        .expect("the quote is within the window after the start");
    assert_eq!(found.start, chapter.text().find(QUOTE).unwrap());
}

#[test]
fn mut_a_capture_without_the_library_epub_has_the_share_of_the_book_before_it() {
    let text = book(BOOK);
    assert_eq!(text.length(), BOOK.len() as u64);
    let second = BOOK.rfind(QUOTE).unwrap();
    let found = annotation("k", format!("{}-{}", second, second + QUOTE.len()), QUOTE);
    let captured = capture(&text, None, &found).unwrap();
    assert_eq!(captured.anchor, None);
    let position = captured.location.unwrap().position;
    let expected = (second as f64 / BOOK.len() as f64) as f32;
    assert!(position < 1.0, "{position}");
    assert!(
        (position - expected).abs() < 1e-6,
        "{position} vs {expected}"
    );
}

#[test]
fn mut_a_clipping_at_location_0_gives_no_ratio_for_a_repeated_text() {
    use ryn_fixtures::books::{BookSpec, epub};
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    let filler = "Sand and spice and the long silence of the desert night. ".repeat(20);
    spec.chapters = vec![
        vec![filler.clone(), QUOTE.into()],
        vec![
            filler.clone(),
            "The end of one paragraph.".into(),
            "The start of the next.".into(),
        ],
        vec![filler.clone(), filler.clone(), QUOTE.into()],
    ];
    let dir = std::env::temp_dir().join(format!(
        "ryn-kindle-mut-m10-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("dune.epub");
    std::fs::write(&path, epub(&spec)).unwrap();
    let library = BookText::open(&path).unwrap();
    let clip = |id: &str, text: &str, location: u32| {
        annotation(id, format!("loc:{location}-{}", location + 1), text)
    };
    // Found once, but at location 0: it gives no ratio of a location to a place.
    let zero = clip("z", "The start of the next.", 0);
    let repeated = clip("b", QUOTE, 1150);
    let found = capture_by_text(&library, "e0e0", &[&zero, &repeated]);
    assert!(found.contains_key("z"));
    assert!(!found.contains_key("b"));
}
