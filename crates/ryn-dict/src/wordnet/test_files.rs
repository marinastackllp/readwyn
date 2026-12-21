//! Small WN-LMF files for the tests of the module, with definitions written for the test.

/// A WN-LMF file with one English lexicon that holds `body`.
pub(crate) fn lmf(body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE LexicalResource SYSTEM "http://globalwordnet.github.io/schemas/WN-LMF-1.5.dtd">
<LexicalResource xmlns:dc="https://globalwordnet.github.io/schemas/dc/">
  <Lexicon id="test" label="Test" language="en" email="test@example.com" license="https://creativecommons.org/licenses/by/4.0" version="1">
{body}
  </Lexicon>
</LexicalResource>
"#
    )
}

/// A WN-LMF file of nouns, each with one sense: the word and its definition.
pub(crate) fn nouns(words: &[(&str, &str)]) -> String {
    let mut entries = String::new();
    let mut synsets = String::new();
    for (n, (word, definition)) in words.iter().enumerate() {
        entries.push_str(&format!(
            r#"    <LexicalEntry id="test-{n}-n">
      <Lemma writtenForm="{word}" partOfSpeech="n"/>
      <Sense id="test-{n}-n-1" synset="test-s{n}-n"/>
    </LexicalEntry>
"#
        ));
        synsets.push_str(&format!(
            r#"    <Synset id="test-s{n}-n" partOfSpeech="n" members="test-{n}-n">
      <Definition>{definition}</Definition>
    </Synset>
"#
        ));
    }
    lmf(&(entries + &synsets))
}

/// A WN-LMF file with the one noun "cat".
pub(crate) fn cat() -> String {
    // Not UI text: the definition of a test file.
    nouns(&[("cat", "a small domesticated feline")])
}
