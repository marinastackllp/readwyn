//! The placer of library highlights in an EPUB (not a KEPUB) on a Kobo reads and decodes
//! each chapter file once, and works out the points of all its highlights in one walk of
//! it (`Placer::prepare`): many highlights in a large chapter go to the device in time.
//!
//! The book: one chapter of 20,000 paragraphs (about 6 MB), and 600 library highlights in
//! it.

use std::time::Duration;

use ryn_api::{Annotation, AnnotationKind, HighlightColor, Timestamp};
use ryn_fixtures::books::{BookSpec, epub, paragraphs};
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_formats::{BookText, Epub, decode_text_file, positions_for_points};
use ryn_kobo::position::Placer;

const CHAPTER: &str = "OEBPS/text/chapter1.xhtml";
const PARAGRAPHS: usize = 20_000;
const WORDS: usize = 60;
const HIGHLIGHTS: usize = 600;
/// The text of each highlight: the first three words of its paragraph.
const QUOTE: &str = "word word word";
/// The budget of CPU time (`ryn_test_rules::cpu`).
const LIMIT: Duration = Duration::from_secs(30);

#[test]
fn many_library_highlights_in_a_large_epub_chapter_are_placed_in_time() {
    let root = tempfile::tempdir().unwrap();
    let mut spec = BookSpec::new("Big", "Some Author");
    spec.chapters = vec![paragraphs(PARAGRAPHS, WORDS, "word")];
    let bytes = epub(&spec);
    let mut book = KoboBook::new("Books/Big.epub", "Big", "Some Author");
    book.opf_folder = Some("OEBPS".into());
    book.chapters = vec![("text/chapter1.xhtml".into(), Some("One".into()))];
    book.file = Some(bytes.clone());
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let library = root.path().join("library.epub");
    std::fs::write(&library, &bytes).unwrap();

    // The start of the paragraph of each highlight, from its point: the body is the
    // second child element of `html`, and the paragraph is the `k`-th child element of
    // the body.
    let step = PARAGRAPHS / HIGHLIGHTS;
    let html = {
        let mut book = Epub::open(&library).unwrap();
        decode_text_file(&book.read_entry(CHAPTER).unwrap().expect("the chapter file"))
    };
    let points: Vec<String> = (0..HIGHLIGHTS)
        .map(|i| format!("/1/4/{}/1:0", 2 * (1 + i * step)))
        .collect();
    let refs: Vec<&str> = points.iter().map(String::as_str).collect();
    let starts = positions_for_points(&html, &refs);
    drop(html);
    let text = BookText::open(&library).unwrap();
    let chapter = text.chapter(CHAPTER).unwrap();
    let annotations: Vec<Annotation> = starts
        .iter()
        .enumerate()
        .map(|(i, start)| {
            let start = start.expect("each paragraph has a start");
            let range = start..start + QUOTE.chars().count();
            Annotation {
                id: format!("h{i}"),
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
                anchor: Some(ryn_formats::make_anchor(CHAPTER, chapter, range, "hash")),
                location: None,
                page: None,
            }
        })
        .collect();
    drop(text);

    let mount = root.path().to_owned();
    // Over the budget, the placer reads and walks the chapter again for each highlight.
    // A quiet run under nextest took 8.0 s of CPU time (2026-12-18).
    let placed = ryn_test_rules::cpu::within(
        LIMIT,
        "the placing of many highlights in a large EPUB chapter",
        move || {
            let device = ryn_kobo::detect(&mount).remove(0);
            let books = device.read_books().unwrap();
            let mut placer = Placer::open(&device, &books[0], (&library, &["hash"][..])).unwrap();
            let refs: Vec<&Annotation> = annotations.iter().collect();
            placer.prepare(&refs);
            refs.iter().filter(|a| placer.bookmark(a).is_ok()).count()
        },
    );
    assert_eq!(placed, HIGHLIGHTS, "each highlight gets a row");
    drop(root);
}
