//! The keys that the first match of a search names for a screen reader.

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

/// A find bar on "distance" with three matches, the first current, as the front end opens
/// it: with the key of the next match.
fn three() -> Find {
    let mut find = Find::new();
    find.query = "distance".into();
    find.matches = vec![hit(10), hit(200), hit(400)];
    find.current = Some(0);
    find.contexts.insert(0, context("Light and Distance"));
    find.next_key = "Ctrl+G".into();
    find
}

/// The field says the first match and the key to the next one, and the first Return goes to
/// the next match, not to match 1 again.
#[test]
fn a_match_that_the_page_does_not_show_yet_names_return_and_the_next_key() {
    let find = three();
    assert_eq!(
        find.spoken_position().as_deref(),
        Some(
            "Match 1 of 3: Light and Distance. Return shows it on the page, and Return again \
             or Ctrl+G goes to the next match."
        )
    );
}

#[test]
fn a_shown_match_names_no_keys() {
    let mut find = three();
    find.shown = true;
    assert_eq!(
        find.spoken_position().as_deref(),
        Some("Match 1 of 3: Light and Distance")
    );
}

#[test]
fn a_match_without_its_text_names_the_keys_too() {
    let mut find = three();
    find.contexts.clear();
    assert_eq!(
        find.spoken_position().as_deref(),
        Some(
            "Match 1 of 3. Return shows it on the page, and Return again or Ctrl+G goes to \
             the next match."
        )
    );
}

#[test]
fn a_single_match_names_only_return() {
    let mut find = three();
    find.matches.truncate(1);
    assert_eq!(
        find.spoken_position().as_deref(),
        Some("Match 1 of 1: Light and Distance. Return shows it on the page.")
    );
}

/// The first Return shows the match: the live status keeps its words, and says nothing
/// again (the front end says the match itself).
#[test]
fn the_first_return_keeps_the_words_of_the_status() {
    let mut find = three();
    find.update_status(false);
    let before = find.status_words().map(str::to_owned);
    find.shown = true;
    find.update_status(false);
    assert_eq!(find.status_words().map(str::to_owned), before);
}
