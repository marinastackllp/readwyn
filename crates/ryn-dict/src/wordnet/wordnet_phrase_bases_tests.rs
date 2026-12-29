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

#[test]
fn a_phrase_is_found_with_each_base_form_of_its_words() {
    let (_dir, dictionary) = installed(&[
        ("get", "v", None),
        ("get things done", "v", None),
        ("leaf", "n", Some("leaves")),
        ("leave", "v", None),
        ("leave behind", "v", None),
        ("life", "n", Some("lives")),
        ("live", "v", None),
        ("live up to", "v", None),
        ("swing", "v", None),
        ("swing around", "v", None),
        ("swinge", "v", None),
        ("thing", "n", None),
    ]);
    for (term, word, phrase) in [
        ("lives up to", "lives", "live up to"),
        ("leaves behind", "leaves", "leave behind"),
        ("swinging around", "swinging", "swing around"),
        ("gets things done", "things", "get things done"),
    ] {
        assert_eq!(headword(&dictionary, term).as_deref(), Some(phrase));
        assert_eq!(
            first_reading(&dictionary, &format!("he {term} it"), word),
            (term.to_owned(), phrase.to_owned())
        );
    }
}

#[test]
fn sec_a_long_term_of_words_with_many_base_forms_ends() {
    // Two base forms of each of 32 words are 2^32 phrases.
    let (_dir, dictionary) = installed(&[
        ("base one", "n", Some("shape")),
        ("base two", "n", Some("shape")),
    ]);
    let term = vec!["shape"; crate::lookup::TERM_WORDS].join(" ");
    let found = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(1),
        "the entry of a term of words with two base forms each",
        move || headword(&dictionary, &term),
    );
    assert_eq!(found, None);
}
