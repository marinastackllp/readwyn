use super::*;

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

#[test]
fn a_match_covers_the_soft_hyphens_inside_it_and_none_at_its_edges() {
    for (text, query, start, end) in [
        ("It was a won\u{AD}der\u{AD}ful day.", "Wonderful", 9, 20),
        ("won\u{AD}der\u{AD}ful", "won", 0, 3),
        ("won\u{AD}der\u{AD}ful", "der", 4, 7),
    ] {
        let expected = Match {
            chapter: 0,
            start,
            end,
        };
        assert_eq!(
            find(&[&chars(text)], &query_chars(query)),
            [expected],
            "{query}"
        );
    }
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
