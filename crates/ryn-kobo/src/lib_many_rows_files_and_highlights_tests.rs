// Tests of `crates/ryn-kobo/src/lib.rs` (`docs/security.md`, "A connected Kobo or Kindle"):
// the work of a list of the device and of a capture stays linear in the count of the rows,
// the files, and the highlights.

use std::time::Duration;

use ryn_api::{AnnotationKind, HighlightColor};
use ryn_fixtures::books::{BookSpec, epub};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};

use super::*;

/// Runs `work` on a thread of its own, and gives its result if it took less than `budget` of
/// CPU time (`ryn_test_rules::cpu`): each budget below is about ten times the CPU time of
/// a quiet run under nextest in a work container (2026-12-18). The deadlines of the device
/// connections of the work are raised on that thread ([`crate::write::TEST_TIME_LIMIT`]):
/// `READ_TIME_LIMIT` (20 s) holds on the clock, and on 2026-12-18 the read of 100,001
/// highlights took 28 s on a server with a load of 158, and the deadline stopped it
/// ("interrupted").
fn within<T: Send + 'static>(
    budget: Duration,
    what: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    ryn_test_rules::cpu::within(budget, what, move || {
        crate::write::TEST_TIME_LIMIT.set(Some(Duration::from_secs(600)));
        work()
    })
}

fn device_at(root: &Path) -> KoboDevice {
    detect(root).remove(0)
}

/// 100,000 table-of-contents headings after the one chapter of a book, and 100,000
/// highlights in that chapter. A walk of the headings for each highlight takes 10^10 steps.
/// The read took 3.2 s to 3.4 s of CPU time.
#[test]
fn fix_the_chapter_title_of_many_highlights_is_found_by_a_binary_search() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    let mut book = KoboBook::new("Books/Atlas.epub", "Atlas", "Zoo Author");
    book.chapters = vec![("ch1.xhtml".to_owned(), Some("Opening".to_owned()))];
    book.highlights = vec![KoboHighlight::new("h0", "ch1.xhtml", "Atlas", None)];
    write_device(&mount, &[book]);
    let conn = Connection::open(mount.join(".kobo/KoboReader.sqlite")).unwrap();
    conn.execute_batch(
        "INSERT INTO content (ContentID, ContentType, MimeType, BookID, Title, VolumeIndex,
                ___UserID)
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 100000)
         SELECT '/mnt/onboard/Books/Atlas.epub!!h' || i || '.xhtml-1', '899',
                'application/x-kobo-epub+zip', 'file:///mnt/onboard/Books/Atlas.epub',
                'Heading ' || i, i, '' FROM n;
         INSERT INTO Bookmark (BookmarkID, VolumeID, ContentID, StartContainerPath,
                StartContainerChildIndex, StartOffset, EndContainerPath, EndContainerChildIndex,
                EndOffset, Text, Annotation, DateCreated, ChapterProgress, Hidden, DateModified,
                Type, Color)
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 100000)
         SELECT 'many-' || i, 'file:///mnt/onboard/Books/Atlas.epub',
                '/mnt/onboard/Books/Atlas.epub!!ch1.xhtml', 'span#kobo\\.1\\.1', -99, 0,
                'span#kobo\\.1\\.1', -99, 5, 'Atlas', NULL, '2025-03-30T11:15:15.102', 0.5,
                'false', '2025-03-30T11:15:15Z', 'highlight', 0 FROM n;",
    )
    .unwrap();
    drop(conn);
    let device = device_at(root.path());
    let found = within(
        Duration::from_secs(30),
        "the read of 100,001 highlights in a chapter after 100,000 headings",
        move || device.read_annotations(),
    )
    .unwrap();
    assert_eq!(found.len(), 100_001);
    assert!(
        found
            .iter()
            .all(|a| a.chapter_title.as_deref() == Some("Opening"))
    );
}

/// 20,000 book files without a database row, and a `metadata.calibre` of 300,000 entries
/// whose last entry names one of the files. A search of the list for each file compares
/// 6 x 10^9 entries. The list took 2.5 s to 2.6 s of CPU time.
#[test]
fn fix_the_titles_of_files_without_a_row_come_from_a_map_of_calibres_list() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, &[]);
    let books = mount.join("Books");
    fs::create_dir_all(&books).unwrap();
    for i in 1..=20_000 {
        fs::write(books.join(format!("Loose {i}.epub")), b"x").unwrap();
    }
    let mut list = String::from("[");
    for i in 1..=300_000 {
        list.push_str(&format!(
            "{{\"lpath\":\"Elsewhere/Other {i}.epub\",\"title\":\"Other\",\"uuid\":null}},"
        ));
    }
    list.push_str("{\"lpath\":\"Books/Loose 7.epub\",\"title\":\"From calibre\",\"uuid\":null}]");
    fs::write(mount.join("metadata.calibre"), list).unwrap();
    let device = device_at(root.path());
    let listed = within(
        Duration::from_secs(25),
        "the list of 20,000 files without a row and a calibre list of 300,001 entries",
        move || device.list_books(),
    )
    .unwrap();
    assert_eq!(listed.len(), 20_000);
    let title = |path: &str| {
        listed
            .iter()
            .find(|b| b.path == path)
            .map(|b| b.title.clone())
    };
    assert_eq!(title("Books/Loose 7.epub").as_deref(), Some("From calibre"));
    assert_eq!(title("Books/Loose 8.epub").as_deref(), Some("Loose 8"));
}

/// An EPUB of one chapter of 20,000 paragraphs (about 0.9 MB) with a highlight at the start
/// of each of 2,000 of them. A read of the chapter and two walks of it for each highlight
/// take some minutes. The capture took 0.62 s to 0.63 s of CPU time.
#[test]
fn fix_the_capture_of_many_epub_highlights_reads_each_chapter_once() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    fs::create_dir_all(mount.join("Books")).unwrap();
    let mut spec = BookSpec::new("Many", "Zoo Author");
    spec.chapters = vec![vec![
        "The harbor lights came on one by one.".to_owned();
        20_000
    ]];
    fs::write(mount.join("Books/Many.epub"), epub(&spec)).unwrap();
    let device = KoboDevice {
        mount,
        name: "Kobo".to_owned(),
        card: None,
    };
    let highlights: Vec<DeviceAnnotation> = (1..=2_000)
        .map(|i| DeviceAnnotation {
            id: format!("many-{i}"),
            book_path: "Books/Many.epub".to_owned(),
            on_card: false,
            kind: AnnotationKind::Highlight,
            text: "The harbor".to_owned(),
            note: None,
            chapter_title: None,
            chapter_index: Some(0),
            chapter_progress: 0.0,
            position: String::new(),
            created: None,
            modified: None,
            chapter_entry: Some("OEBPS/text/chapter1.xhtml".to_owned()),
            start: None,
            end: None,
            color: Some(HighlightColor::Yellow),
            points: Some((
                format!("/1/4/{}/1:0", 2 * i),
                format!("/1/4/{}/1:10", 2 * i),
            )),
        })
        .collect();
    let captures = within(
        Duration::from_secs(6),
        "the capture of 2,000 highlights in a chapter of 20,000 paragraphs",
        move || {
            let wanted: Vec<&DeviceAnnotation> = highlights.iter().collect();
            device.capture(&wanted, None)
        },
    );
    assert_eq!(captures.len(), 2_000);
    assert!(captures.contains_key("many-2000"));
}
