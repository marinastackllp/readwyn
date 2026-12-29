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

fn headwords(dictionary: &WordNet, paragraph: &str, word: &str) -> Vec<String> {
    let at = paragraph.find(word).expect("the word is in the paragraph");
    let lookup = dictionary.look_up(paragraph, at).expect("a lookup");
    lookup
        .readings
        .into_iter()
        .map(|r| {
            assert_eq!(r.text, word);
            r.entry.expect("an entry").headword
        })
        .collect()
}

#[test]
fn a_form_of_two_headwords_shows_both() {
    let (_dir, dictionary) = installed(&[
        ("do", "v", None),
        ("doe", "n", None),
        ("good", "a", Some("better")),
        ("better", "v", None),
        ("life", "n", Some("lives")),
        ("live", "v", None),
        ("well", "r", Some("better")),
    ]);
    assert_eq!(
        headwords(&dictionary, "what he does now", "does"),
        ["doe", "do"]
    );
    assert_eq!(
        headwords(&dictionary, "she lives alone", "lives"),
        ["life", "live"]
    );
    assert_eq!(
        headwords(&dictionary, "he felt better then", "better"),
        ["better", "good", "well"]
    );
}

#[test]
fn sec_a_form_of_many_headwords_shows_a_bounded_number() {
    let words: Vec<String> = (0..BASES + 2).map(|n| format!("base{n}")).collect();
    let words: Vec<(&str, &str, Option<&str>)> = words
        .iter()
        .map(|word| (word.as_str(), "n", Some("shape")))
        .collect();
    let (_dir, dictionary) = installed(&words);
    let shown = headwords(&dictionary, "a shape there", "shape");
    assert_eq!(shown.len(), BASES);
    assert_eq!(shown[0], "base0");
}
