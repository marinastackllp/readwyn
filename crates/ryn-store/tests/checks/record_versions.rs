//! The files of `tests/fixtures/log-v1` are frozen: never write them again. The shape of version 1
//! must always read.

use std::collections::BTreeSet;
use std::path::PathBuf;

use ryn_api::{BookId, Format, LibraryId, ReadOutcome, ReadingStatus, SeriesRef, Timestamp};
use ryn_store::{BlobRef, Event, log};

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
            at: None,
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
            undated: false,
        },
        Event::TimeSpentRecorded {
            book,
            seconds: 3600,
            at,
            device: None,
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

fn reading_position_events() -> Vec<Event> {
    vec![Event::ReadingPositionSet {
        book: BookId(42),
        chapter: "OEBPS/text/அறம் 1.xhtml".into(),
        offset: 1234,
        block: 0,
        at: Timestamp(1_700_000_000_000),
    }]
}

fn conversion_events() -> Vec<Event> {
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
}

fn conversion_not_needed_events() -> Vec<Event> {
    vec![Event::ConversionNotNeeded {
        book: BookId(42),
        source: blob('c', "epub"),
        converter: 1,
    }]
}

fn my_words_events() -> Vec<Event> {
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
}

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

fn settled_cover_events() -> Vec<Event> {
    vec![Event::TallerCoverNotFound {
        book: BookId(42),
        cover: blob('a', "png"),
        sources: vec!["openlibrary".into(), "google".into()],
    }]
}

fn bookmark_events() -> Vec<Event> {
    vec![
        Event::BookmarkSet {
            book: BookId(42),
            id: "7c9e6679-7425-40de-944b-e07fc1f90ae7".into(),
            chapter: "OEBPS/text/chapter20.xhtml".into(),
            offset: 1234,
            block: 0,
            title: Some("Book II · Chapter XX".into()),
            text: "Two hours later, Dorothea was seated".into(),
            created: Timestamp(1_793_800_000_000),
        },
        Event::BookmarkSet {
            book: BookId(42),
            id: "b".into(),
            chapter: "OEBPS/cover.xhtml".into(),
            offset: 0,
            block: 0,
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

fn not_duplicates_undone_events() -> Vec<Event> {
    vec![Event::NotDuplicatesUndone {
        books: vec![BookId(3), BookId(7)],
    }]
}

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

fn optional_field_events() -> Vec<Event> {
    vec![
        Event::ProgressRecorded {
            book: BookId(42),
            percent: 61.5,
            at: Timestamp(1_795_000_000_000),
            source: Some(DEVICE_KEY.into()),
            undated: false,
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

fn frozen(name: &str) -> PathBuf {
    ryn_test_rules::tree::source_tree()
        .expect("the tree of the tests")
        .join("crates/ryn-store/tests/fixtures/log-v1")
        .join(name)
}

fn frozen_segments() -> BTreeSet<String> {
    std::fs::read_dir(frozen(""))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".jsonl"))
        .collect()
}

#[test]
fn every_kind_of_record_of_version_1_still_reads_and_is_written_the_same() {
    // The number of the first record and the time of the records, if this app writes the same bytes.
    let segments = [
        ("000001.jsonl", expected(), None),
        ("000002.jsonl", expected_annotations(), None),
        ("000003.jsonl", expected_context(), None),
        ("000004.jsonl", expected_anchor(), None),
        ("000005.jsonl", expected_durable_anchor(), None),
        ("000006.jsonl", reading_position_events(), None),
        ("000007.jsonl", expected_mac_highlight(), None),
        ("000009.jsonl", expected_device(), None),
        ("000010.jsonl", conversion_events(), None),
        ("000011.jsonl", conversion_not_needed_events(), None),
        (
            "000012.jsonl",
            my_words_events(),
            Some((903, 1_791_100_002_000)),
        ),
        (
            "000013.jsonl",
            voice_events(),
            Some((906, 1_791_800_000_000)),
        ),
        (
            "000014.jsonl",
            book_facts_events(),
            Some((910, 1_792_000_000_000)),
        ),
        (
            "000015.jsonl",
            section_events(),
            Some((920, 1_792_100_000_000)),
        ),
        (
            "000020.jsonl",
            device_sync_events(),
            Some((1100, 1_792_000_000_000)),
        ),
        (
            "000035.jsonl",
            cover_origin_events(),
            Some((1500, 1_793_000_000_000)),
        ),
        (
            "000041.jsonl",
            health_events(),
            Some((1200, 1_793_000_000_000)),
        ),
        (
            "000042.jsonl",
            settled_cover_events(),
            Some((1300, 1_793_500_000_000)),
        ),
        (
            "000043.jsonl",
            spine_events(),
            Some((1400, 1_793_700_000_000)),
        ),
        (
            "000044.jsonl",
            bookmark_events(),
            Some((1550, 1_793_800_000_000)),
        ),
        (
            "000045.jsonl",
            smart_shelf_events(),
            Some((1600, 1_793_900_000_000)),
        ),
        (
            "000048.jsonl",
            not_duplicates_undone_events(),
            Some((1700, 1_794_000_000_000)),
        ),
        (
            "000049.jsonl",
            service_events(),
            Some((1800, 1_794_100_000_000)),
        ),
        (
            "000050.jsonl",
            optional_field_events(),
            Some((1900, 1_795_000_000_000)),
        ),
    ];
    let named: BTreeSet<String> = segments.iter().map(|s| s.0.to_owned()).collect();
    assert_eq!(named, frozen_segments());
    for (name, events, writes) in segments {
        let segment = log::read_segment(&frozen(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(!segment.discarded_partial, "{name}");
        assert!(segment.records.iter().all(|r| r.by == OWNER), "{name}");
        let read: Vec<Event> = segment.records.into_iter().map(|r| r.event).collect();
        assert_eq!(read, events, "{name}");
        let Some((first, at)) = writes else { continue };
        let written: String = events
            .iter()
            .zip(first..)
            .map(|(event, seq)| log::encode_line(seq, Timestamp(at), OWNER, event))
            .collect();
        assert_eq!(
            written,
            std::fs::read_to_string(frozen(name)).unwrap(),
            "{name}"
        );
    }
}

#[test]
fn a_log_of_every_frozen_segment_loads_and_devices_read_back() {
    let data = tempfile::tempdir().unwrap();
    let log_dir = data.path().join("log");
    std::fs::create_dir_all(&log_dir).unwrap();
    let mut numbers = BTreeSet::new();
    for name in frozen_segments() {
        std::fs::copy(frozen(&name), log_dir.join(&name)).unwrap();
        for record in log::read_segment(&frozen(&name)).unwrap().records {
            assert!(
                numbers.insert(record.seq),
                "{name}: seq {} again",
                record.seq
            );
        }
    }
    let store = ryn_store::Store::open(
        data.path(),
        &data.path().join("cache/index.db"),
        ryn_store::StepClock::at(1_800_000_000_000, 0),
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
