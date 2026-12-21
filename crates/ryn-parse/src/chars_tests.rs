use super::*;

#[test]
fn the_invisible_characters_inside_a_word() {
    for c in ['\u{AD}', '\u{2060}', '\u{FEFF}'] {
        assert!(is_invisible_in_word(c), "U+{:04X}", c as u32);
    }
    for c in [
        'a', '-', ' ', '\u{200B}', '\u{200C}', '\u{200D}', '\u{2010}',
    ] {
        assert!(!is_invisible_in_word(c), "U+{:04X}", c as u32);
    }
}
