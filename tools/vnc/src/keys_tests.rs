use super::*;

fn stroke(modifiers: &[u32], keysym: u32) -> Stroke {
    Stroke {
        modifiers: modifiers.to_vec(),
        keysym,
    }
}

#[test]
fn a_lowercase_letter_and_a_digit_need_no_shift() {
    assert_eq!(character('a'), stroke(&[], 0x61));
    assert_eq!(character('7'), stroke(&[], 0x37));
    assert_eq!(character(' '), stroke(&[], 0x20));
    assert_eq!(character(';'), stroke(&[], 0x3b));
}

#[test]
fn an_uppercase_letter_and_a_shifted_character_hold_shift() {
    assert_eq!(character('A'), stroke(&[SHIFT], 0x41));
    assert_eq!(character('Z'), stroke(&[SHIFT], 0x5a));
    assert_eq!(character(':'), stroke(&[SHIFT], 0x3a));
    for c in "~!@#$%^&*()_+{}|:\"<>?".chars() {
        assert_eq!(character(c), stroke(&[SHIFT], c as u32), "{c}");
    }
}

#[test]
fn a_line_break_and_a_tab_are_their_keys() {
    assert_eq!(character('\n'), stroke(&[], 0xff0d));
    assert_eq!(character('\t'), stroke(&[], 0xff09));
}

#[test]
fn a_character_outside_ascii_is_its_unicode_keysym() {
    assert_eq!(character('é'), stroke(&[], 0xe9));
    assert_eq!(character('€'), stroke(&[], 0x0100_20ac));
}

#[test]
fn the_named_keys_are_the_keysyms_of_x11() {
    let cases = [
        ("enter", 0xff0d),
        ("return", 0xff0d),
        ("esc", 0xff1b),
        ("escape", 0xff1b),
        ("tab", 0xff09),
        ("bsp", 0xff08),
        ("backspace", 0xff08),
        ("del", 0xffff),
        ("delete", 0xffff),
        ("space", 0x20),
        ("left", 0xff51),
        ("up", 0xff52),
        ("right", 0xff53),
        ("down", 0xff54),
        ("home", 0xff50),
        ("end", 0xff57),
        ("pgup", 0xff55),
        ("pgdn", 0xff56),
        ("f1", 0xffbe),
        ("f12", 0xffc9),
        ("slash", 0x2f),
        ("fslash", 0x2f),
        ("bslash", 0x5c),
        ("backslash", 0x5c),
        ("comma", 0x2c),
        ("period", 0x2e),
        ("minus", 0x2d),
    ];
    for (name, keysym) in cases {
        assert_eq!(parse(name), Ok(stroke(&[], keysym)), "{name}");
    }
}

#[test]
fn a_single_character_is_its_own_key() {
    assert_eq!(parse("a"), Ok(stroke(&[], 0x61)));
    assert_eq!(parse("A"), Ok(stroke(&[SHIFT], 0x41)));
    assert_eq!(parse("/"), Ok(stroke(&[], 0x2f)));
    assert_eq!(parse(","), Ok(stroke(&[], 0x2c)));
    assert_eq!(parse("-"), Ok(stroke(&[], 0x2d)));
}

#[test]
fn modifier_prefixes_hold_their_keys_in_order() {
    assert_eq!(parse("cmd-,"), Ok(stroke(&[COMMAND], 0x2c)));
    assert_eq!(parse("cmd-a"), Ok(stroke(&[COMMAND], 0x61)));
    assert_eq!(parse("ctrl-c"), Ok(stroke(&[CONTROL], 0x63)));
    assert_eq!(parse("option-e"), Ok(stroke(&[OPTION], 0x65)));
    assert_eq!(parse("alt-e"), Ok(stroke(&[OPTION], 0x65)));
    assert_eq!(parse("super-a"), Ok(stroke(&[COMMAND], 0x61)));
    assert_eq!(parse("cmd-shift-z"), Ok(stroke(&[COMMAND, SHIFT], 0x7a)));
    assert_eq!(parse("cmd--"), Ok(stroke(&[COMMAND], 0x2d)));
    assert_eq!(parse("shift-tab"), Ok(stroke(&[SHIFT], 0xff09)));
}

#[test]
fn an_uppercase_letter_with_a_modifier_holds_shift_once() {
    assert_eq!(parse("cmd-A"), Ok(stroke(&[COMMAND, SHIFT], 0x41)));
    assert_eq!(parse("shift-A"), Ok(stroke(&[SHIFT], 0x41)));
}

#[test]
fn a_modifier_alone_is_a_key() {
    assert_eq!(parse("shift"), Ok(stroke(&[], SHIFT)));
    assert_eq!(parse("cmd"), Ok(stroke(&[], COMMAND)));
}

#[test]
fn a_keysym_in_hex_is_sent_as_it_is() {
    assert_eq!(parse("0xffe9"), Ok(stroke(&[], 0xffe9)));
    assert_eq!(parse("ctrl-0xff50"), Ok(stroke(&[CONTROL], 0xff50)));
}

#[test]
fn an_unknown_name_is_an_error() {
    assert!(parse("entr").is_err());
    assert!(parse("cmd-entr").is_err());
    assert!(parse("").is_err());
    assert!(parse("hyper-a").is_err());
    assert!(parse("0xzz").is_err());
}
