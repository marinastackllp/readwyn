use ryn_dict::wordnet::WordNet;
use ryn_dict::{Dictionary, Offline};

const FILE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource><Lexicon id="t" language="en">
<LexicalEntry id="w"><Lemma writtenForm="wonderful" partOfSpeech="a"/><Sense id="w-1" synset="s"/></LexicalEntry>
<Synset id="s"><Definition>surprisingly excellent, written for the test</Definition></Synset>
</Lexicon></LexicalResource>"#;

#[test]
fn the_reading_of_a_word_with_soft_hyphens_has_the_word_without_them_and_its_whole_range() {
    let dir = tempfile::tempdir().unwrap();
    let dictionary = WordNet::new(dir.path());
    let offline: &dyn Offline = dictionary
        .offline()
        .expect("Open English WordNet is downloadable");
    offline.install(&mut FILE.as_bytes()).unwrap();

    let paragraph = "It was a won\u{AD}der\u{AD}ful day.";
    for position in [12, 14, 17] {
        let lookup = dictionary
            .look_up(paragraph, position)
            .expect("a lookup of the word with soft hyphens");
        let reading = lookup
            .readings
            .iter()
            .find(|r| r.entry.as_ref().is_some_and(|e| e.headword == "wonderful"))
            .expect("the reading of the whole word");
        assert_eq!(reading.text, "wonderful");
        assert_eq!(
            (reading.start, reading.end),
            (9, 20),
            "the whole word on the page"
        );
    }
}
