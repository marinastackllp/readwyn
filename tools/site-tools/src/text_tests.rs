use super::*;

#[test]
fn a_value_is_quoted_as_the_reports_show_it() {
    assert_eq!(quoted("seamless"), "'seamless'");
    assert_eq!(quoted("let's"), "\"let's\"");
    assert_eq!(quoted("a'b\"c"), "'a\\'b\"c'");
    assert_eq!(quoted("a\\b\n"), "'a\\\\b\\n'");
    assert_eq!(quoted("a\u{a0}b\u{200a}c"), "'a\\xa0b\\u200ac'");
    assert_eq!(quoted("\u{2014}"), "'\u{2014}'");
}

#[test]
fn lines_split_at_each_line_end() {
    assert_eq!(lines("\na\r\nb\rc\u{2028}d\n"), ["", "a", "b", "c", "d"]);
    assert_eq!(lines("a\n\n"), ["a", ""]);
    assert_eq!(lines(""), Vec::<&str>::new());
}

#[test]
fn head_counts_characters() {
    assert_eq!(head("\u{2014}abc", 2), "\u{2014}a");
    assert_eq!(head("ab", 5), "ab");
}
