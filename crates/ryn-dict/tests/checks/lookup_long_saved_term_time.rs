use std::ops::Range;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_dict::Lexicon;

const RUN: &str = "run | rʌn | verb move at a speed faster than a walk: he ran across the road.";

/// A source with one word, "run". It finds a word in time that grows with the position
/// and the length of the word only, as a real source does.
struct RunOnly;

impl Lexicon for RunOnly {
    fn name(&self) -> &str {
        "Run only"
    }

    fn term_at(&self, text: &str, position: usize) -> Option<Range<usize>> {
        let mut start = 0;
        let mut word = String::new();
        for (index, c) in text.chars().enumerate() {
            if c.is_whitespace() {
                if index >= position && index > start {
                    break;
                }
                start = index + 1;
                word.clear();
            } else {
                word.push(c);
            }
        }
        let end = start + word.chars().count();
        ((start..end).contains(&position) && word.to_lowercase() == "run").then_some(start..end)
    }

    fn definition(&self, term: &str) -> Option<String> {
        (term.len() <= 16 && term.to_lowercase() == "run").then(|| RUN.to_owned())
    }
}

#[test]
fn sec_entry_of_a_long_saved_term_returns_in_time() {
    // 100,000 words, 400 KB: a term that a crafted Kobo WordList row or a paired device
    // can save.
    let term = "run ".repeat(100_000);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let entry = ryn_dict::lookup::entry(&RunOnly, &term);
        let _ = tx.send(entry.map(|e| e.headword));
    });
    let result = rx.recv_timeout(Duration::from_secs(10));
    assert!(
        result.is_ok(),
        "the entry of a saved term of 100,000 words took more than 10 s (quadratic work in Session::phrase)"
    );
    assert_eq!(result.unwrap(), None);
}

/// Open English WordNet installed in `dir` from a small file: "give" with its form "gave",
/// "give up", and a headword of `TERM_WORDS + 1` (33) words.
fn wordnet(dir: &std::path::Path, long: &str) -> ryn_dict::wordnet::WordNet {
    let file = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource><Lexicon id="t" language="en">
<LexicalEntry id="a"><Lemma writtenForm="give" partOfSpeech="v"/><Form writtenForm="gave"/><Sense id="a-1" synset="s1"/></LexicalEntry>
<LexicalEntry id="b"><Lemma writtenForm="give up" partOfSpeech="v"/><Sense id="b-1" synset="s2"/></LexicalEntry>
<LexicalEntry id="c"><Lemma writtenForm="{long}" partOfSpeech="n"/><Sense id="c-1" synset="s3"/></LexicalEntry>
<Synset id="s1"><Definition>hand something over</Definition></Synset>
<Synset id="s2"><Definition>stop trying</Definition></Synset>
<Synset id="s3"><Definition>a headword over the cap of words</Definition></Synset>
</Lexicon></LexicalResource>"#
    );
    let dictionary = ryn_dict::wordnet::WordNet::new(dir);
    ryn_dict::Dictionary::offline(&dictionary)
        .expect("Open English WordNet is downloaded")
        .install(&mut file.as_bytes())
        .unwrap();
    dictionary
}

#[test]
fn sec_wordnet_entry_of_a_term_over_the_cap_of_words_is_none() {
    use ryn_dict::Dictionary;
    // 33 words: one more than the cap of `crates/ryn-dict/src/lookup.rs` (TERM_WORDS).
    let long = (0..33)
        .map(|i| format!("w{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    let dir = tempfile::tempdir().unwrap();
    let dictionary = wordnet(dir.path(), &long);
    // Every dictionary gives the same answer for a long term: no entry, even though the
    // index has the headword.
    assert_eq!(dictionary.entry(&long).map(|e| e.headword), None);
    assert_eq!(
        dictionary.entry("give up").map(|e| e.headword).as_deref(),
        Some("give up")
    );

    let term = "give up ".repeat(125_000);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(dictionary.entry(&term).map(|e| e.headword));
        drop(dir);
    });
    let result = rx.recv_timeout(Duration::from_secs(10));
    assert!(
        result.is_ok(),
        "the Open English WordNet entry of a saved term of 250,000 words took more than 10 s"
    );
    assert_eq!(result.unwrap(), None);
}
