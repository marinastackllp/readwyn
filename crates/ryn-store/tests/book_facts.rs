//! What the Details tab, the review, and the history of reads show about a book: the
//! dates of its files, its word count, and its last metadata fetch, the spoiler flag and
//! the review on a reading service, the rating of each finished read, and the time read
//! in the reader (`docs/storage.md`, "Book details and reading time").

use std::sync::Arc;

use ryn_api::{BookId, Format, ReadOutcome, Timestamp};
use ryn_store::StepClock;
use ryn_store::{Event, Store};

const BOOK: BookId = BookId(1);

struct Library {
    _dir: tempfile::TempDir,
    clock: Arc<StepClock>,
    store: Store,
}

impl Library {
    fn new() -> Library {
        let dir = tempfile::tempdir().unwrap();
        let clock = StepClock::at(1_000_000, 0);
        let mut store = Store::open(
            &dir.path().join("data"),
            &dir.path().join("cache/index.db"),
            clock.clone(),
            "owner-1",
        )
        .unwrap();
        store
            .append(vec![Event::BookAdded {
                book: BOOK,
                title: "Middlemarch".into(),
                authors: vec!["George Eliot".into()],
                added_at: Timestamp(500),
            }])
            .unwrap();
        Library {
            _dir: dir,
            clock,
            store,
        }
    }

    fn append_at(&mut self, at: i64, events: Vec<Event>) {
        self.clock.set(at);
        self.store.append(events).unwrap();
    }

    fn detail(&self) -> ryn_api::BookDetail {
        self.store
            .cache()
            .book(BOOK, self.store.blobs())
            .unwrap()
            .unwrap()
    }
}

#[test]
fn a_finished_read_keeps_its_rating() {
    let mut lib = Library::new();
    lib.append_at(
        2_000,
        vec![
            Event::ReadSet {
                book: BOOK,
                read: 1,
                started: Some(Timestamp(10)),
                finished: Some(Timestamp(20)),
                outcome: ReadOutcome::Finished,
                rating: Some(8),
            },
            Event::ReadSet {
                book: BOOK,
                read: 2,
                started: Some(Timestamp(30)),
                finished: None,
                outcome: ReadOutcome::InProgress,
                rating: None,
            },
        ],
    );
    let reads = lib.detail().reads;
    assert_eq!(reads[0].rating, Some(8));
    assert_eq!(reads[1].rating, None);
    let state = lib.store.cache().reading_state(BOOK).unwrap().unwrap();
    assert_eq!(state.reads[0].rating, Some(8));
}

#[test]
fn each_file_the_word_count_and_the_fetch_have_their_dates() {
    let mut lib = Library::new();
    let original = lib.store.put_blob_bytes(b"MOBI original", "mobi").unwrap();
    let converted = lib.store.put_blob_bytes(b"EPUB 3 made", "epub").unwrap();
    lib.append_at(
        2_000,
        vec![Event::FormatAdded {
            book: BOOK,
            format: Format::Mobi,
            blob: original.clone(),
            size: 13,
            original_name: Some("Middlemarch.mobi".into()),
        }],
    );
    lib.append_at(
        3_000,
        vec![Event::ConversionAdded {
            book: BOOK,
            source: original,
            blob: converted,
            size: 11,
            converter: 1,
            notes: Vec::new(),
        }],
    );
    lib.append_at(
        4_000,
        vec![Event::WordCountSet {
            book: BOOK,
            words: Some(316_059),
        }],
    );
    lib.append_at(
        5_000,
        vec![Event::MetadataFetched {
            book: BOOK,
            sources: vec!["goodreads".into()],
            at: Timestamp(4_900),
        }],
    );
    let detail = lib.detail();
    let original = detail
        .files
        .iter()
        .find(|f| f.converted_from.is_none())
        .unwrap();
    let converted = detail
        .files
        .iter()
        .find(|f| f.converted_from.is_some())
        .unwrap();
    assert_eq!(original.added, Some(Timestamp(2_000)));
    assert_eq!(converted.added, Some(Timestamp(3_000)));
    assert_eq!(detail.word_count_at, Some(Timestamp(4_000)));
    let fetched = detail.metadata_fetched.unwrap();
    assert_eq!(fetched.sources, ["goodreads"]);
    assert_eq!(fetched.at, Timestamp(4_900));
}

#[test]
fn the_review_has_a_spoiler_flag_and_a_date_on_each_service() {
    let mut lib = Library::new();
    assert!(!lib.detail().review_spoilers);
    lib.append_at(
        2_000,
        vec![
            Event::ReviewSpoilersSet {
                book: BOOK,
                spoilers: true,
                at: Timestamp(2_000),
            },
            Event::ServiceReviewUpdated {
                book: BOOK,
                service: "goodreads".into(),
                updated: Some(Timestamp(1_500)),
            },
        ],
    );
    let detail = lib.detail();
    assert!(detail.review_spoilers);
    assert_eq!(detail.service_reviews.len(), 1);
    assert_eq!(detail.service_reviews[0].service, "goodreads");
    assert_eq!(detail.service_reviews[0].updated, Timestamp(1_500));
    let state = lib.store.cache().reading_state(BOOK).unwrap().unwrap();
    assert!(state.review_spoilers);
    // The flag is reading data: a reading-service sync sees the change.
    assert_eq!(state.changed_at, Some(Timestamp(2_000)));

    // The service has no review of the book any more.
    lib.append_at(
        3_000,
        vec![Event::ServiceReviewUpdated {
            book: BOOK,
            service: "goodreads".into(),
            updated: None,
        }],
    );
    assert!(lib.detail().service_reviews.is_empty());
}

#[test]
fn time_read_in_the_reader_adds_to_the_time_read_and_to_the_speed() {
    let mut lib = Library::new();
    lib.append_at(
        2_000,
        vec![Event::TimeSpentRecorded {
            book: BOOK,
            seconds: 3_600,
            at: Timestamp(2_000),
        }],
    );
    lib.append_at(
        3_000,
        vec![Event::ReadingTimeRecorded {
            book: BOOK,
            started: Timestamp(2_500),
            seconds: 600,
            sample_words: 2_500,
            sample_seconds: 540,
            sample_pages: 0,
        }],
    );
    lib.append_at(
        4_000,
        vec![Event::ReadingTimeRecorded {
            book: BOOK,
            started: Timestamp(3_500),
            seconds: 120,
            sample_words: 500,
            sample_seconds: 120,
            sample_pages: 0,
        }],
    );
    assert_eq!(lib.detail().time_spent_seconds, Some(4_320));
    let state = lib.store.cache().reading_state(BOOK).unwrap().unwrap();
    assert_eq!(state.time_spent_at, Some(Timestamp(4_000)));
    assert_eq!(lib.store.cache().reading_speed().unwrap(), (3_000, 660));

    // A device sync sets the time read to the device's value; the speed stays.
    lib.append_at(
        5_000,
        vec![Event::TimeSpentRecorded {
            book: BOOK,
            seconds: 100,
            at: Timestamp(5_000),
        }],
    );
    assert_eq!(lib.detail().time_spent_seconds, Some(100));
    assert_eq!(lib.store.cache().reading_speed().unwrap(), (3_000, 660));
}

#[test]
fn time_read_rebuilds_from_the_log() {
    let dir = tempfile::tempdir().unwrap();
    let clock = StepClock::at(1_000, 0);
    let open = || {
        Store::open(
            &dir.path().join("data"),
            &dir.path().join("cache/index.db"),
            clock.clone(),
            "owner-1",
        )
        .unwrap()
    };
    let mut store = open();
    store
        .append(vec![
            Event::BookAdded {
                book: BOOK,
                title: "Middlemarch".into(),
                authors: Vec::new(),
                added_at: Timestamp(500),
            },
            Event::ReadingTimeRecorded {
                book: BOOK,
                started: Timestamp(600),
                seconds: 300,
                sample_words: 1_200,
                sample_seconds: 280,
                sample_pages: 0,
            },
        ])
        .unwrap();
    drop(store);
    std::fs::remove_file(dir.path().join("cache/index.db")).unwrap();
    let store = open();
    let detail = store.cache().book(BOOK, store.blobs()).unwrap().unwrap();
    assert_eq!(detail.time_spent_seconds, Some(300));
    assert_eq!(store.cache().reading_speed().unwrap(), (1_200, 280));
}

#[test]
fn the_base_and_the_last_progress_sent_of_a_service_read_back() {
    let mut lib = Library::new();
    assert_eq!(
        lib.store.cache().service_base(BOOK, "goodreads").unwrap(),
        None
    );
    assert!(lib.detail().service_progress.is_empty());
    lib.append_at(
        2_000,
        vec![
            Event::IdentifierSet {
                book: BOOK,
                scheme: "goodreads".into(),
                value: Some("234225".into()),
            },
            Event::ServiceBaseSet {
                book: BOOK,
                service: "goodreads".into(),
                account: Some("4242".into()),
                remote_id: Some("234225".into()),
                status: Some(ryn_api::ReadingStatus::CurrentlyReading),
                shelves: vec!["owned".into(), "to-lend".into()],
                rating: Some(8),
                review: Some("Slow start.".into()),
                review_spoilers: true,
                read_at: None,
            },
            Event::ServiceProgressSent {
                book: BOOK,
                service: "goodreads".into(),
                account: Some("4242".into()),
                remote_id: Some("234225".into()),
                percent: 30,
                at: Timestamp(2_000),
            },
        ],
    );
    let base = lib
        .store
        .cache()
        .service_base(BOOK, "goodreads")
        .unwrap()
        .unwrap();
    assert_eq!(
        base,
        ryn_store::ServiceBase::new(
            "4242",
            ryn_api::ServiceBookState {
                status: Some(ryn_api::ReadingStatus::CurrentlyReading),
                shelves: vec!["owned".into(), "to-lend".into()],
                rating: Some(8),
                review: Some("Slow start.".into()),
                review_spoilers: true,
                read_at: None,
            }
        )
    );
    let sent = ryn_api::ServiceProgressSent {
        percent: 30,
        at: Timestamp(2_000),
    };
    assert_eq!(
        lib.detail().service_progress,
        [ryn_api::ServiceProgress {
            service: "goodreads".into(),
            currently_reading: true,
            last_sent: Some(sent),
        }]
    );
    // The base is no reading data: a sync that keeps it is no local change.
    let state = lib.store.cache().reading_state(BOOK).unwrap().unwrap();
    assert_eq!(state.changed_at, None);

    // The next sync found the book on "read" on the service.
    lib.append_at(
        3_000,
        vec![Event::ServiceBaseSet {
            book: BOOK,
            service: "goodreads".into(),
            account: Some("4242".into()),
            remote_id: Some("234225".into()),
            status: Some(ryn_api::ReadingStatus::Read),
            shelves: Vec::new(),
            rating: None,
            review: None,
            review_spoilers: false,
            read_at: Some(Timestamp(86_400_000)),
        }],
    );
    let progress = lib.detail().service_progress;
    assert!(!progress[0].currently_reading);
    assert_eq!(progress[0].last_sent, Some(sent));
}

/// The notes of a conversion in part stay with the converted file: Library health lists the
/// book. A later conversion of the whole file takes the book from the list.
#[test]
fn the_notes_of_a_conversion_in_part_are_kept() {
    let mut lib = Library::new();
    let original = lib
        .store
        .put_blob_bytes(b"EPUB 2 original", "epub")
        .unwrap();
    let converted = lib.store.put_blob_bytes(b"EPUB 3 made", "epub").unwrap();
    let note = ryn_api::conversion::ConversionNote::DocumentTooLarge {
        document: "OEBPS/ch1.xhtml".into(),
    };
    lib.append_at(
        2_000,
        vec![
            Event::FormatAdded {
                book: BOOK,
                format: Format::Epub,
                blob: original.clone(),
                size: 15,
                original_name: None,
            },
            Event::ConversionAdded {
                book: BOOK,
                source: original.clone(),
                blob: converted.clone(),
                size: 11,
                converter: 1,
                notes: vec![note.clone()],
            },
        ],
    );
    let cache = lib.store.cache();
    assert_eq!(
        cache.partial_conversions().unwrap(),
        [(BOOK, vec![note.clone()])]
    );
    assert_eq!(cache.conversions_of(BOOK).unwrap()[0].notes, [note]);

    // A later converter converts the whole file.
    lib.append_at(
        3_000,
        vec![Event::ConversionAdded {
            book: BOOK,
            source: original,
            blob: converted,
            size: 11,
            converter: 2,
            notes: Vec::new(),
        }],
    );
    assert_eq!(lib.store.cache().partial_conversions().unwrap(), []);
}
