use super::*;
use crate::{PartOfSpeech, Sense};

#[test]
fn copy_all_words_lists_each_headword_with_its_terms() {
    let entry = Entry {
        headword: "forlorn".into(),
        parts: vec![PartOfSpeech {
            name: "adjective".into(),
            senses: vec![Sense {
                text: "Sad and lonely".into(),
                ..Sense::default()
            }],
            ..PartOfSpeech::default()
        }],
        ..Entry::default()
    };
    let group = |headword: &str, entry, terms: &[(&str, Option<&str>)]| WordGroup {
        headword: headword.into(),
        entry,
        terms: terms
            .iter()
            .map(|(term, title)| SavedWord {
                term: (*term).into(),
                book: None,
                book_title: title.map(str::to_owned),
                saved_at: Timestamp(0),
            })
            .collect(),
    };
    let groups = vec![
        group(
            "forlorn",
            Some(entry),
            &[("forlornness", Some("Middlemarch")), ("forlorn", None)],
        ),
        group("vellichor", None, &[("vellichor", Some("Piranesi"))]),
    ];
    assert_eq!(
        words_copy_text(&groups),
        "forlorn — adjective. Sad and lonely.\n  forlornness, in Middlemarch\n  forlorn\n\nvellichor\n  vellichor, in Piranesi\n"
    );
}

#[test]
fn keys_ignore_case_spacing_and_curly_apostrophes() {
    assert_eq!(word_key("Perfunctory"), word_key("perfunctory"));
    assert_eq!(word_key(" gave  up "), "gave up");
    assert_eq!(word_key("Dorothea’s"), "dorothea's");
    assert_ne!(word_key("forlorn"), word_key("forlornness"));
}

#[test]
fn a_composed_and_a_decomposed_term_have_one_key() {
    assert_eq!(word_key("Re\u{301}sume\u{301}"), word_key("résumé"));
    assert_eq!(word_key("J\u{30C}"), word_key("\u{1F0}"));
}

fn group(headword: &str, terms: &[&str]) -> WordGroup {
    WordGroup {
        headword: headword.into(),
        entry: None,
        terms: terms
            .iter()
            .map(|t| SavedWord {
                term: (*t).into(),
                book: None,
                book_title: None,
                saved_at: Timestamp(0),
            })
            .collect(),
    }
}

#[test]
fn a_search_keeps_the_matching_terms_and_the_groups_of_matching_headwords() {
    let words = MyWords {
        groups: vec![
            group("perfunctory", &["Perfunctory", "perfunctorily"]),
            group("forlorn", &["forlornness"]),
            group("liminal", &["liminal"]),
            group("vellichor", &["vellichor"]),
        ],
        books: Vec::new(),
        total: 5,
    };
    let terms = |w: &MyWords| -> Vec<Vec<String>> {
        w.groups
            .iter()
            .map(|g| g.terms.iter().map(|t| t.term.clone()).collect())
            .collect()
    };
    assert_eq!(terms(&words.matching("ORLORN")), [["forlornness"]]);
    assert_eq!(
        terms(&words.matching("functory")),
        [["Perfunctory", "perfunctorily"]]
    );
    assert_eq!(terms(&words.matching("ily")), [["perfunctorily"]]);
    assert!(words.matching("nothing").groups.is_empty());
    assert_eq!(words.matching("  ").groups.len(), 4);
    assert_eq!(words.matching("ily").total, 5);
}

#[test]
fn the_key_of_a_word_with_soft_hyphens_is_the_key_of_the_word() {
    assert_eq!(word_key("Won\u{AD}der\u{AD}ful"), "wonderful");
}
