//! A `Stylesheet` reads at most `MAX_CSS_BYTES` of CSS, counted before its copies, and a
//! declaration reads a bounded number of values.

use super::*;

#[test]
fn a_sheet_is_read_only_up_to_the_room_that_is_left() {
    let mut css = String::from("p { text-indent: 1em }");
    css.push_str(&" ".repeat(MAX_CSS_BYTES));
    css.push_str("h1 { text-indent: 3em }");
    let mut sheet = Stylesheet::default();
    sheet.add(&css);
    assert_eq!(sheet.declarations("p", &[]).text_indent, Some(1.0));
    assert_eq!(sheet.declarations("h1", &[]).text_indent, None);
    assert!(sheet.is_full());
}

#[test]
fn a_margin_of_more_than_four_values_sets_nothing() {
    let value = "1em ".repeat(1_000_000);
    let declarations = parse_declarations(&format!("margin: {value}"));
    assert_eq!(declarations.margin_top, None);
    assert_eq!(declarations.margin_bottom, None);
    assert_eq!(declarations.margin_left, None);
    let four = parse_declarations("margin: 1em 0 2em 3em");
    assert_eq!(four.margin_top, Some(1.0));
    assert_eq!(four.margin_bottom, Some(2.0));
    assert_eq!(four.margin_left, Some(3.0));
}
