use std::time::Duration;

use ryn_api::{Annotation, AnnotationAnchor, AnnotationKind, HighlightColor, Timestamp};
use ryn_fixtures::books::{BookSpec, epub, paragraphs};
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_formats::BookText;
use ryn_kobo::position::Placer;

const CHAPTERS: [&str; 2] = ["text/chapter1.xhtml", "text/chapter2.xhtml"];
const PARAGRAPHS: usize = 250;
const WORDS: usize = 12;
const QUOTE: &str = "word word word";
const LIMIT: Duration = Duration::from_secs(1);

fn highlight(id: String, anchor: AnnotationAnchor) -> Annotation {
    Annotation {
        id,
        source: "mac".into(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Yellow,
        text: QUOTE.into(),
        note: None,
        chapter_title: None,
        chapter_index: Some(0),
        chapter_progress: 0.0,
        created: Some(Timestamp(1_790_000_000_000)),
        modified: None,
        context: None,
        anchor: Some(anchor),
        location: None,
        page: None,
    }
}

#[test]
fn many_library_highlights_in_a_large_epub_chapter_are_placed_in_time() {
    let root = tempfile::tempdir().unwrap();
    let mut spec = BookSpec::new("Big", "Some Author");
    spec.chapters = vec![
        paragraphs(PARAGRAPHS, WORDS, "word"),
        paragraphs(2, WORDS, "word"),
    ];
    let bytes = epub(&spec);
    let mut book = KoboBook::new("Books/Big.epub", "Big", "Some Author");
    book.opf_folder = Some("OEBPS".into());
    book.chapters = CHAPTERS.map(|path| (path.into(), None)).into();
    book.file = Some(bytes.clone());
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let library = root.path().join("library.epub");
    std::fs::write(&library, &bytes).unwrap();

    let text = BookText::open(&library).unwrap();
    let mut annotations = Vec::new();
    let mut expected = Vec::new();
    for (path, count) in CHAPTERS.into_iter().zip([PARAGRAPHS, 2]) {
        let path = format!("OEBPS/{path}");
        let chapter = text.chapter(&path).unwrap();
        let paragraph = WORDS * "word ".len();
        for at in 0..count {
            let start = at * paragraph;
            let range = start..start + QUOTE.len();
            let anchor = ryn_formats::make_anchor(&path, chapter, range, "hash");
            annotations.push(highlight(format!("{path} {at}"), anchor));
            let point = |unit| format!("{path}#point(/1/4/{}/1:{unit})", 2 * (at + 1));
            expected.push((point(0), point(QUOTE.len())));
        }
    }

    let mount = root.path().to_owned();
    let placed = ryn_test_rules::cpu::within(
        LIMIT,
        "the placing of many highlights in a large EPUB chapter",
        move || {
            let device = ryn_kobo::detect(&mount).remove(0);
            let books = device.read_books().unwrap();
            let mut placer = Placer::open(&device, &books[0], (&library, &["hash"][..])).unwrap();
            let refs: Vec<&Annotation> = annotations.iter().collect();
            placer.prepare(&refs);
            let rows = refs.iter().map(|a| placer.bookmark(a).unwrap());
            rows.map(|row| (row.start.0, row.end.0)).collect::<Vec<_>>()
        },
    );
    assert_eq!(placed, expected);
}
