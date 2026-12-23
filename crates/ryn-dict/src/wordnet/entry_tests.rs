use super::*;
use crate::wordnet::index::{Derived, RecordSense};

fn sense(text: &str, example: Option<&str>) -> RecordSense {
    RecordSense {
        text: text.into(),
        example: example.map(str::to_owned),
    }
}

#[test]
fn parts_of_speech_have_the_names_of_a_dictionary() {
    assert_eq!(part_name("n"), "noun");
    assert_eq!(part_name("v"), "verb");
    assert_eq!(part_name("a"), "adjective");
    assert_eq!(part_name("s"), "adjective");
    assert_eq!(part_name("r"), "adverb");
    assert_eq!(part_name("x"), "x");
}

#[test]
fn an_adjective_and_a_satellite_adjective_are_one_part_with_numbered_senses() {
    let records = [
        Record {
            word: "fast".into(),
            pos: "a".into(),
            senses: vec![sense("acting or moving quickly", Some("a fast car"))],
            ..Record::default()
        },
        Record {
            word: "fast".into(),
            pos: "r".into(),
            senses: vec![sense("quickly", None)],
            ..Record::default()
        },
        Record {
            word: "fast".into(),
            pos: "s".into(),
            senses: vec![sense("firmly fixed", None)],
            derived: vec![Derived {
                word: "fastness".into(),
                pos: "n".into(),
            }],
            ..Record::default()
        },
    ];
    let entry = entry(&records, "Open English WordNet").unwrap();
    let names: Vec<&str> = entry.parts.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["adjective", "adverb"]);
    let numbers: Vec<Option<u32>> = entry.parts[0].senses.iter().map(|s| s.number).collect();
    assert_eq!(numbers, [Some(1), Some(2)]);
    assert_eq!(entry.parts[1].senses[0].number, None);
    assert_eq!(entry.derivatives[0].word, "fastness");
    assert_eq!(entry.derivatives[0].part_of_speech, "noun");
    assert_eq!(entry.origin, None);
}

fn spoken(word: &str, pos: &str, ipa: Option<&str>) -> Record {
    Record {
        word: word.into(),
        pos: pos.into(),
        ipa: ipa.map(str::to_owned),
        senses: vec![sense("a sense of the test", None)],
        ..Record::default()
    }
}

#[test]
fn records_with_different_pronunciations_show_none() {
    let live = [
        spoken("live", "a", Some("laɪv")),
        spoken("live", "v", Some("lɪv")),
    ];
    let live = entry(&live, "Open English WordNet").unwrap();
    assert_eq!(live.pronunciation, None);
    assert_eq!(live.parts.len(), 2);
}

#[test]
fn records_with_one_pronunciation_show_it() {
    let look = [
        spoken("look", "n", None),
        spoken("look", "v", Some("lʊk")),
        spoken("look", "a", Some("lʊk")),
    ];
    let look = entry(&look, "Open English WordNet").unwrap();
    assert_eq!(look.pronunciation.as_deref(), Some("lʊk"));
}
