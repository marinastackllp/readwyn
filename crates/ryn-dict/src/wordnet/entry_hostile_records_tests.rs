//! The entry of hostile records (`docs/security.md`): the text shows no hidden or control
//! character, and the senses and the derived words stop at their limits.

use super::*;
use crate::wordnet::index::{Derived, RecordSense};

fn sense(text: &str) -> RecordSense {
    RecordSense {
        text: text.into(),
        example: None,
    }
}

#[test]
fn sec_an_entry_shows_no_control_direction_or_hidden_character() {
    let record = Record {
        word: "zoo\u{200b}".into(),
        pos: "n".into(),
        ipa: Some("z\u{200b}u\u{2060}:\u{e0001}\u{e0041}\0".into()),
        senses: vec![RecordSense {
            text: "a park, \u{202e}regnad fo ecalp a\u{202c}.\u{7} \u{1b}[2J".into(),
            example: Some("\u{2067}We went.\u{2069}".into()),
        }],
        derived: vec![Derived {
            word: "zoo\u{202e}keeper".into(),
            pos: "n".into(),
        }],
    };
    let entry = entry(&[record], "Open English WordNet").unwrap();
    let sense = &entry.parts[0].senses[0];
    assert_eq!(entry.headword, "zoo");
    assert_eq!(sense.text, "a park, regnad fo ecalp a. [2J");
    assert_eq!(sense.example.as_deref(), Some("We went."));
    assert_eq!(entry.pronunciation.as_deref(), Some("zu:"));
    assert_eq!(entry.derivatives[0].word, "zookeeper");
}

#[test]
fn sec_the_senses_and_the_derived_words_stop_at_their_limits() {
    let record = Record {
        word: "zoo".into(),
        pos: "n".into(),
        senses: (0..MAX_SENSES + 50)
            .map(|i| sense(&format!("s{i}")))
            .collect(),
        derived: (0..DERIVED + 50)
            .map(|i| Derived {
                word: format!("d{i}"),
                pos: "n".into(),
            })
            .collect(),
        ..Record::default()
    };
    let entry = entry(&[record], "Open English WordNet").unwrap();
    assert_eq!(entry.parts[0].senses.len(), MAX_SENSES);
    assert_eq!(entry.derivatives.len(), DERIVED);
}
