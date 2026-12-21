use super::*;

#[test]
fn a_clean_escape_is_one_byte_in_every_decoder() {
    assert_eq!(decode("a%20b%2fc%2Fd"), "a b/c/d");
    assert_eq!(decode_form("a%20b%2Fc"), "a b/c");
    assert_eq!(decode_strict("a%20b%2fc").as_deref(), Some("a b/c"));
    assert_eq!(decode_signed("a%20b"), b"a b");
    assert_eq!(decode("%C3%84b"), "Äb");
    assert_eq!(decode_strict("%e2%80%99").as_deref(), Some("\u{2019}"));
}

#[test]
fn empty_input_gives_empty_output() {
    assert_eq!(decode(""), "");
    assert_eq!(decode_form(""), "");
    assert_eq!(decode_strict("").as_deref(), Some(""));
    assert_eq!(decode_signed(""), b"");
    assert_eq!(decode_marked(b"", b'#'), b"");
}

#[test]
fn only_the_strict_decoder_refuses_a_broken_escape() {
    for broken in [
        "%", "a%", "a%4", "%zz", "%4z", "%z4", "%é", "%4é", "% A", "%-1",
    ] {
        assert_eq!(decode(broken), broken);
        assert_eq!(decode_form(broken), broken);
        assert_eq!(decode_signed(broken), broken.as_bytes());
        assert_eq!(decode_strict(broken), None, "{broken}");
    }
    assert_eq!(decode("%zz%41"), "%zzA");
    assert_eq!(decode_strict("%41%zz"), None);
}

#[test]
fn a_sign_before_one_digit_is_an_escape_only_in_the_signed_decoder() {
    assert_eq!(decode("%+A"), "%+A");
    assert_eq!(decode_form("%+A"), "% A");
    assert_eq!(decode_strict("%+A"), None);
    assert_eq!(decode_signed("%+A"), [0x0A]);
    assert_eq!(decode_signed("%+a%+f"), [0x0A, 0x0F]);
    // Only a plus, only as the first of the two bytes, and only before a digit.
    assert_eq!(decode_signed("%-A"), b"%-A");
    assert_eq!(decode_signed("%A+"), b"%A+");
    assert_eq!(decode_signed("%++"), b"%++");
    assert_eq!(decode_signed("%+"), b"%+");
    assert_eq!(decode_signed("%+é"), "%+é".as_bytes());
}

#[test]
fn a_plus_is_a_space_only_in_a_form() {
    assert_eq!(decode("a+b%2Bc"), "a+b+c");
    assert_eq!(decode_form("a+b%2Bc"), "a b+c");
    assert_eq!(decode_strict("a+b").as_deref(), Some("a+b"));
    assert_eq!(decode_signed("a+b"), b"a+b");
}

#[test]
fn bytes_that_are_not_utf_8_differ_by_decoder() {
    assert_eq!(decode("%ff"), "\u{fffd}");
    assert_eq!(decode_form("%ff"), "\u{fffd}");
    assert_eq!(decode_strict("%ff"), None);
    assert_eq!(decode_signed("%ff"), [0xFF]);
    assert_eq!(decode("%C3"), "\u{fffd}");
}

#[test]
fn a_marked_name_takes_its_own_marker() {
    assert_eq!(decode_marked(b"A#20B", b'#'), b"A B");
    assert_eq!(decode_marked(b"A%20B", b'#'), b"A%20B");
    assert_eq!(decode_marked(b"A#2", b'#'), b"A#2");
    assert_eq!(decode_marked(b"A#+2+", b'#'), b"A#+2+");
    assert_eq!(
        decode_marked(&[0x80, b'#', 0x80, 0x80], b'#'),
        [0x80, b'#', 0x80, 0x80]
    );
}

#[test]
fn encoding_keeps_only_the_unreserved_characters() {
    assert_eq!(encode(""), "");
    assert_eq!(encode("AZaz09-._~"), "AZaz09-._~");
    assert_eq!(encode("a b/é+%"), "a%20b%2F%C3%A9%2B%25");
    assert_eq!(encode("\u{0}"), "%00");
    assert_eq!(encode("அ"), "%E0%AE%85");
}

#[test]
fn each_text_survives_its_encoding() {
    for text in ["", "a b", "%41", "+", "a/b?c=d&e", "அறம்", "\u{0}\u{7f}"] {
        assert_eq!(decode_strict(&encode(text)).as_deref(), Some(text));
        assert_eq!(decode_form(&encode_form(text)), text);
    }
}

#[test]
fn a_form_has_a_plus_for_a_space() {
    assert_eq!(encode_form("a b"), "a+b");
    assert_eq!(encode_form("a+b"), "a%2Bb");
    assert_eq!(encode_form("%20"), "%2520");
    assert_eq!(
        encode_form("Göteborg/a~b_c.d-e"),
        "G%C3%B6teborg%2Fa~b_c.d-e"
    );
}

#[test]
fn a_path_keeps_its_slashes_and_its_letters() {
    assert_eq!(encode_path(""), "");
    assert_eq!(encode_path("a/b c.xhtml#d?e"), "a/b%20c.xhtml#d?e");
    assert_eq!(encode_path("அ/é"), "அ/é");
    assert_eq!(
        encode_path("\"<>\\^`{|}%"),
        "%22%3C%3E%5C%5E%60%7B%7C%7D%25"
    );
    assert_eq!(encode_path("\u{1}\u{7f}\u{80}"), "%01%7F%C2%80");
}

#[test]
fn a_file_path_encodes_a_hash_and_a_question_mark() {
    assert_eq!(encode_file_path("Text/C#.xhtml"), "Text/C%23.xhtml");
    assert_eq!(encode_file_path("why?.xhtml"), "why%3F.xhtml");
    assert_eq!(encode_file_path("a/b c.xhtml"), encode_path("a/b c.xhtml"));
    assert_eq!(decode(&encode_file_path("C#?%.xhtml")), "C#?%.xhtml");
}

#[test]
fn a_file_path_encodes_a_colon() {
    // A relative reference whose first segment has a `:` reads as a URL with a scheme
    // (RFC 3986, 4.2).
    assert_eq!(
        encode_file_path("Plate 1: The Island.png"),
        "Plate%201%3A%20The%20Island.png"
    );
    assert_eq!(encode_file_path("../a:b/c:d.png"), "../a%3Ab/c%3Ad.png");
    assert_eq!(encode_path("a:b"), "a:b");
    assert_eq!(decode(&encode_file_path("a:b.png")), "a:b.png");
}
