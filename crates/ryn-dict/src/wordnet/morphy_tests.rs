use super::*;

fn of(word: &str, class: &str) -> Vec<String> {
    candidates(word)
        .into_iter()
        .filter(|(c, _)| *c == class)
        .map(|(_, w)| w)
        .collect()
}

#[test]
fn a_noun_loses_its_plural_ending() {
    assert_eq!(of("boxes", "n"), ["boxe", "box"]);
    assert_eq!(of("glasses", "n"), ["glasse", "glass"]);
    assert_eq!(of("churches", "n"), ["churche", "church"]);
    assert_eq!(of("policemen", "n"), ["policeman"]);
    assert_eq!(of("ladies", "n"), ["ladie", "lady"]);
}

#[test]
fn a_verb_loses_its_ending() {
    assert_eq!(of("looked", "v"), ["looke", "look"]);
    assert_eq!(of("hoping", "v"), ["hope", "hop"]);
    assert_eq!(of("tries", "v"), ["trie", "try", "tri"]);
    assert_eq!(of("running", "v"), ["runne", "runn"]);
}

#[test]
fn an_adjective_loses_its_comparison() {
    assert_eq!(of("greater", "a"), ["great", "greate"]);
    assert_eq!(of("largest", "a"), ["larg", "large"]);
}

#[test]
fn a_noun_with_ful_keeps_ful_after_the_rules() {
    assert_eq!(of("boxesful", "n"), ["boxeful", "boxful"]);
    assert!(of("ful", "n").is_empty());
}

#[test]
fn a_word_without_a_suffix_has_no_candidate_and_never_itself() {
    assert!(candidates("up").is_empty());
    assert!(candidates("s").is_empty());
    assert!(!candidates("press").iter().any(|(_, w)| w == "press"));
}
