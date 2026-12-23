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
