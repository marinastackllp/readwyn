use super::*;

#[test]
fn decodes_text_strings() {
    assert_eq!(decode_text_string(b"Caf\xE9"), "Café");
    assert_eq!(decode_text_string(b"\x93fi\x94"), "\u{FB01}fi\u{FB02}");
    assert_eq!(decode_text_string(b"\xFE\xFF\x0B\x85\x0B\xB1"), "அற");
    assert_eq!(decode_text_string(b"\xFF\xFE\x85\x0B"), "அ");
    assert_eq!(decode_text_string("\u{FEFF}அ".as_bytes()), "அ");
    assert_eq!(decode_text_string(b"\xFE\xFF\x00A\x00"), "A");
}

#[test]
fn maps_simple_font_encodings() {
    assert_eq!(winansi_char(b'A'), 'A');
    assert_eq!(winansi_char(0x93), '\u{201C}');
    assert_eq!(macroman_char(0x80), 'Ä');
    assert_eq!(macroman_char(0x8E), 'é');
    assert_eq!(macroman_char(0xD2), '\u{201C}');
    assert_eq!(macroman_char(0xFF), 'ˇ');
}

#[test]
fn maps_glyph_names() {
    assert_eq!(glyph_text(b"a").as_deref(), Some("a"));
    assert_eq!(glyph_text(b"seven").as_deref(), Some("7"));
    assert_eq!(glyph_text(b"eacute").as_deref(), Some("é"));
    assert_eq!(glyph_text(b"uni0B85").as_deref(), Some("அ"));
    assert_eq!(glyph_text(b"u1F600").as_deref(), Some("😀"));
    assert_eq!(glyph_text(b"fi").as_deref(), Some("fi"));
    assert_eq!(glyph_text(b"a.sc").as_deref(), Some("a"));
    assert_eq!(glyph_text(b"g123"), None);
    assert_eq!(glyph_text(b"germandbls").as_deref(), Some("ß"));
    assert_eq!(glyph_text(b"G41").as_deref(), Some("A"));
    assert_eq!(glyph_text(b"alphatonos").as_deref(), Some("\u{3AC}"));
    assert_eq!(glyph_text(b"iotadieresistonos").as_deref(), Some("\u{390}"));
    assert_eq!(glyph_text(b"G92").as_deref(), Some("\u{2019}"));
    assert_eq!(glyph_text(b"udieresis").as_deref(), Some("ü"));
    assert_eq!(glyph_text(b"Scaron").as_deref(), Some("Š"));
    assert_eq!(glyph_text(b"ncaron").as_deref(), Some("ň"));
    assert_eq!(glyph_text(b"Aogonek").as_deref(), Some("Ą"));
    assert_eq!(glyph_text(b"Omega").as_deref(), Some("Ω"));
    assert_eq!(glyph_text(b"oe").as_deref(), Some("œ"));
    assert_eq!(standard_text(0x27), "\u{2019}");
    assert_eq!(standard_text(0xAE), "fi");
    assert_eq!(standard_text(0xFB), "ß");
    assert_eq!(standard_text(0xE8), "\u{141}");
}

#[test]
fn removes_the_language_escapes_of_text_strings() {
    // UTF-16BE: the escape of `en`, and the escape of `de` and `DE`.
    let title = b"\xFE\xFF\x00\x1B\x65\x6E\x00\x1B\x00Z\x00o\x00o";
    assert_eq!(decode_text_string(title), "Zoo");
    let author = b"\xFE\xFF\x00\x1B\x64\x65\x44\x45\x00\x1B\x00Z\x00o\x00o";
    assert_eq!(decode_text_string(author), "Zoo");
    // UTF-16LE, and an escape in the middle of the text.
    let middle = b"\xFF\xFEA\x00\x1B\x00\x65\x6E\x1B\x00B\x00";
    assert_eq!(decode_text_string(middle), "AB");
    // UTF-8: the escape of `en` and the escape of `en` and `GB`.
    assert_eq!(decode_text_string(b"\xEF\xBB\xBF\x1Ben\x1BZoo"), "Zoo");
    assert_eq!(decode_text_string(b"\xEF\xBB\xBFZ\x1BenGB\x1Boo"), "Zoo");
    // An escape character that starts no escape stays.
    assert_eq!(decode_text_string(b"\xFE\xFF\x00\x1B\x00A"), "\u{1B}A");
}
