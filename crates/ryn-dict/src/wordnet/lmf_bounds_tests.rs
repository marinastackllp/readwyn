//! The bounds of the reader of the WN-LMF file (`docs/security.md`, "The offline
//! dictionary"): a file over a bound fails the read with its message, a list keeps at
//! most its bound of items, and the reader reads no DTD and expands no other entity.

use super::*;

use std::io::Write;

use flate2::Compression;
use flate2::write::GzEncoder;

use crate::wordnet::test_files::lmf;

fn items(data: &[u8]) -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    read(&mut &data[..], |item| {
        items.push(item);
        Ok(())
    })?;
    Ok(items)
}

fn entries(data: &[u8]) -> Vec<LexEntry> {
    items(data)
        .expect("the file reads")
        .into_iter()
        .filter_map(|item| match item {
            Item::Entry(entry) => Some(entry),
            Item::Synset(_) => None,
        })
        .collect()
}

fn gzip(data: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

#[test]
fn the_reader_gives_the_parts_of_an_entry_and_of_a_synset() {
    let file = lmf(r#"
    <LexicalEntry id="e-give-v">
      <Lemma writtenForm="give" partOfSpeech="v">
        <Pronunciation variety="GB">ɡɪv</Pronunciation>
      </Lemma>
      <Form writtenForm="gave"><Pronunciation>ɡeɪv</Pronunciation></Form>
      <Sense id="e-give-v-1" synset="s1">
        <SenseRelation relType="antonym" target="e-take-v-1"/>
        <SenseRelation relType="derivation" target="e-giver-n-1"/>
      </Sense>
    </LexicalEntry>
    <Synset id="s1" partOfSpeech="v">
      <Definition>cause to have &amp; to hold &#233;</Definition>
      <Definition>a second definition</Definition>
      <Example dc:source="A book">She gave him &apos;a&apos; letter</Example>
      <Example>a second example</Example>
    </Synset>"#);
    let items = items(file.as_bytes()).unwrap();
    assert_eq!(
        items,
        [
            Item::Entry(LexEntry {
                word: "give".into(),
                pos: "v".into(),
                pronunciations: vec![Pronunciation {
                    variety: Some("GB".into()),
                    text: "ɡɪv".into(),
                }],
                forms: vec!["gave".into()],
                senses: vec![LexSense {
                    id: "e-give-v-1".into(),
                    synset: "s1".into(),
                    derived: vec!["e-giver-n-1".into()],
                }],
            }),
            Item::Synset(Synset {
                id: "s1".into(),
                definition: Some("cause to have & to hold é".into()),
                example: Some("She gave him 'a' letter".into()),
            }),
        ]
    );
}

#[test]
fn an_attribute_value_keeps_its_tab_and_line_break() {
    // The value is unescaped only, as quick-xml 0.38 gave it: `Attribute::unescape_value`
    // of 0.40 and later turns a tab and a line break into spaces.
    let mut reader =
        Reader::from_str("<Lemma writtenForm=\"one\ttwo\r\nthree &#9; four\" partOfSpeech=\"n\"/>");
    let Ok(Event::Empty(start)) = reader.read_event() else {
        panic!("an empty element");
    };
    let [word, pos] = attributes(&start, ["writtenForm", "partOfSpeech"]).unwrap();
    assert_eq!(word.as_deref(), Some("one\ttwo\r\nthree \t four"));
    assert_eq!(pos.as_deref(), Some("n"));
}

#[test]
fn the_entries_of_a_lexicon_in_another_language_are_left_out() {
    let english =
        lmf(r#"<LexicalEntry id="a"><Lemma writtenForm="cat" partOfSpeech="n"/></LexicalEntry>"#);
    let french = english.replace("language=\"en\"", "language=\"fr\"");
    let mut found = 0;
    let english_there = read(&mut french.as_bytes(), |_| {
        found += 1;
        Ok(())
    })
    .unwrap();
    assert!(!english_there);
    assert_eq!(found, 0);
    assert_eq!(entries(&gzip(english.as_bytes())).len(), 1);
}

#[test]
fn sec_a_doctype_with_declarations_and_an_unknown_entity_fail_the_read() {
    let body = r#"<LexicalEntry id="a"><Lemma writtenForm="cat" partOfSpeech="n"/></LexicalEntry>"#;
    let declared = lmf(body).replace(
        "WN-LMF-1.5.dtd\">",
        "WN-LMF-1.5.dtd\" [<!ENTITY big \"aaaaaaaaaa\">]>",
    );
    assert!(items(declared.as_bytes()).is_err());
    let external = lmf(body).replace(
        "WN-LMF-1.5.dtd\">",
        "WN-LMF-1.5.dtd\" [<!ENTITY ext SYSTEM \"file:///etc/passwd\">]>",
    );
    assert!(items(external.as_bytes()).is_err());
    let unknown = lmf(&body.replace("cat", "&ext;"));
    // The words of the XML reader go to the log, not into the message.
    let error = items(unknown.as_bytes()).unwrap_err();
    assert_eq!(error, text!("dict-wordnet-not-read"));
    let in_text = lmf(r#"<Synset id="s"><Definition>a &big; thing</Definition></Synset>"#);
    assert!(items(in_text.as_bytes()).is_err());
}

#[test]
fn sec_a_file_cut_in_the_middle_fails_the_read() {
    let file =
        lmf(r#"<LexicalEntry id="a"><Lemma writtenForm="cat" partOfSpeech="n"/></LexicalEntry>"#);
    let cut = &file.as_bytes()[..file.len() / 2];
    assert!(items(cut).is_err());
    let zipped = gzip(file.as_bytes());
    assert!(items(&zipped[..zipped.len() - 10]).is_err());
}

#[test]
fn sec_an_event_over_its_bound_fails_the_read() {
    let long = "a".repeat(ELEMENT_BYTES as usize + 10);
    let tag = lmf(&format!(r#"<LexicalEntry id="{long}"/>"#));
    assert_eq!(
        items(tag.as_bytes()).unwrap_err(),
        text!("dict-wordnet-too-long")
    );
    let text = lmf(&format!(
        r#"<Synset id="s"><Definition>{long}</Definition></Synset>"#
    ));
    assert_eq!(
        items(text.as_bytes()).unwrap_err(),
        text!("dict-wordnet-too-long")
    );
}

#[test]
fn sec_the_text_of_an_element_over_its_bound_fails_the_read() {
    // Short pieces of text between entities: each event is small, the text is long.
    let pieces = "ab&amp;".repeat(TEXT_BYTES / 2);
    let file = lmf(&format!(
        r#"<Synset id="s"><Definition>{pieces}</Definition></Synset>"#
    ));
    assert_eq!(
        items(file.as_bytes()).unwrap_err(),
        text!("dict-wordnet-too-long")
    );
}

#[test]
fn sec_an_element_too_deep_or_with_too_many_attributes_fails_the_read() {
    let deep = lmf(&format!("{}{}", "<x>".repeat(DEPTH), "</x>".repeat(DEPTH)));
    assert_eq!(
        items(deep.as_bytes()).unwrap_err(),
        text!("dict-wordnet-too-long")
    );
    let attributes: String = (0..ATTRIBUTES + 1)
        .map(|i| format!(" a{i}=\"x\""))
        .collect();
    let many = lmf(&format!("<x{attributes}/>"));
    assert_eq!(
        items(many.as_bytes()).unwrap_err(),
        text!("dict-wordnet-too-long")
    );
}

#[test]
fn sec_a_file_that_inflates_far_more_than_xml_fails_early() {
    // Small elements, so that no event passes its bound first.
    let mut file = b"<?xml version=\"1.0\"?><LexicalResource>".to_vec();
    file.extend_from_slice(&b"<x/>".repeat((INFLATE_MARGIN as usize) + (8 << 20)));
    let data = gzip(&file);
    assert!(
        (data.len() as u64) * INFLATE_RATIO + INFLATE_MARGIN < file.len() as u64,
        "the test file inflates enough"
    );
    assert_eq!(items(&data).unwrap_err(), text!("dict-wordnet-inflates"));
}

#[test]
fn sec_a_file_over_its_size_fails_the_read() {
    let file = crate::wordnet::test_files::cat();
    let bound = file.len() as u64 / 2;
    let error = read_within(&mut file.as_bytes(), bound, |_| Ok(())).unwrap_err();
    assert_eq!(error, text!("dict-wordnet-too-large"));
    assert!(read_within(&mut file.as_bytes(), file.len() as u64, |_| Ok(())).is_ok());
}

#[test]
fn sec_the_lists_of_an_entry_keep_their_bound_of_items() {
    let mut body =
        String::from(r#"<LexicalEntry id="e"><Lemma writtenForm="zoo" partOfSpeech="n">"#);
    for i in 0..PRONUNCIATIONS + 5 {
        body.push_str(&format!("<Pronunciation>p{i}</Pronunciation>"));
    }
    body.push_str("</Lemma>");
    for i in 0..FORMS + 5 {
        body.push_str(&format!(r#"<Form writtenForm="f{i}"/>"#));
    }
    for i in 0..SENSES + 5 {
        body.push_str(&format!(r#"<Sense id="s{i}" synset="y{i}">"#));
        if i == 0 {
            for l in 0..LINKS + 5 {
                body.push_str(&format!(
                    r#"<SenseRelation relType="derivation" target="t{l}"/>"#
                ));
            }
        }
        body.push_str("</Sense>");
    }
    body.push_str("</LexicalEntry>");
    let found = entries(lmf(&body).as_bytes());
    let entry = &found[0];
    assert_eq!(entry.pronunciations.len(), PRONUNCIATIONS);
    assert_eq!(entry.forms.len(), FORMS);
    assert_eq!(entry.senses.len(), SENSES);
    assert_eq!(entry.senses[0].derived.len(), LINKS);
}
