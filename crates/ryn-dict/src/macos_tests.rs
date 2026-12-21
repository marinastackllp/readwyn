use super::*;
use crate::Dictionary;

#[test]
fn utf16_offsets_count_surrogate_pairs() {
    let text = "a 𝔸 café";
    assert_eq!(utf16_offset(text, 3), 4);
    assert_eq!(char_position(text, 4), 3);
    assert_eq!(char_position(text, 99), 8);
}

/// The installed dictionaries differ from Mac to Mac, so this asks only what every
/// English dictionary of macOS answers.
#[test]
fn the_mac_dictionary_finds_give_up_for_gave_up() {
    let paragraph = "In the end she gave up and went home.";
    let Some(lookup) = MacDictionary.look_up(paragraph, 16) else {
        panic!("no lookup");
    };
    assert_eq!(lookup.source, "macOS Dictionary");
    let first = &lookup.readings[0];
    assert_eq!(
        (first.text.as_str(), first.start, first.end),
        ("gave up", 15, 22)
    );
    let entry = first.entry.as_ref().expect("an entry for give up");
    assert_eq!(entry.headword, "give up");
    assert_eq!(entry.parts[0].name, "phrasal verb");
    assert_eq!(entry.parent.as_ref().unwrap().headword, "give");
    assert_eq!(lookup.readings[1].text, "gave");
    assert_eq!(lookup.readings[1].entry.as_ref().unwrap().headword, "give");
}

/// The name is made up, so that no dictionary of any Mac has it: the dictionaries that are
/// on differ from Mac to Mac. With "Casaubon" the test failed on the macOS VM of
/// 2026-12-18, whose Korean-English dictionary has an entry for Isaac Casaubon.
#[test]
fn the_mac_dictionary_has_no_entry_for_a_name_and_nothing_for_a_space() {
    let paragraph = "when Mrs. Quillenby is discovered";
    let lookup = MacDictionary.look_up(paragraph, 12).unwrap();
    assert_eq!(lookup.readings.len(), 1);
    assert_eq!(lookup.readings[0].text, "Quillenby");
    assert!(lookup.readings[0].entry.is_none());
    assert!(MacDictionary.look_up(paragraph, 4).is_none());
}
