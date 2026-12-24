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

pub(crate) fn words_with_forms(words: &[(&str, &str, Option<&str>)]) -> String {
    let mut body = String::new();
    for (n, (word, pos, form)) in words.iter().enumerate() {
        let form = form.map_or(String::new(), |f| format!(r#"<Form writtenForm="{f}"/>"#));
        body.push_str(&format!(
            r#"<LexicalEntry id="e{n}"><Lemma writtenForm="{word}" partOfSpeech="{pos}"/>{form}<Sense id="e{n}-1" synset="s"/></LexicalEntry>"#
        ));
    }
    // Not UI text: the definition of a test file.
    body.push_str(r#"<Synset id="s"><Definition>a sense of the test</Definition></Synset>"#);
    lmf(&body)
}

pub(crate) fn cat() -> String {
    // Not UI text: the definition of a test file.
    nouns(&[("cat", "a small domesticated feline")])
}
