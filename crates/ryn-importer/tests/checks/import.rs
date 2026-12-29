use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::{BookId, BookQuery, ReadOutcome, ReadingStatus, SortKey, Timestamp};
use ryn_fixtures::calibre::{self, CustomValue, FileFormat};

use crate::support::{import, import_with, import_written, open_store};

fn ts(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

#[test]
fn keeps_every_book_with_its_calibre_id() {
    let imported = import();
    let mut ids: Vec<u64> = imported
        .store
        .cache()
        .list_books(&BookQuery::default(), imported.store.blobs())
        .unwrap()
        .iter()
        .map(|b| b.id.0)
        .collect();
    ids.sort();
    let mut expected: Vec<u64> = calibre::standard_books()
        .iter()
        .map(|b| b.id as u64)
        .collect();
    expected.sort();
    assert_eq!(ids, expected);
    assert_eq!(imported.summary.books, expected.len() as u32);
    assert!(
        imported.summary.warnings.is_empty(),
        "{:?}",
        imported.summary.warnings
    );
}

#[test]
fn keeps_core_metadata_identifiers_and_unicode() {
    let imported = import();
    let dune = imported.book(1);
    assert_eq!(dune.row.title, "Dune");
    assert_eq!(dune.row.authors, ["Frank Herbert"]);
    assert_eq!(
        dune.identifiers.get("goodreads").map(String::as_str),
        Some("234225")
    );
    assert_eq!(
        dune.identifiers.get("isbn").map(String::as_str),
        Some("9780441013593")
    );
    assert_eq!(dune.row.series.as_ref().unwrap().name, "Dune");
    assert_eq!(dune.row.series.as_ref().unwrap().index, 1.0);
    assert_eq!(dune.publisher.as_deref(), Some("Chilton Books"));
    assert_eq!(dune.pubdate.as_deref(), Some("1965-08-01"));
    assert_eq!(dune.description.as_deref(), Some("<p>A desert planet.</p>"));
    assert_eq!(dune.tags, ["Science Fiction", "Novela"]);
    assert_eq!(dune.row.languages, ["eng"]);
    assert_eq!(dune.row.date_added, ts("2023-01-01T10:00:00Z"));

    let aram = imported.book(9);
    assert_eq!(aram.row.title, "அறம்");
    assert_eq!(aram.row.authors, ["ஜெயமோகன்"]);
    assert_eq!(aram.row.languages, ["tam"]);
    assert!(!format!("{aram:?}").contains("jeymooknnn/"));

    let ponniyin = imported.book(10);
    assert_eq!(ponniyin.row.series.as_ref().unwrap().name, "பொன்னியின் செல்வன்");
}

#[test]
fn an_author_name_last_first_comes_in_first_name_first() {
    let imported = import_with(Vec::new(), |books| {
        books[0].spec.authors = [
            "Miller, Madeline",
            "Martin Luther King, Jr.",
            "Frank Herbert",
        ]
        .map(String::from)
        .to_vec();
    });
    let names = [
        "Madeline Miller",
        "Martin Luther King, Jr.",
        "Frank Herbert",
    ];
    assert_eq!(imported.book(1).row.authors, names);

    let listed = ryn_importer::CalibreLibrary::open(&imported.source)
        .unwrap()
        .list();
    let dune = listed.iter().find(|book| book.id == BookId(1)).unwrap();
    assert_eq!(dune.authors, names);
}

#[test]
fn a_language_that_calibre_does_not_know_is_no_language() {
    let imported = import_with(Vec::new(), |books| {
        books[0].languages = vec!["und".to_owned()];
    });
    assert_eq!(imported.book(1).row.languages, Vec::<String>::new());
}

#[test]
fn unknown_publication_date_is_not_year_0101() {
    let imported = import();
    let emma = imported.book(3);
    assert_eq!(emma.pubdate, None);
}

#[test]
fn keeps_files_and_covers_as_unchanged_blobs() {
    let imported = import();
    for book in calibre::standard_books() {
        let detail = imported.book(book.id as u64);
        assert_eq!(
            detail.files.len(),
            book.formats.len(),
            "{}",
            book.spec.title
        );
        for format in &book.formats {
            let original = imported.source.join(&book.path).join(format!(
                "{}.{}",
                book.file_stem,
                format.calibre_name().to_lowercase()
            ));
            let stored = detail
                .files
                .iter()
                .find(|f| f.format.extension() == format.calibre_name().to_lowercase())
                .unwrap();
            assert_eq!(
                fs::read(&stored.path).unwrap(),
                fs::read(&original).unwrap()
            );
            assert!(stored.path.starts_with(imported.store.blobs().root()));
            assert_eq!(
                stored.original_name.as_deref(),
                Some(original.file_name().unwrap().to_str().unwrap())
            );
        }
        match &book.spec.cover {
            Some(cover) => {
                let path = detail.row.cover_path.expect("the cover was imported");
                assert_eq!(&fs::read(&path).unwrap(), cover);
                assert_eq!(path.extension().unwrap(), "jpg");
            }
            None => assert_eq!(detail.row.cover_path, None),
        }
    }
}

#[test]
fn keeps_ratings_and_reviews() {
    let imported = import();
    assert_eq!(imported.book(1).row.rating, Some(20));
    assert_eq!(imported.book(4).row.rating, Some(12));
    assert_eq!(imported.book(3).row.rating, None);
    let dune = imported.book(1);
    assert_eq!(dune.review.as_deref(), Some("A classic."));
    assert_eq!(
        dune.extra.get("#goodreads_review").map(String::as_str),
        Some("<p>A classic.</p>")
    );
}

#[test]
fn maps_goodreads_shelves_to_status_and_shelves() {
    let imported = import();
    let expected = [
        (1, Some(ReadingStatus::Read), vec!["favorites", "owned"]),
        (2, Some(ReadingStatus::CurrentlyReading), vec!["owned"]),
        (3, Some(ReadingStatus::ToRead), vec![]),
        (4, Some(ReadingStatus::DidNotFinish), vec![]),
        (7, Some(ReadingStatus::NextUp), vec!["favorites"]),
        (9, None, vec!["owned"]),
        (10, Some(ReadingStatus::Read), vec![]),
        (12, None, vec![]),
    ];
    for (id, status, shelves) in expected {
        let book = imported.book(id);
        assert_eq!(book.row.status, status, "book {id}");
        assert_eq!(book.row.shelves, shelves, "book {id}");
    }
}

#[test]
fn keeps_kobo_reading_data() {
    let imported = import();
    let dune = imported.book(1);
    assert_eq!(dune.row.percent_read, Some(100.0));
    assert_eq!(dune.row.last_read, Some(ts("2024-03-01T20:15:00Z")));
    assert_eq!(dune.time_spent_seconds, Some(36000));
    let children = imported.book(2);
    assert_eq!(children.row.percent_read, Some(45.0));
    assert_eq!(children.row.last_read, Some(ts("2024-06-10T08:00:00Z")));
    assert_eq!(children.time_spent_seconds, Some(7200));
    assert_eq!(children.rest_of_book_estimate_seconds, Some(9000));
    assert_eq!(imported.book(3).row.percent_read, None);
    let latest_first = BookQuery {
        sort: SortKey::LastRead,
        descending: true,
        ..BookQuery::default()
    };
    let rows = imported
        .store
        .cache()
        .list_books(&latest_first, imported.store.blobs())
        .unwrap();
    assert_eq!(rows[0].title, "Children of Dune");
}

#[test]
fn derives_the_read_history_from_status_and_last_read() {
    let imported = import();
    let dune = imported.book(1);
    assert_eq!(dune.reads.len(), 1);
    assert_eq!(dune.reads[0].outcome, ReadOutcome::Finished);
    assert_eq!(dune.reads[0].finished, Some(ts("2024-03-01T20:15:00Z")));
    assert_eq!(dune.reads[0].rating, Some(20));
    let children = imported.book(2);
    assert_eq!(children.reads[0].outcome, ReadOutcome::InProgress);
    let left = imported.book(4);
    assert_eq!(left.reads[0].outcome, ReadOutcome::Abandoned);
    assert_eq!(left.row.rating, Some(12));
    assert_eq!(left.reads[0].rating, None);
    assert!(imported.book(3).reads.is_empty());
}

#[test]
fn keeps_page_and_word_counts_and_other_custom_columns() {
    let imported = import();
    let dune = imported.book(1);
    assert_eq!(dune.page_count, Some(412));
    assert_eq!(dune.word_count, Some(186000));
    assert_eq!(dune.extra.get("#source").map(String::as_str), Some("Gift"));
    for book in calibre::standard_books() {
        let detail = imported.book(book.id as u64);
        for (label, value) in &book.custom {
            let kept = match (label.as_str(), value) {
                ("goodreads_shelves", _) => true,
                ("kobo_percent_read", CustomValue::Int(n)) => {
                    detail.row.percent_read == Some(*n as f32)
                }
                ("kobo_last_read", CustomValue::Datetime(t)) => {
                    detail.row.last_read == Some(ts(&t.replace(' ', "T")))
                }
                ("kobo_time_spent_reading", CustomValue::Int(n)) => {
                    detail.time_spent_seconds == Some(*n as u64)
                }
                ("kobo_rest_of_book_estimate", CustomValue::Int(n)) => {
                    detail.rest_of_book_estimate_seconds == Some(*n as u64)
                }
                ("goodreads_review", _) => detail.review.is_some(),
                ("page_count", CustomValue::Int(n)) => detail.page_count == Some(*n as u32),
                ("word_count", CustomValue::Int(n)) => detail.word_count == Some(*n as u64),
                (other, _) => detail.extra.contains_key(&format!("#{other}")),
            };
            assert!(kept, "book {}: {label} was not kept", book.id);
        }
    }
}

#[test]
fn never_writes_to_the_calibre_library() {
    let mut before = Vec::new();
    let imported = import_written(|source| {
        calibre::write_standard_library(source);
        before = snapshot(source);
    });
    assert_eq!(snapshot(&imported.source), before);
}

#[test]
fn a_book_that_the_import_splits_takes_the_id_of_no_other_book() {
    let mut imported = import_with(Vec::new(), |books| {
        books.truncate(2);
        books[0].formats = vec![FileFormat::Epub, FileFormat::Cbz];
    });
    let rows = imported
        .store
        .cache()
        .list_books(&BookQuery::default(), imported.store.blobs())
        .unwrap();
    let mut books: Vec<(u64, &str)> = rows.iter().map(|b| (b.id.0, b.title.as_str())).collect();
    books.sort_unstable();
    assert_eq!(books, [(1, "Dune"), (2, "Children of Dune"), (3, "Dune")]);
    assert_eq!(imported.store.next_book_id().unwrap(), BookId(4));
}

#[test]
fn a_scan_counts_the_books_and_bytes_and_the_import_goes_book_by_book() {
    let whole = import();
    let library = ryn_importer::CalibreLibrary::open(&whole.source).unwrap();
    let books = library.books();
    assert_eq!(books.len() as u32, whole.summary.books);
    let rows = whole
        .store
        .cache()
        .list_books(&BookQuery::default(), whole.store.blobs())
        .unwrap();
    let copied: u64 = rows
        .iter()
        .map(|row| {
            let detail = whole.book(row.id.0);
            detail.files.iter().map(|f| f.size).sum::<u64>()
                + row
                    .cover_path
                    .as_ref()
                    .map_or(0, |c| fs::metadata(c).unwrap().len())
        })
        .sum();
    assert_eq!(library.bytes(), copied);
    assert_eq!(books.iter().map(|b| b.bytes).sum::<u64>(), copied);
    let emma = books.iter().find(|b| b.id == BookId(3)).unwrap();
    assert_eq!(emma.title, "Emma");
    assert!(!emma.formats.is_empty());
    let dir = tempfile::tempdir().unwrap();
    let mut store = open_store(dir.path());
    let mut warnings = Vec::new();
    let now = store.now();
    for index in 0..books.len() {
        let events = library
            .book_events(index, store.blobs(), now, &mut warnings)
            .unwrap();
        store.append(events).unwrap();
    }
    assert_eq!(warnings, whole.summary.warnings);
    let one_by_one = store
        .cache()
        .list_books(&BookQuery::default(), store.blobs())
        .unwrap();
    let titles = |rows: &[ryn_api::BookRow]| -> Vec<(BookId, String)> {
        rows.iter().map(|r| (r.id, r.title.clone())).collect()
    };
    assert_eq!(titles(&one_by_one), titles(&rows));
}

#[test]
fn default_library_comes_from_calibre_preferences() {
    let home = tempfile::tempdir().unwrap();
    assert_eq!(
        ryn_importer::default_library_location(home.path()),
        home.path().join("Calibre Library")
    );
    let prefs = if cfg!(target_os = "linux") {
        home.path().join(".config/calibre")
    } else if cfg!(windows) {
        home.path().join("AppData").join("Roaming").join("calibre")
    } else {
        home.path().join("Library/Preferences/calibre")
    };
    fs::create_dir_all(&prefs).unwrap();
    fs::write(
        prefs.join("global.py.json"),
        r#"{"library_path": "/Users/me/Books/Main", "other": 1}"#,
    )
    .unwrap();
    assert_eq!(
        ryn_importer::default_library_location(home.path()),
        PathBuf::from("/Users/me/Books/Main")
    );
}

fn snapshot(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_owned()];
    while let Some(d) = stack.pop() {
        for entry in fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                files.push((path.clone(), fs::read(&path).unwrap()));
            }
        }
    }
    files.sort();
    files
}

#[test]
fn keeps_the_calibre_uuid_for_device_matching() {
    let imported = import();
    for book in calibre::standard_books() {
        let detail = imported.book(book.id as u64);
        assert_eq!(
            detail
                .extra
                .get(ryn_importer::CALIBRE_UUID)
                .map(String::as_str),
            Some(format!("00000000-0000-4000-8000-{:012}", book.id).as_str()),
            "book {}",
            book.id
        );
    }
}

#[test]
fn a_custom_series_column_keeps_its_number() {
    let imported = import_with(
        vec![calibre::CustomColumn::new(
            "myseries",
            "My series",
            "series",
            false,
        )],
        |books| {
            let mut set = |id: i64, value: CustomValue| {
                let book = books.iter_mut().find(|b| b.id == id).unwrap();
                book.custom.push(("myseries".into(), value));
            };
            set(1, CustomValue::Series("Foo".into(), 3.0));
            set(2, CustomValue::Series("Foo".into(), 1.5));
            set(3, CustomValue::Text("Bar".into()));
            set(4, CustomValue::Series("Foo".into(), 1e20));
        },
    );
    let extra = |id: u64| imported.book(id).extra.get("#myseries").cloned();
    assert_eq!(extra(1).as_deref(), Some("Foo [3]"));
    assert_eq!(extra(2).as_deref(), Some("Foo [1.5]"));
    assert_eq!(extra(3).as_deref(), Some("Bar"));
    assert_eq!(extra(4).as_deref(), Some("Foo [100000000000000000000]"));
}
