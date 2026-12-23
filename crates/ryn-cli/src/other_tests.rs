use super::*;

#[test]
fn the_year_of_a_review_without_a_year_is_the_year_of_the_local_date() {
    for (now, offset, year) in [
        ("2027-01-01T01:00:00Z", -5 * 3600, 2026),
        ("2026-12-31T21:30:00Z", 5 * 3600 + 1800, 2027),
        ("2027-01-01T00:00:00Z", -5 * 3600, 2026),
        ("2026-12-31T21:30:00Z", 0, 2026),
    ] {
        let now = Timestamp::parse_rfc3339(now).unwrap();
        assert_eq!(this_year(now, |_| offset), year, "{now} at {offset} s");
    }
}
