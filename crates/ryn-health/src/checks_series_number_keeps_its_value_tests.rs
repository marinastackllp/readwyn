//! The text of a check writes the number of a series as it is: a whole number past the
//! range of `i64` does not become the last `i64`.

use super::*;

#[test]
fn a_whole_number_past_the_range_of_i64_keeps_its_value() {
    assert_eq!(number(1e30), format!("1{}", "0".repeat(30)));
}

#[test]
fn a_normal_number_keeps_its_text() {
    assert_eq!(number(2.0), "2");
    assert_eq!(number(2.5), "2.5");
}
