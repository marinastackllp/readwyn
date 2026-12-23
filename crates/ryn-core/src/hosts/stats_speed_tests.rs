use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{BookId, ReadOutcome, StatsQuery, StatsRange, StatsScope, Timestamp};
use ryn_store::Event;

use super::support::core;
use ryn_store::StepClock;

/// 60,000 books, 20,000 finished reads over 15 years, a Kobo time on 5,000 books,
/// and three reading records a day for three years.
fn events() -> Vec<Event> {
    const DAY: i64 = 86_400_000;
    let mut events = Vec::new();
    let start = Timestamp::parse_rfc3339("2011-01-01T00:00:00Z").unwrap().0;
    for i in 0..60_000u64 {
        let book = BookId(i + 1);
        events.push(Event::BookAdded {
            book,
            title: format!("Book {i}"),
            authors: vec![format!("Author {}", i % 9000)],
            added_at: Timestamp(start + i as i64),
        });
        events.push(Event::GenresSet {
            book,
            genres: vec!["Fantasy".into(), "Fiction".into()],
        });
        events.push(Event::PageCountSet {
            book,
            pages: Some(200 + (i % 400) as u32),
            estimated: false,
        });
        if i % 3 == 0 {
            events.push(Event::ReadSet {
                book,
                read: 1,
                started: None,
                finished: Some(Timestamp(start + (i / 3) as i64 * 23_652_000)),
                outcome: ReadOutcome::Finished,
                rating: Some((i % 10) as u8 + 1),
            });
        }
        if i % 12 == 1 {
            events.push(Event::TimeSpentRecorded {
                book,
                seconds: 3 * 3600,
                at: Timestamp(start),
            });
        }
    }
    let reading = Timestamp::parse_rfc3339("2023-10-01T19:00:00Z").unwrap().0;
    for d in 0..1100i64 {
        for s in 0..3 {
            events.push(Event::ReadingTimeRecorded {
                book: BookId(((d * 7) % 60_000 + 1) as u64),
                started: Timestamp(reading + d * DAY + s * 3_600_000),
                seconds: 900,
                sample_words: 3000,
                sample_seconds: 720,
                sample_pages: 0,
            });
        }
    }
    events
}

/// Each range counts in less than 100 ms in a release build, through the Backend and in the
/// time zone Europe/Berlin, also the first count after a change of the library, which reads
/// the store too. On 2026-10-22 on the M5 host: 1.5 to 6.5 ms for a range, 50 ms for the
/// first count, and 11 ms for a year in review; a debug build takes about ten times as long,
/// and its limits are wider.
#[test]
fn a_library_of_60000_books_counts_each_range_in_less_than_100_ms() {
    let limit = |ms: u64| Duration::from_millis(if cfg!(debug_assertions) { ms * 4 } else { ms });
    let dir = tempfile::tempdir().unwrap();
    let now = Timestamp::parse_rfc3339("2026-10-22T12:00:00Z").unwrap().0;
    let core = core(dir.path(), StepClock::at(now, 1));
    let library = core.create_library("60000 books").unwrap().id;
    core.with_store(&library, |store| ryn_host::store::append(store, events()))
        .unwrap();
    let query = |range| StatsQuery {
        scope: StatsScope::Library(library.clone()),
        range,
        day: None,
        zone: Some("Europe/Berlin".into()),
        years_of: None,
    };
    // The CPU time (`ryn_test_rules::cpu::spent`): the load of other processes does not
    // move it, and it counts the helper threads of the store.
    let cpu = ryn_test_rules::cpu::spent;
    let started = cpu();
    let stats = core.reading_stats(&query(StatsRange::Month)).unwrap();
    let first = cpu().saturating_sub(started);
    assert!(stats.seconds > 0 && stats.finished_count == 0);
    let mut slowest = Duration::ZERO;
    for range in StatsRange::ALL {
        let started = cpu();
        let stats = core.reading_stats(&query(range)).unwrap();
        slowest = slowest.max(cpu().saturating_sub(started));
        if range == StatsRange::AllTime {
            assert_eq!(stats.finished_count, 20_000);
            assert_eq!(stats.undated_seconds, 5_000 * 3 * 3600);
        }
    }
    let started = cpu();
    core.year_review(&query(StatsRange::Year), 2025).unwrap();
    let review = cpu().saturating_sub(started);
    eprintln!("first count {first:?}, slowest range {slowest:?}, review {review:?}");
    assert!(slowest < limit(100), "{slowest:?}");
    assert!(review < limit(100), "{review:?}");
    assert!(first < limit(100), "{first:?}");
}
