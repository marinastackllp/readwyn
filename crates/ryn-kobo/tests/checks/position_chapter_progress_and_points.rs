use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use ryn_api::{Annotation, AnnotationKind, HighlightColor, Timestamp};
use ryn_fixtures::books::{BookSpec, epub, kepub as make_kepub};
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_formats::BookText;
use ryn_kobo::KoboDevice;
use ryn_kobo::position::Placer;
use zip::write::SimpleFileOptions;

const TEXT: [&str; 3] = [
    "The house had more halls than anyone had counted. Water moved below.",
    "I keep a list of the statues. The tide came at the fourth hour.",
    "அறம் என்பது ஒரு கதை. The last sentence.",
];

const CHAPTER: &str = "OEBPS/text/chapter1.xhtml";

fn spec() -> BookSpec {
    let mut spec = BookSpec::new("B", "A");
    spec.chapters = vec![TEXT.iter().map(|s| s.to_string()).collect()];
    spec
}

fn setup(
    file_name: &str,
    device_bytes: Vec<u8>,
    library_bytes: Vec<u8>,
) -> (tempfile::TempDir, KoboDevice, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KoboBook::new(&format!("Books/{file_name}"), "B", "A");
    book.opf_folder = Some("OEBPS".into());
    book.chapters = vec![("text/chapter1.xhtml".into(), Some("One".into()))];
    book.file = Some(device_bytes);
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = ryn_kobo::detect(root.path()).remove(0);
    let library = root.path().join("library.epub");
    std::fs::write(&library, library_bytes).unwrap();
    (root, device, library)
}

fn highlight(library: &Path, quote: &str, kind: AnnotationKind, note: Option<&str>) -> Annotation {
    let text = BookText::open(library).unwrap();
    let chapter = text.chapter(CHAPTER).unwrap();
    let at = chapter.text().find(quote).unwrap();
    let start = chapter.text()[..at].chars().count();
    let anchor = ryn_formats::make_anchor(
        CHAPTER,
        chapter,
        start..start + quote.chars().count(),
        "hash",
    );
    Annotation {
        id: "0f6b2c1e-8d0a-4b8e-9a51-2f3c4d5e6f70".into(),
        source: "mac".into(),
        kind,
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

fn epub_with_chapter(change: impl Fn(&str) -> String) -> Vec<u8> {
    let original = epub(&spec());
    let mut archive = zip::ZipArchive::new(Cursor::new(original)).unwrap();
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).unwrap();
        let name = entry.name().to_owned();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        if name == CHAPTER {
            bytes = change(&String::from_utf8(bytes).unwrap()).into_bytes();
        }
        let options = if name == "mimetype" {
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored)
        } else {
            SimpleFileOptions::default()
        };
        writer.start_file(name, options).unwrap();
        writer.write_all(&bytes).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

#[test]
fn mut_volume_id_takes_the_content_id_and_else_the_path() {
    let (_root, device, library) = setup("A - B.epub", epub(&spec()), epub(&spec()));
    let books = device.read_books().unwrap();
    assert_eq!(books[0].path, "Books/A - B.epub");

    let mut without_row = books[0].clone();
    without_row.content_id = String::new();
    let placer = Placer::open(&device, &without_row, (&library, &["hash"][..])).unwrap();
    assert_eq!(placer.volume_id(), "file:///mnt/onboard/Books/A - B.epub");

    let mut other_form = books[0].clone();
    other_form.content_id = "file:///mnt/onboard/Books/Other form.epub".into();
    let placer = Placer::open(&device, &other_form, (&library, &["hash"][..])).unwrap();
    assert_eq!(
        placer.volume_id(),
        "file:///mnt/onboard/Books/Other form.epub"
    );
}

#[test]
fn mut_only_a_note_with_text_carries_a_note() {
    let (_root, device, library) = setup(
        "A - B.kepub.epub",
        make_kepub(&spec(), "OEBPS"),
        epub(&spec()),
    );
    let books = device.read_books().unwrap();
    let mut placer = Placer::open(&device, &books[0], (&library, &["hash"][..])).unwrap();
    let quote = "The tide came at the fourth hour.";

    let row = placer
        .bookmark(&highlight(
            &library,
            quote,
            AnnotationKind::Highlight,
            Some("A note."),
        ))
        .unwrap();
    assert_eq!(row.note, None);

    let row = placer
        .bookmark(&highlight(
            &library,
            quote,
            AnnotationKind::Note,
            Some("   "),
        ))
        .unwrap();
    assert_eq!(row.note, None);

    let row = placer
        .bookmark(&highlight(
            &library,
            quote,
            AnnotationKind::Note,
            Some("A note."),
        ))
        .unwrap();
    assert_eq!(row.note.as_deref(), Some("A note."));
}

#[test]
fn mut_the_chapter_progress_is_the_start_over_the_chapter_length() {
    let (_root, device, library) = setup("A - B.epub", epub(&spec()), epub(&spec()));
    let books = device.read_books().unwrap();
    let mut placer = Placer::open(&device, &books[0], (&library, &["hash"][..])).unwrap();
    let quote = "Water moved below.";
    let row = placer
        .bookmark(&highlight(&library, quote, AnnotationKind::Highlight, None))
        .unwrap();

    let text = BookText::open(&library).unwrap();
    let chapter = text.chapter(CHAPTER).unwrap();
    let at = chapter.text().find(quote).unwrap();
    let start = chapter.text()[..at].chars().count();
    assert!(start > 0);
    let expected = start as f64 / chapter.len() as f64;
    assert!(
        row.chapter_progress > 0.0 && row.chapter_progress < 1.0,
        "chapter progress {}",
        row.chapter_progress
    );
    assert!(
        (row.chapter_progress - expected).abs() < 1e-9,
        "chapter progress {} instead of {expected}",
        row.chapter_progress
    );
}

/// An EPUB highlight whose start point leads back to other text is refused, also when
/// its end point leads back to the right place.
///
/// The chapter has text before `head` and a paragraph after `</html>`. The first text
/// chunk of the paragraph after `</html>` gets the same point steps (`/1/1`) as the
/// text before `head` and the newline after the XML declaration, so its start point
/// `/1/1:0` leads back to the start of the chapter. Its end point `/1/1:11` is only in
/// the paragraph and leads back to the right place.
#[test]
fn mut_a_start_point_that_leads_elsewhere_is_refused_alone() {
    let changed = epub_with_chapter(|html| {
        let html = html.replacen("<head>", "Q<head>", 1);
        format!("{html}<p>Quiet coda.</p>")
    });
    let (_root, device, library) = setup("A - B.epub", changed.clone(), changed);
    let books = device.read_books().unwrap();
    let mut placer = Placer::open(&device, &books[0], (&library, &["hash"][..])).unwrap();

    // A highlight in the body is placed: the book and the database are good.
    let row = placer
        .bookmark(&highlight(
            &library,
            "Water moved below.",
            AnnotationKind::Highlight,
            None,
        ))
        .unwrap();
    assert!(
        row.start
            .0
            .starts_with("OEBPS/text/chapter1.xhtml#point(/1/4/")
    );

    let html = {
        let text = BookText::open(&library).unwrap();
        let chapter = text.chapter(CHAPTER).unwrap();
        let at = chapter.text().find("Quiet coda.").unwrap();
        let start = chapter.text()[..at].chars().count();
        let end = start + "Quiet coda.".chars().count();
        let mut archive = zip::ZipArchive::new(std::fs::File::open(&library).unwrap()).unwrap();
        let mut html = String::new();
        archive
            .by_name(CHAPTER)
            .unwrap()
            .read_to_string(&mut html)
            .unwrap();
        let start_point = ryn_formats::point_for(&html, start, false).unwrap();
        let end_point = ryn_formats::point_for(&html, end, true).unwrap();
        // The precondition of the test: only the start point leads elsewhere.
        assert_ne!(
            ryn_formats::position_for_point(&html, &start_point),
            Some(start)
        );
        assert_eq!(
            ryn_formats::position_for_point(&html, &end_point),
            Some(end)
        );
        html
    };
    assert!(html.ends_with("<p>Quiet coda.</p>"));

    let refused = placer.bookmark(&highlight(
        &library,
        "Quiet coda.",
        AnnotationKind::Highlight,
        None,
    ));
    assert_eq!(
        refused,
        Err("the point does not lead back to the text".to_owned())
    );
}
