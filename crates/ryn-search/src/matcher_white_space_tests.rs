use ryn_test_rules::cpu::assert_linear;

use super::*;

fn found(text: &str, query: &str) -> Vec<String> {
    let text: Vec<char> = text.chars().collect();
    find(&[&text], &query_chars(query))
        .into_iter()
        .map(|m| text[m.start as usize..m.end as usize].iter().collect())
        .collect()
}

#[test]
fn a_run_of_white_space_in_the_query_is_one_space() {
    for query in [
        "two three",
        "two  three",
        "two\n\nthree",
        "two\r\n\tthree",
        "two\u{a0}three",
        "two \u{202f}\u{ad} three",
    ] {
        assert_eq!(found("one two three", query), ["two three"], "{query:?}");
    }
    assert_eq!(found("other, the end", "the  "), ["the "]);
    assert!(found("twothree", "two  three").is_empty());
}

#[test]
fn a_run_of_white_space_in_the_text_is_one_space() {
    for text in [
        "two  three",
        "two\n\nthree",
        "two\u{a0}three",
        "two \u{ad}\u{202f} three",
    ] {
        assert_eq!(found(text, "two three"), [text]);
        assert_eq!(found(text, "TWO \n THREE"), [text]);
    }
    assert_eq!(found("a \n b  c", " "), [" \n ", "  "]);
    assert_eq!(found("a \n b", " b"), [" \n b"]);
    assert_eq!(found("a \n b", "a "), ["a \n "]);
    assert_eq!(found("two  \u{ad}three", "two "), ["two  "]);
}

#[test]
fn a_long_run_of_white_space_does_not_make_the_scan_slow() {
    let query = query_chars(" x");
    let spaces = |size| vec![' '; size];
    assert_linear("a find in a run of spaces", 2_000, spaces, |text| {
        assert!(find(&[&text], &query).is_empty());
    });
}
