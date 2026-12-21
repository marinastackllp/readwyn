//! A highlight from `My Clippings.txt` is found in the library's EPUB when the book writes
//! an accent as a letter and a combining mark (decomposed form): the clipping and the
//! chapter compare in composed form, and the anchor covers the characters of the book.

use ryn_api::{AnnotationKind, HighlightColor};
use ryn_device::DeviceAnnotation;
use ryn_fixtures::books::{BookSpec, epub};
use ryn_formats::BookText;
use ryn_kindle::capture::capture_by_text;

/// "Ce matin-là, l'été était déjà fini au café de la gare." with each accent as a
/// combining mark after its letter (NFD), as the book file has it.
const DECOMPOSED: &str = "Ce matin-la\u{300}, l'e\u{301}te\u{301} e\u{301}tait de\u{301}ja\u{300} fini au cafe\u{301} de la gare.";

/// The same sentence in composed form (NFC).
const COMPOSED: &str =
    "Ce matin-l\u{e0}, l'\u{e9}t\u{e9} \u{e9}tait d\u{e9}j\u{e0} fini au caf\u{e9} de la gare.";

fn clipping(id: &str, text: &str) -> DeviceAnnotation {
    DeviceAnnotation {
        id: id.into(),
        book_path: "documents/La gare.kfx".into(),
        on_card: false,
        kind: AnnotationKind::Highlight,
        text: text.into(),
        note: None,
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        position: format!("{}12-14", ryn_kindle::clippings::LOCATION_PREFIX),
        created: None,
        modified: None,
        chapter_entry: None,
        start: None,
        end: None,
        color: Some(HighlightColor::Yellow),
        points: None,
    }
}

#[test]
fn a_clipping_is_found_in_a_book_that_writes_its_accents_as_marks() {
    let mut spec = BookSpec::new("La gare", "Anna Berg");
    spec.chapters = vec![vec![
        "The first paragraph of the book has no accent at all.".into(),
        DECOMPOSED.into(),
        "The last paragraph has none either.".into(),
    ]];
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), epub(&spec)).unwrap();
    let library = BookText::open(file.path()).unwrap();
    let chapter = library.chapter(&library.spine()[0]).unwrap();
    assert!(
        chapter.text().contains(DECOMPOSED),
        "the library's EPUB keeps the decomposed text"
    );

    // The Kindle copies the text of its book into the clipping (the same characters), or
    // gives it in composed form.
    let same = clipping("same", DECOMPOSED);
    let composed = clipping("composed", COMPOSED);
    let found = capture_by_text(&library, "e0e0", &[&same, &composed]);
    for id in ["same", "composed"] {
        let (capture, text) = found.get(id).unwrap_or_else(|| {
            panic!(
                "the clipping `{id}` is not found in the library's EPUB, although the chapter \
                 holds its text"
            )
        });
        let anchor = capture.anchor.as_ref().expect("the capture has an anchor");
        assert_eq!(
            chapter.slice(anchor.start as usize..anchor.end as usize),
            *text
        );
        assert_eq!(text, DECOMPOSED, "the text as the library's EPUB has it");
    }
}
