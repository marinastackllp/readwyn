use std::sync::Arc;

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookId, Entry, LibraryId, Lookup, Reading, WordBook};
use ryn_dict::{Dictionaries, Dictionary};

const DUNE: BookId = BookId(1);
const EMMA: BookId = BookId(3);

struct Fake {
    name: &'static str,
    words: &'static [&'static str],
}

impl Fake {
    fn headword(&self, term: &str) -> Option<String> {
        let lower = term.to_lowercase();
        self.words.iter().find_map(|w| {
            let (word, head) = w.split_once('=').unwrap_or((w, w));
            (word == lower).then(|| head.to_owned())
        })
    }
}

impl Dictionary for Fake {
    fn name(&self) -> &str {
        self.name
    }

    fn look_up(&self, paragraph: &str, position: usize) -> Option<Lookup> {
        let chars: Vec<char> = paragraph.chars().collect();
        if !chars.get(position)?.is_alphabetic() {
            return None;
        }
        let start = (0..=position)
            .rev()
            .take_while(|&i| chars[i].is_alphabetic())
            .last()?;
        let end = (position..chars.len())
            .take_while(|&i| chars[i].is_alphabetic())
            .last()?
            + 1;
        let text: String = chars[start..end].iter().collect();
        Some(Lookup {
            source: self.name.into(),
            readings: vec![Reading {
                entry: self.entry(&text),
                text,
                start: start as u32,
                end: end as u32,
                ..Reading::default()
            }],
            ..Lookup::default()
        })
    }

    fn entry(&self, term: &str) -> Option<Entry> {
        self.headword(term).map(|headword| Entry {
            headword,
            source: self.name.into(),
            ..Entry::default()
        })
    }
}

fn dictionaries() -> Dictionaries {
    Dictionaries::new(vec![
        Arc::new(Fake {
            name: "macOS Dictionary",
            words: &["forlorn", "forlornness=forlorn", "perfunctory"],
        }),
        Arc::new(Fake {
            name: "Second",
            words: &["forlorn", "casaubon"],
        }),
    ])
}

fn env() -> Env {
    Env::with_dictionaries(dictionaries())
}

fn word_book(lib: &LibraryId, book: BookId) -> WordBook {
    WordBook {
        library: lib.clone(),
        book,
    }
}

type Term = (String, Option<String>);

fn groups(env: &Env, book: Option<&WordBook>) -> Vec<(String, Vec<Term>)> {
    env.core
        .my_words(book)
        .unwrap()
        .groups
        .into_iter()
        .map(|g| {
            let terms = g
                .terms
                .into_iter()
                .map(|t| (t.term, t.book_title))
                .collect();
            (g.headword, terms)
        })
        .collect()
}

fn term(text: &str, title: Option<&str>) -> Term {
    (text.to_owned(), title.map(str::to_owned))
}

#[test]
fn a_saved_word_shows_in_my_words_after_a_restart() {
    let mut env = env();
    let lib = env.imported_books(&[DUNE]);
    env.core.save_word("forlornness", &lib, DUNE).unwrap();
    env.restart();
    let words = env.core.my_words(None).unwrap();
    assert_eq!(words.total, 1);
    assert_eq!(words.groups.len(), 1);
    let group = &words.groups[0];
    assert_eq!(group.headword, "forlorn");
    assert_eq!(group.entry.as_ref().unwrap().source, "macOS Dictionary");
    assert_eq!(group.terms[0].term, "forlornness");
    assert_eq!(group.terms[0].book, Some(word_book(&lib, DUNE)));
    assert_eq!(group.terms[0].book_title.as_deref(), Some("Dune"));
    let folder = env.paths.app_support.join("My Words");
    assert!(folder.join("log").is_dir());
    assert_eq!(words.books.len(), 1);
    assert_eq!(words.books[0].title, "Dune");
    assert_eq!(words.books[0].words, 1);
}

#[test]
fn a_lookup_of_a_saved_word_in_any_case_and_any_book_shows_in_my_words() {
    let env = env();
    let lib = env.imported_books(&[DUNE, EMMA]);
    let paragraph = "a perfunctory nod";
    let saved = |env: &Env| env.core.look_up(paragraph, 4).unwrap().unwrap().readings[0].saved;
    assert!(!saved(&env));
    env.core.save_word("Perfunctory", &lib, EMMA).unwrap();
    assert!(saved(&env));
    env.core.save_word("perfunctory", &lib, DUNE).unwrap();
    let words = env.core.my_words(None).unwrap();
    assert_eq!(words.total, 1);
    assert_eq!(words.groups[0].terms[0].term, "Perfunctory");
    assert_eq!(words.groups[0].terms[0].book_title.as_deref(), Some("Emma"));
    env.core.remove_words(&["PERFUNCTORY".to_owned()]).unwrap();
    assert!(!saved(&env));
    assert_eq!(env.core.my_words(None).unwrap().total, 0);
}

#[test]
fn words_group_by_headword_newest_first_and_a_book_narrows_the_list() {
    let env = env();
    let lib = env.imported_books(&[DUNE, EMMA]);
    env.core.save_word("Perfunctory", &lib, EMMA).unwrap();
    env.core.save_word("forlorn", &lib, EMMA).unwrap();
    env.core.save_word("Dorothea", &lib, DUNE).unwrap();
    env.core.save_word("forlornness", &lib, DUNE).unwrap();
    assert_eq!(
        groups(&env, None),
        [
            (
                "forlorn".to_owned(),
                vec![
                    term("forlornness", Some("Dune")),
                    term("forlorn", Some("Emma"))
                ]
            ),
            ("Dorothea".to_owned(), vec![term("Dorothea", Some("Dune"))]),
            (
                "perfunctory".to_owned(),
                vec![term("Perfunctory", Some("Emma"))]
            ),
        ]
    );
    let words = env.core.my_words(Some(&word_book(&lib, EMMA))).unwrap();
    assert_eq!(words.total, 4);
    assert_eq!(
        words
            .books
            .iter()
            .map(|b| (b.title.as_str(), b.words))
            .collect::<Vec<_>>(),
        [("Dune", 2), ("Emma", 2)]
    );
    assert_eq!(
        groups(&env, Some(&word_book(&lib, EMMA))),
        [
            ("forlorn".to_owned(), vec![term("forlorn", Some("Emma"))]),
            (
                "perfunctory".to_owned(),
                vec![term("Perfunctory", Some("Emma"))]
            ),
        ]
    );
    env.core
        .remove_words(&["forlornness".to_owned(), "forlorn".to_owned()])
        .unwrap();
    assert_eq!(env.core.my_words(None).unwrap().total, 2);
}

#[test]
fn the_words_of_a_removed_book_stay_without_a_book() {
    let env = env();
    let lib = env.imported_books(&[EMMA]);
    env.core.save_word("forlorn", &lib, EMMA).unwrap();
    env.core.remove_book(&lib, EMMA).unwrap();
    let words = env.core.my_words(None).unwrap();
    assert_eq!(words.total, 1);
    assert_eq!(words.groups[0].terms[0].book, None);
    assert_eq!(words.groups[0].terms[0].book_title, None);
    assert!(words.books.is_empty());
}

#[test]
fn the_words_of_a_merged_book_go_to_the_kept_book() {
    let env = env();
    let lib = env.imported_books(&[DUNE, EMMA]);
    env.core.save_word("forlorn", &lib, EMMA).unwrap();
    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep: DUNE,
                others: vec![EMMA],
                files: Vec::new(),
                progress: None,
            },
        )
        .unwrap();
    let words = env.core.my_words(None).unwrap();
    assert_eq!(words.groups[0].terms[0].book, Some(word_book(&lib, DUNE)));
    assert_eq!(words.books.len(), 1);
    assert_eq!(
        (words.books[0].title.as_str(), words.books[0].words),
        ("Dune", 1)
    );
    assert_eq!(
        groups(&env, Some(&word_book(&lib, DUNE))),
        [("forlorn".to_owned(), vec![term("forlorn", Some("Dune"))])]
    );
}

#[test]
fn a_lookup_opens_on_the_first_dictionary_in_the_order_that_has_the_word() {
    let mut env = env();
    let text = "the forlorn Casaubon";
    let source = |env: &Env, at: u32| env.core.look_up(text, at).unwrap().unwrap().source;
    let names = |env: &Env| -> Vec<String> {
        env.core
            .dictionaries()
            .unwrap()
            .into_iter()
            .map(|d| d.name)
            .collect()
    };
    assert_eq!(names(&env), ["macOS Dictionary", "Second"]);
    assert_eq!(source(&env, 5), "macOS Dictionary");
    let lookup = env.core.look_up(text, 14).unwrap().unwrap();
    assert_eq!(lookup.source, "Second");
    assert_eq!(lookup.sources, ["Second", "macOS Dictionary"]);
    let picked = env.core.look_up_in(text, 5, "Second").unwrap().unwrap();
    assert_eq!(picked.source, "Second");
    assert_eq!(source(&env, 5), "macOS Dictionary");
    env.core
        .set_dictionary_order(&["Second".to_owned(), "Gone".to_owned()])
        .unwrap();
    assert_eq!(names(&env), ["Second", "macOS Dictionary"]);
    assert_eq!(source(&env, 5), "Second");
    env.restart();
    assert_eq!(source(&env, 5), "Second");
    let lib = env.imported_books(&[DUNE]);
    env.core.save_word("forlorn", &lib, DUNE).unwrap();
    let words = env.core.my_words(None).unwrap();
    assert_eq!(words.groups[0].entry.as_ref().unwrap().source, "Second");
}

#[test]
fn a_change_of_my_words_gives_a_new_version() {
    let env = env();
    let lib = env.imported_books(&[DUNE]);
    env.core.my_words(None).unwrap();
    let version = || env.core.version(Some(&lib)).unwrap();
    let empty = version();
    env.core.save_word("forlornness", &lib, DUNE).unwrap();
    let saved = version();
    assert_ne!(saved, empty);
    assert_eq!(version(), saved);
    env.core.remove_words(&["forlornness".to_owned()]).unwrap();
    assert_ne!(version(), saved);
}
