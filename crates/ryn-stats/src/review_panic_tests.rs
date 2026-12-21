//! The share of the top genre stays 0 to 100 for any count of books or seconds.

use super::percent_of;

#[test]
fn the_share_of_a_genre_with_every_book_of_a_huge_year_is_100() {
    assert_eq!(percent_of(42_949_673, 42_949_673), 100);
    assert_eq!(percent_of(u64::from(u32::MAX), u64::from(u32::MAX)), 100);
}

#[test]
fn the_share_of_the_most_seconds_is_100() {
    assert_eq!(percent_of(u64::MAX, u64::MAX), 100);
    assert_eq!(percent_of(u64::MAX / 2, u64::MAX), 49);
}

#[test]
fn the_share_rounds_down_and_an_empty_whole_counts_as_one() {
    assert_eq!(percent_of(1, 3), 33);
    assert_eq!(percent_of(0, 0), 0);
    assert_eq!(percent_of(7, 0), 100);
}
