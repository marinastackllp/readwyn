//! What the Look up dialog says to a screen reader while Open English WordNet downloads, and its
//! entry as one text.

use ryn_api::{Derivative, Phrase};

use super::*;

fn wordnet(state: DictionaryState) -> DictionaryInfo {
    DictionaryInfo {
        name: "Open English WordNet".into(),
        state,
        downloadable: true,
        download_size: Some(11_400_000),
        disk_size: Some(22_900_000),
        kept: 0,
        installed_at: None,
        language: Some("English".into()),
        attribution: None,
    }
}

fn now() -> Timestamp {
    Timestamp::parse_rfc3339("2026-12-02T12:00:00Z").expect("a time")
}

/// The download says what it does, not only "Stop" and "2 percent". The second run of the
/// bar starts again at 49 percent and says what it does too.
#[test]
fn the_download_names_its_button_and_each_run_of_its_bar() {
    let downloading = no_dictionary(
        &[wordnet(DictionaryState::Downloading {
            done: 228_000,
            total: Some(11_400_000),
            seconds_left: None,
        })],
        "linux",
        now(),
    );
    assert_eq!(downloading.label().as_deref(), Some("Stop"));
    assert_eq!(
        downloading.spoken_label().as_deref(),
        Some("Stop downloading Open English WordNet")
    );
    assert_eq!(
        downloading.progress.as_deref(),
        Some("Downloading Open English WordNet")
    );
    assert!(!downloading.waiting);
    let finishing = no_dictionary(
        &[wordnet(DictionaryState::Finishing {
            done: 5_586_000,
            total: 11_400_000,
        })],
        "linux",
        now(),
    );
    assert_eq!(
        finishing.progress.as_deref(),
        Some("Getting Open English WordNet ready")
    );
    assert_eq!(finishing.offer, None);
    // The offer of the download says its label.
    let offered = no_dictionary(&[wordnet(DictionaryState::NotDownloaded)], "linux", now());
    assert_eq!(
        offered.spoken_label().as_deref(),
        Some("Download Open English WordNet")
    );
    assert_eq!(offered.progress, None);
}

/// When the download ends, the Stop button that had the focus goes. While the app gets the
/// dictionary ready, and once it is ready, the dialog keeps the focus.
#[test]
fn the_end_of_the_download_keeps_the_focus_in_the_dialog() {
    let finishing = no_dictionary(
        &[wordnet(DictionaryState::Finishing { done: 1, total: 2 })],
        "linux",
        now(),
    );
    assert!(finishing.waiting);
    let ready = no_dictionary(&[wordnet(DictionaryState::Ready)], "linux", now());
    assert!(ready.waiting);
    let failed = no_dictionary(
        &[wordnet(DictionaryState::Failed {
            message: "offline".into(),
        })],
        "linux",
        now(),
    );
    assert!(!failed.waiting, "Try again holds the focus");
}

fn sense(number: Option<u32>, label: Option<&str>, text: &str) -> Sense {
    Sense {
        number,
        label: label.map(str::to_owned),
        text: text.into(),
        example: None,
        subsenses: Vec::new(),
    }
}

/// The entry is one text in reading order. As loose lines in the order of their place, the
/// lines below the scroll are missing, the parts of speech are lost, and the labels come
/// before each sense.
#[test]
fn the_entry_is_one_text_in_reading_order() {
    let mut first = sense(
        Some(1),
        Some("Ireland, UK, countable, uncountable"),
        "A petroleum-based thin and colourless fuel oil",
    );
    first.example = Some("She poured paraffin on the dry floors".into());
    let entry = Entry {
        headword: "paraffin".into(),
        parts: vec![
            PartOfSpeech {
                name: "noun".into(),
                label: None,
                senses: vec![
                    first,
                    sense(
                        Some(2),
                        Some("countable, uncountable"),
                        "Any member of the alkane series.",
                    ),
                    sense(Some(3), Some("countable, uncountable"), "Paraffin wax"),
                ],
            },
            PartOfSpeech {
                name: "verb".into(),
                label: None,
                senses: vec![sense(None, None, "To treat with paraffin")],
            },
        ],
        phrases: vec![Phrase {
            term: "liquid paraffin".into(),
            parts: vec![PartOfSpeech {
                senses: vec![sense(None, None, "A mineral oil")],
                ..PartOfSpeech::default()
            }],
            ..Phrase::default()
        }],
        derivatives: vec![
            Derivative {
                word: "paraffinic".into(),
                part_of_speech: "adjective".into(),
            },
            Derivative {
                word: "isoparaffin".into(),
                part_of_speech: String::new(),
            },
        ],
        origin: Some("From Latin parum + affinis".into()),
        source: "Open English WordNet".into(),
        ..Entry::default()
    };
    assert_eq!(
        spoken_entry(&entry),
        "noun: 1. Ireland, UK, countable, uncountable: A petroleum-based thin and colourless \
         fuel oil. For example: She poured paraffin on the dry floors. 2. countable, \
         uncountable: Any member of the alkane series. 3. Paraffin wax. verb: To treat with \
         paraffin. Phrases: liquid paraffin: A mineral oil. Derivatives: paraffinic \
         adjective, isoparaffin. Origin: From Latin parum + affinis."
    );
}

/// The entry that holds a phrase follows the senses of the phrase.
#[test]
fn the_entry_that_holds_a_phrase_follows_it() {
    let entry = Entry {
        headword: "give up".into(),
        parts: vec![PartOfSpeech {
            name: "phrasal verb".into(),
            label: Some("[no object]".into()),
            senses: vec![sense(None, None, "Stop trying")],
        }],
        parent: Some(Box::new(Entry {
            headword: "give".into(),
            parts: vec![PartOfSpeech {
                name: "verb".into(),
                label: None,
                senses: vec![sense(Some(1), None, "Hand over")],
            }],
            ..Entry::default()
        })),
        ..Entry::default()
    };
    assert_eq!(
        spoken_entry(&entry),
        "phrasal verb: [no object]: Stop trying. From the entry give: verb: 1. Hand over."
    );
}
