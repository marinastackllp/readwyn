//! A soft hyphen (U+00AD) in the text is no character for a match: the page does not
//! show it, and the user cannot type it. A match keeps the offsets of the text.

use super::*;

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

#[test]
fn a_query_matches_a_word_with_soft_hyphens_over_its_whole_range() {
    let text = chars("It was a won\u{AD}der\u{AD}ful day.");
    let matches = find(&[&text], &query_chars("Wonderful"));
    assert_eq!(
        matches,
        vec![Match {
            chapter: 0,
            start: 9,
            end: 20
        }]
    );
}

#[test]
fn a_match_does_not_start_or_end_on_a_soft_hyphen() {
    let text = chars("won\u{AD}der\u{AD}ful");
    assert_eq!(
        find(&[&text], &query_chars("der")),
        vec![Match {
            chapter: 0,
            start: 4,
            end: 7
        }]
    );
    assert_eq!(
        find(&[&text], &query_chars("won")),
        vec![Match {
            chapter: 0,
            start: 0,
            end: 3
        }]
    );
}

#[test]
fn a_soft_hyphen_in_the_query_is_left_out() {
    let text = chars("a wonderful day");
    assert_eq!(
        query_chars("won\u{AD}der\u{AD}ful"),
        query_chars("wonderful")
    );
    assert_eq!(find(&[&text], &query_chars("won\u{AD}derful")).len(), 1);
    assert!(
        query_chars("\u{AD}").is_empty(),
        "a soft hyphen alone finds nothing"
    );
}

#[test]
fn matches_with_soft_hyphens_do_not_overlap() {
    let text = chars("s\u{AD}s\u{AD}s\u{AD}s");
    let matches = find(&[&text], &query_chars("ss"));
    assert_eq!(
        matches,
        vec![
            Match {
                chapter: 0,
                start: 0,
                end: 3
            },
            Match {
                chapter: 0,
                start: 4,
                end: 7
            }
        ]
    );
}

#[test]
fn the_snippet_of_a_match_leaves_out_the_soft_hyphens() {
    let text = chars("It was a won\u{AD}der\u{AD}ful day.");
    let snippet = snippet(&text, 9, 20, 40);
    assert_eq!(snippet.before, "It was a ");
    assert_eq!(snippet.text, "wonderful");
    assert_eq!(snippet.after, " day.");
}
