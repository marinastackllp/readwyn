use tempfile::TempDir;

use super::*;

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
fn the_other_records_with_a_name_lose_their_controls_of_the_direction_too() {
    let (_dir, mut cache) = open();
    let records = [
        r#"{"type":"title_set","book":1,"title":"Emma\u202e"}"#,
        r#"{"type":"authors_set","book":1,"authors":["Jane\u202e Austen"]}"#,
        r#"{"type":"languages_set","book":1,"languages":["eng\u202e"]}"#,
        r#"{"type":"identifier_set","book":1,"scheme":"isbn\u202e","value":"978\u202e"}"#,
        r#"{"type":"pubdate_set","book":1,"pubdate":"1815\u202e"}"#,
        r#"{"type":"genres_set","book":1,"genres":["Novel\u202e"]}"#,
        r#"{"type":"service_review_updated","book":1,"service":"zoo\u202e","updated":5}"#,
        r#"{"type":"service_synced","book":1,"service":"zoo\u202e","at":5}"#,
        r#"{"type":"service_base_set","book":1,"service":"zoo\u202e","account":"me\u202e","remote_id":"7\u202e","shelves":["owned\u202e"]}"#,
        r#"{"type":"service_progress_sent","book":1,"service":"zoo\u202e","account":"me\u202e","remote_id":"7\u202e","percent":5,"at":5}"#,
        r#"{"type":"bookmark_set","book":1,"id":"b","chapter":"c","offset":1,"title":"One\u202e","text":"t","created":5}"#,
        r#"{"type":"word_saved","term":"whale\u202e","library":"l","book":1,"saved_at":5}"#,
        r#"{"type":"word_saved","term":"ship","library":"l","book":1,"saved_at":5}"#,
        r#"{"type":"word_removed","term":"ship\u202e"}"#,
    ];
    let read = |raw: &&str| crate::event::decode(crate::event::CURRENT_VERSION, raw).unwrap();
    let mut events = vec![added("Old", &["Old"])];
    events.extend(records.iter().map(read));
    apply(&mut cache, events);
    for (sql, shown) in [
        ("SELECT title FROM books", "Emma"),
        ("SELECT name FROM authors", "Jane Austen"),
        ("SELECT lang FROM languages", "eng"),
        ("SELECT scheme || ' ' || value FROM identifiers", "isbn 978"),
        ("SELECT pubdate FROM books", "1815"),
        ("SELECT genre FROM genres", "Novel"),
        ("SELECT service FROM service_reviews", "zoo"),
        ("SELECT service FROM service_synced", "zoo"),
        (
            "SELECT service || ' ' || account || ' ' || remote_id || ' ' || shelves FROM service_base",
            r#"zoo me 7 ["owned"]"#,
        ),
        (
            "SELECT service || ' ' || account || ' ' || remote_id FROM service_progress",
            "zoo me 7",
        ),
        ("SELECT title FROM bookmarks", "One"),
        ("SELECT term FROM words", "whale"),
    ] {
        assert_eq!(texts(&cache, sql), [shown], "{sql}");
    }
}

#[test]
fn the_document_of_a_conversion_note_of_a_synced_record_loses_its_hidden_characters() {
    use ryn_api::conversion::ConversionNote;
    let notes = |document: &str| {
        let document = document.to_owned();
        vec![
            ConversionNote::DocumentTooLarge {
                document: document.clone(),
            },
            ConversionNote::DocumentTooComplex {
                document: document.clone(),
            },
            ConversionNote::BookTooComplex {
                document: document.clone(),
            },
            ConversionNote::DocumentLeftOut { document },
            ConversionNote::LinksLeftOut { page: 3 },
        ]
    };
    let blob = BlobRef {
        hash: HASH.into(),
        extension: "epub".into(),
    };
    let (_dir, mut cache) = open();
    let converted = Event::ConversionAdded {
        book: BookId(1),
        source: blob.clone(),
        blob,
        size: 5,
        converter: 1,
        notes: notes("OEBPS/ch\u{202e}1\n\u{200b}.xhtml"),
    };
    apply(&mut cache, vec![added("Emma", &["Jane Austen"]), converted]);
    assert_eq!(
        cache.partial_conversions().unwrap(),
        [(BookId(1), notes("OEBPS/ch1 .xhtml"))]
    );
}

#[test]
fn the_sources_and_the_voice_on_the_page_of_a_book_lose_their_hidden_characters() {
    let (dir, mut cache) = open();
    let mut noted = highlight("One", "A note");
    if let Event::AnnotationSet { source, .. } = &mut noted {
        *source = "zoo\u{202e}".into();
    }
    apply(
        &mut cache,
        vec![
            added("Emma", &["Jane Austen"]),
            noted,
            Event::MetadataFetched {
                book: BookId(1),
                sources: vec!["zoo\u{202e}".into(), "\u{200b}".into()],
                at: Timestamp(1),
            },
            Event::VoiceDetected {
                book: BookId(1),
                voice: Some("en-\u{202e}zoo".into()),
                source: None,
                rules: 1,
            },
            Event::VoiceChosen {
                book: BookId(1),
                voice: Some("fr-\u{202e}zoo".into()),
            },
        ],
    );
    let book = detail(&dir, &cache);
    assert_eq!(book.annotations[0].source, "zoo");
    assert_eq!(book.metadata_fetched.unwrap().sources, ["zoo"]);
    assert_eq!(book.voice.automatic.as_deref(), Some("en-zoo"));
    assert_eq!(book.voice.chosen.as_deref(), Some("fr-zoo"));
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
    let title = "می\u{200c}خواهم";
    apply(&mut cache, vec![added(title, &["Zoë Café"])]);
    let book = detail(&dir, &cache);
    assert_eq!(book.row.title, title);
    assert_eq!(book.row.authors, vec!["Zoë Café".to_owned()]);
}

#[test]
fn a_name_keeps_the_joiner_after_a_virama() {
    let (dir, mut cache) = open();
    let (title, author) = ("ශ්\u{200D}රී ලංකා", "ന്\u{200D}");
    apply(&mut cache, vec![added(title, &[author])]);
    let book = detail(&dir, &cache);
    assert_eq!(book.row.title, title);
    assert_eq!(book.row.authors, vec![author.to_owned()]);
}

#[test]
fn a_mark_of_many_books_keeps_a_row_for_each_book_not_for_each_pair() {
    let (_dir, mut cache) = open();
    let books: Vec<BookId> = (1..=200).map(BookId).collect();
    apply(&mut cache, vec![Event::NotDuplicates { books }]);
    let rows = texts(&cache, "SELECT COUNT(*) || '' FROM not_duplicates");
    assert_eq!(rows, vec!["200".to_owned()]);
    let marks = cache.not_duplicates().unwrap();
    assert!(marks.contains(1, 200));
    assert!(marks.contains(199, 2));
    assert!(!marks.contains(1, 201));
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
        Event::NotDuplicatesUndone {
            books: ids(&[2, 1, 2]),
        },
        Event::NotDuplicatesUndone {
            books: ids(&[4, 6]),
        },
    ];
    apply(&mut cache, events);
    let marks = cache.not_duplicates().unwrap();
    assert!(marks.contains(1, 2), "the mark of 1, 2, and 3 stays");
    assert!(marks.contains(4, 5));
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
