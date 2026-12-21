//! A number of days between stored dates stays in the range of the figure: it does not
//! wrap around.

use super::day_count;

#[test]
fn a_count_in_the_range_keeps_its_value() {
    assert_eq!(day_count(0), 0);
    assert_eq!(day_count(365), 365);
}

#[test]
fn a_negative_count_is_zero() {
    assert_eq!(day_count(-3), 0);
}

#[test]
fn a_count_past_the_range_is_the_last_value() {
    assert_eq!(day_count(5_000_000_000), u32::MAX);
}
