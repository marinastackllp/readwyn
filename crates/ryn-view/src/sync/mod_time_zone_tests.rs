use super::*;

fn at(time: &str) -> Timestamp {
    Timestamp::parse_rfc3339(time).unwrap()
}

pub(crate) fn berlin(utc: i64) -> i64 {
    let winter = at("2026-10-25T01:00:00Z").0 / 1000;
    if utc < winter { 7200 } else { 3600 }
}

#[test]
fn a_time_from_before_a_clock_change_keeps_the_clock_of_its_day() {
    let now = at("2026-10-25T12:00:00Z");
    let before = at("2026-10-24T12:02:00Z");
    assert_eq!(sync_time(before, now, berlin), "Yesterday, 14:02");
    assert_eq!(
        sync_time(at("2026-10-24T22:30:00Z"), now, berlin),
        "Today, 00:30"
    );
    assert_eq!(sync_day(at("2026-10-24T22:30:00Z"), now, berlin), "today");
    let later = at("2026-12-08T15:00:00Z");
    assert_eq!(
        sync_time(at("2026-10-19T22:30:00Z"), later, berlin),
        "20\u{a0}Oct"
    );
}
