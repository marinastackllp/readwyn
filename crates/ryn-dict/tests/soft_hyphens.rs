//! A book with soft hyphens (`&shy;`, U+00AD) in its words, as hyphenation tools write
//! them for e-readers. The page shows "wonderful"; the lookup takes the whole word, not
//! the syllable between two soft hyphens.

use ryn_dict::wordnet::WordNet;
use ryn_dict::{Dictionary, Offline};

const FILE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource><Lexicon id="t" language="en">
<LexicalEntry id="w"><Lemma writtenForm="wonderful" partOfSpeech="a"/><Sense id="w-1" synset="s"/></LexicalEntry>
<Synset id="s"><Definition>surprisingly excellent, written for the test</Definition></Synset>
</Lexicon></LexicalResource>"#;

#[test]
fn a_word_with_soft_hyphens_is_looked_up_as_the_whole_word() {
    let dir = tempfile::tempdir().unwrap();
    let dictionary = WordNet::new(dir.path());
    let offline: &dyn Offline = dictionary
        .offline()
        .expect("Open English WordNet is downloadable");
    offline.install(&mut FILE.as_bytes()).unwrap();
    assert!(dictionary.available());

    // The page shows "It was a wonderful day." The book has soft hyphens between the
    // syllables, which the page does not show.
    let paragraph = "It was a won\u{AD}der\u{AD}ful day.";
    let chars: Vec<char> = paragraph.chars().collect();
    // The user clicks the "e" of the middle syllable.
    let position = chars
        .iter()
        .position(|&c| c == 'e')
        .expect("the paragraph has an e");

    // Without the soft hyphens, the same click finds the entry.
    let plain = "It was a wonderful day.";
    let plain_lookup = dictionary
        .look_up(plain, position - 1)
        .expect("a lookup of the plain word");
    assert!(
        plain_lookup
            .readings
            .iter()
            .any(|r| r.entry.as_ref().is_some_and(|e| e.headword == "wonderful")),
        "the fixture gives the entry of the plain word: {plain_lookup:?}"
    );

    let lookup = dictionary
        .look_up(paragraph, position)
        .expect("a lookup of the word with soft hyphens");
    let found: Vec<(String, Option<String>)> = lookup
        .readings
        .iter()
        .map(|r| (r.text.clone(), r.entry.as_ref().map(|e| e.headword.clone())))
        .collect();
    assert!(
        lookup
            .readings
            .iter()
            .any(|r| r.entry.as_ref().is_some_and(|e| e.headword == "wonderful")),
        "the lookup cuts the word at its soft hyphens and gives no entry of \"wonderful\": {found:?}"
    );
}

#[test]
fn the_reading_of_a_word_with_soft_hyphens_has_the_word_without_them_and_its_whole_range() {
    let dir = tempfile::tempdir().unwrap();
    let dictionary = WordNet::new(dir.path());
    let offline: &dyn Offline = dictionary
        .offline()
        .expect("Open English WordNet is downloadable");
    offline.install(&mut FILE.as_bytes()).unwrap();

    let paragraph = "It was a won\u{AD}der\u{AD}ful day.";
    // The user clicks the soft hyphen after "won", and then the "f" of the last syllable.
    for position in [12, 17] {
        let lookup = dictionary
            .look_up(paragraph, position)
            .expect("a lookup of the word with soft hyphens");
        let reading = lookup
            .readings
            .iter()
            .find(|r| r.entry.as_ref().is_some_and(|e| e.headword == "wonderful"))
            .expect("the reading of the whole word");
        // "Save to My Words" saves the text of the reading; the page marks its range.
        assert_eq!(reading.text, "wonderful");
        assert_eq!(
            (reading.start, reading.end),
            (9, 20),
            "the whole word on the page"
        );
    }
}
