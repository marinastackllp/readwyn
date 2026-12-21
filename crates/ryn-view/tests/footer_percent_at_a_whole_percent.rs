//! The footer of the reader shows the whole percent of a place: a place at exactly 53 %
//! or 59 % of the text shows 53 % or 59 %, as the core, the library, and
//! `ReaderModel::percent` do. The share of the place is an `f32`, and 0.53 as an `f32` is
//! a little less than 0.53.

use ryn_api::reading_place::{percent_at, share_at};
use ryn_view::reader::footer::footer_percent;

#[test]
fn the_footer_percent_of_a_place_at_53_percent_is_53() {
    // A book of 100,000 characters in two chapters. The page starts at character 53,000:
    // 53 % of the text is before it.
    let lengths = [60_000u32, 40_000];
    for (offset, whole) in [(53_000u32, 53u64), (59_000, 59)] {
        assert_eq!(
            percent_at(&lengths, 0, offset),
            whole,
            "the whole percent of the place"
        );
        let shown = footer_percent(share_at(&lengths, 0, offset));
        assert_eq!(
            shown, whole,
            "the footer shows {shown}% for a place with exactly {whole}% of the text \
             before it"
        );
    }
}

#[test]
fn the_footer_percent_is_the_whole_percent_of_the_place_at_each_percent() {
    let lengths = [100_000u32];
    for offset in (0..=100_000u32).step_by(500).chain([1, 52_999, 99_999]) {
        let shown = footer_percent(share_at(&lengths, 0, offset));
        assert_eq!(
            shown,
            percent_at(&lengths, 0, offset),
            "the footer percent of the place at character {offset} of 100,000"
        );
    }
}
