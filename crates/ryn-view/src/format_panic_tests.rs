use super::*;

#[test]
fn the_longest_time_left_rounds_to_hours() {
    assert_eq!(
        time_left(Some(u64::MAX)).as_deref(),
        Some("about 5124095576030431 h left")
    );
}

#[test]
fn a_time_at_the_ends_of_time_is_many_days_ago_or_just_now() {
    assert_eq!(
        ago(Timestamp(i64::MIN), Timestamp(0)),
        "106751991167 days ago"
    );
    assert_eq!(ago(Timestamp(i64::MAX), Timestamp(i64::MIN)), "just now");
}
