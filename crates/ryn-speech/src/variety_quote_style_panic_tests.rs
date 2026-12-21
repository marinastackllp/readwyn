use super::*;

#[test]
fn more_than_a_quarter_of_the_largest_count_of_single_quotes_is_not_double_quote_style() {
    assert!(!has_double_quote_style(4, (1 << 30) + 1));
}

#[test]
fn the_largest_count_of_double_quotes_against_a_few_single_quotes_is_double_quote_style() {
    assert!(has_double_quote_style(usize::MAX, 3));
}

#[test]
fn four_double_quotes_for_each_single_quote_is_double_quote_style() {
    assert!(has_double_quote_style(8, 2));
    assert!(!has_double_quote_style(7, 2));
    assert!(has_double_quote_style(4, 0));
}
