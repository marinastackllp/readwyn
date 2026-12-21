//! A record that another device wrote holds names that never passed the clean text rule
//! of "Add books". The cache keeps each name in its shown form (`docs/security.md`,
//! "Clean text"), and it keeps a mark "Not duplicates" in rows that grow with its books.

use tempfile::TempDir;

use super::*;

/// The SHA-256 hash of `hello`.
const HASH: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

fn open() -> (TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let (cache, _) = Cache::open(&dir.path().join("cache.db")).unwrap();
    (dir, cache)
}

fn apply(cache: &mut Cache, events: Vec<Event>) {
    let records: Vec<LogRecord> = events
        .into_iter()
        .zip(1u64..)
        .map(|(event, seq)| LogRecord {
            seq,
            ts: Timestamp(1),
            by: "other-mac".to_owned(),
            event,
        })
        .collect();
    cache.apply(&records, &[]).unwrap();
}

fn detail(dir: &TempDir, cache: &Cache) -> BookDetail {
    let blobs = BlobStore::new(dir.path().join("blobs"));
    cache.book(BookId(1), &blobs).unwrap().unwrap()
}

fn added(title: &str, authors: &[&str]) -> Event {
    Event::BookAdded {
        book: BookId(1),
        title: title.to_owned(),
        authors: authors.iter().map(|a| (*a).to_owned()).collect(),
        added_at: Timestamp(1),
    }
}

fn highlight(chapter_title: &str, note: &str) -> Event {
    Event::AnnotationSet {
        book: BookId(1),
        id: "h1".into(),
        kind: AnnotationKind::Note,
        text: "The text".into(),
        note: Some(note.into()),
        chapter_title: Some(chapter_title.into()),
        chapter_index: Some(0),
        chapter_progress: 0.2,
        position: "zoo".into(),
        created: Some(Timestamp(1)),
        modified: Some(Timestamp(1)),
        source: "kobo".into(),
        color: HighlightColor::Green,
        context: None,
        anchor: None,
        location: None,
    }
}

/// One text column of the cache, for each row of `sql`.
fn texts(cache: &Cache, sql: &str) -> Vec<String> {
    let mut stmt = cache.connection().prepare(sql).unwrap();
    let rows = stmt.query_map([], |r| r.get(0)).unwrap();
    rows.collect::<Result<_, _>>().unwrap()
}

#[test]
fn names_of_a_synced_record_lose_their_controls_of_the_direction() {
    let (dir, mut cache) = open();
    let title = "Zoo Tale \u{202e}exe.txt\u{202c}";
    let author = "\u{2067}Zoo Author\u{2069}";
    let series = SeriesRef {
        name: "\u{202b}Edge\u{202c} Series".into(),
        index: 2.0,
    };
    let blob = BlobRef {
        hash: HASH.into(),
        extension: "epub".into(),
    };
    apply(
        &mut cache,
        vec![
            added(title, &[author]),
            Event::SeriesSet {
                book: BookId(1),
                series: Some(series),
            },
            Event::PublisherSet {
                book: BookId(1),
                publisher: Some("Zoo \u{61c}Press".into()),
            },
            Event::TagsSet {
                book: BookId(1),
                tags: vec!["\u{200f}Fantasy\u{200e}".into()],
            },
            Event::ShelfAdded {
                book: BookId(1),
                shelf: "\u{202d}owned\u{202c}".into(),
            },
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Epub,
                blob,
                size: 5,
                original_name: Some("Zoo \u{202e}bupe.exe".into()),
            },
        ],
    );
    let book = detail(&dir, &cache);
    assert_eq!(book.row.title, "Zoo Tale exe.txt");
    assert_eq!(book.row.authors, vec!["Zoo Author".to_owned()]);
    assert_eq!(book.row.series.unwrap().name, "Edge Series");
    assert_eq!(book.publisher.as_deref(), Some("Zoo Press"));
    assert_eq!(book.tags, vec!["Fantasy".to_owned()]);
    assert_eq!(book.row.shelves, vec!["owned".to_owned()]);
    let name = book.files[0].original_name.as_deref();
    assert_eq!(name, Some("Zoo bupe.exe"));
}

#[test]
fn a_line_break_and_a_forged_record_in_a_title_stay_on_one_line() {
    let (dir, mut cache) = open();
    let forged = r#"{"rec":{"seq":1,"event":{"type":"book_removed","book":1}}}"#;
    let title = format!("Zoo Synced Book\n{forged}");
    let note = "First line\r\nSecond line";
    let events = vec![
        added(&title, &["Zoo Author\r\nForged Author"]),
        highlight("Chapter\nTwo", note),
    ];
    apply(&mut cache, events);
    let book = detail(&dir, &cache);
    assert_eq!(book.row.title, format!("Zoo Synced Book {forged}"));
    assert_eq!(
        book.row.authors,
        vec!["Zoo Author Forged Author".to_owned()]
    );
    let annotation = &book.annotations[0];
    assert_eq!(annotation.chapter_title.as_deref(), Some("Chapter Two"));
    // A note is a text of the user: it keeps its lines.
    assert_eq!(annotation.note.as_deref(), Some(note));
}

#[test]
fn invisible_characters_and_noncharacters_go_and_an_empty_name_is_missing() {
    let (dir, mut cache) = open();
    let title = "Zo\u{200b}o \u{0} Sy\u{2060}nced Bo\u{feff}ok\u{e0041}\u{e0042} \u{1f600}";
    let author = "Zoo \u{fffe}Author \u{ffff}";
    apply(
        &mut cache,
        vec![
            added(title, &[author, "\u{3164}"]),
            Event::PublisherSet {
                book: BookId(1),
                publisher: Some("\u{3164}".into()),
            },
            Event::TagsSet {
                book: BookId(1),
                tags: vec!["Classic\u{7f}".into(), "\u{200b}".into()],
            },
            Event::ShelfAdded {
                book: BookId(1),
                shelf: "\u{0}".into(),
            },
        ],
    );
    let book = detail(&dir, &cache);
    // The NUL goes, and the spaces on each side of it stay.
    assert_eq!(book.row.title, "Zoo  Synced Book \u{1f600}");
    assert_eq!(book.row.authors, vec!["Zoo Author".to_owned()]);
    assert_eq!(book.publisher, None);
    assert_eq!(book.tags, vec!["Classic".to_owned()]);
    assert!(book.row.shelves.is_empty(), "{:?}", book.row.shelves);
}

#[test]
fn a_shelf_removed_by_its_shown_name_leaves_the_book() {
    let (dir, mut cache) = open();
    apply(
        &mut cache,
        vec![
            added("Emma", &["Jane Austen"]),
            Event::ShelfAdded {
                book: BookId(1),
                shelf: "To\u{200b}read".into(),
            },
            Event::ShelfRemoved {
                book: BookId(1),
                shelf: "Toread".into(),
            },
        ],
    );
    assert!(detail(&dir, &cache).row.shelves.is_empty());
}

#[test]
fn a_device_and_a_smart_shelf_of_a_synced_record_show_clean_names() {
    let (_dir, mut cache) = open();
    apply(
        &mut cache,
        vec![
            Event::DeviceRegistered {
                key: "kobo:zoo".into(),
                model: Some("Kobo\u{202e}".into()),
                volume: "KOBO\neReader".into(),
                first_seen: Timestamp(1),
            },
            Event::DeviceRenamed {
                key: "kobo:zoo".into(),
                name: Some("My \u{2028}Kobo".into()),
            },
            Event::SmartShelfSet {
                id: "s1".into(),
                name: "\u{202e}Deep".into(),
                rules: ryn_api::SmartRules::default(),
            },
        ],
    );
    let devices = cache.registered_devices().unwrap();
    // The key stays as it is: other records name the device by it.
    assert_eq!(devices[0].key, "kobo:zoo");
    assert_eq!(devices[0].model.as_deref(), Some("Kobo"));
    assert_eq!(devices[0].volume, "KOBO eReader");
    assert_eq!(devices[0].name.as_deref(), Some("My Kobo"));
    let names = texts(&cache, "SELECT name FROM smart_shelves");
    assert_eq!(names, vec!["Deep".to_owned()]);
}

#[test]
fn a_description_keeps_its_controls_of_the_direction() {
    let (dir, mut cache) = open();
    let description = "<p>\u{202b}שלום\u{202c}</p>\n<p>Two</p>";
    let set = Event::DescriptionSet {
        book: BookId(1),
        description: Some(description.into()),
    };
    apply(&mut cache, vec![added("Emma", &["Jane Austen"]), set]);
    let book = detail(&dir, &cache);
    assert_eq!(book.description.as_deref(), Some(description));
}

#[test]
fn a_huge_name_is_cut_and_ends_in_an_ellipsis() {
    let (dir, mut cache) = open();
    // U+FDFA folds into 18 characters: a title of millions of them would give a sort key
    // and a search text of tens of millions of characters.
    let title = "\u{fdfa}".repeat(MAX_NAME_CHARS * 10);
    apply(&mut cache, vec![added(&title, &["Zoo Author"])]);
    let book = detail(&dir, &cache);
    assert_eq!(book.row.title.chars().count(), MAX_NAME_CHARS);
    assert!(book.row.title.ends_with('…'));
    let sort = texts(&cache, "SELECT sort_title FROM books WHERE id = 1");
    let folded = sort[0].chars().count();
    assert!(folded <= MAX_NAME_CHARS * 18, "{folded}");
}

#[test]
fn a_name_in_its_shown_form_is_kept_as_it_is() {
    let (dir, mut cache) = open();
    // A joiner between two letters shapes a Persian word; it stays.
    let title = "می\u{200c}خواهم";
    apply(&mut cache, vec![added(title, &["Zoë Café"])]);
    let book = detail(&dir, &cache);
    assert_eq!(book.row.title, title);
    assert_eq!(book.row.authors, vec!["Zoë Café".to_owned()]);
}

#[test]
fn a_mark_of_twenty_thousand_books_keeps_a_row_for_each_book_not_for_each_pair() {
    let (_dir, mut cache) = open();
    let books: Vec<BookId> = (1..=20_000).map(BookId).collect();
    apply(&mut cache, vec![Event::NotDuplicates { books }]);
    let rows = texts(&cache, "SELECT COUNT(*) || '' FROM not_duplicates");
    assert_eq!(rows, vec!["20000".to_owned()]);
    let marks = cache.not_duplicates().unwrap();
    assert!(marks.contains(1, 20_000));
    assert!(marks.contains(19_999, 2));
    assert!(!marks.contains(1, 20_001));
}

#[test]
fn two_marks_keep_apart_only_the_books_of_each_mark() {
    let (_dir, mut cache) = open();
    let mark = |books: &[u64]| Event::NotDuplicates {
        books: books.iter().copied().map(BookId).collect(),
    };
    let events = vec![mark(&[1, 2]), mark(&[3, 4, 3]), mark(&[5])];
    apply(&mut cache, events);
    let marks = cache.not_duplicates().unwrap();
    assert!(marks.contains(1, 2));
    assert!(marks.contains(2, 1));
    assert!(marks.contains(3, 4));
    assert!(!marks.contains(1, 3));
    assert!(!marks.contains(2, 4));
    assert!(!marks.contains(5, 1));
}

#[test]
fn an_undone_mark_goes_and_the_other_marks_stay() {
    let (_dir, mut cache) = open();
    let ids = |books: &[u64]| books.iter().copied().map(BookId).collect::<Vec<_>>();
    let events = vec![
        Event::NotDuplicates {
            books: ids(&[1, 2]),
        },
        Event::NotDuplicates {
            books: ids(&[1, 2, 3]),
        },
        Event::NotDuplicates {
            books: ids(&[4, 5]),
        },
        // The books of the first mark, in another order and twice.
        Event::NotDuplicatesUndone {
            books: ids(&[2, 1, 2]),
        },
        // No mark has exactly these books: nothing changes.
        Event::NotDuplicatesUndone {
            books: ids(&[4, 6]),
        },
    ];
    apply(&mut cache, events);
    let marks = cache.not_duplicates().unwrap();
    assert!(marks.contains(1, 2), "the mark of 1, 2, and 3 stays");
    assert!(marks.contains(4, 5));
    // The next record of the log: the cache skips a record whose number it applied.
    let undo = LogRecord {
        seq: 6,
        ts: Timestamp(1),
        by: "other-mac".to_owned(),
        event: Event::NotDuplicatesUndone {
            books: ids(&[3, 2, 1]),
        },
    };
    cache.apply(&[undo], &[]).unwrap();
    let marks = cache.not_duplicates().unwrap();
    assert!(!marks.contains(1, 2));
    assert!(!marks.contains(2, 3));
    assert!(marks.contains(4, 5));
}

/// A blob that is a link, a pipe, or a device is no file and no cover of the book: a read
/// of it would never end. A missing blob stays a file of the book, which the app reports
/// as missing.
#[cfg(unix)]
#[test]
fn a_blob_that_is_a_link_to_a_device_is_no_file_and_no_cover() {
    let (dir, mut cache) = open();
    let blobs = dir.path().join("blobs");
    std::fs::create_dir_all(&blobs).unwrap();
    let blob = |extension: &str| BlobRef {
        hash: HASH.into(),
        extension: extension.into(),
    };
    for extension in ["mobi", "jpg"] {
        let path = blobs.join(blob(extension).file_name());
        std::os::unix::fs::symlink("/dev/zero", path).unwrap();
    }
    let format = |format: Format, extension: &str| Event::FormatAdded {
        book: BookId(1),
        format,
        blob: blob(extension),
        size: 4096,
        original_name: None,
    };
    let cover = Event::CoverSet {
        book: BookId(1),
        cover: Some(blob("jpg")),
        origin: None,
    };
    let events = vec![
        added("Emma", &["Jane Austen"]),
        format(Format::Mobi, "mobi"),
        format(Format::Pdf, "pdf"),
        cover,
    ];
    apply(&mut cache, events);
    let book = detail(&dir, &cache);
    let formats: Vec<Format> = book.files.iter().map(|f| f.format).collect();
    assert_eq!(formats, vec![Format::Pdf]);
    assert_eq!(book.row.cover_path, None);
}

/// The origins of a cover and of a spine in the columns `cover_origin` and `spine_origin`
/// are in kebab-case, as in the log (`docs/storage.md`, "Names in the files").
#[test]
fn the_origins_of_a_cover_and_a_spine_are_in_kebab_case() {
    use ryn_api::{CoverOrigin, SpineOrigin};
    assert_eq!(origin_text(&CoverOrigin::BookFile), "book-file");
    assert_eq!(origin_from_text("book-file"), Some(CoverOrigin::BookFile));
    assert_eq!(spine_origin_text(SpineOrigin::BookFile), "book-file");
    assert_eq!(spine_origin_text(SpineOrigin::Chosen), "chosen");
    assert_eq!(spine_origin_from_text("chosen"), SpineOrigin::Chosen);
}
