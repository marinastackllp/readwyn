use std::fs;
use std::path::Path;

use ryn_api::{Annotation, AnnotationKind, BookId, HighlightColor, Timestamp};
use ryn_device::DeviceBook;
use ryn_device::calibre::{CalibreEntry, LibraryBook, match_books};
use ryn_device::files::{find_file, sanitize_component};
use ryn_fixtures::books::{BookSpec, epub, kepub as make_kepub};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};
use ryn_formats::BookText;
use ryn_kobo::position::Placer;
use ryn_kobo::write::DeviceWrite;
use ryn_kobo::{KoboDevice, comic_device_path, detect};

fn device_with(books: &[KoboBook]) -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    write_device(&root.path().join("KOBOeReader"), books);
    let device = detect(root.path()).remove(0);
    (root, device)
}

fn device_book(path: &str, on_card: bool, title: &str, author: &str) -> DeviceBook {
    DeviceBook {
        path: path.into(),
        on_card,
        title: title.into(),
        attribution: Some(author.into()),
        read_status: 0,
        percent_read: None,
        last_read: None,
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: true,
        content_id: String::new(),
    }
}

fn library_book(id: u64, title: &str, author: &str, uuid: Option<&str>) -> LibraryBook {
    LibraryBook {
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        device_path: None,
        calibre_uuid: uuid.map(str::to_owned),
    }
}

#[test]
fn mut_annotation_book_key_names_the_storage() {
    let mut onboard = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    onboard.highlights = vec![KoboHighlight::new(
        "on",
        "ch1.xhtml",
        "Text in the device memory.",
        None,
    )];
    let mut card = KoboBook::new("Tamil/aram.kepub.epub", "அறம்", "ஜெயமோகன்");
    card.on_card = true;
    card.highlights = vec![KoboHighlight::new(
        "sd",
        "ch1.xhtml",
        "Text on the card.",
        None,
    )];
    let (_root, device) = device_with(&[onboard, card]);
    let found = device.read_annotations().unwrap();
    let on = found.iter().find(|a| a.id == "on").unwrap();
    assert!(!on.on_card);
    assert_eq!(on.book_key(), "Books/A - B.kepub.epub");
    let sd = found.iter().find(|a| a.id == "sd").unwrap();
    assert!(sd.on_card);
    assert_eq!(sd.book_key(), "card:Tamil/aram.kepub.epub");
}

/// The device reads an integer `Hidden` as false and the text `true` as true
/// ([`ryn_kobo::device_flag`]).
#[test]
fn mut_only_a_text_hidden_value_hides_a_row() {
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.highlights = vec![
        KoboHighlight::new("shown", "ch1.xhtml", "This row is shown.", None),
        KoboHighlight::new("gone", "ch1.xhtml", "This row is hidden.", None),
    ];
    let (_root, device) = device_with(&[book]);
    let conn = rusqlite::Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap();
    conn.execute(
        "UPDATE Bookmark SET Hidden = 1 WHERE BookmarkID = 'shown'",
        [],
    )
    .unwrap();
    conn.execute(
        "UPDATE Bookmark SET Hidden = 'true' WHERE BookmarkID = 'gone'",
        [],
    )
    .unwrap();
    let types: Vec<String> = conn
        .prepare("SELECT typeof(Hidden) FROM Bookmark ORDER BY BookmarkID")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(types, ["text", "integer"]);
    drop(conn);
    let ids: Vec<String> = device
        .read_annotations()
        .unwrap()
        .into_iter()
        .map(|a| a.id)
        .collect();
    assert_eq!(ids, ["shown"]);
}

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

fn mac_highlight(library: &Path, quote: &str) -> Annotation {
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
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Blue,
        text: quote.into(),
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
fn mut_an_epub_highlight_reads_its_points_and_gets_a_capture() {
    let root = tempfile::tempdir().unwrap();
    let mut book = KoboBook::new("Books/A - B.epub", "B", "A");
    book.opf_folder = Some("OEBPS".into());
    book.chapters = vec![("text/chapter1.xhtml".into(), Some("One".into()))];
    book.file = Some(epub(&spec()));
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = detect(root.path()).remove(0);
    let library = root.path().join("library.epub");
    fs::write(&library, epub(&spec())).unwrap();

    let quote = "Water moved below.";
    let books = device.read_books().unwrap();
    let mut placer = Placer::open(&device, &books[0], (&library, &["hash"][..])).unwrap();
    let row = placer.bookmark(&mac_highlight(&library, quote)).unwrap();
    device
        .write_annotations(
            &DeviceWrite {
                inserts: vec![row],
                ..DeviceWrite::default()
            },
            &root.path().join("backups"),
            Timestamp(1_790_000_100_000),
        )
        .unwrap();

    let found = device.read_annotations().unwrap();
    let mine = found.iter().find(|a| a.id.starts_with("0f6b")).unwrap();
    assert_eq!(mine.text, quote);
    assert_eq!(mine.start, None);
    assert_eq!(
        mine.chapter_entry.as_deref(),
        Some("OEBPS/text/chapter1.xhtml")
    );
    assert_eq!(
        mine.points,
        Some(("/1/4/2/1:50".to_owned(), "/1/4/2/1:68".to_owned()))
    );
    let captured = device.capture(&[mine], Some((&library, "hash")));
    assert!(captured.contains_key(&mine.id), "{captured:?}");
}

#[test]
fn mut_book_file_and_version_come_from_the_device_file() {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec!["I must not fear.".into()]];
    let mut book = KoboBook::new("Books/Dune.kepub.epub", "Dune", "Frank Herbert");
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(make_kepub(&spec, "OEBPS"));
    let (_root, device) = device_with(&[book]);
    let books = device.read_books().unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(
        device.book_file(&books[0]),
        Some(device.mount.join("Books/Dune.kepub.epub"))
    );
    assert_eq!(device.book_version(&books[0]).as_deref(), Some("2.0"));
    assert_eq!(
        device.book_version_checked(&books[0]).unwrap().as_deref(),
        Some("2.0")
    );
    let mut on_card = books[0].clone();
    on_card.on_card = true;
    assert_eq!(device.card, None);
    assert_eq!(device.book_file(&on_card), None);
    assert_eq!(device.book_version(&on_card), None);
    assert_eq!(device.book_version_checked(&on_card).unwrap(), None);
}

#[test]
fn mut_find_file_does_not_take_another_file_for_a_missing_one() {
    let root = tempfile::tempdir().unwrap();
    let flat = root.path().join("flat");
    fs::create_dir_all(&flat).unwrap();
    fs::write(flat.join("a.epub"), b"a").unwrap();
    assert_eq!(find_file(&flat, "missing.epub"), None);
    assert_eq!(find_file(&flat, "a.epub"), Some(flat.join("a.epub")));
}

#[test]
fn mut_sanitize_replaces_control_characters() {
    assert_eq!(sanitize_component("a\tb\u{7}c\nd"), "a_b_c_d");
}

#[test]
fn mut_sanitize_keeps_exactly_200_utf16_units_and_230_bytes() {
    // Tamil letters of 3 bytes: the limit of 230 bytes of UTF-8 cuts first, after 76.
    assert_eq!(sanitize_component(&"அ".repeat(500)), "அ".repeat(76));
    // Cyrillic letters of 2 bytes: exactly 230 bytes stay.
    assert_eq!(sanitize_component(&"ж".repeat(300)), "ж".repeat(115));
    assert_eq!(sanitize_component(&"a".repeat(300)), "a".repeat(200));
}

#[test]
fn mut_comic_device_path_names_author_and_title() {
    assert_eq!(
        comic_device_path("Dune", &["Frank Herbert".to_owned()]),
        "Books/Frank Herbert - Dune.cbz"
    );
    assert_eq!(
        comic_device_path("Who? Me", &[]),
        "Books/Unknown - Who_ Me.cbz"
    );
}

#[test]
fn mut_a_calibre_entry_needs_the_same_storage_and_path() {
    let library = vec![
        library_book(4, "Other Book", "Someone", Some("u-other")),
        library_book(9, "அறம்", "ஜெயமோகன்", Some("u-aram")),
    ];
    let device = vec![device_book("Books/Mine.epub", false, "Mine", "Me")];
    let calibre = vec![CalibreEntry {
        lpath: "Books/Other.epub".into(),
        on_card: false,
        uuid: Some("u-other".into()),
        application_id: None,
        title: "Other Book".into(),
        authors: None,
    }];
    assert!(match_books(&device, &library, &calibre).is_empty());
    let device = vec![device_book("Tamil/aram.epub", false, "x", "y")];
    let calibre = vec![CalibreEntry {
        lpath: "Tamil/aram.epub".into(),
        on_card: true,
        uuid: Some("u-aram".into()),
        application_id: None,
        title: "அறம்".into(),
        authors: None,
    }];
    assert!(match_books(&device, &library, &calibre).is_empty());
}

#[test]
fn mut_a_calibre_book_id_with_the_same_title_matches() {
    let library = vec![
        library_book(3, "Emma", "Jane Austen", None),
        library_book(7, "Dune", "Frank Herbert", None),
    ];
    // The device title differs, so only calibre's list can match the book.
    let device = vec![device_book("Books/x.epub", false, "Something else", "X")];
    let calibre = vec![CalibreEntry {
        lpath: "Books/x.epub".into(),
        on_card: false,
        uuid: None,
        application_id: Some(7),
        title: "Dune".into(),
        authors: None,
    }];
    let matched: Vec<BookId> = match_books(&device, &library, &calibre)
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(matched, [BookId(7)]);
}
