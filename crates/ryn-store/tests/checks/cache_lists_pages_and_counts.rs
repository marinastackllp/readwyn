use std::collections::HashMap;
use std::sync::Arc;

use ryn_api::{
    AnnotationKind, BookId, BookQuery, FacetValue, Filter, ReadOutcome, ReadingStatus, SeriesRef,
    SortKey, Timestamp, VoiceSource,
};
use ryn_store::StepClock;
use ryn_store::{Cache, Event, Store, StoreError};

struct Library {
    _dir: tempfile::TempDir,
    clock: Arc<StepClock>,
    store: Store,
}

impl Library {
    fn new() -> Library {
        let dir = tempfile::tempdir().unwrap();
        let clock = StepClock::at(1_000, 0);
        let store = Store::open(
            &dir.path().join("data"),
            &dir.path().join("cache/index.db"),
            clock.clone(),
            "owner-1",
        )
        .unwrap();
        Library {
            _dir: dir,
            clock,
            store,
        }
    }

    fn append(&mut self, events: Vec<Event>) {
        self.store.append(events).unwrap();
    }

    fn append_at(&mut self, at: i64, events: Vec<Event>) {
        self.clock.set(at);
        self.store.append(events).unwrap();
    }

    fn cache(&self) -> &Cache {
        self.store.cache()
    }

    fn detail(&self, book: u64) -> ryn_api::BookDetail {
        self.store
            .cache()
            .book(BookId(book), self.store.blobs())
            .unwrap()
            .unwrap()
    }
}

fn added(book: u64, title: &str, author: &str, at: i64) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: title.into(),
        authors: vec![author.into()],
        added_at: Timestamp(at),
    }
}

fn removed(book: u64) -> Event {
    Event::BookRemoved { book: BookId(book) }
}

fn series(book: u64, name: &str, index: f64) -> Event {
    Event::SeriesSet {
        book: BookId(book),
        series: Some(SeriesRef {
            name: name.into(),
            index,
        }),
    }
}

fn highlight(book: u64, id: &str, text: &str, note: Option<&str>) -> Event {
    Event::AnnotationSet {
        book: BookId(book),
        id: id.into(),
        kind: if note.is_some() {
            AnnotationKind::Note
        } else {
            AnnotationKind::Highlight
        },
        text: text.into(),
        note: note.map(str::to_owned),
        chapter_title: None,
        chapter_index: Some(1),
        chapter_progress: 0.5,
        position: "span#kobo.1.1:0-span#kobo.1.2:5".into(),
        created: Some(Timestamp(10)),
        modified: Some(Timestamp(10)),
        source: "kobo".into(),
        color: ryn_api::HighlightColor::Yellow,
        context: None,
        anchor: None,
        location: None,
    }
}

fn titles(rows: &[ryn_api::BookRow]) -> Vec<&str> {
    rows.iter().map(|r| r.title.as_str()).collect()
}

#[test]
fn mut_sort_titles_give_each_book_that_is_not_removed() {
    let mut lib = Library::new();
    lib.append(vec![
        added(1, "  The Dune ", "Frank Herbert", 5),
        added(2, "Emma", "Jane Austen", 6),
        removed(2),
    ]);
    let want: HashMap<BookId, String> = HashMap::from([(BookId(1), "the dune".to_owned())]);
    assert_eq!(lib.cache().sort_titles().unwrap(), want);
}

#[test]
fn mut_annotation_texts_give_the_highlights_of_books_that_are_not_removed() {
    let mut lib = Library::new();
    lib.append(vec![
        added(1, "Dune", "Frank Herbert", 5),
        added(2, "Emma", "Jane Austen", 6),
        highlight(1, "a", "Fear is the mind-killer.", Some("Litany")),
        highlight(2, "b", "Badly done, Emma!", None),
        removed(2),
    ]);
    assert_eq!(
        lib.cache().annotation_texts().unwrap(),
        vec![(
            BookId(1),
            "a".to_owned(),
            "Fear is the mind-killer.".to_owned(),
            Some("Litany".to_owned())
        )]
    );
}

#[test]
fn mut_all_book_ids_leave_out_removed_books() {
    let mut lib = Library::new();
    lib.append(vec![
        added(3, "Kim", "Rudyard Kipling", 7),
        added(1, "Dune", "Frank Herbert", 5),
        added(2, "Emma", "Jane Austen", 6),
        removed(2),
    ]);
    assert_eq!(lib.cache().all_book_ids().unwrap(), [BookId(1), BookId(3)]);
}

/// A page of the date-added order walks the index: books with the same date added follow
/// their IDs, newest ID first. The total counts every book of the query.
#[test]
fn mut_a_page_by_date_added_follows_the_ids_on_a_tie() {
    let mut lib = Library::new();
    lib.append(vec![
        added(1, "Alpha", "Ann", 100),
        added(2, "Zeta", "Bob", 100),
        added(3, "Mid", "Cy", 50),
    ]);
    let query = BookQuery {
        sort: SortKey::DateAdded,
        descending: true,
        filter: Filter::default(),
        group_series: false,
    };
    let blobs = lib.store.blobs().clone();
    let (rows, total) = lib.cache().list_books_page(&query, 0, 10, &blobs).unwrap();
    assert_eq!(titles(&rows), ["Zeta", "Alpha", "Mid"]);
    assert_eq!(total, 3);
    let (rows, total) = lib.cache().list_books_page(&query, 1, 1, &blobs).unwrap();
    assert_eq!(titles(&rows), ["Alpha"]);
    assert_eq!(total, 3);
    assert_eq!(rows[0].authors, ["Ann"]);
}

/// A page of one series follows the numbers of the series, also in the date-added
/// order that otherwise walks the index.
#[test]
fn mut_a_page_of_one_series_follows_the_series_numbers() {
    let mut lib = Library::new();
    lib.append(vec![
        added(1, "Second", "Isaac Asimov", 200),
        series(1, "Saga", 2.0),
        added(2, "First", "Isaac Asimov", 100),
        series(2, "Saga", 1.0),
        added(3, "Other", "Jane Austen", 300),
    ]);
    let query = BookQuery {
        sort: SortKey::DateAdded,
        descending: true,
        filter: Filter {
            series: Some("Saga".into()),
            ..Filter::default()
        },
        group_series: false,
    };
    let blobs = lib.store.blobs().clone();
    let (rows, total) = lib.cache().list_books_page(&query, 0, 10, &blobs).unwrap();
    assert_eq!(titles(&rows), ["First", "Second"]);
    assert_eq!(total, 2);
}

#[test]
fn mut_highlight_counts_count_highlights_notes_and_books() {
    let mut lib = Library::new();
    lib.append(vec![
        added(1, "Dune", "Frank Herbert", 5),
        added(2, "Emma", "Jane Austen", 6),
        added(3, "Kim", "Rudyard Kipling", 7),
        highlight(1, "a", "Fear is the mind-killer.", Some("Litany")),
        highlight(1, "b", "A beginning is a delicate time.", None),
        highlight(2, "c", "Badly done, Emma!", Some("  ")),
        highlight(2, "d", "If I loved you less", Some("Knightley")),
        highlight(3, "e", "The Great Game", Some("Spies")),
        removed(3),
    ]);
    assert_eq!(lib.cache().highlight_counts().unwrap(), (4, 2, 2));
}

#[test]
fn mut_names_list_authors_series_and_shelves_with_counts() {
    let mut lib = Library::new();
    lib.append(vec![
        added(1, "Dune", "Frank Herbert", 5),
        series(1, "Dune", 1.0),
        Event::ShelfAdded {
            book: BookId(1),
            shelf: "favorites".into(),
        },
        added(2, "Children of Dune", "Frank Herbert", 6),
        series(2, "Dune", 3.0),
        added(3, "Emma", "Jane Austen", 7),
        Event::ShelfAdded {
            book: BookId(3),
            shelf: "favorites".into(),
        },
        removed(3),
    ]);
    let value = |value: &str, count: u32| FacetValue {
        value: value.into(),
        count,
    };
    assert_eq!(
        lib.cache().names("authors").unwrap(),
        [value("Frank Herbert", 2)]
    );
    assert_eq!(lib.cache().names("series").unwrap(), [value("Dune", 2)]);
    assert_eq!(
        lib.cache().names("shelves").unwrap(),
        [value("favorites", 1)]
    );
    assert!(matches!(
        lib.cache().names("genres"),
        Err(StoreError::Invalid(_))
    ));
}

/// `comic_speed` sums the pages and the seconds of the records with pages; the records of
/// an ebook count for `reading_speed` only.
#[test]
fn mut_comic_speed_sums_the_pages_and_seconds_of_comics() {
    let mut lib = Library::new();
    let time = |pages: u64, words: u64, seconds: u64| Event::ReadingTimeRecorded {
        book: BookId(1),
        started: Timestamp(500),
        seconds,
        sample_words: words,
        sample_seconds: seconds,
        sample_pages: pages,
    };
    lib.append(vec![
        added(1, "Saga", "Brian K. Vaughan", 5),
        time(12, 0, 300),
        time(8, 0, 200),
        time(0, 900, 240),
    ]);
    assert_eq!(lib.cache().comic_speed().unwrap(), (20, 500));
    assert_eq!(lib.cache().reading_speed().unwrap(), (900, 240));
}

#[test]
fn mut_each_read_outcome_reads_back() {
    let mut lib = Library::new();
    let read = |number: u32, outcome: ReadOutcome| Event::ReadSet {
        book: BookId(1),
        read: number,
        started: Some(Timestamp(10 * i64::from(number))),
        finished: None,
        outcome,
        rating: None,
    };
    lib.append(vec![
        added(1, "Middlemarch", "George Eliot", 5),
        read(1, ReadOutcome::Finished),
        read(2, ReadOutcome::Abandoned),
        read(3, ReadOutcome::InProgress),
    ]);
    let want = [
        ReadOutcome::Finished,
        ReadOutcome::Abandoned,
        ReadOutcome::InProgress,
    ];
    let outcomes: Vec<ReadOutcome> = lib.detail(1).reads.iter().map(|r| r.outcome).collect();
    assert_eq!(outcomes, want);
    let state = lib.cache().reading_state(BookId(1)).unwrap().unwrap();
    let outcomes: Vec<ReadOutcome> = state.reads.iter().map(|r| r.outcome).collect();
    assert_eq!(outcomes, want);
}

#[test]
fn mut_each_voice_source_reads_back() {
    let mut lib = Library::new();
    let sources = [
        VoiceSource::Setting,
        VoiceSource::Spelling,
        VoiceSource::Isbn,
        VoiceSource::Publisher,
        VoiceSource::LanguageTag,
    ];
    let mut events = Vec::new();
    for (i, source) in sources.iter().enumerate() {
        let book = i as u64 + 1;
        events.push(added(book, &format!("Book {book}"), "Someone", book as i64));
        events.push(Event::VoiceDetected {
            book: BookId(book),
            voice: Some("en-AU".into()),
            source: Some(*source),
            rules: 1,
        });
    }
    lib.append(events);
    for (i, source) in sources.iter().enumerate() {
        let book = i as u64 + 1;
        assert_eq!(lib.detail(book).voice.source, Some(*source), "{source:?}");
    }
}

/// Only a record of reading data dates the reading data of a book: adding the book or
/// changing its title does not.
#[test]
fn mut_only_reading_records_change_the_reading_date() {
    let mut lib = Library::new();
    lib.append_at(1_000, vec![added(1, "Dune", "Frank Herbert", 5)]);
    let changed = |lib: &Library| {
        lib.cache()
            .reading_state(BookId(1))
            .unwrap()
            .unwrap()
            .changed_at
    };
    assert_eq!(changed(&lib), None);
    lib.append_at(
        2_000,
        vec![Event::StatusSet {
            book: BookId(1),
            status: Some(ReadingStatus::Read),
        }],
    );
    assert_eq!(changed(&lib), Some(Timestamp(2_000)));
    lib.append_at(
        3_000,
        vec![Event::TitleSet {
            book: BookId(1),
            title: "Dune (new)".into(),
        }],
    );
    assert_eq!(changed(&lib), Some(Timestamp(2_000)));
}

/// A cache file of another schema version is replaced. A cache that gives an I/O error
/// (here a folder in the way of its WAL file) is no cache of another schema: the open
/// fails, and the cache file stays (`docs/storage.md`, "SQLite cache").
#[test]
fn mut_an_old_cache_that_cannot_be_removed_is_an_io_error() {
    // Without a WAL file, the old cache gives way to a fresh one.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache/index.db");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"").unwrap();
    let (cache, fresh) = Cache::open(&path).unwrap();
    assert!(fresh);
    drop(cache);

    // A folder where the WAL file goes cannot be removed as a file.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache/index.db");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"").unwrap();
    let wal = dir.path().join("cache/index.db-wal");
    std::fs::create_dir_all(&wal).unwrap();
    assert!(
        Cache::open(&path).is_err(),
        "a cache with a folder in the way of its WAL file does not open"
    );
    assert!(path.is_file(), "the cache file stays");
    assert!(wal.is_dir(), "the folder stays");
}
