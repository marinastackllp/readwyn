//! The texts of group E of the Tamil review (`docs/ui/text.md`, "The check of the screens
//! in each language"): words that the code wrote in English. The language of a process is
//! set once, before its first text, so these tests have a binary of their own. Each test
//! sets Tamil at its start: the call is a no-op after the first.

use ryn_api::ReviewCard;
use ryn_view::stats::{CardVisual, card_visual};

fn in_tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".into(),
        wanted: "ta".into(),
    });
}

/// True if `text` has a letter of the Latin script.
fn has_latin(text: &str) -> bool {
    text.chars().any(|c| c.is_ascii_alphabetic())
}

/// The value menu of the Rating rule of a smart shelf: "3½ stars" in English (T71).
#[test]
fn the_ratings_of_a_smart_shelf_rule_are_in_tamil() {
    in_tamil();
    for quarters in (2..=20).step_by(2) {
        let words = ryn_api::smart::rating_words(quarters);
        assert!(!has_latin(&words), "{quarters}: {words}");
    }
    assert_eq!(ryn_api::smart::rating_words(14), "3½ நட்சத்திரங்கள்");
    assert_eq!(ryn_api::smart::rating_words(2), "½ நட்சத்திரம்");
}

/// The labels under the bars of the months of the story card of the busiest month:
/// "J F M A M J J A S O N D" in English (T72).
#[test]
fn the_month_labels_of_the_story_card_are_in_tamil() {
    in_tamil();
    let card = ReviewCard::When {
        busiest_month: 3,
        month_seconds: vec![1; 12],
        favourite_hour: 22,
        by_hour: vec![1; 24],
    };
    let Some(CardVisual::When { month_letters, .. }) = card_visual(&card) else {
        panic!("the card shows bars");
    };
    assert_eq!(month_letters.len(), 12);
    for letter in &month_letters {
        assert!(!has_latin(letter), "{month_letters:?}");
    }
    assert_eq!(month_letters[0], "ஜ");
}
