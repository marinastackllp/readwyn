use super::*;
use ryn_api::BookId;
use ryn_device::calibre::{LibraryBook, match_books};
use ryn_fixtures::kobo::{
    CalibreDeviceEntry, KoboBook, KoboHighlight, write_calibre_device_files, write_device,
};
use unicode_normalization::UnicodeNormalization;

fn ts(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

fn device_with(books: &[KoboBook]) -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, books);
    let device = detect(root.path()).remove(0);
    (root, device)
}

#[test]
fn detects_only_folders_with_a_kobo_database() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("USB Stick")).unwrap();
    write_device(&root.path().join("KOBOeReader"), &[]);
    let devices = detect(root.path());
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].name, "KOBOeReader");
    assert!(detect(&root.path().join("missing")).is_empty());
}

#[test]
fn kobo_dates_parse_in_every_format() {
    let expected = ts("2024-07-01T09:30:00Z");
    for text in [
        "2024-07-01T09:30:00Z",
        "2024-07-01T09:30:00",
        "2024-07-01T09:30:00+00:00",
        "2024-07-01 09:30:00",
    ] {
        assert_eq!(parse_kobo_date(text), Some(expected), "{text}");
    }
    assert_eq!(
        parse_kobo_date("2024-07-01"),
        Some(ts("2024-07-01T00:00:00Z"))
    );
    assert_eq!(
        parse_kobo_date("2024-07-01T09:30:00.500"),
        Some(Timestamp(expected.0 + 500))
    );
    assert_eq!(parse_kobo_date(""), None);
}

#[test]
fn a_bad_kobo_date_reads_as_no_date() {
    for text in [
        "2024-07",
        "0",
        "123456789",
        "2024-07-0Ä",
        "2024-07-01Ä",
        "ÄÄÄÄÄÄ",
        "2024-07-01T",
        "not a date at all",
    ] {
        assert_eq!(parse_kobo_date(text), None, "{text}");
    }
}

#[test]
fn reads_progress_time_and_rating_and_skips_chapters() {
    let mut reading = KoboBook::new("Books/Frank Herbert - Dune.epub", "Dune", "Frank Herbert");
    reading.read_status = 1;
    reading.percent_read = 63;
    reading.date_last_read = Some("2024-07-01T09:30:00Z".into());
    reading.time_spent_reading = 5400;
    reading.rest_of_book_estimate = 3000;
    reading.rating = Some((4, "2024-07-02T10:00:00Z".into()));
    let mut finished = KoboBook::new("Books/அறம்.epub", "அறம்", "ஜெயமோகன்");
    finished.read_status = 2;
    finished.percent_read = 0;
    finished.date_last_read = Some("2024-05-01T10:00:00Z".into());
    let unread = KoboBook::new("Books/Emma.epub", "Emma", "Jane Austen");
    let (_root, device) = device_with(&[reading, finished, unread]);
    let books = device.read_books().unwrap();
    assert_eq!(books.len(), 3);
    let dune = books.iter().find(|b| b.title == "Dune").unwrap();
    assert_eq!(dune.path, "Books/Frank Herbert - Dune.epub");
    assert_eq!(dune.percent_read, Some(63.0));
    assert_eq!(dune.last_read, Some(ts("2024-07-01T09:30:00Z")));
    assert_eq!(dune.time_spent_seconds, Some(5400));
    assert_eq!(dune.rest_estimate_seconds, Some(3000));
    assert_eq!(dune.rating, Some((8, Some(ts("2024-07-02T10:00:00Z")))));
    let aram = books.iter().find(|b| b.title == "அறம்").unwrap();
    assert_eq!(aram.percent_read, Some(100.0));
    let emma = books.iter().find(|b| b.title == "Emma").unwrap();
    assert_eq!(emma.percent_read, None);
    assert_eq!(emma.last_read, None);
}

#[test]
fn copies_a_book_once_and_keeps_unicode_names() {
    let (root, device) = device_with(&[]);
    let source = root.path().join("source.epub");
    fs::write(&source, b"epub bytes").unwrap();
    let path = device_path("அறம்", &["ஜெயமோகன்".to_owned()], false);
    assert_eq!(path, "Books/ஜெயமோகன் - அறம்.epub");
    assert!(device.copy_book(&source, &path).unwrap());
    assert_eq!(fs::read(device.mount.join(&path)).unwrap(), b"epub bytes");
    let modified = fs::metadata(device.mount.join(&path))
        .unwrap()
        .modified()
        .unwrap();
    assert!(!device.copy_book(&source, &path).unwrap());
    assert_eq!(
        fs::metadata(device.mount.join(&path))
            .unwrap()
            .modified()
            .unwrap(),
        modified
    );
    assert!(device.contains(&path));
    assert!(device.copy_book(&source, "../escape.epub").is_err());
    let names: Vec<String> = fs::read_dir(device.mount.join("Books"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["ஜெயமோகன் - அறம்.epub"]);
}

#[test]
fn sanitizes_characters_that_fat_refuses() {
    assert_eq!(
        sanitize_component("Who? What: <Why>/How*"),
        "Who_ What_ _Why__How_"
    );
    assert_eq!(sanitize_component("Trailing dots..."), "Trailing dots");
    assert_eq!(sanitize_component("...Leading dots"), "Leading dots");
    assert_eq!(sanitize_component(" . .hack"), "hack");
    assert_eq!(sanitize_component(""), "Untitled");
}

fn device_book(path: &str, title: &str, author: &str) -> DeviceBook {
    DeviceBook {
        path: path.into(),
        on_card: false,
        title: title.into(),
        attribution: Some(author.into()),
        read_status: 1,
        percent_read: Some(50.0),
        last_read: Some(ts("2024-07-01T00:00:00Z")),
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: true,
        content_id: format!("{CONTENT_PREFIX}{path}"),
    }
}

#[test]
fn reads_books_on_the_sd_card_and_finds_the_card_volume() {
    let root = tempfile::tempdir().unwrap();
    let mut on_card = KoboBook::new("Tamil/aram.epub", "அறம்", "ஜெயமோகன்");
    on_card.on_card = true;
    on_card.read_status = 1;
    on_card.percent_read = 30;
    on_card.date_last_read = Some("2024-07-01T09:30:00Z".into());
    write_device(&root.path().join("KOBOeReader"), &[on_card]);
    write_calibre_device_files(&root.path().join("KOBOeReader"), "main", &[]);
    write_calibre_device_files(&root.path().join("SDCARD"), "A", &[]);
    fs::create_dir_all(root.path().join("Other Disk")).unwrap();
    let device = detect(root.path()).remove(0);
    assert_eq!(device.card, Some(root.path().join("SDCARD")));
    let books = device.read_books().unwrap();
    assert_eq!(books.len(), 1);
    assert!(books[0].on_card);
    assert_eq!(books[0].path, "Tamil/aram.epub");
    assert_eq!(books[0].key(), "card:Tamil/aram.epub");
    assert_eq!(books[0].percent_read, Some(30.0));
}

#[test]
fn reads_calibres_device_book_lists() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, &[]);
    let entry = |lpath: &str, uuid: &str, id: i64| CalibreDeviceEntry {
        lpath: lpath.into(),
        uuid: Some(uuid.into()),
        application_id: Some(id),
        title: "T".into(),
        authors: vec!["A".into()],
    };
    write_calibre_device_files(
        &mount,
        "main",
        &[entry("Frank Herbert/Dune - Frank Herbert.epub", "u-1", 1)],
    );
    write_calibre_device_files(
        &root.path().join("CARD"),
        "A",
        &[entry("Tamil/aram.epub", "u-9", 9)],
    );
    let device = detect(root.path()).remove(0);
    let entries = device.calibre_books();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].lpath, "Frank Herbert/Dune - Frank Herbert.epub");
    assert_eq!(entries[0].uuid.as_deref(), Some("u-1"));
    assert_eq!(entries[0].application_id, Some(1));
    assert!(!entries[0].on_card);
    assert!(entries[1].on_card);
    fs::write(mount.join("metadata.calibre"), "not json").unwrap();
    assert!(read_calibre_list(&mount, false).is_empty());
    assert!(read_calibre_list(&root.path().join("nowhere"), false).is_empty());
}

#[test]
fn matches_by_calibre_uuid_before_title() {
    let library = vec![
        LibraryBook {
            id: BookId(1),
            title: "Dune".into(),
            authors: vec!["Frank Herbert".into()],
            device_path: None,
            calibre_uuid: Some("uuid-dune".into()),
            comic: false,
        },
        LibraryBook {
            id: BookId(9),
            title: "அறம்".into(),
            authors: vec!["ஜெயமோகன்".into()],
            device_path: None,
            calibre_uuid: Some("uuid-aram".into()),
            comic: false,
        },
    ];
    let mut renamed = device_book(
        "Frank Herbert/Dune - Frank Herbert.epub",
        "Dune (Deluxe)",
        "Herbert, Frank",
    );
    let mut card = device_book("Tamil/aram.epub", "aram", "x");
    card.on_card = true;
    renamed.on_card = false;
    let device = vec![renamed, card];
    let calibre = vec![
        CalibreEntry {
            lpath: "Frank Herbert/Dune - Frank Herbert.epub".into(),
            on_card: false,
            uuid: Some("uuid-dune".into()),
            application_id: Some(1),
            title: "Dune".into(),
            authors: None,
        },
        CalibreEntry {
            lpath: "Tamil/aram.epub".into(),
            on_card: true,
            uuid: Some("uuid-aram".into()),
            application_id: Some(9),
            title: "அறம்".into(),
            authors: None,
        },
    ];
    let matched: Vec<BookId> = match_books(&device, &library, &calibre)
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(matched, [BookId(1), BookId(9)]);
    assert!(match_books(&device[..1], &library, &[]).is_empty());
}

#[test]
fn lists_database_books_and_files_the_kobo_has_not_imported_yet() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    let mut known = KoboBook::new(
        "Frank Herbert/Dune - Frank Herbert.epub",
        "Dune",
        "Frank Herbert",
    );
    known.read_status = 1;
    known.percent_read = 40;
    write_device(&mount, &[known]);
    fs::create_dir_all(mount.join("Books")).unwrap();
    fs::write(mount.join("Books/ஜெயமோகன் - அறம்.epub"), b"epub").unwrap();
    fs::write(mount.join("Books/Notes.PDF"), b"pdf").unwrap();
    fs::write(mount.join("Books/._ஜெயமோகன் - அறம்.epub"), b"x").unwrap();
    fs::create_dir_all(mount.join(".kobo/kepub")).unwrap();
    fs::write(mount.join(".kobo/kepub/store-book"), b"x").unwrap();
    fs::write(mount.join("Books/cover.jpg"), b"x").unwrap();
    write_calibre_device_files(
        &mount,
        "main",
        &[CalibreDeviceEntry {
            lpath: "Books/ஜெயமோகன் - அறம்.epub".into(),
            uuid: Some("u-9".into()),
            application_id: Some(9),
            title: "அறம்".into(),
            authors: vec!["ஜெயமோகன்".into()],
        }],
    );
    let device = detect(root.path()).remove(0);
    let mut books = device.list_books().unwrap();
    books.sort_by(|a, b| a.path.cmp(&b.path));
    let summary: Vec<(&str, &str, bool)> = books
        .iter()
        .map(|b| (b.path.as_str(), b.title.as_str(), b.in_database))
        .collect();
    assert_eq!(
        summary,
        [
            ("Books/Notes.PDF", "Notes", false),
            ("Books/ஜெயமோகன் - அறம்.epub", "அறம்", false),
            ("Frank Herbert/Dune - Frank Herbert.epub", "Dune", true),
        ]
    );
    assert_eq!(books[1].percent_read, None);
    assert_eq!(books[2].percent_read, Some(40.0));
}

#[test]
fn decomposed_unicode_file_names_match_their_database_rows() {
    let composed = "ஜெயமோகன்/அறம் - ஜெயமோகன்.epub";
    let decomposed: String = composed.nfd().collect();
    assert_ne!(composed, decomposed);
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, &[]);
    let conn = rusqlite::Connection::open(mount.join(".kobo/KoboReader.sqlite")).unwrap();
    conn.execute(
        "INSERT INTO content (ContentID, ContentType, MimeType, BookID, Title, Attribution, ReadStatus, ___PercentRead, ___UserID)
             VALUES (?1, '6', 'application/epub+zip', NULL, 'அறம்', 'ஜெயமோகன்', 1, 30, '')",
        [format!("file:///mnt/onboard/{composed}")],
    )
    .unwrap();
    drop(conn);
    let file = mount.join(&decomposed);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, b"epub").unwrap();
    let device = detect(root.path()).remove(0);
    let books = device.list_books().unwrap();
    assert_eq!(books.len(), 1, "{books:?}");
    assert!(books[0].in_database);
    assert_eq!(books[0].path, composed);

    let library = vec![LibraryBook {
        id: BookId(9),
        title: "அறம்".nfd().collect(),
        authors: vec!["ஜெயமோகன்".nfd().collect()],
        device_path: None,
        calibre_uuid: None,
        comic: false,
    }];
    let matched = match_books(&books, &library, &[]);
    assert_eq!(matched.len(), 1);
}

fn annotated_book() -> KoboBook {
    let mut book = KoboBook::new(
        "Frank Herbert/Dune - Frank Herbert.kepub.epub",
        "Dune",
        "Frank Herbert",
    );
    book.chapters = vec![
        ("OEBPS/cover.xhtml".into(), None),
        ("OEBPS/part1.xhtml".into(), Some("Book One: Dune".into())),
        ("OEBPS/ch1.xhtml".into(), None),
        ("OEBPS/ch2.xhtml".into(), Some("Book Two: Muad'Dib".into())),
    ];
    let mut later = KoboHighlight::new(
        "h2",
        "OEBPS/ch2.xhtml#anchor-3",
        "The spice must flow.",
        None,
    );
    later.chapter_progress = 0.2;
    let mut early = KoboHighlight::new(
        "n1",
        "OEBPS/ch1.xhtml",
        "Fear is the mind-killer.",
        Some("Litany\nagainst fear"),
    );
    early.chapter_progress = 0.7;
    early.modified = "2025-04-01T10:00:00Z".into();
    let mut dogear = KoboHighlight::new("d1", "OEBPS/ch1.xhtml", "", None);
    dogear.kind = Some("dogear".into());
    dogear.text = None;
    let mut markup = KoboHighlight::new("m1", "OEBPS/ch1.xhtml", "", None);
    markup.kind = Some("markup".into());
    markup.text = None;
    let mut hidden = KoboHighlight::new("x1", "OEBPS/ch1.xhtml", "Deleted on the device.", None);
    hidden.hidden = true;
    book.highlights = vec![later, early, dogear, markup, hidden];
    book
}

#[test]
fn reads_highlights_and_notes_with_their_chapters() {
    let root = tempfile::tempdir().unwrap();
    write_device(&root.path().join("KOBOeReader"), &[annotated_book()]);
    let device = detect(root.path()).remove(0);
    let mut found = device.read_annotations().unwrap();
    found.sort_by(|a, b| a.id.cmp(&b.id));
    let ids: Vec<&str> = found.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["h2", "n1"]);
    let (highlight, note) = (&found[0], &found[1]);
    assert_eq!(highlight.kind, ryn_api::AnnotationKind::Highlight);
    assert_eq!(highlight.note, None);
    assert_eq!(highlight.chapter_index, Some(3));
    assert_eq!(
        highlight.chapter_title.as_deref(),
        Some("Book Two: Muad'Dib")
    );
    assert_eq!(
        highlight.book_path,
        "Frank Herbert/Dune - Frank Herbert.kepub.epub"
    );
    assert!(!highlight.on_card);
    assert_eq!(note.kind, ryn_api::AnnotationKind::Note);
    assert_eq!(note.text, "Fear is the mind-killer.");
    assert_eq!(note.note.as_deref(), Some("Litany\nagainst fear"));
    assert_eq!(note.chapter_index, Some(2));
    assert_eq!(note.chapter_title.as_deref(), Some("Book One: Dune"));
    assert!((note.chapter_progress - 0.7).abs() < 1e-6);
    assert_eq!(note.created, Some(ts("2025-03-30T11:15:15.102Z")));
    assert_eq!(note.modified, Some(ts("2025-04-01T10:00:00Z")));
    assert!(note.position.contains("span#kobo"));
}

fn chapter_of_the_highlight(device: &KoboDevice) -> (Option<u32>, Option<String>) {
    let found = device.read_annotations().unwrap();
    assert_eq!(found.len(), 1);
    (found[0].chapter_index, found[0].chapter_title.clone())
}

fn book_with_few_headings() -> KoboBook {
    let mut book = KoboBook::new("Books/A - Nights.kepub.epub", "Nights", "A");
    book.opf_folder = Some("OPS".into());
    book.chapters = vec![
        ("cover.xhtml".into(), Some("Cover".into())),
        ("ch1.xhtml".into(), Some("Nights".into())),
        ("ch2.xhtml".into(), None),
        ("ch3.xhtml".into(), None),
        ("ch4.xhtml".into(), None),
        ("copyright.xhtml".into(), Some("Copyright Page".into())),
    ];
    book.highlights = vec![KoboHighlight::new("h", "ch3.xhtml", "A minute.", None)];
    book
}

fn add_heading(device: &KoboDevice, target: &str, title: &str, place: i64) {
    let volume = book_with_few_headings().content_id();
    let prefix = format!("{}!OPS", volume.trim_start_matches("file://"));
    Connection::open(device.database())
        .unwrap()
        .execute(
            "INSERT INTO content (ContentID, ContentType, MimeType, BookID, Title, VolumeIndex, ___UserID)
             VALUES (?1, '899', 'application/x-kobo-epub+zip', ?2, ?3, ?4, '')",
            rusqlite::params![format!("{prefix}!{target}"), volume, title, place],
        )
        .unwrap();
}

#[test]
fn a_highlight_has_the_heading_of_its_chapter_file_and_not_of_the_place_in_the_contents() {
    let (_root, device) = device_with(&[book_with_few_headings()]);
    assert_eq!(
        chapter_of_the_highlight(&device),
        (Some(3), Some("Nights".to_owned()))
    );
    // The contents can link to a file that is not in the spine.
    add_heading(&device, "gone.xhtml-1", "Gone", 3);
    assert_eq!(
        chapter_of_the_highlight(&device).1.as_deref(),
        Some("Nights")
    );
}

#[test]
fn a_highlight_after_a_file_with_many_headings_has_the_last_of_them() {
    let (_root, device) = device_with(&[book_with_few_headings()]);
    add_heading(&device, "ch2.xhtml#s-10-2", "The tenth part", 10);
    add_heading(&device, "ch2.xhtml#s-9-2", "The ninth part", 9);
    add_heading(&device, "ch2.xhtml-1", "The second night", 8);
    assert_eq!(
        chapter_of_the_highlight(&device).1.as_deref(),
        Some("The tenth part")
    );
}

#[test]
fn a_highlight_in_a_file_with_a_heading_at_an_anchor_has_the_headings_of_its_file() {
    let (_root, device) = device_with(&[book_with_few_headings()]);
    add_heading(&device, "ch3.xhtml-1", "The third night", 8);
    assert_eq!(
        chapter_of_the_highlight(&device).1.as_deref(),
        Some("The third night")
    );
    add_heading(&device, "ch3.xhtml#morning-2", "Morning", 9);
    let found = device.read_annotations().unwrap().remove(0);
    assert_eq!((found.chapter_index, found.chapter_title), (Some(3), None));
    let headings = found.headings.unwrap();
    assert_eq!(headings.before.as_deref(), Some("Nights"));
    let rows = headings.headings.iter();
    let rows: Vec<_> = rows.map(|h| (h.anchor.as_deref(), &*h.title)).collect();
    assert_eq!(
        rows,
        [(None, "The third night"), (Some("morning"), "Morning")]
    );
}

#[test]
fn a_highlight_of_a_book_with_a_number_sign_in_its_name_has_its_chapter() {
    let mut book = KoboBook::new(
        "Books/Jon Skeet - C# in Depth.kepub.epub",
        "C# in Depth",
        "Jon Skeet",
    );
    book.opf_folder = Some("OEBPS".into());
    book.chapters = vec![
        ("ch1.xhtml".into(), Some("Generics".into())),
        ("ch2.xhtml".into(), Some("Delegates".into())),
    ];
    let text = "A delegate is a type.";
    book.highlights = vec![KoboHighlight::new("h", "ch2.xhtml#p3", text, None)];
    let (_root, device) = device_with(&[book]);
    assert_eq!(
        chapter_of_the_highlight(&device),
        (Some(1), Some("Delegates".to_owned()))
    );
}

#[test]
fn a_highlight_of_a_plain_epub_has_its_chapter() {
    let mut book = KoboBook::new("Books/Dune.epub", "Dune", "Frank Herbert");
    book.highlights = vec![KoboHighlight::new("h", "ch2.xhtml", "Fear.", None)];
    let volume = book.content_id();
    let (_root, device) = device_with(&[book]);
    let conn = Connection::open(device.database()).unwrap();
    for (index, file) in ["ch1.xhtml", "ch2.xhtml"].iter().enumerate() {
        conn.execute(
            "INSERT INTO content (ContentID, ContentType, MimeType, BookID, Title, VolumeIndex, ___UserID)
             VALUES (?1, '9', 'application/xhtml+xml', ?2, ?3, ?4, '')",
            rusqlite::params![
                format!("{volume}#({index})OEBPS/{file}"),
                volume,
                file,
                index as i64
            ],
        )
        .unwrap();
    }
    conn.execute(
        "UPDATE Bookmark SET ContentID = ?1",
        [format!("{volume}#(1)OEBPS/ch2.xhtml#p3")],
    )
    .unwrap();
    drop(conn);
    assert_eq!(chapter_of_the_highlight(&device).0, Some(1));
}

#[test]
fn reading_leaves_no_wal_files_on_the_device() {
    let root = tempfile::tempdir().unwrap();
    write_device(&root.path().join("KOBOeReader"), &[annotated_book()]);
    let device = detect(root.path()).remove(0);
    let db = device.database();
    Connection::open(&db)
        .unwrap()
        .query_row("PRAGMA journal_mode = WAL", [], |r| r.get::<_, String>(0))
        .unwrap();
    let before = fs::read(&db).unwrap();
    device.read_books().unwrap();
    device.list_books().unwrap();
    device.read_annotations().unwrap();
    device
        .chapter_content_id("file:///mnt/onboard/x.epub", "a.xhtml")
        .unwrap();
    assert!(!db.with_extension("sqlite-wal").exists());
    assert!(!db.with_extension("sqlite-shm").exists());
    assert_eq!(fs::read(&db).unwrap(), before);
}

#[test]
fn reads_the_colour_of_each_highlight() {
    let root = tempfile::tempdir().unwrap();
    let mut book = annotated_book();
    book.highlights.truncate(2);
    for (i, value) in [1, 2, 3, 7].into_iter().enumerate() {
        let mut h = KoboHighlight::new(&format!("c{value}"), "OEBPS/ch1.xhtml", "Coloured.", None);
        h.color = value;
        h.chapter_progress = 0.1 * i as f64;
        book.highlights.push(h);
    }
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = detect(root.path()).remove(0);
    let found = device.read_annotations().unwrap();
    let color = |id: &str| found.iter().find(|a| a.id == id).unwrap().color;
    assert_eq!(color("h2"), Some(ryn_api::HighlightColor::Yellow));
    assert_eq!(color("c1"), Some(ryn_api::HighlightColor::Pink));
    assert_eq!(color("c2"), Some(ryn_api::HighlightColor::Blue));
    assert_eq!(color("c3"), Some(ryn_api::HighlightColor::Green));
    assert_eq!(color("c7"), Some(ryn_api::HighlightColor::Yellow));
    let db = root.path().join("KOBOeReader/.kobo/KoboReader.sqlite");
    let conn = Connection::open(&db).unwrap();
    conn.execute_batch(
        "CREATE TABLE b2 AS SELECT BookmarkID, VolumeID, ContentID, StartContainerPath, StartContainerChildIndex, StartOffset, EndContainerPath, EndContainerChildIndex, EndOffset, Text, Annotation, DateCreated, ChapterProgress, Hidden, DateModified, Type FROM Bookmark; DROP TABLE Bookmark; ALTER TABLE b2 RENAME TO Bookmark;",
    )
    .unwrap();
    drop(conn);
    let old = device.read_annotations().unwrap();
    assert!(old.iter().all(|a| a.color.is_none()));
    assert_eq!(old.len(), found.len());
}

#[test]
fn annotations_of_a_decomposed_tamil_path_use_the_composed_path() {
    let composed = "ஜெயமோகன்/அறம் - ஜெயமோகன்.kepub.epub";
    let mut book = KoboBook::new(&composed.nfd().collect::<String>(), "அறம்", "ஜெயமோகன்");
    book.chapters = vec![("ch1.xhtml".into(), Some("முதல் பகுதி".into()))];
    book.highlights = vec![KoboHighlight::new("t1", "ch1.xhtml", "அறம் என்பது", None)];
    let root = tempfile::tempdir().unwrap();
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = detect(root.path()).remove(0);
    let found = device.read_annotations().unwrap();
    assert_eq!(found[0].book_path, composed);
    assert_eq!(found[0].chapter_title.as_deref(), Some("முதல் பகுதி"));
}

#[test]
fn the_version_file_gives_the_model_and_the_firmware() {
    let root = tempfile::tempdir().unwrap();
    write_device(&root.path().join("KOBOeReader"), &[]);
    let device = detect(root.path()).remove(0);
    fs::write(
        device.mount.join(".kobo/version"),
        "N1234567890123,4.9.77,4.45.23792,4.9.77,4.9.77,00000000-0000-0000-0000-000000000390\n",
    )
    .unwrap();
    let version = device.version().unwrap();
    assert_eq!(version.product_id, Some(390));
    assert_eq!(version.firmware.as_deref(), Some("4.45.23792"));
    assert_eq!(model_name(390), Some("Kobo Libra Colour"));
    assert_eq!(model_name(380), Some("Kobo Forma"));
    assert_eq!(model_name(377), Some("Kobo Forma"));
    assert_eq!(drawing_product(377), 380);
    assert_eq!(model_name(999), None);
    let id = "00000000-0000-0000-0000-000000000390";
    for (text, product_id) in [
        ("garbage".to_owned(), None),
        ("N1234567890123,4.9.77,4.45.23792\n".to_owned(), None),
        (
            format!("N1234567890123,4.9.77,beta,4.9.77,4.9.77,{id}\n"),
            Some(390),
        ),
    ] {
        fs::write(device.mount.join(".kobo/version"), &text).unwrap();
        assert_eq!(
            device.version(),
            Some(DeviceVersion {
                product_id,
                firmware: None
            }),
            "{text}"
        );
    }
    fs::remove_file(device.mount.join(".kobo/version")).unwrap();
    assert_eq!(device.version(), None);
}

#[test]
fn captures_come_from_the_kepub_on_the_device() {
    let mut spec = ryn_fixtures::books::BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec![
        "The first paragraph. It has two sentences.".into(),
        "I must not fear. Fear is the mind-killer.".into(),
        "The last paragraph.".into(),
    ]];
    let mut book = KoboBook::new("Frank Herbert/Dune.kepub.epub", "Dune", "Frank Herbert");
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(ryn_fixtures::books::kepub(&spec, "OEBPS"));
    book.chapters = vec![("text/chapter1.xhtml".into(), Some("One".into()))];
    let mut exact = KoboHighlight::new(
        "exact",
        "text/chapter1.xhtml#p2",
        "Fear is the mind-killer.",
        None,
    );
    exact.start = Some(("kobo.2.2".into(), 0));
    exact.end = Some(("kobo.2.2".into(), 24));
    let mut differs = KoboHighlight::new(
        "differs",
        "text/chapter1.xhtml",
        "Fear is the mind killer.",
        None,
    );
    differs.start = Some(("kobo.2.2".into(), 0));
    differs.end = Some(("kobo.2.2".into(), 24));
    book.highlights = vec![exact, differs];
    let root = tempfile::tempdir().unwrap();
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = detect(root.path()).remove(0);
    let found = device.read_annotations().unwrap();
    let exact = found.iter().find(|a| a.id == "exact").unwrap();
    assert_eq!(
        exact.chapter_entry.as_deref(),
        Some("OEBPS/text/chapter1.xhtml")
    );
    assert_eq!(exact.start, Some(("kobo.2.2".to_owned(), 0)));
    assert_eq!(exact.end, Some(("kobo.2.2".to_owned(), 24)));
    let refs: Vec<&DeviceAnnotation> = found.iter().collect();
    let captures = device.capture(&refs, None);
    assert_eq!(captures.len(), 1);
    let context = &captures["exact"].context;
    assert_eq!(
        context.before,
        "The first paragraph. It has two sentences.\nI must not fear. "
    );
    assert_eq!(context.after, "\nThe last paragraph.");
    let library = root.path().join("library.epub");
    fs::write(&library, ryn_fixtures::books::epub(&spec)).unwrap();
    let captures = device.capture(&refs, Some((&library, "1111")));
    let anchor = captures["exact"].anchor.clone().unwrap();
    assert_eq!(anchor.chapter, "OEBPS/text/chapter1.xhtml");
    assert_eq!(anchor.end - anchor.start, 24);
}

fn with_the_chapter_renamed(epub: Vec<u8>, name: &str, href: &str) -> Vec<u8> {
    use std::io::{Cursor, Read, Write};
    let mut from = zip::ZipArchive::new(Cursor::new(epub)).unwrap();
    let mut to = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..from.len() {
        let mut entry = from.by_index(index).unwrap();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        let entry_name = entry.name().replace("chapter1.xhtml", name);
        to.start_file(entry_name, ryn_fixtures::zip_options())
            .unwrap();
        let text = String::from_utf8(bytes).unwrap();
        to.write_all(text.replace("chapter1.xhtml", href).as_bytes())
            .unwrap();
    }
    to.finish().unwrap().into_inner()
}

#[test]
fn an_epub_highlight_anchors_with_each_form_of_the_chapter_name() {
    let mut spec = ryn_fixtures::books::BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec!["I must not fear. Fear is the mind-killer.".into()]];
    let epub = with_the_chapter_renamed(
        ryn_fixtures::books::epub(&spec),
        "p\u{e8}re chapter.xhtml",
        "p%C3%A8re%20chapter.xhtml",
    );
    let quote = "Fear is the mind-killer.";
    let mut book = KoboBook::new("Books/Dune.epub", "Dune", "Frank Herbert");
    book.file = Some(epub.clone());
    book.highlights = vec![KoboHighlight::new("h", "ch1.xhtml", quote, None)];
    let (root, device) = device_with(&[book]);
    let library = root.path().join("library.epub");
    fs::write(&library, epub).unwrap();
    for name in [
        "p\u{e8}re chapter.xhtml",
        "p%C3%A8re%20chapter.xhtml",
        "pe\u{300}re chapter.xhtml",
    ] {
        let path = |offset: usize| format!("OEBPS/text/{name}#point(/1/4/2/1:{offset})");
        Connection::open(device.database())
            .unwrap()
            .execute(
                "UPDATE Bookmark SET StartContainerPath = ?1, EndContainerPath = ?2",
                [path(17), path(41)],
            )
            .unwrap();
        let found = device.read_annotations().unwrap();
        let captures = device.capture(&[&found[0]], Some((&library, "hash")));
        let anchor = captures.get("h").and_then(|c| c.anchor.as_ref());
        assert_eq!(anchor.map(|a| (a.start, a.end)), Some((17, 41)), "{name}");
    }
}

#[test]
fn a_missing_or_broken_book_file_gives_no_context() {
    let mut book = annotated_book();
    for highlight in &mut book.highlights {
        highlight.start = Some(("kobo.1.1".into(), 0));
        highlight.end = Some(("kobo.1.1".into(), 4));
    }
    let root = tempfile::tempdir().unwrap();
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = detect(root.path()).remove(0);
    let found = device.read_annotations().unwrap();
    let refs: Vec<&DeviceAnnotation> = found.iter().collect();
    assert!(device.capture(&refs, None).is_empty());
}
