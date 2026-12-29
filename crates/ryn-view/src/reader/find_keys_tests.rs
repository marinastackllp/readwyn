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

fn three() -> Find {
    let mut find = Find::new();
    find.query = "distance".into();
    find.matches = vec![hit(10), hit(200), hit(400)];
    find.current = Some(0);
    find.contexts.insert(0, context("Light and Distance"));
    find.next_key = "Ctrl+G".into();
    find
}

#[test]
fn the_words_of_a_match_name_the_keys_until_it_shows() {
    type Change = fn(&mut Find);
    let cases: [(Change, &str); 5] = [
        (
            |_| (),
            "Match 1 of 3: Light and Distance. Return shows it on the page, and Return again \
             or Ctrl+G goes to the next match.",
        ),
        (
            |find| find.contexts.clear(),
            "Match 1 of 3. Return shows it on the page, and Return again or Ctrl+G goes to \
             the next match.",
        ),
        (
            |find| find.matches.truncate(1),
            "Match 1 of 1: Light and Distance. Return shows it on the page.",
        ),
        (|find| find.shown = true, "Match 1 of 3: Light and Distance"),
        (
            |find| {
                find.shown = true;
                find.contexts.clear();
            },
            "Match 1 of 3",
        ),
    ];
    for (change, words) in cases {
        let mut find = three();
        change(&mut find);
        assert_eq!(find.spoken_position().as_deref(), Some(words));
    }
}

#[test]
fn the_first_return_keeps_the_words_of_the_status() {
    let mut find = three();
    find.update_status(false);
    let before = find.status_words().map(str::to_owned);
    find.shown = true;
    find.update_status(false);
    assert_eq!(find.status_words().map(str::to_owned), before);
}
