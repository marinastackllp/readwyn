//! The preview writes the number of a series as it is: a whole number past the range of
//! `i64` does not become the last `i64`.

use super::*;

fn text(index: f64) -> String {
    series_text(Some(&SeriesRef {
        name: "Saga".into(),
        index,
    }))
}

#[test]
fn a_whole_number_past_the_range_of_i64_keeps_its_value() {
    assert_eq!(text(1e30), format!("Saga, book 1{}", "0".repeat(30)));
}

#[test]
fn a_normal_number_keeps_its_text() {
    assert_eq!(text(2.0), "Saga, book 2");
    assert_eq!(text(2.5), "Saga, book 2.5");
}
