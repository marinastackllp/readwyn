#[cfg(not(any(target_os = "macos", target_os = "linux")))]
use super::super::zone::Fixed;
use super::tests::{at, book};
use super::*;

/// A library of 60,000 books: 20,000 finished reads over 15 years and three years of
/// reading in the reader. Each range counts in well under the 100 ms of a screen
/// switch in a release build. The test counts the figures alone, in the CPU time of its
/// thread.
#[test]
fn a_large_library_counts_each_range_fast() {
    let mut facts = Facts::default();
    for i in 0..20_000 {
        let mut b = book(&format!("Book {i}"), &format!("Author {}", i % 3000));
        b.pages = Some(200 + (i % 400) as u32);
        b.genre = Some(Genre::LiteraryFiction);
        facts.books.push(b);
        facts.reads.push(FactRead {
            book: i,
            started: None,
            finished: Timestamp(at("2011-01-01T00:00:00Z").0 + i as i64 * 23_652_000),
            rating: Some((i % 10) as u8 + 1),
        });
    }
    let start = at("2023-10-01T20:00:00Z").0;
    for d in 0..1100 {
        for s in 0..3 {
            facts.sessions.push(FactSession {
                book: (d * 7) % 20_000,
                started: Timestamp(start + d as i64 * 86_400_000 + s * 600_000),
                seconds: 600,
                sample_words: 2000,
                sample_seconds: 480,
                sample_pages: 0,
            });
        }
    }
    let today = Day::new(2026, 10, 22);
    // The zone of the system with its daylight saving time, as the app counts.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    let zone = super::super::zone::Named::new("Europe/Berlin").unwrap();
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    let zone = Fixed(3600);
    for range in StatsRange::ALL {
        // CPU time (`ryn_test_rules::cpu`): the load of other processes does not move it.
        let t = ryn_test_rules::cpu::thread_cpu_time();
        let f = figures(&zone, &facts, range, today, today);
        let took = ryn_test_rules::cpu::thread_cpu_time().saturating_sub(t);
        // A debug build takes about ten times as long as a release build.
        let limit = if cfg!(debug_assertions) { 400 } else { 100 };
        assert!(took.as_millis() < limit, "{range:?}: {took:?}");
        assert!(f.seconds > 0 || range == StatsRange::Week);
    }
}
