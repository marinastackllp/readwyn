use super::*;

fn mid_2026() -> Timestamp {
    Timestamp::parse_rfc3339("2026-06-15T12:00:00Z").unwrap()
}

#[test]
fn a_bookmark_made_at_the_ends_of_time_shows_a_date_in_any_time_zone() {
    // The offset of this computer is east or west of UTC: one of the two ends overflows
    // without the clamp.
    assert_eq!(
        date_text(Timestamp(i64::MAX), mid_2026()),
        "1\u{a0}Jan\u{a0}1970"
    );
    assert_eq!(
        date_text(Timestamp(i64::MIN), mid_2026()),
        "1\u{a0}Jan\u{a0}1970"
    );
}
