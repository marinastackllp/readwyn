use ryn_api::{AnnotationKind, HighlightColor};
use ryn_device::DeviceAnnotation;
use ryn_fixtures::books::{BookSpec, epub};
use ryn_formats::{BookText, Epub, decode_text_file, point_for};
use ryn_kobo::kepub::capture;

const CHAPTER: &str = "OEBPS/text/chapter1.xhtml";

const TEXT: [&str; 4] = [
    "The first paragraph. It has two sentences.",
    "I must not fear. Fear is the mind-killer. Fear is the little-death.",
    "Fear is the mind-killer. Again, in another paragraph.",
    "The last paragraph.",
];

const QUOTE: &str = "Fear is the mind-killer.";

/// An EPUB on the device: its text, and the HTML of chapter 1 as the file has it.
fn device_epub() -> (tempfile::TempDir, BookText, String) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Dune.epub");
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![TEXT.iter().map(|p| p.to_string()).collect()];
    std::fs::write(&path, epub(&spec)).unwrap();
    let book = BookText::open(&path).unwrap();
    let mut file = Epub::open(&path).unwrap();
    let bytes = file
        .read_entry(CHAPTER)
        .unwrap()
        .expect("the chapter file is in the EPUB");
    (dir, book, decode_text_file(&bytes))
}

fn point_highlight(start: String, end: String, text: &str) -> DeviceAnnotation {
    DeviceAnnotation {
        id: "h".into(),
        book_path: "Dune.epub".into(),
        on_card: false,
        kind: AnnotationKind::Highlight,
        text: text.into(),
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
        points: Some((start, end)),
    }
}

#[test]
fn mut_a_highlight_in_an_epub_is_captured_at_its_points() {
    let (_dir, book, html) = device_epub();
    let chapter = book.chapter(CHAPTER).unwrap();
    let text = chapter.text();
    // The second occurrence: the points decide which one it is.
    let at = text.rfind(QUOTE).unwrap();
    let start = text[..at].chars().count();
    let end = start + QUOTE.chars().count();
    let start_point = point_for(&html, start, false).unwrap();
    let end_point = point_for(&html, end, true).unwrap();
    let annotation = point_highlight(start_point.clone(), end_point.clone(), QUOTE);
    let captured = capture(&book, None, &annotation, Some(html.as_str()))
        .expect("a highlight at its points in an EPUB gets a capture");
    assert_eq!(captured.anchor, None);
    assert_eq!(
        captured.context.after,
        " Again, in another paragraph.\nThe last paragraph."
    );
    assert!(captured.location.is_some());
    let reversed = point_highlight(end_point, start_point, QUOTE);
    assert_eq!(capture(&book, None, &reversed, Some(html.as_str())), None);
}
