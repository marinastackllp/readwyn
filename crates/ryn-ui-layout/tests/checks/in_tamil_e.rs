use crate::common::in_language;
use ryn_api::ReviewCard;
use ryn_view::stats::{CardVisual, card_visual};

fn has_latin(text: &str) -> bool {
    text.chars().any(|c| c.is_ascii_alphabetic())
}

#[test]
fn the_ratings_of_a_smart_shelf_rule_are_in_tamil() {
    ryn_test_rules::own_process!();
    in_language("ta");
    for quarters in (2..=20).step_by(2) {
        let words = ryn_api::smart::rating_words(quarters);
        assert!(!has_latin(&words), "{quarters}: {words}");
    }
    assert_eq!(ryn_api::smart::rating_words(14), "3½ நட்சத்திரங்கள்");
    assert_eq!(ryn_api::smart::rating_words(2), "½ நட்சத்திரம்");
}

#[test]
fn the_month_labels_of_the_story_card_are_in_tamil() {
    ryn_test_rules::own_process!();
    in_language("ta");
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
