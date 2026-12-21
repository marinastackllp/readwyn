//! The capture of the highlights of an EPUB (not a KEPUB) on a Kobo reads and decodes
//! each chapter file once, and converts the points of all its highlights in one walk of
//! it: a book with many highlights in a large chapter syncs in time.
//!
//! The book: one chapter of 20,000 paragraphs (about 6 MB), and 600 highlights in it.
//! A capture that reads and walks the chapter once takes a few seconds, also in a debug
//! build.
use std::fs;
use std::time::Duration;

use ryn_api::{AnnotationKind, HighlightColor};
use ryn_device::DeviceAnnotation;
use ryn_fixtures::books::{BookSpec, epub, paragraphs};
use ryn_formats::{Epub, decode_text_file, point_for};
use ryn_kobo::KoboDevice;

const BOOK: &str = "Books/Big.epub";
const CHAPTER: &str = "OEBPS/text/chapter1.xhtml";
/// The paragraphs of the one chapter, each of `WORDS` words "word".
const PARAGRAPHS: usize = 20_000;
const WORDS: usize = 60;
/// The highlights in the chapter, each in another paragraph.
const HIGHLIGHTS: usize = 600;
/// The text of each highlight: the first three words of its paragraph.
const QUOTE: &str = "word word word";
/// The budget of CPU time (`ryn_test_rules::cpu`).
const LIMIT: Duration = Duration::from_secs(30);

/// The point of the UTF-16 offset `units` in the text of paragraph `k` (1 for the first):
/// the body is the second child element of `html`, and the paragraph is the `k`-th child
/// element of the body.
fn point(k: usize, units: usize) -> String {
    format!("/1/4/{}/1:{units}", 2 * k)
}

fn highlight(i: usize, k: usize) -> DeviceAnnotation {
    DeviceAnnotation {
        id: format!("h{i}"),
        book_path: BOOK.into(),
        on_card: false,
        kind: AnnotationKind::Highlight,
        text: QUOTE.into(),
        note: None,
        chapter_title: None,
        chapter_index: Some(0),
        chapter_progress: 0.0,
        position: String::new(),
        created: None,
        modified: None,
        chapter_entry: Some(CHAPTER.into()),
        start: None,
        end: None,
        color: Some(HighlightColor::Yellow),
        points: Some((point(k, 0), point(k, QUOTE.len()))),
    }
}

#[test]
fn many_highlights_in_a_large_epub_chapter_capture_in_time() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    let file = mount.join(BOOK);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let mut spec = BookSpec::new("Big", "Some Author");
    spec.chapters = vec![paragraphs(PARAGRAPHS, WORDS, "word")];
    fs::write(&file, epub(&spec)).unwrap();

    // The points of the test name the words that the Kobo would name: the first highlight
    // agrees with `point_for`.
    let html = {
        let mut book = Epub::open(&file).unwrap();
        let bytes = book.read_entry(CHAPTER).unwrap().expect("the chapter file");
        decode_text_file(&bytes)
    };
    assert_eq!(point_for(&html, 0, false), Some(point(1, 0)));
    assert_eq!(
        point_for(&html, QUOTE.chars().count(), true),
        Some(point(1, QUOTE.len()))
    );
    drop(html);

    let step = PARAGRAPHS / HIGHLIGHTS;
    let annotations: Vec<DeviceAnnotation> = (0..HIGHLIGHTS)
        .map(|i| highlight(i, 1 + i * step))
        .collect();
    let device = KoboDevice {
        mount,
        name: "Kobo".into(),
        card: None,
    };

    // Over the budget, KoboDevice::capture reads and decompresses the chapter file and walks
    // it twice (position_for_point) for each highlight.
    // A quiet run under nextest took 1.6 s of CPU time (2026-12-18).
    let captured = ryn_test_rules::cpu::within(
        LIMIT,
        "the capture of many highlights in a large EPUB chapter",
        move || {
            let refs: Vec<&DeviceAnnotation> = annotations.iter().collect();
            device.capture(&refs, None).len()
        },
    );
    assert_eq!(
        captured, HIGHLIGHTS,
        "each highlight at its points gets a capture"
    );
    drop(root);
}
