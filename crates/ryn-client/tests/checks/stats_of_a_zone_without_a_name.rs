#![cfg(target_os = "linux")]

use ryn_api::calls::*;
use ryn_api::{Day, ReadingPosition, StatsQuery, StatsRange, StatsScope, Timestamp};
use ryn_store::StepClock;

use crate::two_computers::{Computer, small_book};

#[test]
fn stats_count_in_the_local_time_of_a_copied_zone_file() {
    ryn_test_rules::own_process!();
    let dir = tempfile::tempdir().unwrap();
    // In 2021 this zone had summer time, and the rule at the end of its file has none.
    let zone = dir.path().join("localtime");
    std::fs::copy("/usr/share/zoneinfo/America/Mexico_City", &zone).unwrap();
    // SAFETY: the test has a process of its own, and no other thread reads the environment while
    // it changes.
    unsafe { std::env::set_var("TZ", &zone) };

    let at_23_30_of_30_june = Timestamp::parse_rfc3339("2021-07-01T04:30:00Z").unwrap();
    let clock = StepClock::at(at_23_30_of_30_june.0, 1);
    let mac = Computer::with_clock(&clock);
    let (library, book) = mac.library_with(&small_book("Emma"));
    let chapter = mac.client.open_reader(&library, book).unwrap().chapters[0].clone();
    for offset in 1..=6 {
        clock.advance(60);
        let position = ReadingPosition {
            chapter: chapter.clone(),
            offset,
        };
        mac.client
            .set_reading_position(&library, book, &position)
            .unwrap();
    }
    mac.client.close_reader(&library, book).unwrap();

    let query = StatsQuery {
        scope: StatsScope::Library(library),
        range: StatsRange::Month,
        day: None,
        zone: None,
        years_of: None,
    };
    let stats = mac.client.reading_stats(&query).unwrap();
    assert_eq!(stats.seconds, 6 * 60);
    assert_eq!(stats.today, Day::new(2021, 6, 30));
    assert_eq!(stats.by_hour[23], 6 * 60, "{:?}", stats.by_hour);
}
