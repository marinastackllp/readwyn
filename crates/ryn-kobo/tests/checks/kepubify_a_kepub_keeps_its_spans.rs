//! A library book whose EPUB is already a KEPUB (a `.kepub.epub` that the user added:
//! its chapters already wrap each sentence in a `koboSpan`). "Send to device" keeps its
//! spans: each `kobo.*` ID stays on one element, so highlights go both ways.

use std::path::Path;

use ryn_api::{Annotation, AnnotationKind, HighlightColor, Timestamp};
use ryn_fixtures::books::{BookSpec, kepub};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};
use ryn_formats::BookText;
use ryn_kobo::KoboDevice;
use ryn_kobo::position::Placer;

const QUOTE: &str = "Water moved below.";

fn spec() -> BookSpec {
    let mut spec = BookSpec::new("B", "A");
    spec.chapters = vec![vec![
        "The house had more halls than anyone had counted. Water moved below.".to_owned(),
        "I keep a list of the statues. The tide came at the fourth hour.".to_owned(),
    ]];
    spec
}

/// The library EPUB is a KEPUB; the device gets what "Send to device" makes of it with
/// "Convert EPUB to KEPUB when sending" on (the default).
fn setup(highlights: Vec<KoboHighlight>) -> (tempfile::TempDir, KoboDevice, std::path::PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let library = root.path().join("library.epub");
    std::fs::write(&library, kepub(&spec(), "OEBPS")).unwrap();
    let sent = ryn_kobo::kepubify::convert(&library).unwrap();
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.opf_folder = Some("OEBPS".into());
    book.chapters = vec![("text/chapter1.xhtml".into(), Some("One".into()))];
    book.file = Some(sent);
    book.highlights = highlights;
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = ryn_kobo::detect(root.path()).remove(0);
    (root, device, library)
}

fn library_highlight(library: &Path) -> Annotation {
    let text = BookText::open(library).unwrap();
    let chapter = text.chapter("OEBPS/text/chapter1.xhtml").unwrap();
    let at = chapter.text().find(QUOTE).unwrap();
    let start = chapter.text()[..at].chars().count();
    let anchor = ryn_formats::make_anchor(
        "OEBPS/text/chapter1.xhtml",
        chapter,
        start..start + QUOTE.chars().count(),
        "hash",
    );
    Annotation {
        id: "0f6b2c1e-8d0a-4b8e-9a51-2f3c4d5e6fc2".into(),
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

/// Readwyn → Device: the highlight has a place in the book on the device (the span
/// `kobo.1.2` holds exactly its text), so the sync must write it.
#[test]
fn a_mac_highlight_goes_to_a_sent_kepub_of_a_kepub() {
    let (_root, device, library) = setup(Vec::new());
    let books = device.read_books().unwrap();
    let mut placer = Placer::open(&device, &books[0], (&library, &["hash"][..])).unwrap();
    let row = placer.bookmark(&library_highlight(&library));
    assert_eq!(
        row.map(|r| (r.start, r.end)),
        Ok((
            ("span#kobo\\.1\\.2".to_owned(), 0),
            ("span#kobo\\.1\\.2".to_owned(), QUOTE.len() as u32)
        )),
        "the conversion wrapped each sentence of the KEPUB again, in a span with the same \
         ID, so no highlight of the book can go to the Kobo"
    );
}

/// Device → Readwyn: a highlight that the Kobo made on the span `kobo.1.2` must get its
/// anchor (and so its context and page) in the library.
#[test]
fn a_kobo_highlight_in_a_sent_kepub_of_a_kepub_gets_its_anchor() {
    let mut highlight = KoboHighlight::new(
        "5c0ffee0-0000-4000-8000-0000000000c2",
        "text/chapter1.xhtml",
        QUOTE,
        None,
    );
    highlight.start = Some(("kobo.1.2".into(), 0));
    highlight.end = Some(("kobo.1.2".into(), QUOTE.len() as u32));
    let (_root, device, library) = setup(vec![highlight]);
    let found = device.read_annotations().unwrap();
    assert_eq!(found.len(), 1);
    let captured = device.capture(&[&found[0]], Some((&library, "hash")));
    let anchor = captured
        .get(&found[0].id)
        .and_then(|c| c.anchor.clone())
        .expect(
            "a Kobo highlight in a sent KEPUB of a KEPUB gets no capture: every kobo.* ID \
             of the chapter is on two nested spans",
        );
    let text = BookText::open(&library).unwrap();
    let chapter = text.chapter(&anchor.chapter).unwrap();
    assert_eq!(
        chapter.slice(anchor.start as usize..anchor.end as usize),
        QUOTE
    );
}
