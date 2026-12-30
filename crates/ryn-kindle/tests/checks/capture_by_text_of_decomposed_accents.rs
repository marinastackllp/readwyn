use ryn_api::{AnnotationKind, HighlightColor};
use ryn_device::DeviceAnnotation;
use ryn_fixtures::books::{BookSpec, epub};
use ryn_formats::BookText;
use ryn_kindle::capture::capture_by_text;

const DECOMPOSED: &str = "Ce matin-la\u{300}, l'e\u{301}te\u{301} e\u{301}tait de\u{301}ja\u{300} fini au cafe\u{301} de la gare.";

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
        headings: None,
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

#[test]
fn a_clipping_is_found_in_a_book_that_writes_a_vowel_in_two_parts() {
    for (two_parts, one_sign) in [
        (
            "\u{baa}\u{bc7}\u{bbe}\u{ba9}\u{bbe}\u{ba9}",
            "\u{baa}\u{bcb}\u{ba9}\u{bbe}\u{ba9}",
        ),
        (
            "\u{b95}\u{bc6}\u{bbe}\u{b9f}\u{bc1}",
            "\u{b95}\u{bca}\u{b9f}\u{bc1}",
        ),
        ("\u{995}\u{9c7}\u{9be}\u{9a8}", "\u{995}\u{9cb}\u{9a8}"),
        (
            "\u{c95}\u{cc6}\u{cc2}\u{cd5}\u{ca1}\u{cbf}",
            "\u{c95}\u{ccb}\u{ca1}\u{cbf}",
        ),
        (
            "\u{d15}\u{d46}\u{d3e}\u{d1f}\u{d3f}",
            "\u{d15}\u{d4a}\u{d1f}\u{d3f}",
        ),
        (
            "\u{d9a}\u{dd9}\u{dcf}\u{dca}\u{da9}",
            "\u{d9a}\u{ddd}\u{da9}",
        ),
    ] {
        let mut spec = BookSpec::new("Kon", "Anna Berg");
        spec.chapters = vec![vec!["The first paragraph.".into(), two_parts.into()]];
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), epub(&spec)).unwrap();
        let library = BookText::open(file.path()).unwrap();
        let chapter = library.chapter(&library.spine()[0]).unwrap();
        assert!(chapter.text().ends_with(two_parts));

        let same = clipping("same", two_parts);
        let composed = clipping("composed", one_sign);
        let found = capture_by_text(&library, "e0e0", &[&same, &composed]);
        for id in ["same", "composed"] {
            let (capture, text) = found
                .get(id)
                .unwrap_or_else(|| panic!("the clipping `{id}` of `{two_parts}` is not found"));
            let anchor = capture.anchor.as_ref().expect("the capture has an anchor");
            let range = anchor.start as usize..anchor.end as usize;
            assert_eq!(chapter.slice(range), two_parts);
            assert_eq!(text, two_parts);
        }
    }
}
