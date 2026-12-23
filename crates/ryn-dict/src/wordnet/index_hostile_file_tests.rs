//! A hostile file: a file of more entries, synsets, senses, or text than its bounds fails the
//! build and leaves no index, and an ID that repeats names one synset or one sense.

use super::*;

use crate::wordnet::test_files::{lmf, nouns};

/// A file of `count` nouns.
fn file(count: usize) -> String {
    let words: Vec<(String, String)> = (0..count)
        .map(|i| (format!("w{i}"), format!("the word {i}")))
        .collect();
    let words: Vec<(&str, &str)> = words
        .iter()
        .map(|(w, d)| (w.as_str(), d.as_str()))
        .collect();
    nouns(&words)
}

fn fine(_: &Path) -> io::Result<()> {
    Ok(())
}

/// The result of a build of `data` with `bounds` in a new folder, and the names in the
/// folder after it.
fn built(data: &str, bounds: Bounds) -> (Result<u64, String>, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wordnet.db");
    let result = build_within(&mut data.as_bytes(), &path, fine, bounds);
    let left = fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    (result, left)
}

#[test]
fn sec_a_file_over_each_bound_of_its_counts_is_refused_without_an_index() {
    let data = file(50);
    let wide = Bounds {
        entries: 50,
        synsets: 50,
        rows: 50,
        // "the word 0" to "the word 49".
        text: 10 * 10 + 40 * 11,
    };
    let (result, left) = built(&data, wide);
    assert_eq!(result, Ok(50));
    assert_eq!(left, ["wordnet.db"]);
    for bounds in [
        Bounds {
            entries: 49,
            ..wide
        },
        Bounds {
            synsets: 49,
            ..wide
        },
        Bounds { rows: 49, ..wide },
        Bounds {
            text: wide.text - 1,
            ..wide
        },
    ] {
        let (result, left) = built(&data, bounds);
        assert_eq!(result, Err(text!("dict-wordnet-too-many").to_owned()));
        assert!(left.is_empty(), "{left:?}");
    }
}

/// The 2026 edition (136,018 entries, 107,535 synsets, 185,181 senses, 4,473 forms, and
/// 73,518 `derivation` links) is far inside the bounds.
#[test]
fn the_real_file_is_far_inside_the_bounds_of_its_counts() {
    const { assert!(ENTRIES > 5 * 136_018) };
    const { assert!(SYNSETS > 5 * 107_535) };
    const { assert!(ROWS > 5 * (185_181 + 4_473 + 73_518)) };
    const { assert!(TEXT > 5 * 21_717_825) };
}

/// The records of "zoo" in the index of a file that holds `body`.
fn zoo(body: &str) -> Vec<Record> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wordnet.db");
    build(&mut lmf(body).as_bytes(), &path).unwrap();
    Index::open(&path).unwrap().records("zoo")
}

#[test]
fn sec_synsets_that_share_an_id_give_a_sense_one_definition() {
    let mut body = String::from(
        r#"<LexicalEntry id="zoo"><Lemma writtenForm="zoo" partOfSpeech="n"/><Sense id="zoo-1" synset="s"/></LexicalEntry>"#,
    );
    for n in 0..100 {
        body.push_str(&format!(
            r#"<Synset id="s"><Definition>the meaning {n}</Definition></Synset>"#
        ));
    }
    let records = zoo(&body);
    let texts: Vec<&str> = records[0].senses.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(texts, ["the meaning 0"]);
}

#[test]
fn sec_senses_that_share_an_id_give_a_link_one_derived_word() {
    let mut body = String::from(
        r#"<LexicalEntry id="zoo"><Lemma writtenForm="zoo" partOfSpeech="n"/><Sense id="zoo-1" synset="s"><SenseRelation relType="derivation" target="shared"/></Sense></LexicalEntry>"#,
    );
    for n in 0..10 {
        body.push_str(&format!(
            r#"<LexicalEntry id="w{n}"><Lemma writtenForm="w{n}" partOfSpeech="n"/><Sense id="shared" synset="s"/></LexicalEntry>"#
        ));
    }
    body.push_str(r#"<Synset id="s"><Definition>a park of animals</Definition></Synset>"#);
    let records = zoo(&body);
    let words: Vec<&str> = records[0].derived.iter().map(|d| d.word.as_str()).collect();
    assert_eq!(words, ["w0"]);
}

#[test]
fn sec_the_bound_of_the_text_counts_the_forms_and_the_derived_words() {
    let data = lmf(
        r#"<LexicalEntry id="zoo"><Lemma writtenForm="zoo" partOfSpeech="n"/><Form writtenForm="zoos"/><Sense id="zoo-1" synset="s"><SenseRelation relType="derivation" target="keeper-1"/></Sense></LexicalEntry>
<LexicalEntry id="keeper"><Lemma writtenForm="keeper" partOfSpeech="n"/><Sense id="keeper-1" synset="s"/></LexicalEntry>
<Synset id="s"><Definition>a park</Definition></Synset>"#,
    );
    // The form and its headword, the derived word and its part of speech, two definitions.
    let text: usize = ["zoos", "zoo", "keeper", "n", "a park", "a park"]
        .map(str::len)
        .iter()
        .sum();
    let exact = Bounds {
        text: text as u64,
        ..BOUNDS
    };
    assert_eq!(built(&data, exact).0, Ok(2));
    let less = Bounds {
        text: exact.text - 1,
        ..exact
    };
    assert_eq!(
        built(&data, less).0,
        Err(text!("dict-wordnet-too-many").to_owned())
    );
}
