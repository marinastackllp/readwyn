use ryn_api::{AnnotationKind, BookId, ReadOutcome, Timestamp};
use ryn_store::StepClock;
use ryn_store::{Event, StatsHighlight, StatsRead, StatsSession, Store};

/// A library with one book that has time read, a finished read, and a highlight, and
/// one book without reading data.
fn library() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        StepClock::at(1_000_000, 0),
        "owner-1",
    )
    .unwrap();
    let book = BookId(1);
    store
        .append(vec![
            Event::BookAdded {
                book,
                title: "Dune".into(),
                authors: vec!["Frank Herbert".into()],
                added_at: Timestamp(5),
            },
            Event::BookAdded {
                book: BookId(2),
                title: "Emma".into(),
                authors: vec!["Jane Austen".into()],
                added_at: Timestamp(6),
            },
            Event::ReadingTimeRecorded {
                book,
                started: Timestamp(100),
                seconds: 60,
                sample_words: 200,
                sample_seconds: 50,
                sample_pages: 0,
            },
            Event::ReadSet {
                book,
                read: 1,
                started: Some(Timestamp(10)),
                finished: Some(Timestamp(20)),
                outcome: ReadOutcome::Finished,
                rating: Some(8),
            },
            Event::AnnotationSet {
                book,
                id: "h1".into(),
                kind: AnnotationKind::Highlight,
                text: "Fear is the mind-killer.".into(),
                note: None,
                chapter_title: None,
                chapter_index: Some(1),
                chapter_progress: 0.5,
                position: "p1".into(),
                created: Some(Timestamp(30)),
                modified: Some(Timestamp(30)),
                source: "mac".into(),
                color: ryn_api::HighlightColor::Yellow,
                context: None,
                anchor: None,
                location: None,
            },
        ])
        .unwrap();
    (dir, store)
}

#[test]
fn mut_stats_sessions_give_each_record_of_time_read() {
    let (_dir, store) = library();
    let sessions = store.cache().stats_sessions().unwrap();
    assert_eq!(
        sessions,
        [StatsSession {
            book: BookId(1),
            started: Timestamp(100),
            seconds: 60,
            sample_words: 200,
            sample_seconds: 50,
            sample_pages: 0,
        }]
    );
}

#[test]
fn mut_stats_reads_give_each_finished_read() {
    let (_dir, store) = library();
    let reads = store.cache().stats_reads().unwrap();
    assert_eq!(
        reads,
        [StatsRead {
            book: BookId(1),
            started: Some(Timestamp(10)),
            finished: Timestamp(20),
            rating: Some(8),
        }]
    );
}

#[test]
fn mut_stats_highlights_give_each_highlight_with_a_date() {
    let (_dir, store) = library();
    let highlights = store.cache().stats_highlights().unwrap();
    assert_eq!(
        highlights,
        [StatsHighlight {
            book: BookId(1),
            created: Timestamp(30),
            text: "Fear is the mind-killer.".into(),
        }]
    );
}

#[test]
fn mut_stats_books_give_the_books_with_reading_data() {
    let (_dir, store) = library();
    let books = store.cache().stats_books().unwrap();
    assert_eq!(books.len(), 1, "{books:?}");
    assert_eq!(books[0].id, BookId(1));
    assert_eq!(books[0].title, "Dune");
    assert_eq!(books[0].authors, ["Frank Herbert"]);
    assert_eq!(books[0].time_spent, 60);
    // A second call gives the same books: the temporary table of the IDs is emptied.
    assert_eq!(store.cache().stats_books().unwrap(), books);
}

#[test]
fn mut_stats_books_say_which_books_are_comics() {
    let (_dir, mut store) = library();
    assert!(!store.cache().stats_books().unwrap()[0].comic);
    let blob = store.put_blob_bytes(b"CBZ pages", "cbz").unwrap();
    store
        .append(vec![Event::FormatAdded {
            book: BookId(1),
            format: ryn_api::Format::Cbz,
            blob,
            size: 9,
            original_name: None,
        }])
        .unwrap();
    assert!(store.cache().stats_books().unwrap()[0].comic);
}
