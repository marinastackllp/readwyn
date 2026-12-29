use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, Day, ReadingPosition, StatsQuery, StatsRange, StatsScope, Timestamp};
use ryn_store::StepClock;

const PIRANESI: BookId = BookId(7);

fn at(s: &str) -> i64 {
    Timestamp::parse_rfc3339(s).unwrap().0
}

#[test]
fn a_pause_of_more_than_5_minutes_counts_nothing_and_a_night_starts_a_new_day() {
    let clock = StepClock::at(at("2026-10-21T23:50:00Z"), 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported_books(&[PIRANESI]);

    let reader = env.core.open_reader(&lib, PIRANESI).unwrap();
    let chapter = reader.chapters[0].clone();
    let mut offset = 0;
    let mut turn = |env: &Env| {
        offset += 40;
        env.core
            .set_reading_position(
                &lib,
                PIRANESI,
                &ReadingPosition {
                    chapter: chapter.clone(),
                    offset,
                },
            )
            .unwrap();
    };

    for seconds in [60, 301, 60] {
        clock.advance(seconds);
        turn(&env);
    }
    clock.set(at("2026-10-22T08:00:00Z"));
    turn(&env);
    for _ in 0..9 {
        clock.advance(60);
        turn(&env);
    }
    env.core.close_reader(&lib, PIRANESI).unwrap();

    let stats = env
        .core
        .reading_stats(&StatsQuery {
            scope: StatsScope::Library(lib.clone()),
            range: StatsRange::Week,
            day: None,
            zone: Some("UTC".into()),
            years_of: None,
        })
        .unwrap();
    assert_eq!(stats.today, Day::new(2026, 10, 22));
    assert_eq!(stats.seconds, 660, "11 minutes counted in all");
    let on = |day: Day| {
        stats
            .bars
            .iter()
            .find(|b| b.first == day)
            .map_or(0, |b| b.seconds)
    };
    let wednesday = on(Day::new(2026, 10, 21));
    let thursday = on(Day::new(2026, 10, 22));
    assert_eq!(
        (wednesday, thursday),
        (120, 540),
        "bug: the 9 minutes read on Thursday morning count on Wednesday night \
         (Wednesday {wednesday} s, Thursday {thursday} s)"
    );
    assert_eq!(
        stats.by_hour[8], 540,
        "bug: the reading of 08:00 to 08:09 is not in the hour of 8 AM"
    );
}
