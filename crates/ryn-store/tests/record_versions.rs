//! The log must stay readable forever. `tests/fixtures/log-v1` holds at least one record
//! of each event type in record format version 1, the format of the first release. The
//! files are frozen: never regenerate them. If a later version changes an event, this
//! test proves that the shape of version 1 still reads.

use std::path::Path;

use ryn_api::{BookId, Format, LibraryId, ReadOutcome, ReadingStatus, SeriesRef, Timestamp};
use ryn_store::{BlobRef, Event, log};

/// The person of the records of the frozen segments.
const OWNER: &str = "5f0c7a3e9d2b4c1e8a6f1b2d3c4e5f60";
const DEVICE_KEY: &str = "kobo:6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d";

fn blob(c: char, ext: &str) -> BlobRef {
    format!("{}.{ext}", c.to_string().repeat(64))
        .parse()
        .unwrap()
}

fn expected() -> Vec<Event> {
    let book = BookId(42);
    let at = Timestamp(1_700_000_000_000);
    vec![
        Event::BookAdded {
            book,
            title: "அறம்".into(),
            authors: vec!["ஜெயமோகன்".into()],
            added_at: at,
        },
        Event::TitleSet {
            book,
            title: "Title".into(),
        },
        Event::AuthorsSet {
            book,
            authors: vec!["A".into(), "B".into()],
        },
        Event::SeriesSet {
            book,
            series: Some(SeriesRef {
                name: "S".into(),
                index: 2.5,
            }),
        },
        Event::LanguagesSet {
            book,
            languages: vec!["tam".into()],
        },
        Event::IdentifierSet {
            book,
            scheme: "goodreads".into(),
            value: Some("123".into()),
        },
        Event::DescriptionSet {
            book,
            description: Some("<p>d</p>".into()),
        },
        Event::PublisherSet {
            book,
            publisher: None,
        },
        Event::PubdateSet {
            book,
            pubdate: Some("2020-01-31".into()),
        },
        Event::GenresSet {
            book,
            genres: vec!["Fiction".into()],
        },
        Event::TagsSet {
            book,
            tags: vec!["Novela".into()],
        },
        Event::PageCountSet {
            book,
            pages: Some(300),
            estimated: false,
        },
        Event::WordCountSet {
            book,
            words: Some(90_000),
        },
        // A cover of the calibre import has no origin: it counts as not chosen.
        Event::CoverSet {
            book,
            cover: Some(blob('c', "jpg")),
            origin: None,
        },
        Event::FormatAdded {
            book,
            format: Format::Epub,
            blob: blob('e', "epub"),
            size: 1234,
            original_name: Some("x.epub".into()),
        },
        Event::FormatRemoved {
            book,
            format: Format::Mobi,
        },
        Event::StatusSet {
            book,
            status: Some(ReadingStatus::DidNotFinish),
        },
        Event::ShelfAdded {
            book,
            shelf: "favorites".into(),
        },
        Event::ShelfRemoved {
            book,
            shelf: "owned".into(),
        },
        Event::ReadSet {
            book,
            read: 1,
            started: Some(at),
            finished: None,
            outcome: ReadOutcome::InProgress,
            rating: None,
        },
        Event::ProgressRecorded {
            book,
            percent: 42.5,
            at,
            source: None,
        },
        Event::TimeSpentRecorded {
            book,
            seconds: 3600,
            at,
        },
        Event::RestEstimateRecorded {
            book,
            seconds: 600,
            at,
        },
        Event::RatingSet {
            book,
            rating: Some(16),
            at,
        },
        Event::ReviewSet {
            book,
            review: Some("Good.".into()),
            at,
        },
        Event::ExtraSet {
            book,
            key: "#custom".into(),
            value: Some("v".into()),
        },
        Event::DevicePathSet {
            book,
            device: DEVICE_KEY.into(),
            path: Some("Books/x.epub".into()),
        },
        Event::ServiceSynced {
            book,
            service: "goodreads".into(),
            at,
        },
        Event::BookRemoved { book },
    ]
}

const FIXTURE: &str = "tests/fixtures/log-v1/000001.jsonl";

#[test]
fn version_1_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    assert!(segment.records.iter().all(|r| r.by == OWNER));
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, expected());
}

fn expected_annotations() -> Vec<Event> {
    let book = BookId(42);
    let at = Timestamp(1_700_000_000_000);
    vec![
        Event::AnnotationSet {
            book,
            id: "3f2c-uuid".into(),
            kind: ryn_api::AnnotationKind::Note,
            text: "அறம் என்பது".into(),
            note: Some("A note.\nSecond line.".into()),
            chapter_title: Some("Part One".into()),
            chapter_index: Some(3),
            chapter_progress: 0.25,
            position: "span#kobo\\.2\\.1:0|span#kobo\\.2\\.3:5".into(),
            created: Some(at),
            modified: Some(at),
            source: "kobo".into(),
            color: ryn_api::HighlightColor::Yellow,
            context: None,
            anchor: None,
            location: None,
        },
        Event::AnnotationRemoved {
            book,
            id: "3f2c-uuid".into(),
        },
    ]
}

/// A highlight that the sync could not place, and the removal of a highlight.
const ANNOTATION_FIXTURE: &str = "tests/fixtures/log-v1/000002.jsonl";

#[test]
fn version_1_annotation_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(ANNOTATION_FIXTURE);
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, expected_annotations());
}

/// A highlight with a context, without an anchor.
const CONTEXT_FIXTURE: &str = "tests/fixtures/log-v1/000003.jsonl";

fn expected_context() -> Vec<Event> {
    let at = Timestamp(1_700_000_000_000);
    vec![Event::AnnotationSet {
        book: BookId(42),
        id: "ctx-uuid".into(),
        kind: ryn_api::AnnotationKind::Highlight,
        text: "Fear is the mind-killer.".into(),
        note: None,
        chapter_title: None,
        chapter_index: Some(2),
        chapter_progress: 0.5,
        position: "span#kobo\\.2\\.2:0|span#kobo\\.2\\.2:24".into(),
        created: Some(at),
        modified: Some(at),
        source: "kobo".into(),
        color: ryn_api::HighlightColor::Yellow,
        context: Some(ryn_api::AnnotationContext {
            before: "அறம் என்பது.\nI must not fear. ".into(),
            after: " Fear is the little-death.".into(),
            notes: Vec::new(),
        }),
        anchor: None,
        location: None,
    }]
}

#[test]
fn version_1_annotation_records_with_context_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(CONTEXT_FIXTURE);
    let segment = log::read_segment(&path).unwrap();
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, expected_context());
}

/// A highlight with footnotes, an anchor, and a location with a printed page.
const ANCHOR_FIXTURE: &str = "tests/fixtures/log-v1/000004.jsonl";

fn expected_anchor() -> Vec<Event> {
    let at = Timestamp(1_700_000_000_000);
    vec![Event::AnnotationSet {
        book: BookId(42),
        id: "anchor-uuid".into(),
        kind: ryn_api::AnnotationKind::Highlight,
        text: "Captain Vale joined.".into(),
        note: None,
        chapter_title: Some("அறம்".into()),
        chapter_index: Some(4),
        chapter_progress: 0.75,
        position: "span#kobo\\.7\\.1:0|span#kobo\\.7\\.2:8".into(),
        created: Some(at),
        modified: Some(at),
        source: "kobo".into(),
        color: ryn_api::HighlightColor::Yellow,
        context: Some(ryn_api::AnnotationContext {
            before: "The guests came.\n".into(),
            after: "⁴⁷ More than anyone counted.".into(),
            notes: vec![ryn_api::Footnote {
                label: "⁴⁷".into(),
                text: "Vale was tall.".into(),
                place: None,
            }],
        }),
        anchor: Some(ryn_api::AnnotationAnchor {
            chapter: "OEBPS/text/chapter 2.xhtml".into(),
            start: 1200,
            end: 1223,
            rules: 1,
            book_hash: "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08".into(),
            before: "The guests came. ".into(),
            after: " More than anyone counted.".into(),
        }),
        location: Some(ryn_api::AnnotationLocation {
            position: 0.375,
            print_page: Some("142".into()),
        }),
    }]
}

#[test]
fn version_1_annotation_records_with_an_anchor_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(ANCHOR_FIXTURE);
    let segment = log::read_segment(&path).unwrap();
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, expected_anchor());
}

/// A highlight whose anchor holds text in another script.
const DURABLE_ANCHOR_FIXTURE: &str = "tests/fixtures/log-v1/000005.jsonl";

fn expected_durable_anchor() -> Vec<Event> {
    let at = Timestamp(1_700_000_000_000);
    vec![Event::AnnotationSet {
        book: BookId(42),
        id: "durable-uuid".into(),
        kind: ryn_api::AnnotationKind::Highlight,
        text: "Fear is the mind-killer.".into(),
        note: None,
        chapter_title: Some("அறம்".into()),
        chapter_index: Some(2),
        chapter_progress: 0.5,
        position: "span#kobo\\.2\\.2:0|span#kobo\\.2\\.2:24".into(),
        created: Some(at),
        modified: Some(at),
        source: "kobo".into(),
        color: ryn_api::HighlightColor::Yellow,
        context: Some(ryn_api::AnnotationContext {
            before: "I must not fear. ".into(),
            after: " Fear is the little-death.".into(),
            notes: Vec::new(),
        }),
        anchor: Some(ryn_api::AnnotationAnchor {
            chapter: "OEBPS/text/chapter 2.xhtml".into(),
            start: 17,
            end: 41,
            rules: 1,
            book_hash: "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08".into(),
            before: "அறம் என்பது. I must not fear. ".into(),
            after: " Fear is the little-death. The".into(),
        }),
        location: Some(ryn_api::AnnotationLocation {
            position: 0.125,
            print_page: None,
        }),
    }]
}

#[test]
fn version_1_annotation_records_with_a_durable_anchor_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(DURABLE_ANCHOR_FIXTURE);
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, expected_durable_anchor());
}

/// The reader stores the reading position as a chapter and an offset in its canonical
/// text.
const READING_POSITION_FIXTURE: &str = "tests/fixtures/log-v1/000006.jsonl";

#[test]
fn version_1_reading_position_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(READING_POSITION_FIXTURE);
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(
        events,
        vec![Event::ReadingPositionSet {
            book: BookId(42),
            chapter: "OEBPS/text/அறம் 1.xhtml".into(),
            offset: 1234,
            at: Timestamp(1_700_000_000_000),
        }]
    );
}

/// A highlight made in the reader has the source `mac`.
const MAC_HIGHLIGHT_FIXTURE: &str = "tests/fixtures/log-v1/000007.jsonl";

fn expected_mac_highlight() -> Vec<Event> {
    let at = Timestamp(1_700_000_000_000);
    vec![Event::AnnotationSet {
        book: BookId(42),
        id: "0f6b2c1e-8d0a-4b8e-9a51-2f3c4d5e6f70".into(),
        kind: ryn_api::AnnotationKind::Note,
        text: "The beauty of the house is immeasurable;".into(),
        note: Some("A note made on the Mac.".into()),
        chapter_title: Some("The First Hall".into()),
        chapter_index: Some(0),
        chapter_progress: 0.25,
        position: String::new(),
        created: Some(at),
        modified: Some(at),
        source: "mac".into(),
        color: ryn_api::HighlightColor::Pink,
        context: Some(ryn_api::AnnotationContext {
            before: "The house had more halls.\n".into(),
            after: " its kindness infinite.".into(),
            notes: Vec::new(),
        }),
        anchor: Some(ryn_api::AnnotationAnchor {
            chapter: "OEBPS/text/chapter1.xhtml".into(),
            start: 300,
            end: 340,
            rules: 1,
            book_hash: "ab".repeat(32),
            before: "The house had more halls. ".into(),
            after: " its kindness infinite. I believ".into(),
        }),
        location: Some(ryn_api::AnnotationLocation {
            position: 0.05,
            print_page: Some("1".into()),
        }),
    }]
}

#[test]
fn version_1_mac_highlight_records_with_a_colour_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(MAC_HIGHLIGHT_FIXTURE);
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, expected_mac_highlight());
}

/// Device identity: the `DeviceRegistered` record, and a device path under the key
/// `kobo:<uuid>`.
const DEVICE_FIXTURE: &str = "tests/fixtures/log-v1/000009.jsonl";

fn expected_device() -> Vec<Event> {
    vec![
        Event::DeviceRegistered {
            key: DEVICE_KEY.into(),
            model: Some("Kobo Libra Colour".into()),
            volume: "KOBOeReader".into(),
            first_seen: Timestamp(1_790_000_000_000),
        },
        Event::DevicePathSet {
            book: BookId(42),
            device: DEVICE_KEY.into(),
            path: Some("Books/A - B.kepub.epub".into()),
        },
    ]
}

#[test]
fn version_1_device_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(DEVICE_FIXTURE);
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, expected_device());
}

const CONVERSION_FIXTURE: &str = "tests/fixtures/log-v1/000010.jsonl";

#[test]
fn version_1_conversion_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(CONVERSION_FIXTURE);
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(
        events,
        vec![
            Event::ConversionAdded {
                book: BookId(42),
                source: blob('f', "mobi"),
                blob: blob('e', "epub"),
                size: 123_456,
                converter: 1,
                notes: Vec::new(),
            },
            Event::ConversionFailed {
                book: BookId(42),
                source: blob('d', "zip"),
                converter: 1,
                reason: ryn_api::conversion::ConversionFailure::Damaged,
            },
        ]
    );
}

const NOT_NEEDED_FIXTURE: &str = "tests/fixtures/log-v1/000011.jsonl";

#[test]
fn version_1_conversion_not_needed_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(NOT_NEEDED_FIXTURE);
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(
        events,
        vec![Event::ConversionNotNeeded {
            book: BookId(42),
            source: blob('c', "epub"),
            converter: 1,
        }]
    );
}

const WORDS_FIXTURE: &str = "tests/fixtures/log-v1/000012.jsonl";

#[test]
fn version_1_my_words_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(WORDS_FIXTURE);
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(
        events,
        vec![
            Event::WordSaved {
                term: "forlornness".into(),
                library: LibraryId("lib-1".into()),
                book: BookId(42),
                saved_at: Timestamp(1_791_100_000_000),
            },
            Event::WordSaved {
                term: "Perfunctory".into(),
                library: LibraryId("lib-1".into()),
                book: BookId(42),
                saved_at: Timestamp(1_791_100_001_000),
            },
            Event::WordRemoved {
                term: "perfunctory".into(),
            },
        ]
    );
    let written: Vec<String> = events
        .iter()
        .zip(903..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_791_100_002_000), OWNER, event))
        .collect();
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}

/// Each record of the frozen segments has its own sequence number: a library of every
/// segment loads each record, and a record of a test is never the duplicate of another.
#[test]
fn each_record_of_the_frozen_segments_has_its_own_sequence_number() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/log-v1");
    let mut seen = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir(&fixtures).unwrap() {
        let path = entry.unwrap().path();
        if !path.extension().is_some_and(|e| e == "jsonl") {
            continue;
        }
        for record in log::read_segment(&path).unwrap().records {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if let Some(other) = seen.insert(record.seq, name.clone()) {
                panic!("seq {} is in {other} and in {name}", record.seq);
            }
        }
    }
}

/// A library whose log holds every frozen segment opens. The registered device and its
/// device path read back from the cache.
#[test]
fn a_log_of_every_frozen_segment_loads_and_devices_read_back() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/log-v1");
    let data = tempfile::tempdir().unwrap();
    let log_dir = data.path().join("log");
    std::fs::create_dir_all(&log_dir).unwrap();
    for entry in std::fs::read_dir(&fixtures).unwrap() {
        let entry = entry.unwrap();
        if !entry.path().extension().is_some_and(|e| e == "jsonl") {
            continue;
        }
        std::fs::copy(entry.path(), log_dir.join(entry.file_name())).unwrap();
    }
    let store = ryn_store::Store::open(
        data.path(),
        &data.path().join("cache/index.db"),
        std::sync::Arc::new(ryn_store::SystemClock),
        OWNER,
    )
    .unwrap();
    let cache = store.cache();
    assert!(
        cache
            .annotation_times(BookId(42))
            .unwrap()
            .contains_key("durable-uuid")
    );
    let device = cache.registered_device(DEVICE_KEY).unwrap().unwrap();
    assert_eq!(device.model.as_deref(), Some("Kobo Libra Colour"));
    assert_eq!(device.volume, "KOBOeReader");
    assert_eq!(device.first_seen, Timestamp(1_790_000_000_000));
    assert_eq!(device.name.as_deref(), Some("Bedside Kobo"));
    assert_eq!(
        cache.last_sync(DEVICE_KEY).unwrap(),
        Some(Timestamp(1_792_000_000_000))
    );
    assert_eq!(cache.recent_syncs(10).unwrap().len(), 2);
    assert_eq!(cache.registered_device("kobo:other").unwrap(), None);
    assert_eq!(
        cache
            .device_path(BookId(42), DEVICE_KEY)
            .unwrap()
            .as_deref(),
        Some("Books/A - B.kepub.epub")
    );
}

const VOICE_FIXTURE: &str = "tests/fixtures/log-v1/000013.jsonl";

fn voice_events() -> Vec<Event> {
    vec![
        Event::VoiceDetected {
            book: BookId(1),
            voice: Some("en-AU".into()),
            source: Some(ryn_api::VoiceSource::Setting),
            rules: 1,
        },
        Event::VoiceDetected {
            book: BookId(1),
            voice: None,
            source: None,
            rules: 1,
        },
        Event::VoiceChosen {
            book: BookId(1),
            voice: Some("en-GB".into()),
        },
        Event::VoiceChosen {
            book: BookId(1),
            voice: None,
        },
    ]
}

#[test]
fn version_1_voice_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(VOICE_FIXTURE);
    let written: Vec<String> = voice_events()
        .iter()
        .zip(906..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_791_800_000_000), OWNER, event))
        .collect();
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, voice_events());
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}

const BOOK_FACTS_FIXTURE: &str = "tests/fixtures/log-v1/000014.jsonl";

/// The records of the rating of a read, the spoiler flag, the review on a reading
/// service, the metadata fetch, and the time read in the reader.
fn book_facts_events() -> Vec<Event> {
    let book = BookId(42);
    vec![
        Event::ReadSet {
            book,
            read: 2,
            started: Some(Timestamp(1_791_900_000_000)),
            finished: Some(Timestamp(1_791_950_000_000)),
            outcome: ReadOutcome::Finished,
            rating: Some(16),
        },
        Event::ReviewSpoilersSet {
            book,
            spoilers: true,
            at: Timestamp(1_791_960_000_000),
        },
        Event::ServiceReviewUpdated {
            book,
            service: "goodreads".into(),
            updated: Some(Timestamp(1_559_174_400_000)),
        },
        Event::ServiceReviewUpdated {
            book,
            service: "goodreads".into(),
            updated: None,
        },
        Event::MetadataFetched {
            book,
            sources: vec!["openlibrary".into(), "google".into()],
            at: Timestamp(1_791_970_000_000),
        },
        Event::ReadingTimeRecorded {
            book,
            started: Timestamp(1_791_980_000_000),
            seconds: 1_260,
            sample_words: 4_800,
            sample_seconds: 1_140,
            sample_pages: 0,
        },
    ]
}

#[test]
fn version_1_book_facts_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(BOOK_FACTS_FIXTURE);
    let written: Vec<String> = book_facts_events()
        .iter()
        .zip(910..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_792_000_000_000), OWNER, event))
        .collect();
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, book_facts_events());
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}

const SECTION_FIXTURE: &str = "tests/fixtures/log-v1/000015.jsonl";

fn section_events() -> Vec<Event> {
    vec![
        Event::SectionChosen {
            book: BookId(42),
            genre: Some("science-fiction".into()),
        },
        Event::SectionChosen {
            book: BookId(42),
            genre: None,
        },
    ]
}

#[test]
fn version_1_section_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SECTION_FIXTURE);
    let written: Vec<String> = section_events()
        .iter()
        .zip(920..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_792_100_000_000), OWNER, event))
        .collect();
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, section_events());
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}

const DEVICE_SYNC_FIXTURE: &str = "tests/fixtures/log-v1/000020.jsonl";

/// The records of the devices and syncs of the Sync screen: a name, a forgotten device,
/// and the applied syncs with a device and with a reading service.
fn device_sync_events() -> Vec<Event> {
    vec![
        Event::DeviceRenamed {
            key: DEVICE_KEY.into(),
            name: Some("Bedside Kobo".into()),
        },
        Event::DeviceRenamed {
            key: "kobo:0e1f2a3b-4c5d-4f5a-9c7d-6f1d2c3a8b4e".into(),
            name: None,
        },
        Event::DeviceForgotten {
            key: "kobo:0e1f2a3b-4c5d-4f5a-9c7d-6f1d2c3a8b4e".into(),
        },
        Event::SyncApplied {
            peer: DEVICE_KEY.into(),
            direction: Some(ryn_api::SyncDirection::FromDevice),
            changes: 4,
            unticked: 1,
            left_out: 1,
            at: Timestamp(1_792_000_000_000),
        },
        Event::SyncApplied {
            peer: "service:goodreads".into(),
            direction: None,
            changes: 3,
            unticked: 0,
            left_out: 0,
            at: Timestamp(1_792_000_100_000),
        },
    ]
}

#[test]
fn version_1_device_and_sync_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(DEVICE_SYNC_FIXTURE);
    let written: Vec<String> = device_sync_events()
        .iter()
        .zip(1100..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_792_000_000_000), OWNER, event))
        .collect();
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, device_sync_events());
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}

const COVER_ORIGIN_FIXTURE: &str = "tests/fixtures/log-v1/000035.jsonl";

fn cover_origin_events() -> Vec<Event> {
    vec![
        Event::CoverSet {
            book: BookId(42),
            cover: Some(blob('a', "png")),
            origin: Some(ryn_api::CoverOrigin::Chosen),
        },
        Event::CoverSet {
            book: BookId(42),
            cover: Some(blob('b', "jpg")),
            origin: Some(ryn_api::CoverOrigin::BookFile),
        },
        Event::CoverSet {
            book: BookId(42),
            cover: Some(blob('d', "jpg")),
            origin: Some(ryn_api::CoverOrigin::Fetched("openlibrary".into())),
        },
    ]
}

#[test]
fn version_1_cover_records_with_an_origin_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(COVER_ORIGIN_FIXTURE);
    let written: Vec<String> = cover_origin_events()
        .iter()
        .zip(1500..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_793_000_000_000), OWNER, event))
        .collect();
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, cover_origin_events());
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}

const HEALTH_FIXTURE: &str = "tests/fixtures/log-v1/000041.jsonl";

fn health_events() -> Vec<Event> {
    vec![
        Event::NotDuplicates {
            books: vec![BookId(3), BookId(7)],
        },
        Event::BooksMerged {
            kept: BookId(3),
            removed: vec![BookId(9)],
            reads: None,
        },
        Event::FindingIgnored {
            book: BookId(3),
            check: "missing-details".into(),
            ignored: true,
        },
        Event::FindingIgnored {
            book: BookId(3),
            check: "missing-details".into(),
            ignored: false,
        },
    ]
}

#[test]
fn version_1_library_health_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(HEALTH_FIXTURE);
    let written: Vec<String> = health_events()
        .iter()
        .zip(1200..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_793_000_000_000), OWNER, event))
        .collect();
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, health_events());
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}

const SPINE_FIXTURE: &str = "tests/fixtures/log-v1/000043.jsonl";

fn spine_events() -> Vec<Event> {
    vec![
        Event::SpineSet {
            book: BookId(42),
            spine: Some(blob('a', "png")),
            origin: Some(ryn_api::SpineOrigin::Chosen),
            width: 95,
            height: 480,
        },
        Event::SpineSet {
            book: BookId(42),
            spine: Some(blob('b', "jpg")),
            origin: Some(ryn_api::SpineOrigin::BookFile),
            width: 60,
            height: 512,
        },
        Event::SpineSet {
            book: BookId(42),
            spine: None,
            origin: None,
            width: 0,
            height: 0,
        },
    ]
}

#[test]
fn version_1_spine_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SPINE_FIXTURE);
    let written: Vec<String> = spine_events()
        .iter()
        .zip(1400..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_793_700_000_000), OWNER, event))
        .collect();
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, spine_events());
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}

const SETTLED_COVER_FIXTURE: &str = "tests/fixtures/log-v1/000042.jsonl";

fn settled_cover_events() -> Vec<Event> {
    vec![Event::TallerCoverNotFound {
        book: BookId(42),
        cover: blob('a', "png"),
        sources: vec!["openlibrary".into(), "google".into()],
    }]
}

#[test]
fn version_1_taller_cover_not_found_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SETTLED_COVER_FIXTURE);
    let written: Vec<String> = settled_cover_events()
        .iter()
        .zip(1300..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_793_500_000_000), OWNER, event))
        .collect();
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, settled_cover_events());
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}

const BOOKMARK_FIXTURE: &str = "tests/fixtures/log-v1/000044.jsonl";

/// A bookmark with a chapter title, one before the first entry of the table of contents,
/// and a removed bookmark.
fn bookmark_events() -> Vec<Event> {
    vec![
        Event::BookmarkSet {
            book: BookId(42),
            id: "7c9e6679-7425-40de-944b-e07fc1f90ae7".into(),
            chapter: "OEBPS/text/chapter20.xhtml".into(),
            offset: 1234,
            title: Some("Book II · Chapter XX".into()),
            text: "Two hours later, Dorothea was seated".into(),
            created: Timestamp(1_793_800_000_000),
        },
        Event::BookmarkSet {
            book: BookId(42),
            id: "b".into(),
            chapter: "OEBPS/cover.xhtml".into(),
            offset: 0,
            title: None,
            text: String::new(),
            created: Timestamp(1_793_800_000_000),
        },
        Event::BookmarkRemoved {
            book: BookId(42),
            id: "b".into(),
        },
    ]
}

const SMART_SHELF_FIXTURE: &str = "tests/fixtures/log-v1/000045.jsonl";

/// A smart shelf with a rule of a newer app, and a removed smart shelf.
fn smart_shelf_events() -> Vec<Event> {
    use ryn_api::{SmartCondition, SmartField, SmartMatch, SmartRule, SmartRules};
    vec![
        Event::SmartShelfSet {
            id: "a".into(),
            name: "Short unread books".into(),
            rules: SmartRules {
                matching: SmartMatch::Any,
                rules: vec![
                    SmartRule {
                        field: SmartField::Pages,
                        condition: SmartCondition::IsUnder,
                        value: "300".into(),
                    },
                    SmartRule {
                        field: SmartField::Other("mood".into()),
                        condition: SmartCondition::Other("feels-like".into()),
                        value: "calm".into(),
                    },
                ],
            },
        },
        Event::SmartShelfRemoved { id: "b".into() },
    ]
}

#[test]
fn version_1_smart_shelf_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SMART_SHELF_FIXTURE);
    let written: Vec<String> = smart_shelf_events()
        .iter()
        .zip(1600..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_793_900_000_000), OWNER, event))
        .collect();
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, smart_shelf_events());
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}

#[test]
fn version_1_bookmark_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(BOOKMARK_FIXTURE);
    let written: Vec<String> = bookmark_events()
        .iter()
        .zip(1550..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_793_800_000_000), OWNER, event))
        .collect();
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, bookmark_events());
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}

const NOT_DUPLICATES_UNDONE_FIXTURE: &str = "tests/fixtures/log-v1/000048.jsonl";

/// The Undo of "Not duplicates".
fn not_duplicates_undone_events() -> Vec<Event> {
    vec![Event::NotDuplicatesUndone {
        books: vec![BookId(3), BookId(7)],
    }]
}

#[test]
fn version_1_not_duplicates_undone_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(NOT_DUPLICATES_UNDONE_FIXTURE);
    let written: Vec<String> = not_duplicates_undone_events()
        .iter()
        .zip(1700..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_794_000_000_000), OWNER, event))
        .collect();
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, not_duplicates_undone_events());
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}

const SERVICE_FIXTURE: &str = "tests/fixtures/log-v1/000049.jsonl";

/// The base of a sync with a reading service, with each field and with none, and the
/// progress that the app sent to the service.
fn service_events() -> Vec<Event> {
    vec![
        Event::ServiceBaseSet {
            book: BookId(42),
            service: "goodreads".into(),
            account: None,
            remote_id: None,
            status: Some(ReadingStatus::CurrentlyReading),
            shelves: vec!["favorites".into(), "to-read".into()],
            rating: Some(8),
            review: Some("A slow start, then a fine book.".into()),
            review_spoilers: true,
            read_at: Some(Timestamp(1_793_664_000_000)),
        },
        Event::ServiceBaseSet {
            book: BookId(42),
            service: "goodreads".into(),
            account: None,
            remote_id: None,
            status: None,
            shelves: Vec::new(),
            rating: None,
            review: None,
            review_spoilers: false,
            read_at: None,
        },
        Event::ServiceProgressSent {
            book: BookId(42),
            service: "goodreads".into(),
            account: None,
            remote_id: None,
            percent: 37,
            at: Timestamp(1_794_100_000_000),
        },
    ]
}

#[test]
fn version_1_reading_service_records_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SERVICE_FIXTURE);
    let written: Vec<String> = service_events()
        .iter()
        .zip(1800..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_794_100_000_000), OWNER, event))
        .collect();
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, service_events());
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}

const OPTIONAL_FIELDS_FIXTURE: &str = "tests/fixtures/log-v1/000050.jsonl";

/// The optional fields of known records that a record can be without: the source of a
/// progress, the notes of a conversion in part, the pages of time read in a comic, a rating
/// of quarter stars (15 is 3¾ stars), and the format that a merged book reads.
fn optional_field_events() -> Vec<Event> {
    vec![
        Event::ProgressRecorded {
            book: BookId(42),
            percent: 61.5,
            at: Timestamp(1_795_000_000_000),
            source: Some(DEVICE_KEY.into()),
        },
        Event::ConversionAdded {
            book: BookId(42),
            source: blob('f', "pdf"),
            blob: blob('e', "epub"),
            size: 54_321,
            converter: 3,
            notes: vec![ryn_api::conversion::ConversionNote::ImagesOverLimit { count: 3 }],
        },
        Event::ReadingTimeRecorded {
            book: BookId(42),
            started: Timestamp(1_794_990_000_000),
            seconds: 600,
            sample_words: 0,
            sample_seconds: 540,
            sample_pages: 30,
        },
        Event::RatingSet {
            book: BookId(42),
            rating: Some(15),
            at: Timestamp(1_795_000_000_000),
        },
        Event::ReadSet {
            book: BookId(42),
            read: 3,
            started: Some(Timestamp(1_794_000_000_000)),
            finished: Some(Timestamp(1_795_000_000_000)),
            outcome: ReadOutcome::Finished,
            rating: Some(15),
        },
        Event::ServiceBaseSet {
            book: BookId(42),
            service: "goodreads".into(),
            account: None,
            remote_id: None,
            status: None,
            shelves: Vec::new(),
            rating: Some(15),
            review: None,
            review_spoilers: false,
            read_at: None,
        },
        Event::BooksMerged {
            kept: BookId(3),
            removed: vec![BookId(9)],
            reads: Some(Format::Mobi),
        },
    ]
}

#[test]
fn version_1_records_with_optional_fields_still_read() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(OPTIONAL_FIELDS_FIXTURE);
    let written: Vec<String> = optional_field_events()
        .iter()
        .zip(1900..)
        .map(|(event, seq)| log::encode_line(seq, Timestamp(1_795_000_000_000), OWNER, event))
        .collect();
    let segment = log::read_segment(&path).unwrap();
    assert!(!segment.discarded_partial);
    let events: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
    assert_eq!(events, optional_field_events());
    assert_eq!(written.concat(), std::fs::read_to_string(&path).unwrap());
}
