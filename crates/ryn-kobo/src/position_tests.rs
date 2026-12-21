use super::*;
use crate::write::DeviceWrite;
use ryn_api::{HighlightColor, Timestamp};
use ryn_fixtures::books::{BookSpec, epub, kepub as make_kepub};
use ryn_fixtures::kobo::{KoboBook, write_device};

const TEXT: [&str; 3] = [
    "The house had more halls than anyone had counted. Water moved below.",
    "I keep a list of the statues. The tide came at the fourth hour.",
    "அறம் என்பது ஒரு கதை. The last sentence.",
];

fn spec() -> BookSpec {
    let mut spec = BookSpec::new("B", "A");
    spec.chapters = vec![TEXT.iter().map(|s| s.to_string()).collect()];
    spec
}

fn setup(file_name: &str, bytes: Vec<u8>) -> (tempfile::TempDir, KoboDevice, std::path::PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KoboBook::new(&format!("Books/{file_name}"), "B", "A");
    book.opf_folder = Some("OEBPS".into());
    book.chapters = vec![("text/chapter1.xhtml".into(), Some("One".into()))];
    book.file = Some(bytes);
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = crate::detect(root.path()).remove(0);
    let library = root.path().join("library.epub");
    std::fs::write(&library, epub(&spec())).unwrap();
    (root, device, library)
}

fn mac_highlight(library: &Path, quote: &str, note: Option<&str>) -> Annotation {
    let text = BookText::open(library).unwrap();
    let chapter = text.chapter("OEBPS/text/chapter1.xhtml").unwrap();
    let at = chapter.text().find(quote).unwrap();
    let start = chapter.text()[..at].chars().count();
    let anchor = ryn_formats::make_anchor(
        "OEBPS/text/chapter1.xhtml",
        chapter,
        start..start + quote.chars().count(),
        "hash",
    );
    Annotation {
        id: "0f6b2c1e-8d0a-4b8e-9a51-2f3c4d5e6f70".into(),
        source: "mac".into(),
        kind: if note.is_some() {
            AnnotationKind::Note
        } else {
            AnnotationKind::Highlight
        },
        color: HighlightColor::Blue,
        text: quote.into(),
        note: note.map(str::to_owned),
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

/// Writes the highlight, reads the device again, and captures the new row from the
/// book file on the device: the text at the row's position.
fn written_text(device: &KoboDevice, row: NewBookmark, library: &Path) -> (String, HighlightColor) {
    let backups = device.mount.join("../backups");
    device
        .write_annotations(
            &DeviceWrite {
                inserts: vec![row],
                ..DeviceWrite::default()
            },
            &backups,
            Timestamp(1_790_000_100_000),
        )
        .unwrap();
    let found = device.read_annotations().unwrap();
    let mine = found.iter().find(|a| a.id.starts_with("0f6b")).unwrap();
    let captured = device.capture(&[mine], Some((library, "hash")));
    assert!(captured.contains_key(&mine.id) || mine.start.is_none());
    (mine.text.clone(), mine.color.unwrap_or_default())
}

#[test]
fn a_mac_highlight_goes_to_a_kepub_at_the_same_text() {
    let (_root, device, library) = setup("A - B.kepub.epub", make_kepub(&spec(), "OEBPS"));
    let books = device.read_books().unwrap();
    let mut placer = Placer::open(&device, &books[0], (&library, &["hash"][..])).unwrap();
    let quote = "The tide came at the fourth hour.";
    let row = placer
        .bookmark(&mac_highlight(&library, quote, Some("A note.")))
        .unwrap();
    assert_eq!(row.start, ("span#kobo\\.2\\.2".into(), 0));
    assert_eq!(
        row.end,
        ("span#kobo\\.2\\.2".into(), quote.chars().count() as u32)
    );
    assert_eq!(
        row.content_id,
        "/mnt/onboard/Books/A - B.kepub.epub!OEBPS!text/chapter1.xhtml"
    );
    assert_eq!(row.volume_id, "file:///mnt/onboard/Books/A - B.kepub.epub");
    assert_eq!(row.note.as_deref(), Some("A note."));
    // Written and read back, the device's own capture finds the same text at the span.
    let (text, color) = written_text(&device, row, &library);
    assert_eq!((text.as_str(), color), (quote, HighlightColor::Blue));
    let found = device.read_annotations().unwrap();
    let captured = device.capture(&found.iter().collect::<Vec<_>>(), Some((&library, "hash")));
    let capture = captured.values().next().unwrap();
    let anchor = capture.anchor.as_ref().unwrap();
    let chapter = BookText::open(&library).unwrap();
    let chapter = chapter.chapter(&anchor.chapter).unwrap();
    assert_eq!(
        chapter.slice(anchor.start as usize..anchor.end as usize),
        quote
    );
    // Tamil text in a KEPUB: offsets in UTF-16 units.
    let tamil = placer
        .bookmark(&mac_highlight(&library, "ஒரு கதை.", None))
        .unwrap();
    assert_eq!(tamil.start, ("span#kobo\\.3\\.1".into(), 12));
}

#[test]
fn a_mac_highlight_goes_to_an_epub_as_a_point() {
    let (_root, device, library) = setup("A - B.epub", epub(&spec()));
    let books = device.read_books().unwrap();
    let mut placer = Placer::open(&device, &books[0], (&library, &["hash"][..])).unwrap();
    let quote = "Water moved below.";
    let row = placer
        .bookmark(&mac_highlight(&library, quote, None))
        .unwrap();
    // chapter1.xhtml: body is the second child of html; the first p is its first child.
    let start = 50;
    assert_eq!(
        row.start,
        (
            format!("OEBPS/text/chapter1.xhtml#point(/1/4/2/1:{start})"),
            start
        )
    );
    assert_eq!(
        row.end.0,
        format!("OEBPS/text/chapter1.xhtml#point(/1/4/2/1:{})", start + 18)
    );
    let (text, _) = written_text(&device, row, &library);
    assert_eq!(text, quote);
}

#[test]
fn a_highlight_that_cannot_be_placed_is_refused() {
    let (_root, device, library) = setup("A - B.kepub.epub", make_kepub(&spec(), "OEBPS"));
    let books = device.read_books().unwrap();
    let mut placer = Placer::open(&device, &books[0], (&library, &["hash"][..])).unwrap();
    let mut no_anchor = mac_highlight(&library, "Water moved below.", None);
    no_anchor.anchor = None;
    assert!(placer.bookmark(&no_anchor).is_err());
    let mut wrong_text = mac_highlight(&library, "Water moved below.", None);
    wrong_text.text = "Something that is not in the book.".into();
    assert!(placer.bookmark(&wrong_text).is_err());
}
