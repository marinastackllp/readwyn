//! A word that is a form of more than one headword shows the entry of each.

use super::*;

use crate::wordnet::test_files::lmf;

/// Open English WordNet with one sense for each of `words`: the word, its part of speech,
/// and its irregular form.
fn installed(words: &[(&str, &str, Option<&str>)]) -> (tempfile::TempDir, WordNet) {
    let mut body = String::new();
    for (n, (word, pos, form)) in words.iter().enumerate() {
        let form = form.map_or(String::new(), |f| format!(r#"<Form writtenForm="{f}"/>"#));
        body.push_str(&format!(
            r#"<LexicalEntry id="e{n}"><Lemma writtenForm="{word}" partOfSpeech="{pos}"/>{form}<Sense id="e{n}-1" synset="s"/></LexicalEntry>"#
        ));
    }
    body.push_str(r#"<Synset id="s"><Definition>a sense of the test</Definition></Synset>"#);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dictionary = WordNet::new(dir.path());
    dictionary
        .install(&mut lmf(&body).as_bytes())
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
    let words: Vec<String> = (0..100).map(|n| format!("base{n}")).collect();
    let words: Vec<(&str, &str, Option<&str>)> = words
        .iter()
        .map(|word| (word.as_str(), "n", Some("shape")))
        .collect();
    let (_dir, dictionary) = installed(&words);
    let shown = headwords(&dictionary, "a shape there", "shape");
    assert_eq!(shown.len(), BASES);
    assert_eq!(shown[0], "base0");
}
