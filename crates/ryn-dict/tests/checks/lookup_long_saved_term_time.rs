use std::ops::Range;

use ryn_dict::Lexicon;
use ryn_test_rules::cpu::assert_linear;

const RUN: &str = "run | rʌn | verb move at a speed faster than a walk: he ran across the road.";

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
    assert_linear(
        "the entry of a long saved term",
        100,
        |words| "run ".repeat(words),
        |term| assert!(ryn_dict::lookup::entry(&RunOnly, &term).is_none()),
    );
}

fn wordnet(dir: &std::path::Path, at_cap: &str, over_cap: &str) -> ryn_dict::wordnet::WordNet {
    let file = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource><Lexicon id="t" language="en">
<LexicalEntry id="a"><Lemma writtenForm="give" partOfSpeech="v"/><Form writtenForm="gave"/><Sense id="a-1" synset="s1"/></LexicalEntry>
<LexicalEntry id="b"><Lemma writtenForm="give up" partOfSpeech="v"/><Sense id="b-1" synset="s2"/></LexicalEntry>
<LexicalEntry id="c"><Lemma writtenForm="{at_cap}" partOfSpeech="n"/><Sense id="c-1" synset="s3"/></LexicalEntry>
<LexicalEntry id="d"><Lemma writtenForm="{over_cap}" partOfSpeech="n"/><Sense id="d-1" synset="s3"/></LexicalEntry>
<Synset id="s1"><Definition>hand something over</Definition></Synset>
<Synset id="s2"><Definition>stop trying</Definition></Synset>
<Synset id="s3"><Definition>a long headword</Definition></Synset>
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
    let words = |count: usize| {
        (0..count)
            .map(|i| format!("w{i}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let (at_cap, over_cap) = (words(32), words(33));
    let dir = tempfile::tempdir().unwrap();
    let dictionary = wordnet(dir.path(), &at_cap, &over_cap);
    let headword = |term: &str| dictionary.entry(term).map(|e| e.headword);
    assert_eq!(headword(&over_cap), None);
    assert_eq!(headword(&at_cap).as_deref(), Some(&*at_cap));
    assert_eq!(headword("give up").as_deref(), Some("give up"));
    assert_linear(
        "the Open English WordNet entry of a long saved term",
        100,
        |words| "give up ".repeat(words),
        |term| assert_eq!(headword(&term), None),
    );
}
