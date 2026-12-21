use super::*;

#[test]
fn the_loose_fold_drops_case_and_accents() {
    assert_eq!(fold("Charlotte Brontë"), "charlotte bronte");
    assert_eq!(fold("Ångström’s CAFÉ"), "angstrom's cafe");
    assert_eq!(fold("Søren Straße"), "soren strasse");
    assert_eq!(fold("Jun'ichirō"), "jun'ichiro");
    assert_eq!(fold("ＡＢＣ"), "abc");
}

#[test]
fn the_loose_fold_keeps_the_letters_of_other_scripts() {
    assert_eq!(fold("Война и мир"), "война и мир");
    assert_eq!(fold("ΛΟΓΟΣ"), fold("λόγος"));
    assert_eq!(fold("ΣΟΦΙΑ"), fold("ςοφια"));
    // A query in its own fold is found in the fold of the text.
    assert!(fold("பொன்னியின் செல்வன்").contains(&fold("செல்வன்")));
    assert!(fold("村上春樹").contains(&fold("春樹")));
}

#[test]
fn the_words_of_a_query_are_folded_and_split_at_white_space() {
    assert_eq!(words("  Herbert   DUNE "), ["herbert", "dune"]);
    assert_eq!(words("Brontë\tJane\u{a0}Eyre"), ["bronte", "jane", "eyre"]);
    assert!(words("").is_empty());
    assert!(words(" \t ").is_empty());
}

/// Each word of a query must be in the text, in any order: "herbert dune" finds "Dune" by
/// Frank Herbert (`docs/library/view.md`, "The search").
#[test]
fn each_word_of_a_query_must_be_in_the_text_in_any_order() {
    let dune = fold("Dune Frank Herbert Dune Chronicles");
    assert!(has_words(&dune, &words("herbert dune")));
    assert!(has_words(&dune, &words("DUNE Herb")));
    assert!(has_words(&dune, &words("chron")));
    assert!(!has_words(&dune, &words("herbert emma")));
    assert!(!has_words(&dune, &words("herbret")));
    assert!(has_words(
        &fold("Jane Eyre Charlotte Brontë"),
        &words("Bronte")
    ));
    assert!(has_words(&dune, &words("  ")));
}
