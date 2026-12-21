use super::*;

fn book(html: &str) -> KindleText {
    KindleText::new(ryn_convert::MobiText {
        text: html.as_bytes().to_vec(),
        utf8: true,
        text_length: html.len() as u32,
        unique_id: Some(1),
        title: None,
        authors: Vec::new(),
    })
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

const DECOMPOSED: &str = "<html><head></head><body><p>Un cafe\u{301} noir.</p>\
    <mbp:pagebreak/><p>Le cafe\u{301} est bon. Fin.</p></body></html>";

/// The Kindle range ends on the first byte of the last character (an inclusive end),
/// so only the range one character longer holds the quote. The quote "cafe" covers the
/// base letters of a decomposed "cafe\u{301}": the range lookup finds it, but the search
/// for the nearest occurrence does not, because it matches only whole composed characters.
#[test]
fn mut_final_an_inclusive_end_finds_a_quote_that_only_the_range_gives() {
    let text = book(DECOMPOSED);
    let word = "cafe\u{301}";
    let start = DECOMPOSED.rfind(word).unwrap();
    assert_eq!(text.section_of(start as u64), Some(1));
    let (chapter, range) = text.section(1).unwrap();
    // The byte of the `e`: the first byte of the last character of "cafe".
    let end = start + 3;
    let found = text.locate(chapter, &range, start as u64, Some(end as u64), "cafe");
    let found = found.expect("the inclusive end gives the range of the quote");
    assert_eq!(chapter.slice(found.clone()), "cafe");
    assert_eq!(chapter.chars()[found.end], '\u{301}');
    // Without the range, the quote is not found: only the range lookup can give it.
    assert_eq!(
        text.locate(chapter, &range, start as u64, None, "cafe"),
        None
    );
}

/// The Kindle range starts on
/// the space before the highlight, and an occurrence of the quote that starts one
/// character before the space is as near to the start as the highlight. The range lookup
/// gives the highlight; the nearest occurrence is the earlier one.
#[test]
fn mut_final_an_inclusive_end_takes_the_range_over_an_equally_near_occurrence() {
    let html = "<html><head></head><body><p>a a a</p></body></html>";
    let text = book(html);
    let (chapter, range) = text.section(0).unwrap();
    assert_eq!(chapter.text(), "a a a");
    let at = html.find("a a a").unwrap();
    // The start is the space after the first "a"; the end is the first byte of the last
    // "a" (an inclusive end).
    let (start, end) = (at + 1, at + 4);
    assert_eq!(chapter.position_at_byte(start), Some(1));
    assert_eq!(chapter.position_at_byte(end), Some(4));
    let found = text.locate(chapter, &range, start as u64, Some(end as u64), "a a");
    assert_eq!(found, Some(2..5));
    // Without the end, the first of the two equally near occurrences.
    assert_eq!(
        text.locate(chapter, &range, start as u64, None, "a a"),
        Some(0..3)
    );
}

/// At the start of a section the
/// window starts at 0. An occurrence that starts more than [`SEARCH_WINDOW`] characters
/// after the position is outside the window, even though the characters that the search
/// composes reach it.
#[test]
fn mut_final_without_an_end_an_occurrence_past_the_window_is_not_found() {
    let quote = "Fear is the mind-killer.";
    let filler = "Sand and spice. ".repeat(14);
    let html = format!("<html><head></head><body><p>{filler}{quote}</p></body></html>");
    let text = book(&html);
    let (chapter, range) = text.section(0).unwrap();
    let place = chapter.text().find(quote).unwrap();
    let n = quote.chars().count();
    assert!(place > SEARCH_WINDOW, "{place}");
    assert!(
        place + n <= SEARCH_WINDOW + n * MAX_DECOMPOSITION,
        "{place}"
    );
    assert_eq!(place + n, chapter.len());
    let start = html.find("Sand").unwrap();
    assert_eq!(chapter.position_at_byte(start), Some(0));
    assert_eq!(
        text.locate(chapter, &range, start as u64, None, quote),
        None
    );
    let near = start + 16 * 3;
    let found = text
        .locate(chapter, &range, near as u64, None, quote)
        .expect("the occurrence is in the window of the nearer position");
    assert_eq!(found, place..place + n);
}

/// A clipping text found
/// exactly [`MAX_PLACES`] times, with a ratio from a text found once, still gets a capture.
#[test]
fn mut_final_a_clipping_text_found_max_places_times_gets_a_capture() {
    use ryn_fixtures::books::{BookSpec, epub};
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![
        vec![vec!["spice"; MAX_PLACES].join(" ")],
        vec!["Qwzyx glyph quark.".into()],
    ];
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), epub(&spec)).unwrap();
    let library = BookText::open(file.path()).unwrap();
    let clip = |id: &str, text: &str, location: u32| {
        annotation(id, format!("loc:{location}-{}", location + 1), text)
    };
    let anchor = clip("anchor", "Qwzyx glyph quark.", 1_500);
    let often = clip("often", "spice", 10);
    let found = capture_by_text(&library, "e0e0", &[&anchor, &often]);
    assert!(found.contains_key("anchor"));
    assert_eq!(found.get("often").map(|f| f.1.as_str()), Some("spice"));
}
