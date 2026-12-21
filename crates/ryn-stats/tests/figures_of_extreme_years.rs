use std::sync::mpsc;
use std::time::Duration;

use ryn_api::{BookId, Day, LibraryId, StatsRange, Timestamp};
use ryn_host::zone::Fixed;
use ryn_stats::figures::{FactBook, FactSession, Facts, figures};

/// A client at Level::Reading can send a StatsQuery with the year i32::MAX (or call
/// YearReview with it). The figures of that year must come back quickly, with at most
/// the 12 month bars of one year, and must not panic, wrap, or loop over 2^32 years.
#[test]
fn sec_year_figures_of_year_i32_max_stay_bounded() {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let facts = Facts::default();
        let today = Day::new(2026, 11, 3);
        let f = figures(
            &Fixed(0),
            &facts,
            StatsRange::Year,
            Day::new(i32::MAX, 1, 1),
            today,
        );
        let _ = tx.send(f.bars.len());
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(bars) => assert!(
            bars <= 12,
            "the figures of one year gave {bars} month bars, expected at most 12"
        ),
        Err(mpsc::RecvTimeoutError::Timeout) => {
            panic!("the figures of the year i32::MAX did not return in 10 s (the bar loop wraps)")
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            panic!("the figures of the year i32::MAX panicked (overflow of the year)")
        }
    }
}

/// The log can hold a reading-time record with a start far before year 1 (a record of
/// another device or a sync service). The All-time figures must still come back quickly:
/// the range and its month bars start at 0001-01-01, not hundreds of millions of years
/// before today.
#[test]
fn sec_all_time_figures_of_a_session_before_year_1_stay_bounded() {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let facts = Facts {
            books: vec![FactBook {
                library: LibraryId("home".into()),
                id: BookId(0),
                title: "A".into(),
                authors: vec!["B".into()],
                series: None,
                genre: None,
                pages: None,
                words: None,
                comic: false,
                time_spent: 0,
            }],
            sessions: vec![FactSession {
                book: 0,
                // About 285 million years before 1970.
                started: Timestamp(-9_000_000_000_000_000_000),
                seconds: 600,
                sample_words: 0,
                sample_seconds: 0,
                sample_pages: 0,
            }],
            reads: Vec::new(),
        };
        let today = Day::new(2026, 11, 3);
        let f = figures(&Fixed(0), &facts, StatsRange::AllTime, today, today);
        let _ = tx.send((f.first, f.last, f.bars.len()));
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok((first, last, bars)) => {
            assert_eq!(first, Day::new(1, 1, 1));
            assert_eq!(last, Day::new(2026, 11, 3));
            assert_eq!(
                bars,
                2025 * 12 + 11,
                "the month bars run from 0001-01 to 2026-11"
            );
        }
        Err(mpsc::RecvTimeoutError::Timeout) => panic!(
            "the All-time figures of a session before year 1 did not return in 10 s \
             (the range runs over hundreds of millions of years)"
        ),
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            panic!("the All-time figures of a session before year 1 panicked")
        }
    }
}
