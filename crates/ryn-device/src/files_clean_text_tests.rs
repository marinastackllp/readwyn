//! The name of a file that the app writes onto a device gets the clean text rule
//! (`docs/security.md`, "Clean text").

use super::*;

#[test]
fn a_name_on_the_device_loses_its_hidden_characters() {
    assert_eq!(
        sanitize_component("Zoo Author - Zoo Tale \u{202e}exe.txt\u{202c}"),
        "Zoo Author - Zoo Tale exe.txt"
    );
    assert_eq!(
        sanitize_component("\u{2067}Zoo\u{2069} \u{200b}Book\u{feff}\u{ad}\u{e0041}"),
        "Zoo Book"
    );
    assert_eq!(sanitize_component("Deep\u{2028}Water"), "Deep Water");
    assert_eq!(sanitize_component("Deep\u{fdd0}Water\u{ffff}"), "DeepWater");
}

#[test]
fn a_control_character_still_becomes_a_mark() {
    assert_eq!(sanitize_component("a\tb\u{7}c\nd"), "a_b_c_d");
}

#[test]
fn a_name_of_only_hidden_characters_gets_the_fallback() {
    assert_eq!(sanitize_component("\u{200b}\u{202e}\u{feff}"), "Untitled");
}

#[test]
fn a_joiner_between_two_letters_stays() {
    assert_eq!(sanitize_component("می\u{200C}خواهم"), "می\u{200C}خواهم");
}
