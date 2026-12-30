use super::*;

fn text(html: &str) -> KindleText {
    KindleText::new(ryn_convert::MobiText {
        text: html.as_bytes().to_vec(),
        utf8: true,
        text_length: html.len() as u32,
        unique_id: Some(1),
        title: None,
        authors: Vec::new(),
    })
}

const BOOK: &str = "<html><head></head><body><p>The first paragraph.</p>\
        <mbp:pagebreak/><p>I must not fear. Fear is the mind-killer.</p>\
        <p>Fear is the mind-killer. Again.</p><mbp:pagebreak/><p>The end.</p></body></html>";

fn annotation(position: String, text: &str) -> DeviceAnnotation {
    DeviceAnnotation {
        id: "k".into(),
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
fn page_breaks_cut_the_book_into_sections() {
    let book = text(BOOK);
    assert_eq!(book.sections.len(), 3);
    let second = BOOK.find("I must").unwrap() as u64;
    assert_eq!(book.section_of(second), Some(1));
    let (chapter, _) = book.section(1).unwrap();
    assert!(chapter.text().starts_with("I must not fear."));
}

#[test]
fn the_byte_range_decides_which_occurrence_it_is() {
    let book = text(BOOK);
    let quote = "Fear is the mind-killer.";
    let second = BOOK.rfind(quote).unwrap();
    let (chapter, range) = book.section(1).unwrap();
    let found = book
        .locate(
            chapter,
            &range,
            second as u64,
            Some((second + quote.len()) as u64),
            quote,
        )
        .unwrap();
    assert_eq!(found.start, chapter.text().rfind(quote).unwrap());
    let inclusive = book
        .locate(
            chapter,
            &range,
            second as u64,
            Some((second + quote.len() - 1) as u64),
            quote,
        )
        .unwrap();
    assert_eq!(inclusive, found);
    assert!(
        book.locate(
            chapter,
            &range,
            second as u64,
            Some(second as u64 + 24),
            "Other"
        )
        .is_none()
    );
}

#[test]
fn without_an_end_the_nearest_occurrence_counts() {
    let book = text(BOOK);
    let quote = "Fear is the mind-killer.";
    let (chapter, range) = book.section(1).unwrap();
    let just_before = BOOK.find(quote).unwrap() - 3;
    let section_start = BOOK.find("I must").unwrap();
    for start in [just_before, section_start] {
        let found = book.locate(chapter, &range, start as u64, None, quote);
        assert_eq!(
            found.map(|r| r.start),
            chapter.text().find(quote),
            "from {start}"
        );
    }
}

#[test]
fn a_highlight_anchors_in_the_library_epub_by_the_text_of_its_section() {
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
    let book = text(BOOK);
    let quote = "Fear is the mind-killer.";
    let second = BOOK.rfind(quote).unwrap();
    let found = annotation(format!("{}-{}", second, second + quote.len()), quote);
    let captured = capture(&book, Some((&library, "e0e0")), &found).unwrap();
    let anchor = captured.anchor.unwrap();
    let chapter = library.chapter(&anchor.chapter).unwrap();
    let range = anchor.start as usize..anchor.end as usize;
    assert_eq!(chapter.slice(range.clone()), quote);
    assert_eq!(range.start, chapter.text().rfind(quote).unwrap());
    assert!(captured.context.after.starts_with(" Again."));
    let captured = capture(&book, None, &found).unwrap();
    assert_eq!(captured.anchor, None);
    assert!(captured.context.before.contains("I must not fear."));
}

#[test]
fn a_clipping_is_found_by_its_text_and_a_repeated_text_by_its_location() {
    use ryn_fixtures::books::{BookSpec, epub};
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    let filler = "Sand and spice and the long silence of the desert night. ".repeat(20);
    spec.chapters = vec![
        vec![filler.clone(), "Fear is the mind-killer.".into()],
        vec![
            filler.clone(),
            "The end of one paragraph.".into(),
            "The start of the next.".into(),
        ],
        vec![
            filler.clone(),
            filler.clone(),
            "Fear is the mind-killer.".into(),
        ],
    ];
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), epub(&spec)).unwrap();
    let library = BookText::open(file.path()).unwrap();
    let clip = |id: &str, text: &str, location: u32| DeviceAnnotation {
        id: id.into(),
        position: format!("loc:{location}-{}", location + 1),
        ..annotation(String::new(), text)
    };
    let across = clip("a", "The end of one paragraph.The start of the next.", 700);
    let late = clip("b", "Fear is the mind-killer.", 1150);
    let early = clip("c", "Fear is the mind-killer.", 100);
    let missing = clip("d", "Not in this book.", 10);
    let found = capture_by_text(&library, "e0e0", &[&across, &late, &early, &missing]);
    let (captured, text) = &found["a"];
    assert_eq!(text, "The end of one paragraph. The start of the next.");
    let anchor = captured.anchor.as_ref().unwrap();
    let chapter = library.chapter(&anchor.chapter).unwrap();
    assert_eq!(
        chapter.slice(anchor.start as usize..anchor.end as usize),
        *text
    );
    let chapter_of = |id: &str| found[id].0.anchor.as_ref().unwrap().chapter.clone();
    assert_eq!(chapter_of("b"), library.spine()[2]);
    assert_eq!(chapter_of("c"), library.spine()[0]);
    assert!(!found.contains_key("d"));
    let alone = capture_by_text(&library, "e0e0", &[&late]);
    assert!(alone.is_empty());
}

#[test]
fn a_note_without_a_highlight_takes_the_text_of_its_range() {
    let book = text(BOOK);
    let at = BOOK.find("must").unwrap() as u64;
    assert_eq!(book.text_at(at, Some(at + 8)).as_deref(), Some("must not"));
    assert_eq!(book.text_at(at, None).as_deref(), Some("must"));
}

#[test]
fn a_highlight_in_a_text_with_soft_hyphens_is_found() {
    use ryn_fixtures::books::{BookSpec, epub};
    const SOFT: &str = "Fear is the mind-kil\u{ad}ler.";
    const TEXT: &str = "Fear is the mind-killer.";
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec!["I must not fear.".into(), SOFT.into()]];
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), epub(&spec)).unwrap();
    let library = BookText::open(file.path()).unwrap();
    let html = format!("<html><body><p>I must not fear.</p><p>{SOFT}</p></body></html>");
    let at = html.find(SOFT).unwrap();
    let whole = annotation(format!("{at}-{}", at + SOFT.len()), TEXT);
    let start_only = annotation((at - 5).to_string(), TEXT);
    let clipping = annotation("loc:1-2".into(), TEXT);
    let by_text = capture_by_text(&library, "e0e0", &[&clipping]);
    let book = text(&html);
    for captured in [
        capture(&book, Some((&library, "e0e0")), &whole).unwrap(),
        capture(&book, Some((&library, "e0e0")), &start_only).unwrap(),
        by_text["k"].0.clone(),
    ] {
        let anchor = captured.anchor.unwrap();
        let chapter = library.chapter(&anchor.chapter).unwrap();
        let range = anchor.start as usize..anchor.end as usize;
        assert_eq!(chapter.slice(range), SOFT);
    }
}
