use super::*;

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
        headings: None,
    }
}

#[test]
fn an_empty_text_has_no_section() {
    let book = mobi(Vec::new(), true);
    assert_eq!(book.section_of(0), None);
    assert_eq!(book.section_of(1), None);
    assert_eq!(book.text_at(0, None), None);
}

#[test]
fn a_cp1252_book_counts_offsets_past_the_step_of_its_table() {
    let mut bytes = b"<html><head></head><body><p>".to_vec();
    bytes.extend(std::iter::repeat_n(0xE9, 3 * DECODED_STEP + 7));
    bytes.extend(b" I must not fear.</p><mbp:pagebreak/><p>");
    bytes.extend(std::iter::repeat_n(0xE9, DECODED_STEP + 300));
    bytes.extend(b" Fear is the mind-killer.</p></body></html>");
    let find = |needle: &[u8]| {
        bytes
            .windows(needle.len())
            .position(|w| w == needle)
            .unwrap() as u64
    };
    let must = find(b"must");
    let fear = find(b"Fear");
    let book = mobi(bytes.clone(), false);
    assert_eq!(book.section_of(must), Some(0));
    assert_eq!(book.section_of(fear), Some(1));
    assert_eq!(
        book.text_at(must, Some(must + 8)).as_deref(),
        Some("must not")
    );
    assert_eq!(book.text_at(fear, Some(fear + 4)).as_deref(), Some("Fear"));
    assert_eq!(book.text_at(fear, None).as_deref(), Some("Fear"));
    let (first, _) = book.section(1).unwrap();
    let (again, _) = book.section(1).unwrap();
    assert!(std::ptr::eq(first, again));
}

const BOOK: &str = "<html><head></head><body><p>The first paragraph.</p>\
    <mbp:pagebreak/><p>I must not fear. Fear is the mind-killer.</p>\
    <p>Fear is the mind-killer. Again.</p><mbp:pagebreak/><p>The end.</p></body></html>";

const QUOTE: &str = "Fear is the mind-killer.";

#[test]
fn captures_give_what_capture_gives_for_each_annotation() {
    use ryn_fixtures::books::{BookSpec, epub};
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![
        vec!["The first paragraph.".into()],
        vec![
            "I must not fear. Fear is the mind-killer.".into(),
            "Fear is the mind-killer. Again.".into(),
        ],
    ];
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), epub(&spec)).unwrap();
    let library = BookText::open(file.path()).unwrap();
    let book = mobi(BOOK.as_bytes().to_vec(), true);
    let first = BOOK.find(QUOTE).unwrap();
    let second = BOOK.rfind(QUOTE).unwrap();
    let start = BOOK.find("The first").unwrap();
    let found = [
        annotation("a", format!("{}-{}", first, first + QUOTE.len()), QUOTE),
        annotation("b", format!("{}-{}", second, second + QUOTE.len()), QUOTE),
        annotation("c", format!("{}-{}", start, start + 9), "The first"),
        annotation("d", format!("{}-{}", start, start + 9), "Not there"),
    ];
    let wanted: Vec<&DeviceAnnotation> = found.iter().collect();
    for library in [Some((&library, "e0e0")), None] {
        let all = captures(&book, library, &wanted);
        for a in &found {
            assert_eq!(
                all.get(&a.id),
                capture(&book, library, a).as_ref(),
                "{}",
                a.id
            );
        }
        assert_eq!(all.len(), 3);
    }
    let all = captures(&book, Some((&library, "e0e0")), &wanted);
    let a = all["a"].anchor.as_ref().unwrap();
    let b = all["b"].anchor.as_ref().unwrap();
    assert_eq!(
        (&a.chapter, &b.chapter),
        (&library.spine()[1], &library.spine()[1])
    );
    let chapter = library.chapter(&a.chapter).unwrap();
    assert_eq!(Some(a.start as usize), chapter.text().find(QUOTE));
    assert_eq!(Some(b.start as usize), chapter.text().rfind(QUOTE));
}

#[test]
fn a_clipping_text_found_too_often_gets_no_capture() {
    use ryn_fixtures::books::{BookSpec, epub};
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![
        vec![vec!["spice"; MAX_PLACES + 1].join(" ")],
        vec!["Qwzyx glyph quark.".into()],
        vec![vec!["melange"; MAX_PLACES].join(" ")],
    ];
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), epub(&spec)).unwrap();
    let library = BookText::open(file.path()).unwrap();
    let clip = |id: &str, text: &str, location: u32| {
        annotation(id, format!("loc:{location}-{}", location + 1), text)
    };
    let anchor = clip("anchor", "Qwzyx glyph quark.", 1_500);
    let often = clip("often", "spice", 10);
    let at_the_limit = clip("at the limit", "melange", 1_600);
    let found = capture_by_text(&library, "e0e0", &[&anchor, &often, &at_the_limit]);
    assert!(found.contains_key("anchor"));
    assert!(!found.contains_key("often"));
    assert_eq!(found["at the limit"].1, "melange");
}
