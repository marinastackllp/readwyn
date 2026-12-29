use ryn_api::{BookMatch, MatchContext};

use super::*;

fn hit(start: u32) -> BookMatch {
    BookMatch {
        chapter: 0,
        start,
        end: start + 8,
    }
}

fn context(text: &str) -> MatchContext {
    MatchContext {
        before: String::new(),
        text: text.into(),
        after: String::new(),
        chapter_title: None,
        percent: 0.0,
    }
}

fn find(query: &str, starts: &[u32], around: &str) -> Find {
    let mut find = Find::new();
    find.query = query.into();
    find.matches = starts.iter().map(|s| hit(*s)).collect();
    find.current = (!starts.is_empty()).then_some(0);
    if !starts.is_empty() {
        find.contexts.insert(0, context(around));
    }
    find.next_key = "Ctrl+G".into();
    find
}

#[test]
fn a_text_that_ends_a_sentence_gets_no_second_full_stop() {
    let one = find(
        "extra hour",
        &[10],
        "counts the extra hour of a winter night.",
    );
    assert_eq!(
        one.spoken_position().as_deref(),
        Some("Match 1 of 1: counts the extra hour of a winter night. Return shows it on the page.")
    );
    let three = find("tide", &[10, 20, 30], "Is the tide high?");
    assert_eq!(
        three.spoken_position().as_deref(),
        Some(
            "Match 1 of 3: Is the tide high? Return shows it on the page, and Return again or \
             Ctrl+G goes to the next match."
        )
    );
    let quoted = find("lamp", &[10], "“Light the lamp.”");
    assert_eq!(
        quoted.spoken_position().as_deref(),
        Some("Match 1 of 1: “Light the lamp.” Return shows it on the page.")
    );
    let middle = find("lamp", &[10], "the keeper lit the lamp at dusk");
    assert_eq!(
        middle.spoken_position().as_deref(),
        Some("Match 1 of 1: the keeper lit the lamp at dusk. Return shows it on the page.")
    );
}

#[test]
fn a_new_query_without_a_match_is_said_again() {
    let mut bar = find("harbour office", &[], "");
    bar.update_status(false);
    assert_eq!(bar.status_words(), Some("No matches"));
    let first = bar.said_serial;
    bar.query = "harbour".into();
    bar.update_status(false);
    assert_eq!(bar.status_words(), Some("No matches"));
    assert_ne!(bar.said_serial, first, "the second query is a new result");
    let mut runs = find("harbour", &[], "");
    runs.update_status(false);
    runs.searching = true;
    runs.update_status(false);
    assert_eq!(runs.status_words(), None, "the search still runs");
}

#[test]
fn the_same_result_keeps_its_serial() {
    let mut bar = find("harbour", &[], "");
    bar.update_status(false);
    let first = bar.said_serial;
    bar.update_status(false);
    assert_eq!(bar.said_serial, first);
    let mut bar = find("lam", &[10, 20], "the lamp");
    bar.update_status(false);
    let first = bar.said_serial;
    bar.query = "lamp".into();
    bar.update_status(false);
    assert_eq!(bar.said_serial, first);
}

#[test]
fn a_key_without_a_match_says_the_result_again() {
    let mut bar = find("harbour", &[], "");
    bar.update_status(false);
    let first = bar.said_serial;
    assert_eq!(bar.next_match(true), None);
    assert!(bar.say_again());
    assert_ne!(bar.said_serial, first);
    assert_eq!(bar.status_words(), Some("No matches"));
    let mut quiet = Find::new();
    assert!(!quiet.say_again());
}
