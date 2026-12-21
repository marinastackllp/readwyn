//! A record over the bound of a record (`docs/security.md`): the build leaves it out and
//! keeps the other entries, and a lookup does not read a stored record over the bound.

use super::*;

use crate::wordnet::test_files::lmf;

#[test]
fn sec_build_leaves_out_a_record_over_the_cap() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let path = dir.path().join("wordnet.db");
    // "the" has 20 senses with a definition of 60 KB each: a record over 1 MB.
    let definition = "a".repeat(60 << 10);
    let mut entries =
        String::from(r#"<LexicalEntry id="the"><Lemma writtenForm="the" partOfSpeech="n"/>"#);
    let mut synsets = String::new();
    for i in 0..20 {
        entries.push_str(&format!(r#"<Sense id="the-{i}" synset="big{i}"/>"#));
        synsets.push_str(&format!(
            r#"<Synset id="big{i}"><Definition>{definition}</Definition></Synset>"#
        ));
    }
    entries.push_str("</LexicalEntry>");
    entries.push_str(
        r#"<LexicalEntry id="cat"><Lemma writtenForm="cat" partOfSpeech="n"/><Sense id="cat-1" synset="small"/></LexicalEntry>"#,
    );
    synsets.push_str(
        r#"<Synset id="small"><Definition>a small domesticated feline</Definition></Synset>"#,
    );
    let file = lmf(&(entries + &synsets));
    assert!(20 * definition.len() > RECORD_BYTES);
    assert_eq!(build(&mut file.as_bytes(), &path), Ok(1));
    let index = Index::open(&path).expect("the built index opens");
    assert!(index.records("the").is_empty());
    assert_eq!(index.records("cat").len(), 1);
}

#[test]
fn sec_unpack_refuses_a_record_over_the_cap() {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::fast());
    encoder
        .write_all(&vec![b' '; RECORD_BYTES + 1])
        .expect("writes to memory");
    let data = encoder.finish().expect("writes to memory");
    assert!(unpack(&data).is_none());

    let small = Record {
        word: "cat".into(),
        pos: "n".into(),
        senses: vec![RecordSense {
            text: "a small domesticated feline".into(),
            example: None,
        }],
        ..Record::default()
    };
    let packed = pack(&small).expect("a small record packs");
    assert_eq!(unpack(&packed), Some(small));
}
