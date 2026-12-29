use super::*;

#[test]
fn four_double_quotes_for_each_single_quote_is_double_quote_style() {
    assert!(has_double_quote_style(8, 2));
    assert!(!has_double_quote_style(7, 2));
    assert!(has_double_quote_style(4, 0));
}
