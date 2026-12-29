use super::*;

#[test]
fn a_sheet_is_read_only_up_to_the_room_that_is_left() {
    let mut sheet = Stylesheet {
        limits: Limits {
            bytes: 60,
            ..Limits::default()
        },
        ..Stylesheet::default()
    };
    sheet.add("p { text-indent: 1em }");
    assert!(!sheet.is_full());
    sheet.add(
        "h1 { text-indent: 2em } /* \u{e9}\u{e9}\u{e9}\u{e9}\u{e9} */ h2 { text-indent: 3em }",
    );
    assert_eq!(sheet.declarations("p", &[]).text_indent, Some(1.0));
    assert_eq!(sheet.declarations("h1", &[]).text_indent, Some(2.0));
    assert_eq!(sheet.declarations("h2", &[]).text_indent, None);
    let mut exact = Stylesheet {
        limits: Limits {
            bytes: 22,
            ..Limits::default()
        },
        ..Stylesheet::default()
    };
    exact.add("p { text-indent: 1em }");
    assert!(exact.is_full());
    assert_eq!(exact.declarations("p", &[]).text_indent, Some(1.0));
}

#[test]
fn a_margin_of_more_than_four_values_sets_nothing() {
    let five = parse_declarations("margin: 1em 1em 1em 1em 1em");
    assert_eq!(five.margin_top, None);
    assert_eq!(five.margin_bottom, None);
    assert_eq!(five.margin_left, None);
    let four = parse_declarations("margin: 1em 0 2em 3em");
    assert_eq!(four.margin_top, Some(1.0));
    assert_eq!(four.margin_bottom, Some(2.0));
    assert_eq!(four.margin_left, Some(3.0));
}
