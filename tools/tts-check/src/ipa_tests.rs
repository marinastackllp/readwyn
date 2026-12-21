use super::*;

#[test]
fn stress_length_ties_and_spaces_go() {
    assert_eq!(normalize("həlˈoʊ wˈɜːld"), "həloʊwɜld");
    assert_eq!(normalize("ˌt͡ʃeɪ̯n"), "tʃeɪ̯n");
    assert_eq!(normalize("lə- mˈɔ̃d"), "ləmɔ̃d");
}

#[test]
fn a_language_switch_of_espeak_goes() {
    assert_eq!(normalize("(en)wˈiːk(fr)"), "wik");
}

#[test]
fn the_two_letters_g_are_one() {
    assert_eq!(normalize("gˈoʊ"), normalize("ɡoʊ"));
}

#[test]
fn a_precomposed_letter_is_its_letter_and_its_diacritic() {
    assert_eq!(normalize("n\u{00E3}w"), normalize("na\u{0303}w"));
    assert_eq!(distance(&normalize("\u{00E3}"), &normalize("a\u{0303}")), 0);
}

#[test]
fn a_phoneme_keeps_its_diacritics() {
    assert_eq!(units("mɔ̃d"), vec!["m", "ɔ̃", "d"]);
}

#[test]
fn the_distance_counts_phonemes() {
    assert_eq!(distance("kat", "kat"), 0);
    assert_eq!(distance("kat", "kɑt"), 1);
    assert_eq!(distance("mɔ̃d", "mɔd"), 1);
    assert_eq!(distance("abc", ""), 3);
}
