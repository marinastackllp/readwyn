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

#[test]
fn the_loose_fold_leaves_out_the_joiners_inside_a_word() {
    assert_eq!(fold("ශ්\u{200D}රී"), fold("ශ්රී"));
    assert_eq!(fold("می\u{200C}خواهم"), fold("میخواهم"));
}

#[test]
fn a_cyrillic_letter_folds_the_same_with_its_mark_apart() {
    for (apart, whole) in [
        ("Толстои\u{306}", "Толстой"),
        ("Короле\u{308}в", "Королёв"),
        ("Семе\u{308}н", "Семён"),
        ("Украі\u{308}на", "Україна"),
        ("Бы\u{301}ков", "Быков"),
    ] {
        assert_eq!(fold(apart), fold(whole), "{whole}");
        assert!(has_words(&fold(apart), &words(whole)), "{whole}");
    }
    assert!(!has_words(&fold("Толстои\u{306}"), &words("толстои")));
}

#[test]
fn a_capital_or_an_accent_does_not_keep_a_letter_from_being_written_out() {
    assert_eq!(fold("GROẞE"), "grosse");
    assert_eq!(fold("Ǣlfric"), "aelfric");
    assert_eq!(fold("ǽ Ǿ"), "ae o");
    assert!(has_words(&fold("DIE GROẞE REISE"), &words("große")));
}

#[test]
fn the_fold_of_a_folded_character_is_the_same() {
    // Each block of Unicode 17 with a case or a decomposition. Of the Hangul syllables, the first
    // ones hold each form.
    let letters = [
        '\0'..='\u{10ff}',
        '\u{13a0}'..='\u{13ff}',
        '\u{1b00}'..='\u{24ff}',
        '\u{2a00}'..='\u{33ff}',
        '\u{a640}'..='\u{ac1f}',
        '\u{f900}'..='\u{ffff}',
        '\u{10400}'..='\u{107bf}',
        '\u{10c80}'..='\u{10d8f}',
        '\u{11080}'..='\u{115cf}',
        '\u{118a0}'..='\u{1193f}',
        '\u{16100}'..='\u{1613f}',
        '\u{16d40}'..='\u{16edf}',
        '\u{1cc00}'..='\u{1ccff}',
        '\u{1d150}'..='\u{1d1ff}',
        '\u{1d400}'..='\u{1d7ff}',
        '\u{1e000}'..='\u{1e08f}',
        '\u{1e900}'..='\u{1e95f}',
        '\u{1ee00}'..='\u{1eeff}',
        '\u{1f100}'..='\u{1f2ff}',
        '\u{1fbf0}'..='\u{1fbff}',
        '\u{2f800}'..='\u{2fa1f}',
    ];
    let mut folded = String::new();
    for c in letters.into_iter().flatten() {
        folded.clear();
        fold_letter(c.encode_utf8(&mut [0; 4]), &mut folded);
        if !folded.chars().eq([c]) {
            assert_eq!(fold(&folded), folded, "U+{:04X}", c as u32);
        }
    }
}
