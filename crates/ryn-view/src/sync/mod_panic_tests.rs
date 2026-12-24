use super::*;

fn mid_2026() -> Timestamp {
    Timestamp::parse_rfc3339("2026-06-15T12:00:00Z").unwrap()
}

#[test]
fn a_sync_at_the_ends_of_time_shows_a_date() {
    let now = mid_2026();
    assert_eq!(
        sync_time(Timestamp(i64::MAX), now, |_| 3600),
        "1\u{a0}Jan\u{a0}1970"
    );
    assert_eq!(
        sync_time(Timestamp(i64::MIN), now, |_| -3600),
        "1\u{a0}Jan\u{a0}1970"
    );
    assert_eq!(
        sync_day(Timestamp(i64::MAX), now, |_| 3600),
        "1\u{a0}Jan\u{a0}1970"
    );
    assert_eq!(
        sync_day(Timestamp(i64::MIN), now, |_| -3600),
        "1\u{a0}Jan\u{a0}1970"
    );
}
