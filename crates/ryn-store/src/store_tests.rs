use std::collections::BTreeMap;
use std::time::SystemTime;

use ryn_api::{
    BookKind, BookQuery, FacetValue, Filter, Format, ReadingStatus, SortKey, StatusFilter,
    SyncDirection,
};

use super::*;
use crate::StepClock;
use crate::log::encode_line;

fn clock(start: i64) -> Arc<dyn Clock> {
    StepClock::at(start, 1000)
}

struct Dirs {
    _root: tempfile::TempDir,
    data: PathBuf,
    cache: PathBuf,
}

fn dirs() -> Dirs {
    let root = tempfile::tempdir().unwrap();
    Dirs {
        data: root.path().join("data"),
        cache: root.path().join("cache/index.db"),
        _root: root,
    }
}

fn open(d: &Dirs) -> Store {
    Store::open(&d.data, &d.cache, clock(1_000_000), "owner-1").unwrap()
}

fn added(book: u64, title: &str, author: &str, at: i64) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: title.into(),
        authors: vec![author.into()],
        added_at: Timestamp(at),
    }
}

fn titles(store: &Store, query: &BookQuery) -> Vec<String> {
    store
        .cache()
        .list_books(query, store.blobs())
        .unwrap()
        .into_iter()
        .map(|b| b.title)
        .collect()
}

fn all_titles(store: &Store) -> Vec<String> {
    titles(
        store,
        &BookQuery {
            sort: SortKey::Title,
            ..BookQuery::default()
        },
    )
}

fn snapshot(dir: &Path) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
    let mut map = BTreeMap::new();
    let mut stack = vec![dir.to_owned()];
    while let Some(d) = stack.pop() {
        for entry in fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let modified = fs::metadata(&path).unwrap().modified().unwrap();
                map.insert(path.clone(), (fs::read(&path).unwrap(), modified));
            }
        }
    }
    map
}

/// The core keeps results of a library while its version stays the same. A store
/// that opens again (after the library was removed or compacted) must not give the
/// version of the store before it.
#[test]
fn each_change_and_each_open_gives_a_new_version() {
    let d = dirs();
    let mut store = open(&d);
    let first = store.version();
    assert_eq!(store.version(), first);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    let second = store.version();
    assert_ne!(second, first);
    drop(store);
    let again = open(&d);
    assert_ne!(again.version(), first);
    assert_ne!(again.version(), second);
}

fn saved(term: &str, book: u64, at: i64) -> Event {
    Event::WordSaved {
        term: term.into(),
        library: ryn_api::LibraryId("lib".into()),
        book: BookId(book),
        saved_at: Timestamp(at),
    }
}

fn words(store: &Store) -> Vec<(String, Option<u64>, i64)> {
    store
        .cache()
        .words()
        .unwrap()
        .into_iter()
        .map(|w| (w.term, w.book.map(|b| b.0), w.saved_at.0))
        .collect()
}

#[test]
fn the_voice_of_a_book_reads_back_with_its_rules_and_the_choice() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "The Thorn Birds", "Colleen McCullough", 10),
            Event::VoiceDetected {
                book: BookId(1),
                voice: Some("en-AU".into()),
                source: Some(ryn_api::VoiceSource::Setting),
                rules: 1,
            },
        ])
        .unwrap();
    let blobs = store.blobs().clone();
    let detail = store.cache().book(BookId(1), &blobs).unwrap().unwrap();
    assert_eq!(
        detail.voice,
        ryn_api::BookVoice {
            automatic: Some("en-AU".into()),
            source: Some(ryn_api::VoiceSource::Setting),
            chosen: None,
        }
    );
    assert_eq!(store.cache().voice_rules(BookId(1)).unwrap(), Some(1));
    // A choice wins; a choice of `None` returns to automatic. A new detection
    // replaces the automatic voice and keeps the choice.
    store
        .append(vec![
            Event::VoiceChosen {
                book: BookId(1),
                voice: Some("en-GB".into()),
            },
            Event::VoiceDetected {
                book: BookId(1),
                voice: None,
                source: None,
                rules: 2,
            },
        ])
        .unwrap();
    let detail = store.cache().book(BookId(1), &blobs).unwrap().unwrap();
    assert_eq!(detail.voice.chosen.as_deref(), Some("en-GB"));
    assert_eq!(detail.voice.automatic, None);
    assert_eq!(store.cache().voice_rules(BookId(1)).unwrap(), Some(2));
    store
        .append(vec![Event::VoiceChosen {
            book: BookId(1),
            voice: None,
        }])
        .unwrap();
    let detail = store.cache().book(BookId(1), &blobs).unwrap().unwrap();
    assert_eq!(detail.voice.chosen, None);
    // A book never detected has no rules.
    store
        .append(vec![added(2, "Emma", "Jane Austen", 20)])
        .unwrap();
    assert_eq!(store.cache().voice_rules(BookId(2)).unwrap(), None);
}

#[test]
fn the_section_that_the_owner_chose_reads_back_until_automatic() {
    let d = dirs();
    let mut store = open(&d);
    let blobs = store.blobs().clone();
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 10)])
        .unwrap();
    let section = |store: &Store| {
        store
            .cache()
            .book(BookId(1), &blobs)
            .unwrap()
            .unwrap()
            .section
    };
    assert_eq!(section(&store).chosen, None);
    store
        .append(vec![Event::SectionChosen {
            book: BookId(1),
            genre: Some("fantasy".into()),
        }])
        .unwrap();
    assert_eq!(section(&store).chosen, Some(ryn_api::Genre::Fantasy));
    assert_eq!(
        store.cache().section_chosen(BookId(1)).unwrap(),
        Some(ryn_api::Genre::Fantasy)
    );
    // A genre ID that this version does not know reads as no choice.
    store
        .append(vec![Event::SectionChosen {
            book: BookId(1),
            genre: Some("cookery".into()),
        }])
        .unwrap();
    assert_eq!(section(&store).chosen, None);
    store
        .append(vec![
            Event::SectionChosen {
                book: BookId(1),
                genre: Some("science-fiction".into()),
            },
            Event::SectionChosen {
                book: BookId(1),
                genre: None,
            },
        ])
        .unwrap();
    assert_eq!(section(&store).chosen, None);
    store
        .append(vec![Event::SectionChosen {
            book: BookId(1),
            genre: Some("poetry".into()),
        }])
        .unwrap();
    store.rebuild_cache().unwrap();
    assert_eq!(section(&store).chosen, Some(ryn_api::Genre::Poetry));
}

#[test]
fn the_3d_library_reads_every_book_with_its_lists_and_cover_colour() {
    let d = dirs();
    let mut store = open(&d);
    let cover = store.put_blob_bytes(b"not really a jpeg", "jpg").unwrap();
    let epub = store.put_blob_bytes(b"not really an epub", "epub").unwrap();
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 10),
            Event::AuthorsSet {
                book: BookId(1),
                authors: vec!["Frank Herbert".into(), "Brian Herbert".into()],
            },
            Event::SeriesSet {
                book: BookId(1),
                series: Some(ryn_api::SeriesRef {
                    name: "Dune".into(),
                    index: 1.0,
                }),
            },
            Event::PubdateSet {
                book: BookId(1),
                pubdate: Some("1965-08-01".into()),
            },
            Event::PageCountSet {
                book: BookId(1),
                pages: Some(412),
                estimated: false,
            },
            Event::GenresSet {
                book: BookId(1),
                genres: vec!["Science Fiction".into(), "Fiction".into()],
            },
            Event::TagsSet {
                book: BookId(1),
                tags: vec!["Novela".into(), "Ciencia ficción".into()],
            },
            Event::CoverSet {
                book: BookId(1),
                cover: Some(cover.clone()),
                origin: None,
            },
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Epub,
                blob: epub,
                size: 18,
                original_name: None,
            },
            Event::StatusSet {
                book: BookId(1),
                status: Some(ReadingStatus::CurrentlyReading),
            },
            Event::ProgressRecorded {
                book: BookId(1),
                percent: 45.0,
                at: Timestamp(20),
                source: None,
            },
            Event::SectionChosen {
                book: BookId(1),
                genre: Some("fantasy".into()),
            },
            added(2, "Emma", "Jane Austen", 30),
            Event::WordCountSet {
                book: BookId(2),
                words: Some(160_000),
            },
            added(3, "Gone", "Nobody", 40),
            Event::BookRemoved { book: BookId(3) },
        ])
        .unwrap();
    let rows = store.cache().library_3d_rows().unwrap();
    assert_eq!(rows.len(), 2);
    let dune = &rows[0];
    assert_eq!(dune.id, BookId(1));
    assert_eq!(dune.authors, ["Frank Herbert", "Brian Herbert"]);
    assert_eq!(dune.series.as_ref().unwrap().name, "Dune");
    assert_eq!(dune.pubdate.as_deref(), Some("1965-08-01"));
    assert_eq!(dune.page_count, Some(412));
    assert_eq!(dune.genres, ["Science Fiction", "Fiction"]);
    assert_eq!(dune.tags, ["Novela", "Ciencia ficción"]);
    assert_eq!(dune.cover.as_ref(), Some(&cover));
    assert_eq!(dune.cover_color, None);
    assert!(dune.readable);
    assert_eq!(dune.status, Some(ReadingStatus::CurrentlyReading));
    assert_eq!(dune.percent_read, Some(45.0));
    assert_eq!(dune.section_chosen, Some(ryn_api::Genre::Fantasy));
    let emma = &rows[1];
    assert_eq!(emma.authors, ["Jane Austen"]);
    assert_eq!(emma.word_count, Some(160_000));
    assert_eq!(emma.page_count, None);
    assert!(emma.genres.is_empty() && emma.tags.is_empty());
    assert_eq!(emma.cover, None);
    assert!(!emma.readable);
    // The colour of a cover is kept by the file name of its blob.
    store
        .cache()
        .set_cover_colors(&[(cover.file_name(), Some(ryn_api::Rgb(20, 30, 80)))])
        .unwrap();
    let rows = store.cache().library_3d_rows().unwrap();
    assert_eq!(rows[0].cover_color, Some(Some(ryn_api::Rgb(20, 30, 80))));
    store
        .cache()
        .set_cover_colors(&[(cover.file_name(), None)])
        .unwrap();
    let rows = store.cache().library_3d_rows().unwrap();
    assert_eq!(rows[0].cover_color, Some(None));
}

/// The spine of a book: the cache keeps the blob, the origin, and the size; a rebuild
/// gives the same values.
#[test]
fn the_cache_keeps_the_spine_of_a_book_and_a_rebuild_gives_it_again() {
    let d = dirs();
    let mut store = open(&d);
    let scan = store.put_blob_bytes(b"a spine scan", "jpg").unwrap();
    store
        .append(vec![
            added(1, "Tom Sawyer", "Mark Twain", 10),
            Event::LanguagesSet {
                book: BookId(1),
                languages: vec!["eng".into(), "deu".into()],
            },
            Event::SpineSet {
                book: BookId(1),
                spine: Some(scan.clone()),
                origin: Some(ryn_api::SpineOrigin::BookFile),
                width: 95,
                height: 480,
            },
            added(2, "Emma", "Jane Austen", 20),
        ])
        .unwrap();
    let check = |store: &Store| {
        let rows = store.cache().library_3d_rows().unwrap();
        let tom = &rows[0];
        assert_eq!(tom.language.as_deref(), Some("eng"));
        assert_eq!(tom.spine.as_ref(), Some(&scan));
        assert_eq!(tom.spine_origin, Some(ryn_api::SpineOrigin::BookFile));
        assert_eq!(tom.spine_size, Some((95, 480)));
        let emma = &rows[1];
        assert_eq!(emma.language, None);
        assert_eq!(emma.spine, None);
        assert_eq!(emma.spine_origin, None);
        assert_eq!(emma.spine_size, None);
        let detail = store
            .cache()
            .book(BookId(1), store.blobs())
            .unwrap()
            .unwrap();
        assert_eq!(
            detail.spine,
            Some(ryn_api::SpineInfo {
                thumb_path: store.blobs().path(&scan),
                origin: ryn_api::SpineOrigin::BookFile,
                width: 95,
                height: 480,
            })
        );
        let none = store
            .cache()
            .book(BookId(2), store.blobs())
            .unwrap()
            .unwrap();
        assert_eq!(none.spine, None);
    };
    check(&store);
    store.rebuild_cache().unwrap();
    check(&store);
}

/// A spine of the book file never replaces a chosen spine; a chosen spine replaces any
/// spine; a record without a spine removes it.
#[test]
fn a_spine_of_the_book_file_does_not_replace_a_chosen_spine() {
    let d = dirs();
    let mut store = open(&d);
    let scan = store.put_blob_bytes(b"a spine scan", "jpg").unwrap();
    let chosen = store.put_blob_bytes(b"a chosen spine", "png").unwrap();
    let set = |blob: Option<&BlobRef>, origin, size: (u32, u32)| Event::SpineSet {
        book: BookId(1),
        spine: blob.cloned(),
        origin,
        width: size.0,
        height: size.1,
    };
    let current = |store: &Store| {
        let row = store.cache().library_3d_rows().unwrap().remove(0);
        (row.spine, row.spine_origin, row.spine_size)
    };
    use ryn_api::SpineOrigin::{BookFile, Chosen};
    store
        .append(vec![
            added(1, "Tom Sawyer", "Mark Twain", 10),
            set(Some(&scan), Some(BookFile), (95, 480)),
            set(Some(&chosen), Some(Chosen), (60, 600)),
        ])
        .unwrap();
    let chosen_now = (Some(chosen.clone()), Some(Chosen), Some((60, 600)));
    assert_eq!(current(&store), chosen_now);
    store
        .append(vec![set(Some(&scan), Some(BookFile), (95, 480))])
        .unwrap();
    assert_eq!(current(&store), chosen_now);
    store.rebuild_cache().unwrap();
    assert_eq!(current(&store), chosen_now);
    store.append(vec![set(None, None, (0, 0))]).unwrap();
    assert_eq!(current(&store), (None, None, None));
    store
        .append(vec![set(Some(&scan), Some(BookFile), (95, 480))])
        .unwrap();
    assert_eq!(
        current(&store),
        (Some(scan.clone()), Some(BookFile), Some((95, 480)))
    );
    store
        .append(vec![set(Some(&chosen), Some(Chosen), (60, 600))])
        .unwrap();
    assert_eq!(current(&store), chosen_now);
    store.rebuild_cache().unwrap();
    assert_eq!(current(&store), chosen_now);
}

/// The spine blob is a blob of the book: compaction deletes it with a removed book,
/// and keeps it while another book uses it.
#[test]
fn the_spine_blob_goes_with_its_removed_book() {
    let d = dirs();
    let mut store = open(&d);
    let gone = store
        .put_blob_bytes(b"spine of a removed book", "jpg")
        .unwrap();
    let shared = store.put_blob_bytes(b"a shared image", "jpg").unwrap();
    store
        .append(vec![
            added(1, "Gone", "Nobody", 10),
            Event::SpineSet {
                book: BookId(1),
                spine: Some(gone.clone()),
                origin: Some(ryn_api::SpineOrigin::Chosen),
                width: 20,
                height: 100,
            },
            Event::CoverSet {
                book: BookId(1),
                cover: Some(shared.clone()),
                origin: None,
            },
            added(2, "Kept", "Somebody", 20),
            Event::SpineSet {
                book: BookId(2),
                spine: Some(shared.clone()),
                origin: Some(ryn_api::SpineOrigin::Chosen),
                width: 20,
                height: 100,
            },
            Event::BookRemoved { book: BookId(1) },
        ])
        .unwrap();
    assert_eq!(
        store.cache().blobs_of_removed_books().unwrap(),
        vec![gone.clone()]
    );
    store.compact().unwrap();
    assert!(!store.blobs().contains(&gone));
    assert!(store.blobs().contains(&shared));
}

#[test]
fn my_words_keep_the_first_save_and_match_without_case() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            saved("Perfunctory", 1, 100),
            saved("forlornness", 2, 300),
            // The same word in another case and another book: the first save stays.
            saved("perfunctory", 2, 200),
            // An earlier save of the same word wins with its case, book, and date.
            saved("FORLORNNESS", 3, 50),
            saved("ephemeral", 4, 400),
        ])
        .unwrap();
    let expected = vec![
        ("ephemeral".to_owned(), Some(4), 400),
        ("Perfunctory".to_owned(), Some(1), 100),
        ("FORLORNNESS".to_owned(), Some(3), 50),
    ];
    assert_eq!(words(&store), expected);
    let found = store.cache().word("PERFUNCTORY").unwrap().unwrap();
    assert_eq!(found.term, "Perfunctory");
    assert_eq!(found.library, Some(ryn_api::LibraryId("lib".into())));
    // A removal in any case removes the word; a new save starts again.
    store
        .append(vec![
            Event::WordRemoved {
                term: "perfunctory".into(),
            },
            saved("perfunctory", 4, 500),
        ])
        .unwrap();
    assert_eq!(
        store.cache().word("Perfunctory").unwrap().unwrap().term,
        "perfunctory"
    );
    let before = words(&store);
    drop(store);
    fs::remove_file(&d.cache).unwrap();
    assert_eq!(words(&open(&d)), before);
}

#[test]
fn book_rows_give_the_rows_of_book_row_in_the_order_asked() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 5),
            added(2, "Emma", "Jane Austen", 6),
            added(3, "Ulysses", "James Joyce", 7),
            Event::BookRemoved { book: BookId(3) },
        ])
        .unwrap();
    let asked = [BookId(2), BookId(9), BookId(3), BookId(1)];
    let want: Vec<ryn_api::BookRow> = asked
        .iter()
        .filter_map(|&b| store.cache().book_row(b, store.blobs()).unwrap())
        .collect();
    assert_eq!(want.len(), 2);
    let rows = store.cache().book_rows(&asked, store.blobs()).unwrap();
    assert_eq!(rows, want);
}

#[test]
fn a_row_says_if_its_book_has_a_review_with_words() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    let mut reviewed = |review: Option<&str>| {
        store
            .append(vec![Event::ReviewSet {
                book: BookId(1),
                review: review.map(str::to_owned),
                at: ryn_api::Timestamp(9),
            }])
            .unwrap();
        let row = store.cache().book_row(BookId(1), store.blobs()).unwrap();
        row.unwrap().reviewed
    };
    assert!(reviewed(Some("Sand.")));
    assert!(!reviewed(Some(" \n\u{a0}")));
    assert!(!reviewed(None));
}

#[test]
fn appended_records_reach_the_log_and_the_cache() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    assert_eq!(all_titles(&store), ["Dune"]);
    let segment = fs::read_to_string(d.data.join("log/000001.jsonl")).unwrap();
    assert!(segment.contains("\"title\":\"Dune\""));
    assert_eq!(store.cache().applied().unwrap(), 1);
}

#[test]
fn missing_cache_is_rebuilt_from_the_log() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 5),
            Event::StatusSet {
                book: BookId(1),
                status: Some(ReadingStatus::Read),
            },
        ])
        .unwrap();
    drop(store);
    fs::remove_file(&d.cache).unwrap();
    let store = open(&d);
    assert_eq!(all_titles(&store), ["Dune"]);
    let detail = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap();
    assert_eq!(detail.row.status, Some(ReadingStatus::Read));
}

#[test]
fn compaction_keeps_the_person_of_each_record() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 5),
            added(2, "Emma", "Jane Austen", 6),
        ])
        .unwrap();
    store
        .append(vec![Event::BookRemoved { book: BookId(2) }])
        .unwrap();
    drop(store);
    let mut store = Store::open(&d.data, &d.cache, clock(1_000_000), "owner-2").unwrap();
    store.compact().unwrap();
    let segments = log::read_all(&d.data.join("log")).unwrap();
    let people: Vec<&str> = segments
        .iter()
        .flat_map(|s| s.records.iter().map(|r| r.by.as_str()))
        .collect();
    assert!(!people.is_empty());
    assert!(people.iter().all(|by| *by == "owner-1"), "{people:?}");
}

#[test]
fn schema_change_rebuilds_the_cache() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    drop(store);
    // The cache has another schema version.
    let conn = rusqlite::Connection::open(&d.cache).unwrap();
    conn.execute("DELETE FROM books", []).unwrap();
    conn.pragma_update(None, "user_version", 0).unwrap();
    drop(conn);
    let store = open(&d);
    assert_eq!(all_titles(&store), ["Dune"]);
}

#[test]
fn startup_applies_records_that_the_cache_has_not_applied() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    drop(store);
    // The app crashed after the flush and before the cache apply: the record is only in
    // the log.
    let mut writer = SegmentWriter::open(&d.data.join("log"), "owner-1").unwrap();
    let records = writer
        .append(Timestamp(6), &[added(2, "Emma", "Jane Austen", 6)])
        .unwrap();
    assert_eq!(records[0].seq, 2);
    drop(writer);
    let store = open(&d);
    assert_eq!(all_titles(&store), ["Dune", "Emma"]);
    assert_eq!(store.cache().applied().unwrap(), 2);
}

#[test]
fn startup_discards_a_partial_last_record() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    let segment = store.current_segment().to_owned();
    drop(store);
    let line = encode_line(
        2,
        Timestamp(9),
        "owner-1",
        &added(2, "Emma", "Jane Austen", 6),
    );
    let mut bytes = fs::read(&segment).unwrap();
    bytes.extend_from_slice(&line.as_bytes()[..20]);
    fs::write(&segment, &bytes).unwrap();
    fs::remove_file(&d.cache).unwrap();

    let mut store = open(&d);
    assert_eq!(all_titles(&store), ["Dune"]);
    store
        .append(vec![added(3, "Ulysses", "James Joyce", 7)])
        .unwrap();
    assert_eq!(all_titles(&store), ["Dune", "Ulysses"]);
    assert_eq!(fs::read(&segment).unwrap(), bytes);
}

#[test]
fn a_record_is_rejected_if_its_blob_is_not_stored() {
    let d = dirs();
    let mut store = open(&d);
    let missing: BlobRef = format!("{}.epub", "a".repeat(64)).parse().unwrap();
    let result = store.append(vec![
        added(1, "Dune", "Frank Herbert", 5),
        Event::FormatAdded {
            book: BookId(1),
            format: Format::Epub,
            blob: missing,
            size: 1,
            original_name: None,
        },
    ]);
    assert!(result.is_err());
    assert!(!store.current_segment().exists());
}

#[test]
fn a_launch_without_changes_writes_no_file() {
    let d = dirs();
    let mut store = open(&d);
    let blob = store.put_blob_bytes(b"epub bytes", "epub").unwrap();
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 5),
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Epub,
                blob,
                size: 10,
                original_name: Some("Dune.epub".into()),
            },
        ])
        .unwrap();
    drop(store);
    let before = snapshot(&d.data);
    std::thread::sleep(std::time::Duration::from_millis(20));
    let store = open(&d);
    let _ = all_titles(&store);
    drop(store);
    assert_eq!(snapshot(&d.data), before);
}

/// The library moves to another Mac, whose clock is behind. That Mac continues with
/// the next sequence number, and its change wins: the order of the log is the order
/// of `seq`, not of `ts`.
#[test]
fn a_library_on_another_mac_continues_the_sequence_and_its_change_wins() {
    let d = dirs();
    let mut mac = Store::open(&d.data, &d.cache, clock(10_000), "owner-1").unwrap();
    mac.append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    mac.append(vec![Event::TitleSet {
        book: BookId(1),
        title: "Dune (Mac A)".into(),
    }])
    .unwrap(); // ts 11,000
    drop(mac);
    let other_cache = d.cache.with_file_name("other.db");
    let mut other = Store::open(&d.data, &other_cache, clock(10_500), "owner-1").unwrap();
    assert_eq!(all_titles(&other), ["Dune (Mac A)"]);
    let records = other
        .append(vec![Event::TitleSet {
            book: BookId(1),
            title: "Dune (Mac B)".into(),
        }])
        .unwrap();
    assert_eq!((records[0].seq, records[0].ts), (3, Timestamp(10_500)));
    assert_eq!(all_titles(&other), ["Dune (Mac B)"]);
    assert_eq!(
        fs::read_dir(d.data.join("log")).unwrap().count(),
        2,
        "both Macs write the one log folder of the library"
    );
    drop(other);
    let mac = Store::open(&d.data, &d.cache, clock(20_000), "owner-1").unwrap();
    assert_eq!(all_titles(&mac), ["Dune (Mac B)"]);
    assert_eq!(mac.cache().applied().unwrap(), 3);
    drop(mac);
    fs::remove_file(&d.cache).unwrap();
    let mac = Store::open(&d.data, &d.cache, clock(30_000), "owner-1").unwrap();
    assert_eq!(all_titles(&mac), ["Dune (Mac B)"]);
}

/// The log changes under the cache: a new segment holds a record whose number the
/// cache applied, and a record below it. The cache then equals a rebuild, which
/// applies the records in the order of `seq`.
#[test]
fn a_new_record_with_an_applied_number_rebuilds_the_cache() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap(); // seq 1
    store
        .append(vec![added(2, "Emma", "Jane Austen", 6)])
        .unwrap(); // seq 2
    drop(store);
    fs::write(
        d.data.join("log/000005.jsonl"),
        [
            encode_line(
                1,
                Timestamp(1),
                "owner-1",
                &Event::TitleSet {
                    book: BookId(1),
                    title: "Dune (late)".into(),
                },
            ),
            encode_line(
                3,
                Timestamp(1),
                "owner-1",
                &Event::TitleSet {
                    book: BookId(2),
                    title: "Emma (late)".into(),
                },
            ),
        ]
        .concat(),
    )
    .unwrap();
    let store = open(&d);
    assert_cache_equals_rebuild(&d, &store);
    // The first record with the number 1 wins; the late one is a second record with
    // that number. The record of number 3 is new.
    assert_eq!(all_titles(&store), ["Dune", "Emma (late)"]);
    assert_eq!(store.cache().applied().unwrap(), 3);
}

/// A segment that is shorter than the part that the cache applied (a restore of an
/// older copy) rebuilds the cache.
#[test]
fn a_segment_shorter_than_its_applied_part_rebuilds_the_cache() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    let segment = store.current_segment().to_owned();
    let one = fs::read(&segment).unwrap();
    store
        .append(vec![added(2, "Emma", "Jane Austen", 6)])
        .unwrap();
    drop(store);
    fs::write(&segment, &one).unwrap();
    fs::write(
        d.data.join("log/000002.jsonl"),
        encode_line(
            2,
            Timestamp(1),
            "owner-1",
            &added(3, "Middlemarch", "George Eliot", 7),
        ),
    )
    .unwrap();
    let store = open(&d);
    assert_eq!(all_titles(&store), ["Dune", "Middlemarch"]);
    assert_cache_equals_rebuild(&d, &store);
}

/// A catch-up that finds only new records applies them without a rebuild: the cover
/// colours, which a rebuild drops, stay.
#[test]
fn a_catch_up_of_new_records_does_not_rebuild_the_cache() {
    let d = dirs();
    let mut store = open(&d);
    let cover = store.put_blob_bytes(b"not really a jpeg", "jpg").unwrap();
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 5),
            Event::CoverSet {
                book: BookId(1),
                cover: Some(cover.clone()),
                origin: None,
            },
        ])
        .unwrap();
    let blue = ryn_api::Rgb(20, 30, 80);
    store
        .cache()
        .set_cover_colors(&[(cover.file_name(), Some(blue))])
        .unwrap();
    drop(store);
    // Another Mac held the library and added a book.
    let other_cache = d.cache.with_file_name("other.db");
    let mut other = Store::open(&d.data, &other_cache, clock(2_000_000), "owner-1").unwrap();
    other
        .append(vec![added(2, "Emma", "Jane Austen", 6)])
        .unwrap();
    drop(other);
    let store = open(&d);
    assert_eq!(all_titles(&store), ["Dune", "Emma"]);
    let dune = store.cache().library_3d_rows().unwrap().remove(0);
    assert_eq!(dune.cover_color, Some(Some(blue)));
}

/// A segment that is not the newest one becomes shorter than the part that the cache
/// applied (a restore of an older copy of that file). The cache then equals a rebuild.
#[test]
fn an_older_segment_shorter_than_its_applied_part_rebuilds_the_cache() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    let first = store.current_segment().to_owned();
    let one = fs::read(&first).unwrap();
    store
        .append(vec![added(2, "Emma", "Jane Austen", 6)])
        .unwrap();
    drop(store);
    let mut store = open(&d);
    store
        .append(vec![added(3, "Middlemarch", "George Eliot", 7)])
        .unwrap();
    drop(store);
    fs::write(&first, &one).unwrap();
    let store = open(&d);
    assert_eq!(all_titles(&store), ["Dune", "Middlemarch"]);
    assert_cache_equals_rebuild(&d, &store);
}

/// An append records in the same transaction how far the cache holds the segment, so
/// that the next launch reads no record that it applied.
#[test]
fn an_append_records_the_applied_length_of_its_segment() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    let len = fs::metadata(store.current_segment()).unwrap().len();
    assert_eq!(
        store
            .cache()
            .applied_segments()
            .unwrap()
            .get("000001.jsonl"),
        Some(&len)
    );
}

#[test]
fn a_folder_in_the_log_is_not_read() {
    let d = dirs();
    let folder = d.data.join("log/mac");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("000001.jsonl"),
        encode_line(
            1,
            Timestamp(1),
            "owner-1",
            &added(1, "Dune", "Frank Herbert", 5),
        ),
    )
    .unwrap();
    let mut store = open(&d);
    assert!(all_titles(&store).is_empty());
    let records = store
        .append(vec![added(1, "Emma", "Jane Austen", 6)])
        .unwrap();
    assert_eq!(records[0].seq, 1);
    assert_eq!(store.current_segment(), d.data.join("log/000001.jsonl"));
}

/// A store with three books in three segments, and Dune removed.
fn store_with_a_removed_book(d: &Dirs) -> (Store, BlobRef) {
    let dune_file = {
        let store = open(d);
        store.put_blob_bytes(b"dune", "epub").unwrap()
    };
    for (book, title) in [(1, "Dune"), (2, "Emma"), (3, "Persuasion")] {
        let mut store = open(d);
        let blob = if book == 1 {
            dune_file.clone()
        } else {
            store.put_blob_bytes(title.as_bytes(), "epub").unwrap()
        };
        store
            .append(vec![
                added(book, title, "Author", book as i64),
                Event::FormatAdded {
                    book: BookId(book),
                    format: Format::Epub,
                    blob,
                    size: title.len() as u64,
                    original_name: None,
                },
            ])
            .unwrap();
    }
    let mut store = open(d);
    store
        .append(vec![Event::BookRemoved { book: BookId(1) }])
        .unwrap();
    (store, dune_file)
}

#[test]
fn compaction_reports_its_progress_up_to_100_percent() {
    let d = dirs();
    let (mut store, dune_file) = store_with_a_removed_book(&d);
    let mut seen = Vec::new();
    let report = store
        .compact_with(&mut |percent| {
            seen.push(percent);
            true
        })
        .unwrap()
        .expect("the compaction was not stopped");
    assert_eq!(report.books_purged, 1);
    assert!(!store.blobs().contains(&dune_file));
    assert!(seen.len() >= 3, "{seen:?}");
    assert!(seen.windows(2).all(|w| w[0] <= w[1]), "{seen:?}");
    assert_eq!(seen.last(), Some(&100));
}

#[test]
fn a_compaction_stopped_before_its_commit_changes_nothing() {
    let d = dirs();
    let (mut store, dune_file) = store_with_a_removed_book(&d);
    let before = snapshot(&d.data);
    // Stop at the first report of progress.
    let result = store.compact_with(&mut |_| false).unwrap();
    assert_eq!(result, None);
    assert_eq!(snapshot(&d.data), before);
    assert!(store.blobs().contains(&dune_file));
    assert_eq!(store.cache().removed_books().unwrap(), [BookId(1)]);
    assert_eq!(all_titles(&store), ["Emma", "Persuasion"]);
    assert_eq!(store.compact().unwrap().books_purged, 1);
    assert!(!store.blobs().contains(&dune_file));
}

#[test]
fn removal_hides_a_book_and_only_compaction_deletes_it() {
    let d = dirs();
    let mut store = open(&d);
    let dune_file = store.put_blob_bytes(b"dune", "epub").unwrap();
    let emma_file = store.put_blob_bytes(b"emma", "epub").unwrap();
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 5),
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Epub,
                blob: dune_file.clone(),
                size: 4,
                original_name: None,
            },
        ])
        .unwrap();
    drop(store);
    let mut store = open(&d);
    store
        .append(vec![
            added(2, "Emma", "Jane Austen", 6),
            Event::FormatAdded {
                book: BookId(2),
                format: Format::Epub,
                blob: emma_file.clone(),
                size: 4,
                original_name: None,
            },
        ])
        .unwrap();
    drop(store);
    let mut store = open(&d);
    store
        .append(vec![Event::BookRemoved { book: BookId(1) }])
        .unwrap();
    assert_eq!(all_titles(&store), ["Emma"]);
    let first = d.data.join("log/000001.jsonl");
    assert!(fs::read_to_string(&first).unwrap().contains("Dune"));
    assert!(store.blobs().contains(&dune_file));

    let second = d.data.join("log/000002.jsonl");
    let untouched = fs::read(&second).unwrap();
    let untouched_time = fs::metadata(&second).unwrap().modified().unwrap();
    let report = store.compact().unwrap();
    assert_eq!(report.books_purged, 1);
    assert_eq!(report.blobs_deleted, 1);
    // Segments 1 and 3 held records of the removed book.
    assert_eq!(report.segments_rewritten, 2);
    for (path, (bytes, _)) in snapshot(&d.data) {
        assert!(
            !String::from_utf8_lossy(&bytes).contains("Dune"),
            "{} still holds the removed book",
            path.display()
        );
    }
    assert!(!store.blobs().contains(&dune_file));
    assert!(store.blobs().contains(&emma_file));
    assert_eq!(fs::read(&second).unwrap(), untouched);
    assert_eq!(
        fs::metadata(&second).unwrap().modified().unwrap(),
        untouched_time
    );
    assert_eq!(all_titles(&store), ["Emma"]);

    // The next record continues the sequence of the log.
    let records = store
        .append(vec![Event::TitleSet {
            book: BookId(2),
            title: "Emma!".into(),
        }])
        .unwrap();
    assert_eq!(records[0].seq, 6);
    drop(store);
    fs::remove_file(&d.cache).unwrap();
    let store = open(&d);
    assert_eq!(all_titles(&store), ["Emma!"]);
}

#[test]
fn a_change_only_appends_to_one_file() {
    // Kopia backups stay incremental: a change touches one small region of one file.
    let d = dirs();
    let mut store = open(&d);
    let blob = store.put_blob_bytes(b"epub bytes", "epub").unwrap();
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 5),
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Epub,
                blob,
                size: 10,
                original_name: None,
            },
        ])
        .unwrap();
    let before = snapshot(&d.data);
    std::thread::sleep(std::time::Duration::from_millis(20));
    store
        .append(vec![Event::RatingSet {
            book: BookId(1),
            rating: Some(8),
            at: Timestamp(9),
        }])
        .unwrap();
    let after = snapshot(&d.data);
    let changed: Vec<&PathBuf> = after
        .iter()
        .filter(|(path, value)| before.get(*path) != Some(value))
        .map(|(path, _)| path)
        .collect();
    assert_eq!(changed, [&store.current_segment().to_owned()]);
    let old = &before[changed[0]].0;
    let new = &after[changed[0]].0;
    assert!(new.starts_with(old), "the change rewrote earlier bytes");
    assert!(new.len() - old.len() < 200, "the appended record is small");
}

#[test]
fn reads_sorts_and_searches_use_the_cache() {
    let d = dirs();
    let mut store = open(&d);
    library(&mut store);
    fs::remove_dir_all(d.data.join("log")).unwrap();
    assert_eq!(sorted(&store, SortKey::Rating, true)[0], "Dune");
    let found = titles(
        &store,
        &BookQuery {
            filter: Filter {
                text: Some("austen".into()),
                ..Filter::default()
            },
            ..BookQuery::default()
        },
    );
    assert_eq!(found, ["Emma"]);
    assert!(
        store
            .cache()
            .book(BookId(3), store.blobs())
            .unwrap()
            .is_some()
    );
}

fn highlight(
    book: u64,
    id: &str,
    text: &str,
    note: Option<&str>,
    chapter: u32,
    progress: f32,
    modified: i64,
) -> Event {
    Event::AnnotationSet {
        book: BookId(book),
        id: id.into(),
        kind: if note.is_some() {
            ryn_api::AnnotationKind::Note
        } else {
            ryn_api::AnnotationKind::Highlight
        },
        text: text.into(),
        note: note.map(str::to_owned),
        chapter_title: Some(format!("Part {chapter}")),
        chapter_index: Some(chapter),
        chapter_progress: progress,
        position: "span#kobo.1.1:0-span#kobo.1.2:5".into(),
        created: Some(Timestamp(modified)),
        modified: Some(Timestamp(modified)),
        source: "kobo".into(),
        color: if chapter == 2 {
            ryn_api::HighlightColor::Green
        } else {
            ryn_api::HighlightColor::Yellow
        },
        context: (chapter == 1).then(|| ryn_api::AnnotationContext {
            before: "Before.\n".into(),
            after: " After.¹".into(),
            notes: vec![ryn_api::Footnote {
                label: "¹".into(),
                text: "A note.".into(),
                place: Some(ryn_api::LabelPlace::After(7)),
            }],
        }),
        anchor: (chapter == 1).then(|| ryn_api::AnnotationAnchor {
            chapter: "OEBPS/text/chapter1.xhtml".into(),
            start: 8,
            end: 39,
            rules: 1,
            book_hash: "ab".repeat(32),
            before: "Before. ".into(),
            after: " After.".into(),
        }),
        location: (chapter == 1).then(|| ryn_api::AnnotationLocation {
            position: 0.25,
            print_page: Some("xii".into()),
        }),
    }
}

fn bookmark(book: u64, id: &str, offset: u32, created: i64) -> Event {
    Event::BookmarkSet {
        book: BookId(book),
        id: id.into(),
        chapter: "text/ch1.xhtml".into(),
        offset,
        title: Some("Chapter I".into()),
        text: "Two hours later".into(),
        created: Timestamp(created),
    }
}

fn bookmark_ids(store: &Store, book: u64) -> Vec<String> {
    store
        .cache()
        .book(BookId(book), store.blobs())
        .unwrap()
        .unwrap()
        .bookmarks
        .into_iter()
        .map(|b| b.id)
        .collect()
}

#[test]
fn a_bookmark_keeps_its_place_and_goes_with_its_record() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 5),
            bookmark(1, "b", 90, 2000),
            bookmark(1, "a", 10, 1000),
            // A record with the same ID replaces the bookmark.
            bookmark(1, "b", 91, 2000),
            bookmark(1, "c", 5, 3000),
            Event::BookmarkRemoved {
                book: BookId(1),
                id: "c".into(),
            },
        ])
        .unwrap();
    let marks = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap()
        .bookmarks;
    assert_eq!(
        marks,
        [
            ryn_api::Bookmark {
                id: "a".into(),
                position: ryn_api::ReadingPosition {
                    chapter: "text/ch1.xhtml".into(),
                    offset: 10,
                },
                title: Some("Chapter I".into()),
                text: "Two hours later".into(),
                created: Timestamp(1000),
            },
            ryn_api::Bookmark {
                id: "b".into(),
                position: ryn_api::ReadingPosition {
                    chapter: "text/ch1.xhtml".into(),
                    offset: 91,
                },
                title: Some("Chapter I".into()),
                text: "Two hours later".into(),
                created: Timestamp(2000),
            },
        ]
    );
}

/// The log holds the bookmarks: the cache can go at any time.
#[test]
fn bookmarks_survive_a_restart_a_rebuild_and_a_compaction() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 5),
            added(2, "Emma", "Jane Austen", 6),
            bookmark(1, "kept", 10, 1000),
            bookmark(2, "gone", 20, 1000),
            Event::BookRemoved { book: BookId(2) },
        ])
        .unwrap();
    drop(store);
    let mut store = open(&d);
    assert_eq!(bookmark_ids(&store, 1), ["kept"]);
    store.rebuild_cache().unwrap();
    assert_eq!(bookmark_ids(&store, 1), ["kept"]);
    store.compact().unwrap();
    assert_eq!(bookmark_ids(&store, 1), ["kept"]);
    let log: String = plain_segments(&store.log_root())
        .unwrap()
        .iter()
        .map(|path| std::fs::read_to_string(path).unwrap())
        .collect();
    assert!(log.contains("\"id\":\"kept\""));
    assert!(!log.contains("\"id\":\"gone\""), "{log}");
    store.rebuild_cache().unwrap();
    assert_eq!(bookmark_ids(&store, 1), ["kept"]);
}

/// The page of a comic is a place of the same record: the name of the page and its index,
/// without a chapter path and without a text.
#[test]
fn a_page_of_a_comic_keeps_its_bookmark_through_a_restart_and_a_rebuild() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "The Lantern Keeper", "Mira Okafor", 5),
            Event::BookmarkSet {
                book: BookId(1),
                id: "page".into(),
                chapter: "Issue 1/page10.jpg".into(),
                offset: 9,
                title: None,
                text: String::new(),
                created: Timestamp(1000),
            },
            Event::BookmarkSet {
                book: BookId(1),
                id: "gone".into(),
                chapter: "Issue 1/page11.jpg".into(),
                offset: 10,
                title: None,
                text: String::new(),
                created: Timestamp(2000),
            },
            Event::BookmarkRemoved {
                book: BookId(1),
                id: "gone".into(),
            },
        ])
        .unwrap();
    let marks = |store: &Store| {
        store
            .cache()
            .book(BookId(1), store.blobs())
            .unwrap()
            .unwrap()
            .bookmarks
    };
    let kept = marks(&store);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].position.chapter, "Issue 1/page10.jpg");
    assert_eq!(kept[0].position.offset, 9);
    assert_eq!(kept[0].title, None);
    assert_eq!(kept[0].text, "");
    drop(store);
    let mut store = open(&d);
    assert_eq!(marks(&store), kept);
    store.rebuild_cache().unwrap();
    assert_eq!(marks(&store), kept);
}

#[test]
fn annotations_are_kept_in_reading_order_and_can_change_or_go() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 5),
            highlight(1, "b", "Fear is the mind-killer.", None, 2, 0.5, 10),
            highlight(
                1,
                "a",
                "A beginning is a delicate time.",
                Some("Opening"),
                1,
                0.9,
                11,
            ),
            highlight(1, "c", "Later in part one.", None, 2, 0.1, 12),
        ])
        .unwrap();
    let notes = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap()
        .annotations;
    let ids: Vec<&str> = notes.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["a", "c", "b"]);
    assert_eq!(notes[0].note.as_deref(), Some("Opening"));
    let context = notes[0].context.as_ref().unwrap();
    assert_eq!(context.before, "Before.\n");
    assert_eq!(context.notes[0].text, "A note.");
    assert_eq!(notes[0].anchor.as_ref().unwrap().end, 39);
    let location = notes[0].location.as_ref().unwrap();
    assert_eq!(location.position, 0.25);
    assert_eq!(location.print_page.as_deref(), Some("xii"));
    assert_eq!(notes[1].context, None);
    assert_eq!(notes[1].anchor, None);
    // The colour and the source come back; a record without a colour is yellow.
    assert_eq!(notes[1].color, ryn_api::HighlightColor::Green);
    assert_eq!(notes[0].color, ryn_api::HighlightColor::Yellow);
    assert_eq!(notes[0].source, "kobo");
    assert_eq!(notes[1].location, None);
    let captures = store.cache().annotation_captures(BookId(1)).unwrap();
    assert_eq!(captures.keys().collect::<Vec<_>>(), ["a"]);
    assert_eq!(captures["a"].context.as_ref(), Some(context));
    assert_eq!(notes[0].chapter_title.as_deref(), Some("Part 1"));
    assert_eq!(
        store.cache().annotation_times(BookId(1)).unwrap().get("b"),
        Some(&Some(Timestamp(10)))
    );

    store
        .append(vec![
            highlight(
                1,
                "b",
                "Fear is the mind-killer.",
                Some("Litany"),
                2,
                0.5,
                20,
            ),
            Event::AnnotationRemoved {
                book: BookId(1),
                id: "c".into(),
            },
        ])
        .unwrap();
    let notes = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap()
        .annotations;
    let ids: Vec<&str> = notes.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["a", "b"]);
    assert_eq!(notes[1].note.as_deref(), Some("Litany"));
    assert_eq!(notes[1].kind, ryn_api::AnnotationKind::Note);

    drop(store);
    fs::remove_file(&d.cache).unwrap();
    let mut store = open(&d);
    assert_eq!(
        store
            .cache()
            .book(BookId(1), store.blobs())
            .unwrap()
            .unwrap()
            .annotations
            .len(),
        2
    );
    store
        .append(vec![Event::BookRemoved { book: BookId(1) }])
        .unwrap();
    store.compact().unwrap();
    for (path, (bytes, _)) in snapshot(&d.data) {
        assert!(
            !String::from_utf8_lossy(&bytes).contains("mind-killer"),
            "{}",
            path.display()
        );
    }
    assert!(
        store
            .cache()
            .annotation_times(BookId(1))
            .unwrap()
            .is_empty()
    );
}

/// A device record changes no book. Compaction of a removed book in the same segment
/// keeps it.
#[test]
fn compaction_keeps_device_records() {
    let d = dirs();
    let mut store = open(&d);
    let key = "kobo:6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d";
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 5),
            Event::DeviceRegistered {
                key: key.into(),
                model: Some("Kobo Libra Colour".into()),
                volume: "KOBOeReader".into(),
                first_seen: Timestamp(7),
            },
            Event::DevicePathSet {
                book: BookId(1),
                device: key.into(),
                path: Some("Books/Dune.kepub.epub".into()),
            },
            Event::BookRemoved { book: BookId(1) },
        ])
        .unwrap();
    let report = store.compact().unwrap();
    assert_eq!(report.books_purged, 1);
    let device = store.cache().registered_device(key).unwrap().unwrap();
    assert_eq!(device.volume, "KOBOeReader");
    assert_eq!(store.cache().device_paths(key).unwrap(), []);
}

/// The devices of a library: their names, their book counts, and their syncs. A
/// forgotten device leaves the cache, and its next sync registers it again.
#[test]
fn devices_have_names_book_counts_and_syncs_until_they_are_forgotten() {
    let d = dirs();
    let mut store = open(&d);
    let key = "kobo:6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d";
    let other = "kobo:0e1f2a3b-4c5d-4f5a-9c7d-6f1d2c3a8b4e";
    let registered = |key: &str, at: i64| Event::DeviceRegistered {
        key: key.into(),
        model: Some("Kobo Clara 2E".into()),
        volume: "KOBOeReader".into(),
        first_seen: Timestamp(at),
    };
    let path = |book: u64, key: &str| Event::DevicePathSet {
        book: BookId(book),
        device: key.into(),
        path: Some(format!("Books/{book}.kepub.epub")),
    };
    let synced = |peer: &str, at: i64, changes: u32| Event::SyncApplied {
        peer: peer.into(),
        direction: Some(SyncDirection::FromDevice),
        changes,
        unticked: 1,
        left_out: 2,
        at: Timestamp(at),
    };
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 5),
            added(2, "Emma", "Jane Austen", 5),
            added(3, "Kim", "Rudyard Kipling", 5),
            registered(key, 7),
            registered(other, 8),
            path(1, key),
            path(2, key),
            path(3, key),
            path(1, other),
            Event::BookRemoved { book: BookId(3) },
            synced(key, 10, 4),
            synced(key, 20, 11),
            synced("service:goodreads", 30, 3),
            Event::DeviceRenamed {
                key: key.into(),
                name: Some("Bedside Kobo".into()),
            },
        ])
        .unwrap();
    let cache = store.cache();
    let devices = cache.registered_devices().unwrap();
    assert_eq!(devices.len(), 2);
    assert_eq!(devices[0].key, key);
    assert_eq!(devices[0].name.as_deref(), Some("Bedside Kobo"));
    assert_eq!(devices[1].name, None);
    assert_eq!(cache.device_book_count(key).unwrap(), 2);
    assert_eq!(cache.last_sync(key).unwrap(), Some(Timestamp(20)));
    assert_eq!(cache.last_sync(other).unwrap(), None);
    let recent = cache.recent_syncs(2).unwrap();
    assert_eq!(recent.len(), 2);
    assert_eq!(recent[0].peer, "service:goodreads");
    assert_eq!(recent[1].changes, 11);
    assert_eq!(recent[1].direction, Some(SyncDirection::FromDevice));
    assert_eq!((recent[1].unticked, recent[1].left_out), (1, 2));
    assert_eq!(
        cache.book_device_paths(BookId(1)).unwrap(),
        vec![
            (other.to_owned(), "Books/1.kepub.epub".to_owned()),
            (key.to_owned(), "Books/1.kepub.epub".to_owned()),
        ]
    );
    store
        .append(vec![Event::DeviceRenamed {
            key: key.into(),
            name: None,
        }])
        .unwrap();
    assert_eq!(store.cache().registered_devices().unwrap()[0].name, None);
    store
        .append(vec![Event::DeviceForgotten { key: key.into() }])
        .unwrap();
    let cache = store.cache();
    assert_eq!(cache.registered_device(key).unwrap(), None);
    assert_eq!(cache.device_paths(key).unwrap(), []);
    assert_eq!(cache.last_sync(key).unwrap(), None);
    assert_eq!(cache.registered_devices().unwrap().len(), 1);
    store.append(vec![registered(key, 50)]).unwrap();
    let again = store.cache().registered_device(key).unwrap().unwrap();
    assert_eq!(again.first_seen, Timestamp(50));
    drop(store);
    std::fs::remove_file(&d.cache).unwrap();
    let store = open(&d);
    assert_eq!(store.cache().registered_devices().unwrap().len(), 2);
    assert_eq!(store.cache().last_sync(key).unwrap(), None);
}

#[test]
fn a_comic_is_readable_filters_as_a_comic_and_never_converts() {
    let d = dirs();
    let mut store = open(&d);
    let cbz = store.put_blob_bytes(b"cbz comic", "cbz").unwrap();
    let cbt = store.put_blob_bytes(b"cbt comic", "cbt").unwrap();
    let mobi = store.put_blob_bytes(b"mobi book", "mobi").unwrap();
    let format = |book: u64, format: Format, blob: &BlobRef| Event::FormatAdded {
        book: BookId(book),
        format,
        blob: blob.clone(),
        size: 9,
        original_name: None,
    };
    store
        .append(vec![
            added(1, "Saga", "Brian K. Vaughan", 5),
            format(1, Format::Cbz, &cbz),
            added(2, "Akira", "Katsuhiro Otomo", 6),
            format(2, Format::Cbt, &cbt),
            added(3, "Dune", "Frank Herbert", 7),
            format(3, Format::Mobi, &mobi),
        ])
        .unwrap();
    let rows = store
        .cache()
        .list_books(&BookQuery::default(), store.blobs())
        .unwrap();
    let readable = |id: u64| rows.iter().find(|r| r.id == BookId(id)).unwrap().readable;
    assert!(readable(1) && readable(2) && !readable(3));
    let with = |kind| {
        titles(
            &store,
            &BookQuery {
                filter: Filter {
                    kind: Some(kind),
                    ..Filter::default()
                },
                sort: SortKey::Title,
                descending: false,
                group_series: false,
            },
        )
    };
    assert_eq!(with(BookKind::Comic), ["Akira", "Saga"]);
    assert_eq!(with(BookKind::Ebook), ["Dune"]);
    // Each kind counts the books of the other filters, not of its own filter.
    let facets = store
        .cache()
        .facets_for(&Filter {
            kind: Some(BookKind::Comic),
            author: Some("Frank Herbert".into()),
            ..Filter::default()
        })
        .unwrap();
    assert_eq!(facets.kinds, [(BookKind::Ebook, 1)]);
    let facets = store.cache().facets().unwrap();
    assert_eq!(facets.kinds, [(BookKind::Comic, 2), (BookKind::Ebook, 1)]);
    assert_eq!(
        store.cache().files_to_convert(1).unwrap(),
        vec![(BookId(3), Format::Mobi, mobi)]
    );
}

#[test]
fn a_converted_epub_joins_the_file_group_of_its_original() {
    let d = dirs();
    let mut store = open(&d);
    let mobi = store.put_blob_bytes(b"mobi book", "mobi").unwrap();
    let pdf = store.put_blob_bytes(b"pdf book", "pdf").unwrap();
    let epub = store.put_blob_bytes(b"converted", "epub").unwrap();
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 5),
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Mobi,
                blob: mobi.clone(),
                size: 9,
                original_name: Some("Dune.mobi".into()),
            },
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Pdf,
                blob: pdf.clone(),
                size: 8,
                original_name: None,
            },
        ])
        .unwrap();
    assert_eq!(
        store.cache().files_to_convert(1).unwrap(),
        vec![
            (BookId(1), Format::Mobi, mobi.clone()),
            (BookId(1), Format::Pdf, pdf.clone())
        ]
    );
    let row = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap()
        .row;
    assert!(!row.readable);
    store
        .append(vec![Event::ConversionAdded {
            book: BookId(1),
            source: mobi.clone(),
            blob: epub.clone(),
            size: 9,
            converter: 1,
            notes: Vec::new(),
        }])
        .unwrap();
    let detail = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap();
    assert!(detail.row.readable);
    assert_eq!(detail.row.formats, [Format::Mobi, Format::Pdf]);
    let reading = detail.reading_epub().unwrap();
    assert_eq!(reading.content_hash, epub.hash);
    assert_eq!(reading.converted_from.as_deref(), Some(mobi.hash.as_str()));
    assert_eq!(detail.converted_original().unwrap().format, Format::Mobi);
    assert_eq!(
        detail.file_group_hashes(),
        [epub.hash.as_str(), mobi.hash.as_str()]
    );
    assert_eq!(
        store.cache().files_to_convert(1).unwrap(),
        vec![(BookId(1), Format::Pdf, pdf.clone())]
    );
    // A file equal to the converted EPUB is a duplicate of the book.
    assert_eq!(
        store.cache().book_with_blob(&epub).unwrap(),
        Some(BookId(1))
    );
    drop(store);
    fs::remove_file(&d.cache).unwrap();
    let mut store = open(&d);
    let detail = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap();
    assert_eq!(detail.files.len(), 3);
    // Removing the original removes its conversion from the group.
    store
        .append(vec![Event::FormatRemoved {
            book: BookId(1),
            format: Format::Mobi,
        }])
        .unwrap();
    let detail = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap();
    assert_eq!(detail.files.len(), 1);
    assert!(detail.reading_epub().is_none());
}

#[test]
fn a_failed_conversion_is_tried_again_by_a_newer_converter_only() {
    let d = dirs();
    let mut store = open(&d);
    let mobi = store.put_blob_bytes(b"broken", "mobi").unwrap();
    store
        .append(vec![
            added(1, "Broken", "Someone", 5),
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Mobi,
                blob: mobi.clone(),
                size: 6,
                original_name: None,
            },
            Event::ConversionFailed {
                book: BookId(1),
                source: mobi.clone(),
                converter: 1,
                reason: ryn_api::conversion::ConversionFailure::Damaged,
            },
        ])
        .unwrap();
    assert_eq!(store.cache().files_to_convert(1).unwrap(), []);
    assert_eq!(store.cache().files_to_convert(2).unwrap().len(), 1);
    assert_eq!(
        store.cache().conversion_failure(BookId(1), &mobi).unwrap(),
        Some(ryn_api::conversion::ConversionFailure::Damaged)
    );
    let detail = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap();
    assert_eq!(detail.files.len(), 1);
    assert!(!detail.row.readable);
}

#[test]
fn compaction_without_removed_books_writes_nothing() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    let before = snapshot(&d.data);
    assert_eq!(store.compact().unwrap(), CompactReport::default());
    assert_eq!(snapshot(&d.data), before);
}

fn library(store: &mut Store) {
    let mut events = vec![
        added(1, "Dune", "Frank Herbert", 100),
        added(2, "Emma", "Jane Austen", 300),
        added(3, "அறம்", "ஜெயமோகன்", 200),
        added(4, "Children of Dune", "Frank Herbert", 400),
    ];
    events.extend([
        Event::RatingSet {
            book: BookId(1),
            rating: Some(10),
            at: Timestamp(1),
        },
        Event::RatingSet {
            book: BookId(2),
            rating: Some(6),
            at: Timestamp(1),
        },
        Event::ProgressRecorded {
            book: BookId(1),
            percent: 100.0,
            at: Timestamp(5_000),
            source: None,
        },
        Event::ProgressRecorded {
            book: BookId(3),
            percent: 40.0,
            at: Timestamp(9_000),
            source: None,
        },
        Event::StatusSet {
            book: BookId(1),
            status: Some(ReadingStatus::Read),
        },
        Event::StatusSet {
            book: BookId(3),
            status: Some(ReadingStatus::CurrentlyReading),
        },
        Event::ShelfAdded {
            book: BookId(1),
            shelf: "favorites".into(),
        },
        Event::ShelfAdded {
            book: BookId(3),
            shelf: "owned".into(),
        },
        Event::LanguagesSet {
            book: BookId(3),
            languages: vec!["tam".into()],
        },
        Event::LanguagesSet {
            book: BookId(1),
            languages: vec!["eng".into()],
        },
        Event::SeriesSet {
            book: BookId(1),
            series: Some(ryn_api::SeriesRef {
                name: "Dune".into(),
                index: 1.0,
            }),
        },
        Event::SeriesSet {
            book: BookId(4),
            series: Some(ryn_api::SeriesRef {
                name: "Dune".into(),
                index: 2.0,
            }),
        },
    ]);
    store.append(events).unwrap();
}

fn sorted(store: &Store, sort: SortKey, descending: bool) -> Vec<String> {
    titles(
        store,
        &BookQuery {
            sort,
            descending,
            filter: Filter::default(),
            group_series: false,
        },
    )
}

/// Books by the authors of `LibrarySortAuthor.dc.html`, and books without an author.
fn authors_library(store: &mut Store) {
    let mut events = Vec::new();
    for (id, (title, author)) in [
        ("Station Eleven", "Emily St. John Mandel"),
        ("Jane Eyre", "Charlotte Brontë"),
        ("Persuasion", "Jane Austen"),
        ("Frankenstein", "Mary Shelley"),
        ("Middlemarch", "George Eliot"),
        ("Emma", "Austen, Jane"),
    ]
    .into_iter()
    .enumerate()
    {
        events.push(added(id as u64 + 1, title, author, id as i64));
    }
    events.push(Event::BookAdded {
        book: BookId(7),
        title: "Beowulf".into(),
        authors: Vec::new(),
        added_at: Timestamp(7),
    });
    store.append(events).unwrap();
}

#[test]
fn author_sorts_by_the_last_name_and_books_without_an_author_come_last_in_both_orders() {
    let d = dirs();
    let mut store = open(&d);
    authors_library(&mut store);
    assert_eq!(
        sorted(&store, SortKey::Author, false),
        [
            "Emma",
            "Persuasion",
            "Jane Eyre",
            "Middlemarch",
            "Station Eleven",
            "Frankenstein",
            "Beowulf"
        ]
    );
    assert_eq!(
        sorted(&store, SortKey::Author, true),
        [
            "Frankenstein",
            "Station Eleven",
            "Middlemarch",
            "Jane Eyre",
            "Emma",
            "Persuasion",
            "Beowulf"
        ]
    );
}

#[test]
fn the_first_author_decides_and_a_change_of_the_authors_moves_the_book() {
    let d = dirs();
    let mut store = open(&d);
    authors_library(&mut store);
    store
        .append(vec![Event::AuthorsSet {
            book: BookId(5),
            authors: vec!["Andy Weir".into(), "Jane Austen".into()],
        }])
        .unwrap();
    let order = sorted(&store, SortKey::Author, false);
    assert_eq!(order[5], "Middlemarch", "{order:?}");
    store
        .append(vec![Event::AuthorsSet {
            book: BookId(5),
            authors: Vec::new(),
        }])
        .unwrap();
    let order = sorted(&store, SortKey::Author, false);
    assert_eq!(order.len(), 7);
    assert_eq!(order[5..], ["Beowulf", "Middlemarch"], "{order:?}");
}

#[test]
fn a_rebuild_of_the_cache_makes_the_author_keys_again() {
    let d = dirs();
    let mut store = open(&d);
    authors_library(&mut store);
    let before = sorted(&store, SortKey::Author, false);
    store.rebuild_cache().unwrap();
    assert_eq!(sorted(&store, SortKey::Author, false), before);
}

#[test]
fn tags_filter_by_any_of_the_chosen_tags_and_their_counts_follow_the_other_filters() {
    let d = dirs();
    let mut store = open(&d);
    library(&mut store);
    store
        .append(vec![
            Event::TagsSet {
                book: BookId(1),
                tags: vec!["Reread".into(), "Sand".into()],
            },
            Event::TagsSet {
                book: BookId(2),
                tags: vec!["Reread".into()],
            },
            Event::TagsSet {
                book: BookId(3),
                tags: vec!["Gift from Mum".into()],
            },
        ])
        .unwrap();
    let with = |tags: &[&str]| {
        titles(
            &store,
            &BookQuery {
                filter: Filter {
                    tags: tags.iter().map(|t| t.to_string()).collect(),
                    ..Filter::default()
                },
                sort: SortKey::Title,
                descending: false,
                group_series: false,
            },
        )
    };
    assert_eq!(with(&["Sand"]), ["Dune"]);
    assert_eq!(with(&["Sand", "Gift from Mum"]), ["Dune", "அறம்"]);
    assert!(with(&["sand"]).is_empty(), "a tag matches as it is written");
    let count = |facets: &ryn_api::Facets, tag: &str| {
        facets
            .tags
            .iter()
            .find(|t| t.value == tag)
            .map_or(0, |t| t.count)
    };
    let all = store.cache().facets().unwrap();
    assert_eq!(count(&all, "Reread"), 2);
    assert_eq!(store.cache().tag_facets().unwrap(), all.tags);
    // The status filter narrows the counts of the tags; the chosen tags do not.
    let read = store
        .cache()
        .facets_for(&Filter {
            status: Some(StatusFilter::Is(ReadingStatus::Read)),
            tags: vec!["Sand".into()],
            ..Filter::default()
        })
        .unwrap();
    assert_eq!(count(&read, "Reread"), 1);
    assert_eq!(count(&read, "Gift from Mum"), 0);
    assert_eq!(read.total, 1);
}

#[test]
fn the_version_of_the_labels_keeps_while_the_reader_reads() {
    let d = dirs();
    let mut store = open(&d);
    library(&mut store);
    let before = store.labels_version();
    store
        .append(vec![Event::ProgressRecorded {
            book: BookId(1),
            percent: 50.0,
            at: Timestamp(10_000),
            source: None,
        }])
        .unwrap();
    assert_eq!(store.labels_version(), before);
    store
        .append(vec![Event::TagsSet {
            book: BookId(1),
            tags: vec!["Sand".into()],
        }])
        .unwrap();
    assert_ne!(store.labels_version(), before);
}

#[test]
fn a_filter_gives_the_ids_of_its_books() {
    let d = dirs();
    let mut store = open(&d);
    library(&mut store);
    let mut ids = store
        .cache()
        .book_ids(&Filter {
            author: Some("Frank Herbert".into()),
            ..Filter::default()
        })
        .unwrap();
    ids.sort();
    assert_eq!(ids, [BookId(1), BookId(4)]);
}

#[test]
fn sorts_put_books_without_a_value_last() {
    let d = dirs();
    let mut store = open(&d);
    library(&mut store);
    assert_eq!(
        sorted(&store, SortKey::DateAdded, true),
        ["Children of Dune", "Emma", "அறம்", "Dune"]
    );
    assert_eq!(
        sorted(&store, SortKey::Rating, true),
        ["Dune", "Emma", "Children of Dune", "அறம்"]
    );
    assert_eq!(
        sorted(&store, SortKey::LastRead, true),
        ["அறம்", "Dune", "Children of Dune", "Emma"]
    );
    assert_eq!(
        sorted(&store, SortKey::PercentRead, false),
        ["அறம்", "Dune", "Children of Dune", "Emma"]
    );
}

/// "Recent" sorts by the later of the date added and the last read: a new book that was
/// never read stands between the books read before and after it came in.
#[test]
fn the_recent_sort_takes_the_later_of_added_and_last_read() {
    let d = dirs();
    let mut store = open(&d);
    library(&mut store);
    store
        .append(vec![added(5, "Middlemarch", "George Eliot", 6_000)])
        .unwrap();
    assert_eq!(
        sorted(&store, SortKey::Recent, true),
        ["அறம்", "Middlemarch", "Dune", "Children of Dune", "Emma"]
    );
    assert_eq!(
        sorted(&store, SortKey::Recent, false),
        ["Emma", "Children of Dune", "Dune", "Middlemarch", "அறம்"]
    );
    // Under "Last read", the book that was never read comes last.
    assert_eq!(
        sorted(&store, SortKey::LastRead, true)
            .last()
            .map(String::as_str),
        Some("Middlemarch")
    );
}

#[test]
fn filters_narrow_the_list() {
    let d = dirs();
    let mut store = open(&d);
    library(&mut store);
    let with = |filter: Filter| {
        titles(
            &store,
            &BookQuery {
                filter,
                sort: SortKey::Title,
                descending: false,
                group_series: false,
            },
        )
    };
    assert_eq!(
        with(Filter {
            status: Some(StatusFilter::Is(ReadingStatus::Read)),
            ..Filter::default()
        }),
        ["Dune"]
    );
    assert_eq!(
        with(Filter {
            status: Some(StatusFilter::NoStatus),
            ..Filter::default()
        }),
        ["Children of Dune", "Emma"]
    );
    assert_eq!(
        with(Filter {
            shelf: Some("owned".into()),
            ..Filter::default()
        }),
        ["அறம்"]
    );
    assert_eq!(
        with(Filter {
            author: Some("Frank Herbert".into()),
            ..Filter::default()
        }),
        ["Children of Dune", "Dune"]
    );
    assert_eq!(
        with(Filter {
            series: Some("Dune".into()),
            ..Filter::default()
        }),
        ["Children of Dune", "Dune"]
    );
    assert_eq!(
        with(Filter {
            language: Some("tam".into()),
            ..Filter::default()
        }),
        ["அறம்"]
    );
    assert_eq!(
        with(Filter {
            text: Some("ஜெய".into()),
            ..Filter::default()
        }),
        ["அறம்"]
    );
    assert_eq!(
        with(Filter {
            text: Some("AUSTEN".into()),
            ..Filter::default()
        }),
        ["Emma"]
    );
    let facets = store.cache().facets().unwrap();
    assert_eq!(
        facets.statuses,
        [
            (ReadingStatus::CurrentlyReading, 1),
            (ReadingStatus::Read, 1)
        ]
    );
    assert_eq!(facets.authors.len(), 3);
    assert_eq!(facets.series[0].count, 2);
}

#[test]
fn the_search_text_also_matches_the_series() {
    let d = dirs();
    let mut store = open(&d);
    library(&mut store);
    store
        .append(vec![
            added(5, "Foundation and Empire", "Isaac Asimov", 500),
            Event::SeriesSet {
                book: BookId(5),
                series: Some(ryn_api::SeriesRef {
                    name: "The Galactic Empire".into(),
                    index: 2.0,
                }),
            },
        ])
        .unwrap();
    let search = |store: &Store, text: &str| {
        titles(
            store,
            &BookQuery {
                filter: Filter {
                    text: Some(text.into()),
                    ..Filter::default()
                },
                sort: SortKey::Title,
                descending: false,
                group_series: false,
            },
        )
    };
    assert_eq!(search(&store, "galactic"), ["Foundation and Empire"]);
    store
        .append(vec![Event::SeriesSet {
            book: BookId(5),
            series: None,
        }])
        .unwrap();
    assert!(search(&store, "galactic").is_empty());
    assert_eq!(search(&store, "asimov"), ["Foundation and Empire"]);
}

#[test]
fn shelves_and_authors_filter_by_any_of_the_chosen_values() {
    let d = dirs();
    let mut store = open(&d);
    library(&mut store);
    let with = |filter: Filter| {
        titles(
            &store,
            &BookQuery {
                filter,
                sort: SortKey::Title,
                descending: false,
                group_series: false,
            },
        )
    };
    assert_eq!(
        with(Filter {
            shelves: vec!["favorites".into(), "owned".into()],
            ..Filter::default()
        }),
        ["Dune", "அறம்"]
    );
    assert_eq!(
        with(Filter {
            authors: vec!["Jane Austen".into(), "ஜெயமோகன்".into()],
            ..Filter::default()
        }),
        ["Emma", "அறம்"]
    );
    // The single value joins the chosen values.
    assert_eq!(
        with(Filter {
            author: Some("Frank Herbert".into()),
            authors: vec!["Jane Austen".into()],
            ..Filter::default()
        }),
        ["Children of Dune", "Dune", "Emma"]
    );
    // Shelves and authors narrow each other.
    assert_eq!(
        with(Filter {
            shelves: vec!["favorites".into(), "owned".into()],
            authors: vec!["Frank Herbert".into()],
            ..Filter::default()
        }),
        ["Dune"]
    );
}

#[test]
fn the_facets_of_a_query_count_each_value_under_the_other_filters() {
    let d = dirs();
    let mut store = open(&d);
    library(&mut store);
    // Frank Herbert: Dune (read, favorites) and Children of Dune (no status).
    let facets = store
        .cache()
        .facets_for(&Filter {
            author: Some("Frank Herbert".into()),
            status: Some(StatusFilter::Is(ReadingStatus::Read)),
            ..Filter::default()
        })
        .unwrap();
    // The status counts follow the author, not the status.
    assert_eq!(facets.total, 2);
    assert_eq!(facets.statuses, [(ReadingStatus::Read, 1)]);
    // The author counts follow the status, not the author.
    assert_eq!(
        facets.authors,
        [FacetValue {
            value: "Frank Herbert".into(),
            count: 1
        }]
    );
    assert_eq!(
        facets.shelves,
        [FacetValue {
            value: "favorites".into(),
            count: 1
        }]
    );
    assert_eq!(
        store.cache().facets_for(&Filter::default()).unwrap(),
        store.cache().facets().unwrap()
    );
    // The text and "only highlighted" narrow every count.
    let facets = store
        .cache()
        .facets_for(&Filter {
            text: Some("emma".into()),
            ..Filter::default()
        })
        .unwrap();
    assert_eq!(facets.total, 1);
    assert_eq!(facets.authors.len(), 1);
    assert!(facets.statuses.is_empty());
}

#[test]
fn sorted_and_filtered_queries_on_a_large_library_are_fast() {
    let d = dirs();
    let mut store = open(&d);
    let mut events = Vec::new();
    for id in 1..=5000u64 {
        events.push(added(
            id,
            &format!("Book {id}"),
            &format!("Author {}", id % 300),
            id as i64,
        ));
        events.push(Event::RatingSet {
            book: BookId(id),
            rating: Some((id % 10 + 1) as u8),
            at: Timestamp(1),
        });
        events.push(Event::ShelfAdded {
            book: BookId(id),
            shelf: if id % 2 == 0 { "owned" } else { "favorites" }.into(),
        });
    }
    store.append(events).unwrap();
    // The CPU time (`ryn_test_rules::cpu::measure`): the load of other processes does not
    // move it, and it counts the helper threads of a list of 2,000 books or more.
    let ((), elapsed) = ryn_test_rules::cpu::measure(|| {
        for sort in SortKey::ALL {
            let rows = store
                .cache()
                .list_books(
                    &BookQuery {
                        sort,
                        descending: true,
                        group_series: false,
                        filter: Filter {
                            shelf: Some("owned".into()),
                            text: Some("author 1".into()),
                            ..Filter::default()
                        },
                    },
                    store.blobs(),
                )
                .unwrap();
            assert!(!rows.is_empty());
        }
    });
    eprintln!("five queries took {elapsed:?}");
    assert!(elapsed.as_millis() < 1000, "five queries took {elapsed:?}");
}

/// The 3D library reads a library without a query for each book.
#[test]
fn the_3d_library_of_a_large_library_is_fast() {
    let d = dirs();
    let mut store = open(&d);
    let mut events = Vec::new();
    for id in 1..=10_000u64 {
        let book = BookId(id);
        events.push(added(
            id,
            &format!("Book {id}"),
            &format!("Author {}", id % 2500),
            id as i64,
        ));
        events.push(Event::GenresSet {
            book,
            genres: vec!["Fantasy".into(), "Fiction".into(), "Magic".into()],
        });
        events.push(Event::TagsSet {
            book,
            tags: vec!["Novela".into(), "Fantasía".into()],
        });
    }
    store.append(events).unwrap();
    // The CPU time (`ryn_test_rules::cpu::measure`): the time of the clock took 318 ms and
    // 352 ms in 2 of 4 gates of 2026-12-18 under the load of the build server. 20 runs
    // beside a cold release build took 74 to 121 ms of CPU time.
    let (rows, elapsed) = ryn_test_rules::cpu::measure(|| store.cache().library_3d_rows().unwrap());
    eprintln!("the 3D rows of 10,000 books took {elapsed:?}");
    assert_eq!(rows.len(), 10_000);
    assert_eq!(rows[9_999].tags, ["Novela", "Fantasía"]);
    assert_eq!(rows[9_999].authors, ["Author 0"]);
    assert!(elapsed.as_millis() < 250, "the query took {elapsed:?}");
}

/// A filter by language, author, or shelf reads the books of that value once. A
/// correlated scan of the value's index for each book took 300 ms with 10,000 books.
#[test]
fn a_filter_of_a_large_library_reads_each_value_once() {
    let d = dirs();
    let mut store = open(&d);
    let mut events = Vec::new();
    for i in 0..10_000u64 {
        let book = BookId(i + 1);
        events.push(added(
            i + 1,
            &format!("Book {i}"),
            &format!("Author {}", i % 3000),
            i as i64,
        ));
        let lang = if i % 25 == 0 { "deu" } else { "eng" };
        events.push(Event::LanguagesSet {
            book,
            languages: vec![lang.into()],
        });
        if i % 10 == 0 {
            events.push(Event::ShelfAdded {
                book,
                shelf: "classics".into(),
            });
        }
    }
    store.append(events).unwrap();
    let count = |filter: Filter| {
        let query = BookQuery {
            filter,
            ..BookQuery::default()
        };
        // The CPU time (`ryn_test_rules::cpu::measure`): the load of other processes does
        // not move it.
        let (rows, took) = ryn_test_rules::cpu::measure(|| {
            store.cache().list_books(&query, store.blobs()).unwrap()
        });
        (rows.len(), took)
    };
    let (deu, deu_time) = count(Filter {
        language: Some("deu".into()),
        ..Filter::default()
    });
    let (author, author_time) = count(Filter {
        author: Some("Author 7".into()),
        ..Filter::default()
    });
    let (shelf, shelf_time) = count(Filter {
        shelf: Some("classics".into()),
        ..Filter::default()
    });
    assert_eq!((deu, author, shelf), (400, 4, 1000));
    eprintln!("the filters took {deu_time:?}, {author_time:?}, and {shelf_time:?}");
    for time in [deu_time, author_time, shelf_time] {
        assert!(time.as_millis() < 100, "a filter took {time:?}");
    }
}

fn search(store: &Store, text: &str) -> Vec<String> {
    titles(
        store,
        &BookQuery {
            filter: Filter {
                text: Some(text.into()),
                ..Filter::default()
            },
            sort: SortKey::Title,
            descending: false,
            group_series: false,
        },
    )
}

#[test]
fn the_search_ignores_case_in_every_script() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Éloge de l'ombre", "Jun'ichirō Tanizaki", 1),
            added(2, "Война и мир", "Лев Толстой", 2),
            added(3, "ΟΔΥΣΣΕΥΣ", "Όμηρος", 3),
            Event::SeriesSet {
                book: BookId(2),
                series: Some(ryn_api::SeriesRef {
                    name: "Эпопея".into(),
                    index: 1.0,
                }),
            },
        ])
        .unwrap();
    for text in ["Éloge", "éloge", "ÉLOGE", "TANIZAKI", "jun'ichirō"] {
        assert_eq!(search(&store, text), ["Éloge de l'ombre"], "{text}");
    }
    for text in ["ВОЙНА", "война", "ТОЛСТОЙ", "эпопея", "ЭПОПЕЯ"] {
        assert_eq!(search(&store, text), ["Война и мир"], "{text}");
    }
    // A final sigma matches a capital sigma and a medial sigma.
    for text in ["οδυσσευς", "ΟΔΥΣΣΕΥΣ", "Οδυσσευσ", "όμηρος", "ΌΜΗΡΟΣ"]
    {
        assert_eq!(search(&store, text), ["ΟΔΥΣΣΕΥΣ"], "{text}");
    }
}

/// A cache of another schema version can hold another search text. The open
/// rebuilds it, so the library finds its books without an action of the user.
#[test]
fn a_cache_of_another_version_gets_the_search_text_again() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Éloge de l'ombre", "Tanizaki", 1)])
        .unwrap();
    drop(store);
    // A search text of SQLite `lower()`, which folds only ASCII letters.
    let conn = rusqlite::Connection::open(&d.cache).unwrap();
    conn.execute("UPDATE books SET search = lower(title)", [])
        .unwrap();
    conn.pragma_update(None, "user_version", 19).unwrap();
    drop(conn);
    let store = open(&d);
    assert_eq!(search(&store, "éloge"), ["Éloge de l'ombre"]);
}

/// The library search ignores accents: "Bronte" finds "Brontë", and "Brontë" finds
/// "Bronte".
#[test]
fn the_search_ignores_accents() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Jane Eyre", "Charlotte Brontë", 1),
            added(2, "Éloge de l'ombre", "Jun'ichirō Tanizaki", 2),
            added(3, "Wuthering Heights", "Emily Bronte", 3),
            added(4, "Die Straße", "Søren Ångström", 4),
        ])
        .unwrap();
    for text in ["bronte", "BRONTË", "Brontë"] {
        assert_eq!(
            search(&store, text),
            ["Jane Eyre", "Wuthering Heights"],
            "{text}"
        );
    }
    for text in ["eloge", "ELOGE", "jun'ichiro", "Jun’ichiro"] {
        assert_eq!(search(&store, text), ["Éloge de l'ombre"], "{text}");
    }
    // Punctuation still counts.
    assert!(search(&store, "junichiro").is_empty());
    for text in ["strasse", "soren", "angstrom"] {
        assert_eq!(search(&store, text), ["Die Straße"], "{text}");
    }
}

/// Each word of the search must be in the title, an author, or the series, in any order:
/// "herbert dune" finds "Dune" by Frank Herbert.
#[test]
fn each_word_of_the_search_matches_in_any_order() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 1),
            added(2, "Emma", "Jane Austen", 2),
            added(3, "Jane Eyre", "Charlotte Brontë", 3),
            added(4, "Foundation and Empire", "Isaac Asimov", 4),
            Event::SeriesSet {
                book: BookId(4),
                series: Some(ryn_api::SeriesRef {
                    name: "The Galactic Empire".into(),
                    index: 2.0,
                }),
            },
        ])
        .unwrap();
    for text in [
        "herbert dune",
        "DUNE Herbert",
        "  dune   frank  ",
        "herb du",
    ] {
        assert_eq!(search(&store, text), ["Dune"], "{text}");
    }
    assert!(search(&store, "herbert emma").is_empty());
    assert_eq!(search(&store, "Bronte"), ["Jane Eyre"]);
    assert_eq!(search(&store, "eyre bronte"), ["Jane Eyre"]);
    // Each word can match in another field: a word of the series counts.
    assert_eq!(search(&store, "galactic asimov"), ["Foundation and Empire"]);
    assert_eq!(search(&store, "jane"), ["Emma", "Jane Eyre"]);
    // The counts follow the same rule.
    let facets = store
        .cache()
        .facets_for(&Filter {
            text: Some("herbert dune".into()),
            ..Filter::default()
        })
        .unwrap();
    assert_eq!(facets.total, 1);
    assert_eq!(facets.authors.len(), 1);
}

/// A cache of the version before the search ignored accents keeps the search text
/// with its accents. The open rebuilds it, so "bronte" finds "Brontë" at once.
#[test]
fn a_cache_with_the_accents_in_its_search_text_gets_it_again() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Jane Eyre", "Charlotte Brontë", 1)])
        .unwrap();
    drop(store);
    // The search text of version 34: lower case, with the accents.
    let conn = rusqlite::Connection::open(&d.cache).unwrap();
    conn.execute(
        "UPDATE books SET search = 'jane eyre charlotte brontë '",
        [],
    )
    .unwrap();
    conn.pragma_update(None, "user_version", 34).unwrap();
    drop(conn);
    let store = open(&d);
    assert_eq!(search(&store, "bronte"), ["Jane Eyre"]);
}

/// Compaction and a rebuild of the cache keep the highest book ID, so a new
/// book never takes the ID of a removed book.
#[test]
fn a_new_book_never_takes_the_id_of_a_compacted_book() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 1),
            added(2, "Emma", "Jane Austen", 2),
        ])
        .unwrap();
    store
        .append(vec![Event::BookRemoved { book: BookId(2) }])
        .unwrap();
    store.compact().unwrap();
    assert_eq!(store.next_book_id().unwrap(), BookId(3));
    for (path, (bytes, _)) in snapshot(&d.data) {
        assert!(
            !String::from_utf8_lossy(&bytes).contains("Emma"),
            "{} still holds the removed book",
            path.display()
        );
    }
    assert_eq!(store.compact().unwrap(), CompactReport::default());
    drop(store);
    fs::remove_file(&d.cache).unwrap();
    let mut store = open(&d);
    assert_eq!(store.next_book_id().unwrap(), BookId(3));
    assert_eq!(all_titles(&store), ["Dune"]);
}

#[test]
fn a_compacted_empty_library_still_had_books() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune", "Frank Herbert", 1),
            added(2, "Emma", "Jane Austen", 2),
        ])
        .unwrap();
    store
        .append(vec![
            Event::BookRemoved { book: BookId(1) },
            Event::BookRemoved { book: BookId(2) },
        ])
        .unwrap();
    // A record of another kind is the last of the log.
    store
        .append(vec![Event::DeviceRegistered {
            key: "kobo:1".into(),
            model: None,
            volume: "KOBOeReader".into(),
            first_seen: Timestamp(9),
        }])
        .unwrap();
    store.compact().unwrap();
    assert!(all_titles(&store).is_empty());
    assert_eq!(store.cache().max_book_id().unwrap(), 2);
    drop(store);
    fs::remove_file(&d.cache).unwrap();
    let store = open(&d);
    assert_eq!(store.cache().max_book_id().unwrap(), 2);
}

/// A write that fails partway leaves no broken line inside a segment.
#[test]
fn a_failed_log_write_leaves_the_log_readable() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    store.writer.inject(crate::log::Faults {
        write_bytes: Some(30),
        ..Default::default()
    });
    assert!(
        store
            .append(vec![added(2, "Emma", "Jane Austen", 6)])
            .is_err()
    );
    store
        .append(vec![added(3, "Frankenstein", "Mary Shelley", 7)])
        .unwrap();
    assert_eq!(all_titles(&store), ["Dune", "Frankenstein"]);
    drop(store);
    let store = open(&d);
    assert_eq!(all_titles(&store), ["Dune", "Frankenstein"]);
    drop(store);
    fs::remove_file(&d.cache).unwrap();
    let store = open(&d);
    assert_eq!(all_titles(&store), ["Dune", "Frankenstein"]);
}

#[test]
fn a_failed_flush_does_not_reuse_sequence_numbers() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    store.writer.inject(crate::log::Faults {
        sync: true,
        ..Default::default()
    });
    assert!(
        store
            .append(vec![added(2, "Emma", "Jane Austen", 6)])
            .is_err()
    );
    store
        .append(vec![added(3, "Frankenstein", "Mary Shelley", 7)])
        .unwrap();
    drop(store);
    fs::remove_file(&d.cache).unwrap();
    let store = open(&d);
    assert!(
        all_titles(&store).contains(&"Frankenstein".to_owned()),
        "{:?}",
        all_titles(&store)
    );
    let seqs: Vec<u64> = log::read_all(&d.data.join("log"))
        .unwrap()
        .iter()
        .flat_map(|s| s.records.iter().map(|r| r.seq))
        .collect();
    let mut unique = seqs.clone();
    unique.dedup();
    assert_eq!(seqs, unique);
}

/// If the bytes of a failed write cannot be removed, the next append goes to a
/// new segment, and the broken line stays the partial last line of the old one.
#[test]
fn a_failed_write_that_cannot_be_undone_starts_a_new_segment() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    store.writer.inject(crate::log::Faults {
        write_bytes: Some(30),
        truncate: true,
        ..Default::default()
    });
    assert!(
        store
            .append(vec![added(2, "Emma", "Jane Austen", 6)])
            .is_err()
    );
    let records = store
        .append(vec![added(3, "Frankenstein", "Mary Shelley", 7)])
        .unwrap();
    assert_eq!(records[0].seq, 3);
    drop(store);
    fs::remove_file(&d.cache).unwrap();
    let mut store = open(&d);
    assert_eq!(all_titles(&store), ["Dune", "Frankenstein"]);
    let records = store
        .append(vec![Event::TitleSet {
            book: BookId(1),
            title: "Dune!".into(),
        }])
        .unwrap();
    assert_eq!(records[0].seq, 4);
}

/// A record whose cache apply failed leaves the log again: the step that failed changes
/// nothing, the next append works, and a restart keeps it.
#[test]
fn a_failed_cache_apply_changes_nothing_and_the_next_append_works() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    store.fail_next_cache_apply();
    assert!(
        store
            .append(vec![added(2, "Emma", "Jane Austen", 6)])
            .is_err()
    );
    store
        .append(vec![added(3, "Frankenstein", "Mary Shelley", 7)])
        .unwrap();
    assert_eq!(all_titles(&store), ["Dune", "Frankenstein"]);
    assert_cache_equals_rebuild(&d, &store);
    drop(store);
    let store = open(&d);
    assert_eq!(all_titles(&store), ["Dune", "Frankenstein"]);
}

fn assert_cache_equals_rebuild(d: &Dirs, store: &Store) {
    let live = all_titles(store);
    let rebuilt = tempfile::tempdir().unwrap();
    let other = Store::open(
        &d.data,
        &rebuilt.path().join("index.db"),
        clock(9_000_000),
        "owner-1",
    )
    .unwrap();
    assert_eq!(live, all_titles(&other));
}

/// A flush fails and its bytes cannot be removed. The records can be in
/// the log, so the error says so, and the next append reads them from the log.
#[test]
fn records_of_a_failed_flush_that_stay_in_the_log_reach_the_cache() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    store.writer.inject(crate::log::Faults {
        sync: true,
        truncate: true,
        ..Default::default()
    });
    let error = store
        .append(vec![added(2, "Emma", "Jane Austen", 6)])
        .unwrap_err();
    assert!(error.to_string().contains("may have been saved"), "{error}");
    store
        .append(vec![added(3, "Frankenstein", "Mary Shelley", 7)])
        .unwrap();
    assert_eq!(all_titles(&store), ["Dune", "Emma", "Frankenstein"]);
    assert_cache_equals_rebuild(&d, &store);
    drop(store);
    let store = open(&d);
    assert_cache_equals_rebuild(&d, &store);
}

/// A write of two records stops after the first, and its bytes cannot be
/// removed. An append is all or nothing: the reader drops the first record, and
/// the cache equals a rebuild.
#[test]
fn half_of_a_failed_append_that_stays_in_the_log_is_dropped() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    store.writer.inject(crate::log::Faults {
        write_lines: Some(1),
        truncate: true,
        ..Default::default()
    });
    let error = store
        .append(vec![
            added(2, "Emma", "Jane Austen", 6),
            added(4, "Persuasion", "Jane Austen", 6),
        ])
        .unwrap_err();
    assert!(error.to_string().contains("may have been saved"), "{error}");
    store
        .append(vec![added(3, "Frankenstein", "Mary Shelley", 7)])
        .unwrap();
    assert_eq!(all_titles(&store), ["Dune", "Frankenstein"]);
    assert_cache_equals_rebuild(&d, &store);
    drop(store);
    let store = open(&d);
    assert_eq!(all_titles(&store), ["Dune", "Frankenstein"]);
}

/// After a failed append that may be in the log, the live cache reads
/// those records at once, without a further append.
#[test]
fn records_of_an_unsure_append_reach_the_cache_at_once() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune", "Frank Herbert", 5)])
        .unwrap();
    store.writer.inject(crate::log::Faults {
        sync: true,
        truncate: true,
        ..Default::default()
    });
    let before = store.version();
    let error = store
        .append(vec![added(2, "Emma", "Jane Austen", 6)])
        .unwrap_err();
    assert!(error.to_string().contains("may have been saved"), "{error}");
    assert_eq!(all_titles(&store), ["Dune", "Emma"]);
    assert_ne!(
        store.version(),
        before,
        "the cache changed, so its version changes"
    );
    assert_cache_equals_rebuild(&d, &store);
}

/// The reading state names the Kobo or the Kindle whose sync brought the last progress.
/// A later progress without a source, and a source that is no Kobo or Kindle, name none.
#[test]
fn the_cache_keeps_the_device_that_brought_the_progress() {
    let d = dirs();
    let mut store = open(&d);
    library(&mut store);
    let progress = |percent: f32, source: Option<&str>| Event::ProgressRecorded {
        book: BookId(1),
        percent,
        at: Timestamp(10_000),
        source: source.map(str::to_owned),
    };
    let source = |store: &Store| {
        store
            .cache()
            .reading_state(BookId(1))
            .unwrap()
            .unwrap()
            .progress_source
    };
    store
        .append(vec![progress(6.0, Some("kindle:B0A1"))])
        .unwrap();
    assert_eq!(source(&store).as_deref(), Some("kindle:B0A1"));
    store.append(vec![progress(7.0, None)]).unwrap();
    assert_eq!(source(&store), None);
    store
        .append(vec![progress(8.0, Some("service:goodreads"))])
        .unwrap();
    assert_eq!(source(&store), None, "only a Kobo or a Kindle");
}
