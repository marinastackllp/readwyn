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
    assert_eq!(standard_text(0x60), "\u{2018}");
    assert_eq!(standard_text(0xAE), "fi");
    assert_eq!(standard_text(0xFB), "ß");
    assert_eq!(standard_text(0xE8), "\u{141}");
}

#[test]
fn maps_the_names_of_the_adobe_glyph_list() {
    for (name, text) in [
        ("afii10018", "Б"),
        ("afii10065", "а"),
        ("afii57664", "א"),
        ("Dcroat", "Đ"),
        ("dcroat", "đ"),
        ("dmacron", "đ"),
        ("ldotaccent", "\u{140}"),
        ("foursuperior", "⁴"),
        ("fourinferior", "₄"),
        ("infinity", "∞"),
        ("lessequal", "≤"),
        ("daletpatah", "\u{5D3}\u{5B7}"),
    ] {
        assert_eq!(glyph_text(name.as_bytes()).as_deref(), Some(text), "{name}");
    }
}

#[test]
fn a_styled_form_of_a_glyph_gives_its_plain_character() {
    for (name, text) in [
        ("oneoldstyle", "1"),
        ("nineoldstyle", "9"),
        ("Asmall", "A"),
        ("Eacutesmall", "É"),
        ("dollarsuperior", "$"),
        ("periodinferior", "."),
        ("onefitted", "1"),
        ("trademarkserif", "\u{2122}"),
        ("registersans", "®"),
        ("threequartersemdash", "\u{2014}"),
        ("maiekupperleftthai", "\u{E48}"),
        ("saraiileftthai", "\u{E35}"),
    ] {
        assert_eq!(glyph_text(name.as_bytes()).as_deref(), Some(text), "{name}");
    }
}

#[test]
fn a_ligature_name_gives_the_text_of_each_part() {
    for (name, text) in [
        ("f_i", "fi"),
        ("f_f_i", "ffi"),
        ("T_h.liga", "Th"),
        ("f_i.a_b", "fi"),
        ("uni0066_eacute", "fé"),
        ("a_alt", "a"),
        ("f_f_alt", "ff"),
    ] {
        assert_eq!(glyph_text(name.as_bytes()).as_deref(), Some(text), "{name}");
    }
    assert_eq!(glyph_text(b"glyph_a"), None);
    assert_eq!(glyph_text(b".notdef"), None);
}

#[test]
fn a_numbered_glyph_name_is_no_dingbat() {
    assert_eq!(glyph_text(b"a65"), None);
    assert_eq!(glyph_text(b"controlSTX"), None);
}

#[test]
fn a_comma_accent_gives_the_letter_of_its_alphabet() {
    for (name, text) in [
        ("gcommaaccent", "\u{123}"),
        ("kcommaaccent", "\u{137}"),
        ("lcommaaccent", "\u{13C}"),
        ("ncommaaccent", "\u{146}"),
        ("rcommaaccent", "\u{157}"),
        ("Kcommaaccent", "\u{136}"),
        ("scommaaccent", "\u{219}"),
        ("Tcommaaccent", "\u{21A}"),
        ("tcommaaccent", "\u{21B}"),
    ] {
        assert_eq!(glyph_text(name.as_bytes()).as_deref(), Some(text), "{name}");
    }
}

#[test]
fn removes_the_language_escapes_of_text_strings() {
    let title = b"\xFE\xFF\x00\x1B\x65\x6E\x00\x1B\x00Z\x00o\x00o";
    assert_eq!(decode_text_string(title), "Zoo");
    let author = b"\xFE\xFF\x00\x1B\x64\x65\x44\x45\x00\x1B\x00Z\x00o\x00o";
    assert_eq!(decode_text_string(author), "Zoo");
    let middle = b"\xFF\xFEA\x00\x1B\x00\x65\x6E\x1B\x00B\x00";
    assert_eq!(decode_text_string(middle), "AB");
    assert_eq!(decode_text_string(b"\xEF\xBB\xBF\x1Ben\x1BZoo"), "Zoo");
    assert_eq!(decode_text_string(b"\xEF\xBB\xBFZ\x1BenGB\x1Boo"), "Zoo");
    assert_eq!(decode_text_string(b"\xFE\xFF\x00\x1B\x00A"), "\u{1B}A");
}
