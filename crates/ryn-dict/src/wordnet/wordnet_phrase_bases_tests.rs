use super::*;

use crate::wordnet::test_files::words_with_forms;

fn installed(words: &[(&str, &str, Option<&str>)]) -> (tempfile::TempDir, WordNet) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dictionary = WordNet::new(dir.path());
    dictionary
        .install(&mut words_with_forms(words).as_bytes())
        .expect("the install works");
    (dir, dictionary)
}

fn headword(dictionary: &WordNet, term: &str) -> Option<String> {
    dictionary.entry(term).map(|entry| entry.headword)
}

fn first_reading(dictionary: &WordNet, paragraph: &str, word: &str) -> (String, String) {
    let at = paragraph.find(word).expect("the word is in the paragraph");
    let lookup = dictionary.look_up(paragraph, at).expect("a lookup");
    let reading = lookup.readings.into_iter().next().expect("a reading");
    (reading.text, reading.entry.expect("an entry").headword)
}

#[test]
fn a_possessive_after_an_inflected_verb_reads_as_ones() {
    let (_dir, dictionary) = installed(&[
        ("hi", "n", None),
        ("IT", "n", None),
        ("temper", "n", None),
        ("lose", "v", Some("lost")),
        ("lose one's temper", "v", None),
    ]);
    for possessive in ["his", "its", "her", "His"] {
        let term = format!("lost {possessive} temper");
        assert_eq!(
            headword(&dictionary, &term).as_deref(),
            Some("lose one's temper"),
            "{term}"
        );
        assert_eq!(
            first_reading(&dictionary, &format!("then {term} again"), "lost"),
            (term, "lose one's temper".to_owned())
        );
    }
}

#[test]
fn a_possessive_is_not_a_form_of_a_noun_in_a_phrase() {
    let (_dir, dictionary) = installed(&[("IT", "n", None), ("at it", "r", None)]);
    assert_eq!(headword(&dictionary, "at it").as_deref(), Some("at it"));
    assert_eq!(headword(&dictionary, "at its"), None);
}
