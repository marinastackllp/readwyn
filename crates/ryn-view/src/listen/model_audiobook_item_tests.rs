//! The item "Create audiobook" of the menu of a book for a screen reader.

use super::*;

/// The item says its voice line in its name, and names the voice: as a description, Orca
/// said it after a pause, like another item, and "Read by Heart" sounded like "by heart".
#[test]
fn the_item_says_its_voice_in_its_name() {
    let item =
        spoken_create_audiobook_item("Create audiobook…", "voice: Heart · Natural (Automatic)");
    assert_eq!(
        item,
        "Create audiobook…, voice: Heart · Natural (Automatic)"
    );
    assert!(!item.contains("Read by"), "{item}");
}

#[test]
fn an_item_without_a_voice_says_the_missing_step_in_its_name() {
    let line = spoken_create_audiobook_line(None, true);
    assert_eq!(
        spoken_create_audiobook_item("Create audiobook", &line),
        "Create audiobook, First download a voice in Settings"
    );
}
