use super::*;

use crate::wordnet::test_files::{lmf, nouns};

fn installed(words: &[&str]) -> (tempfile::TempDir, WordNet) {
    let words: Vec<(&str, &str)> = words.iter().map(|word| (*word, *word)).collect();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dictionary = WordNet::new(dir.path());
    dictionary
        .install(&mut nouns(&words).as_bytes())
        .expect("the install works");
    (dir, dictionary)
}

fn readings(
    dictionary: &WordNet,
    paragraph: &str,
    position: usize,
) -> Vec<(String, Option<String>)> {
    let lookup = dictionary
        .look_up(paragraph, position)
        .expect("a lookup")
        .readings;
    lookup
        .into_iter()
        .map(|r| (r.text, r.entry.map(|e| e.headword)))
        .collect()
}

fn found(text: &str, headword: &str) -> (String, Option<String>) {
    (text.to_owned(), Some(headword.to_owned()))
}

#[test]
fn the_possessive_of_a_word_gives_the_entry_of_the_word() {
    let (_dir, dictionary) = installed(&["king", "child", "china", "China"]);
    assert_eq!(
        readings(&dictionary, "the king’s horse", 5),
        [found("king’s", "king")]
    );
    assert_eq!(
        readings(&dictionary, "THE KING'S HORSE", 5),
        [found("KING'S", "king")]
    );
    for (possessive, word) in [
        ("king's", "king"),
        ("child’s", "child"),
        ("kings's", "king"),
        ("China’s", "China"),
    ] {
        let entry = dictionary.entry(possessive);
        assert!(entry.is_some(), "{possessive}");
        assert_eq!(entry, dictionary.entry(word), "{possessive}");
    }
}

#[test]
fn an_entry_that_has_the_possessive_comes_first() {
    let (_dir, dictionary) = installed(&["king", "king's ransom", "chemist's", "chemist"]);
    assert_eq!(
        readings(&dictionary, "a king’s ransom there", 3),
        [
            found("king’s ransom", "king's ransom"),
            found("king’s", "king"),
        ]
    );
    assert_eq!(
        readings(&dictionary, "a chemist's shop", 5),
        [
            found("chemist's", "chemist's"),
            found("chemist's", "chemist")
        ]
    );
}

#[test]
fn a_phrase_keeps_the_possessive_inside_it_and_loses_the_one_at_its_end() {
    let (_dir, dictionary) =
        installed(&["bull", "eye", "bull's eye", "prime minister", "minister"]);
    assert_eq!(
        readings(&dictionary, "two bull’s eyes there", 11),
        [found("bull’s eyes", "bull's eye"), found("eyes", "eye")]
    );
    assert_eq!(
        readings(&dictionary, "the prime minister’s office", 5),
        [found("prime minister’s", "prime minister")]
    );
    assert_eq!(
        dictionary
            .entry("prime ministers's")
            .map(|entry| entry.headword)
            .as_deref(),
        Some("prime minister")
    );
}

#[test]
fn a_contraction_of_a_pronoun_does_not_show_a_noun_of_the_same_letters() {
    let (_dir, dictionary) = installed(&["he", "IT", "WHO", "at it"]);
    for contraction in ["he’s", "It's", "who’s"] {
        assert_eq!(
            readings(&dictionary, &format!("and {contraction} here"), 4),
            [(contraction.to_owned(), None)]
        );
        assert_eq!(dictionary.entry(contraction), None);
    }
    assert_eq!(dictionary.entry("at it’s"), None);
}

#[test]
fn the_possessive_after_a_phrase_that_is_no_noun_does_not_give_the_phrase() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dictionary = WordNet::new(dir.path());
    let file = lmf(
        r#"<LexicalEntry id="e"><Lemma writtenForm="for one" partOfSpeech="r"/><Sense id="e-1" synset="s"/></LexicalEntry>
<Synset id="s"><Definition>as one example</Definition></Synset>"#,
    );
    dictionary
        .install(&mut file.as_bytes())
        .expect("the install works");
    assert!(dictionary.entry("for one").is_some());
    assert_eq!(
        readings(&dictionary, "for one’s sake", 1),
        [("for".to_owned(), None)]
    );
}
