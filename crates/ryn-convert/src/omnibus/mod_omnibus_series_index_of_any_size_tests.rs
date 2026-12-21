//! A series index that the metadata writes keeps its value at any size.

use super::format_index;

#[test]
fn a_usual_index_is_written_as_before() {
    assert_eq!(format_index(3.0), "3");
    assert_eq!(format_index(-0.0), "0");
    assert_eq!(format_index(1.5), "1.5");
}

#[test]
fn a_whole_number_past_the_range_of_i64_keeps_its_value() {
    assert_eq!(format_index(1e19), "10000000000000000000");
    assert_eq!(format_index(-1e19), "-10000000000000000000");
}
