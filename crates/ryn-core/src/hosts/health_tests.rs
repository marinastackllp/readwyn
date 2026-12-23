use std::io::{Cursor, Write};
use std::sync::Arc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::health::Check;
use ryn_api::{BookId, Format, SeriesRef, Timestamp};
use ryn_store::StepClock;
use ryn_store::{BlobRef, Event, Store};
use zip::write::SimpleFileOptions;

use crate::Core;

fn core(home: &std::path::Path) -> Core {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Core::new(
        crate::config::Paths::for_home(home),
        crate::Services {
            clock: StepClock::at(1_800_000_000_000, 1),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: http.clone(),
            metadata_sources: crate::default_metadata_sources(http.clone(), None),
            sync_services: crate::default_sync_services(
                http,
                ryn_sync::DeveloperKey {
                    key: "k".into(),
                    secret: "s".into(),
                },
            ),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap()
}

fn isbn(n: u64) -> String {
    let body = format!("978{:09}", n);
    let sum: u32 = body
        .bytes()
        .enumerate()
        .map(|(i, b)| u32::from(b - b'0') * if i % 2 == 0 { 1 } else { 3 })
        .sum();
    format!("{body}{}", (10 - sum % 10) % 10)
}

fn complete(book: u64, title: &str, author: &str, cover: &BlobRef) -> Vec<Event> {
    let book = BookId(book);
    vec![
        Event::BookAdded {
            book,
            title: title.into(),
            authors: vec![author.into()],
            added_at: Timestamp(1_700_000_000_000 + book.0 as i64),
        },
        Event::LanguagesSet {
            book,
            languages: vec!["eng".into()],
        },
        Event::IdentifierSet {
            book,
            scheme: "isbn".into(),
            value: Some(isbn(book.0)),
        },
        Event::DescriptionSet {
            book,
            description: Some("A book.".into()),
        },
        Event::PubdateSet {
            book,
            pubdate: Some("2000-01-01".into()),
        },
        Event::CoverSet {
            book,
            cover: Some(cover.clone()),
            origin: None,
        },
        Event::GenresSet {
            book,
            genres: vec!["Fiction".into()],
        },
        Event::PageCountSet {
            book,
            pages: Some(320),
            estimated: false,
        },
    ]
}

fn zip(files: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, body) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

const CONTAINER: &str =
    r#"<container><rootfiles><rootfile full-path="content.opf"/></rootfiles></container>"#;

fn series(book: u64, name: &str, index: f64, pubdate: &str) -> Vec<Event> {
    vec![
        Event::SeriesSet {
            book: BookId(book),
            series: Some(SeriesRef {
                name: name.into(),
                index,
            }),
        },
        Event::PubdateSet {
            book: BookId(book),
            pubdate: Some(pubdate.into()),
        },
    ]
}

fn file(store: &Store, book: u64, format: Format, bytes: &[u8]) -> Vec<Event> {
    let blob = store.put_blob_bytes(bytes, format.extension()).unwrap();
    vec![Event::FormatAdded {
        book: BookId(book),
        format,
        blob,
        size: bytes.len() as u64,
        original_name: None,
    }]
}

#[test]
fn a_series_number_too_large_for_the_count_of_gaps_gives_no_gap() {
    let dir = tempfile::tempdir().unwrap();
    let core = core(dir.path());
    let library = core.create_library("Numbers").unwrap().id;
    core.with_store(&library, |store| {
        let mut events = Vec::new();
        for (id, index) in [(1, 1.0), (2, 1e300)] {
            events.push(Event::BookAdded {
                book: BookId(id),
                title: format!("Book {id}"),
                authors: vec!["Ann Writer".into()],
                added_at: Timestamp(1_700_000_000_000),
            });
            events.extend(series(id, "Numbers", index, "2000-01-01"));
        }
        ryn_host::store::append(store, events)
    })
    .unwrap();
    assert_eq!(
        core.library_health(&library)
            .unwrap()
            .count(Check::SeriesGap),
        0
    );
}

#[test]
fn a_library_with_one_book_of_each_finding_shows_each_check_with_one_finding() {
    let dir = tempfile::tempdir().unwrap();
    let core = core(dir.path());
    let library = core.create_library("Checks").unwrap().id;
    let expected: Vec<(Check, u64)> = core
        .with_store(&library, |store| {
            let tall = store
                .put_blob_bytes(&ryn_fixtures::books::cover_jpeg_sized([9, 9, 9], [1, 1, 1], 600, 900), "jpg")
                .unwrap();
            let small = store
                .put_blob_bytes(&ryn_fixtures::books::cover_jpeg_sized([9, 9, 9], [1, 1, 1], 200, 300), "jpg")
                .unwrap();
            let mut events = Vec::new();
            let add = |id: u64, title: &str, author: &str| complete(id, title, author, &tall);
            events.extend(add(1, "A Clean Book", "Ann Writer"));
            let mut missing = add(2, "Missing a Description", "Ann Writer");
            missing.retain(|e| !matches!(e, Event::DescriptionSet { .. }));
            events.extend(missing);
            events.extend(complete(3, "A Small Cover", "Ann Writer", &small));
            events.extend(add(4, "A Bad Number", "Ann Writer"));
            events.push(Event::IdentifierSet {
                book: BookId(4),
                scheme: "isbn".into(),
                value: Some("9780441013590".into()),
            });
            for (id, title, index, date) in [
                (5, "Leviathan Wakes", 1.0, "2011-06-15"),
                (6, "Caliban's War", 2.0, "2012-06-26"),
                (7, "Cibola Burn", 4.0, "2010-06-17"),
            ] {
                events.extend(add(id, title, "James Corey"));
                events.extend(series(id, "The Expanse", index, date));
            }
            for (id, title) in [(8, "Mort"), (9, "Guards! Guards!")] {
                events.extend(add(id, title, "Terry Pratchett"));
                events.extend(series(id, "Discworld", 4.0, "2000-01-01"));
            }
            events.extend(add(10, "Leviathan Falls (The Expanse, Book 9)", "James Corey"));
            events.extend(add(11, "SHOUTING IN THE HALL", "Ann Writer"));
            events.extend(add(12, "A Wizard of Earthsea", "Ursula K. Le Guin"));
            events.extend(add(13, "The Lathe of Heaven", "Ursula K. Le Guin"));
            events.extend(add(14, "The Dispossessed", "Le Guin, Ursula K."));
            events.extend(add(15, "Did Not Convert", "Ann Writer"));
            let mobi = file(store, 15, Format::Mobi, b"BOOKMOBI-not-really");
            let source = match &mobi[0] {
                Event::FormatAdded { blob, .. } => blob.clone(),
                _ => unreachable!(),
            };
            events.extend(mobi);
            events.push(Event::ConversionFailed {
                book: BookId(15),
                source,
                converter: ryn_convert::CONVERTER_VERSION,
                reason: ryn_api::conversion::ConversionFailure::Damaged,
            });
            events.extend(add(16, "A Broken File", "Ann Writer"));
            let opf = r#"<package><manifest><item id="a" href="a.xhtml" media-type="application/xhtml+xml"/><item id="b" href="gone.xhtml" media-type="application/xhtml+xml"/></manifest></package>"#;
            events.extend(file(store, 16, Format::Epub, &zip(&[("mimetype", "application/epub+zip"), ("META-INF/container.xml", CONTAINER), ("content.opf", opf), ("a.xhtml", "<html/>")])));
            events.extend(add(17, "A Locked File", "Ann Writer"));
            let opf = r#"<package><manifest><item id="a" href="a.xhtml" media-type="application/xhtml+xml"/></manifest></package>"#;
            let encryption = r#"<encryption><EncryptedData><EncryptionMethod Algorithm="http://www.w3.org/2001/04/xmlenc#aes128-cbc"/><CipherData><CipherReference URI="a.xhtml"/></CipherData></EncryptedData></encryption>"#;
            events.extend(file(store, 17, Format::Epub, &zip(&[("mimetype", "application/epub+zip"), ("META-INF/container.xml", CONTAINER), ("META-INF/encryption.xml", encryption), ("content.opf", opf), ("a.xhtml", "<html/>")])));
            events.extend(add(18, "Converted in Part", "Ann Writer"));
            let mobi = file(store, 18, Format::Mobi, b"BOOKMOBI-long");
            let source = match &mobi[0] {
                Event::FormatAdded { blob, .. } => blob.clone(),
                _ => unreachable!(),
            };
            events.extend(mobi);
            events.push(Event::ConversionAdded {
                book: BookId(18),
                source,
                blob: store.put_blob_bytes(b"the first part", "epub").unwrap(),
                size: 14,
                converter: ryn_convert::CONVERTER_VERSION,
                notes: vec![ryn_api::conversion::ConversionNote::DocumentTooComplex { document: "part2.html".into() }],
            });
            ryn_host::store::append(store, events)?;
            Ok(vec![
                (Check::MissingDetails, 2),
                (Check::SmallCover, 3),
                (Check::InvalidIsbn, 4),
                (Check::SeriesGap, 7),
                (Check::SeriesSameNumber, 9),
                (Check::SeriesOrder, 7),
                (Check::SeriesInTitle, 10),
                (Check::Case, 11),
                (Check::AuthorSpellings, 14),
                (Check::DidNotConvert, 15),
                (Check::PartlyConverted, 18),
                (Check::BrokenEpub, 16),
                (Check::Drm, 17),
            ])
        })
        .unwrap();
    let before = core.library_health(&library).unwrap();
    assert!(before.unchecked > 0, "the files are not read yet");
    assert_eq!(before.count(Check::SmallCover), 0);
    let read = core.check_library_files(&library).unwrap();
    assert!(read > 0);
    assert_eq!(before.unchecked, read);
    let health = core.library_health(&library).unwrap();
    assert_eq!(health.unchecked, 0);
    assert_eq!(health.duplicate_count, 0, "{:?}", health.duplicates);
    for (check, book) in expected {
        let findings = core.health_findings(&library, check).unwrap();
        let books: Vec<BookId> = findings.findings.iter().map(|f| f.row.id).collect();
        assert_eq!(
            books,
            vec![BookId(book)],
            "{check:?}: {:?}",
            findings.findings
        );
        assert_eq!(health.count(check), 1, "{check:?}");
    }
    let detail = |check| {
        core.health_findings(&library, check).unwrap().findings[0]
            .detail
            .clone()
    };
    assert_eq!(detail(Check::SeriesGap), "The Expanse: no book 3");
    assert_eq!(
        detail(Check::SeriesOrder),
        "Book 4 came out in 2010, before book 2 (2012)"
    );
    assert_eq!(
        detail(Check::SeriesSameNumber),
        "Book 4 of Discworld, as “Mort”"
    );
    assert_eq!(
        detail(Check::SeriesInTitle),
        "“(The Expanse, Book 9)” in the title"
    );
    assert_eq!(
        detail(Check::InvalidIsbn),
        "ISBN 9780441013590 has a wrong check digit"
    );
    assert_eq!(detail(Check::SmallCover), "The cover is 300 pixels high");
    assert_eq!(
        detail(Check::BrokenEpub),
        "The manifest lists gone.xhtml, which is not in the EPUB."
    );
    assert_eq!(
        detail(Check::DidNotConvert),
        ryn_api::conversion::ConversionFailure::Damaged.message()
    );
    assert_eq!(
        detail(Check::PartlyConverted),
        ryn_api::conversion::ConversionNote::DocumentTooComplex {
            document: "part2.html".into()
        }
        .message()
    );
    assert_eq!(
        detail(Check::AuthorSpellings),
        "“Le Guin, Ursula K.”, also spelled “Ursula K. Le Guin”"
    );
}

#[test]
fn a_file_that_does_not_read_does_not_count_as_read() {
    let dir = tempfile::tempdir().unwrap();
    let core = core(dir.path());
    let library = core.create_library("Covers").unwrap().id;
    core.with_store(&library, |store| {
        let cover = |color: [u8; 3]| {
            let jpeg = ryn_fixtures::books::cover_jpeg_sized(color, [1, 1, 1], 600, 900);
            store.put_blob_bytes(&jpeg, "jpg").unwrap()
        };
        let (here, gone) = (cover([9, 9, 9]), cover([99, 9, 9]));
        let mut events = complete(1, "Emma", "Jane Austen", &here);
        events.extend(complete(2, "Persuasion", "Jane Austen", &gone));
        ryn_host::store::append(store, events)?;
        std::fs::remove_file(store.blobs().path(&gone)).unwrap();
        Ok(())
    })
    .unwrap();
    assert_eq!(core.library_health(&library).unwrap().unchecked, 2);
    assert_eq!(core.check_library_files(&library).unwrap(), 1);
    assert_eq!(core.library_health(&library).unwrap().unchecked, 1);
    assert_eq!(core.check_library_files(&library).unwrap(), 0);
    assert_eq!(core.library_health(&library).unwrap().unchecked, 1);
}

fn large_library() -> Vec<Event> {
    let mut events = Vec::new();
    for i in 0..60_000u64 {
        let book = BookId(i + 1);
        let title = if i % 200 == 1 {
            format!("Book {}", i - 1)
        } else {
            format!("Book {i}")
        };
        events.push(Event::BookAdded {
            book,
            title,
            authors: vec![format!("Author {}", i % 9000)],
            added_at: Timestamp(1_600_000_000_000 + i as i64),
        });
        events.push(Event::LanguagesSet {
            book,
            languages: vec!["eng".into()],
        });
        if i % 2 == 0 {
            let n = if i % 200 == 100 { i - 2 } else { i };
            events.push(Event::IdentifierSet {
                book,
                scheme: "isbn".into(),
                value: Some(isbn(n)),
            });
        }
        if i % 3 == 0 {
            events.push(Event::SeriesSet {
                book,
                series: Some(SeriesRef {
                    name: format!("Series {}", i % 5000),
                    index: (i / 5000 + 1) as f64,
                }),
            });
            events.push(Event::PubdateSet {
                book,
                pubdate: Some(format!("{}-01-01", 1950 + (i % 70))),
            });
        }
    }
    events
}

#[test]
fn the_panel_of_a_library_of_60000_books_opens_in_less_than_1_s() {
    // The CPU time of a debug build was 2.5 s, and the limit is about three times that.
    let limit = Duration::from_millis(if cfg!(debug_assertions) { 8000 } else { 1000 });
    let dir = tempfile::tempdir().unwrap();
    let core = core(dir.path());
    let library = core.create_library("60000 books").unwrap().id;
    core.with_store(&library, |store| {
        ryn_host::store::append(store, large_library())
    })
    .unwrap();
    let cpu = ryn_test_rules::cpu::spent;
    let started = cpu();
    let health = core.library_health(&library).unwrap();
    let first = health
        .checks
        .iter()
        .find(|c| c.count > 0)
        .map(|c| c.check)
        .unwrap();
    let findings = core.health_findings(&library, first).unwrap();
    let open = cpu().saturating_sub(started);
    assert!(health.duplicate_count >= 300, "{}", health.duplicate_count);
    assert!(findings.findings.len() <= ryn_api::health::MAX_FINDINGS);
    let started = cpu();
    core.library_health(&library).unwrap();
    core.health_findings(&library, Check::SeriesGap).unwrap();
    let again = cpu().saturating_sub(started);
    eprintln!(
        "open {open:?}, again {again:?}, {} groups",
        health.duplicate_count
    );
    assert!(open < limit, "{open:?}");
    assert!(again < limit / 4, "{again:?}");
}
