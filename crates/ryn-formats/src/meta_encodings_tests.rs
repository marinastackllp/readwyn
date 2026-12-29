use super::*;

fn utf16le(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

fn utf16be(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_be_bytes).collect()
}

fn utf32(text: &str, big_endian: bool) -> Vec<u8> {
    text.chars()
        .flat_map(|c| {
            if big_endian {
                u32::from(c).to_be_bytes()
            } else {
                u32::from(c).to_le_bytes()
            }
        })
        .collect()
}

const PACKAGE: &str = "<?xml version=\"1.0\" encoding=\"UTF-16\"?><package><dc:title>Zoo Sixteen</dc:title></package>";

#[test]
fn utf16_without_a_byte_order_mark_is_read_by_its_declaration() {
    assert_eq!(decode_text_file(&utf16le(PACKAGE)), PACKAGE);
    assert_eq!(decode_text_file(&utf16be(PACKAGE)), PACKAGE);
}

#[test]
fn the_byte_order_mark_of_utf32_is_not_the_mark_of_utf16() {
    let text = "<?xml version=\"1.0\" encoding=\"UTF-32\"?><dc:title>Zoo Thirty-Two</dc:title>";
    let mut little = b"\xFF\xFE\0\0".to_vec();
    little.extend(utf32(text, false));
    assert_eq!(decode_text_file(&little), text);
    let mut big = b"\0\0\xFE\xFF".to_vec();
    big.extend(utf32(text, true));
    assert_eq!(decode_text_file(&big), text);
    assert_eq!(decode_text_file(&utf32(text, false)), text);
    let mut sixteen = b"\xFF\xFE".to_vec();
    sixteen.extend(utf16le("ab"));
    assert_eq!(decode_text_file(&sixteen), "ab");
}

#[test]
fn a_declared_encoding_is_followed() {
    let mut chapter = b"<?xml version=\"1.0\" encoding=\"windows-1251\"?><html><head><meta http-equiv=\"Content-Type\" content=\"text/html; charset=windows-1251\"/></head><body><p>".to_vec();
    chapter.extend_from_slice(b"\xCF\xF0\xE8\xE2\xE5\xF2 \xEC\xE8\xF0");
    chapter.extend_from_slice(b"</p></body></html>");
    assert!(decode_text_file(&chapter).contains("<p>Привет мир</p>"));
    let mut html = b"<html><head><meta charset='koi8-r'></head><body>".to_vec();
    html.extend_from_slice(b"\xF0\xD2\xC9\xD7\xC5\xD4");
    assert!(decode_text_file(&html).ends_with("<body>Привет"));
}

#[test]
fn invalid_bytes_beside_valid_utf8_become_replacement_characters_only() {
    let mut package = b"<?xml version=\"1.0\" encoding=\"utf-8\"?><dc:title>Caf\xC3\xA9 ".to_vec();
    package.extend_from_slice(b"\xC0\xAF\xED\xA0\x80\x80");
    package.extend_from_slice(" Noir</dc:title><dc:creator>Zoë Writer</dc:creator>".as_bytes());
    let text = decode_text_file(&package);
    assert!(
        text.contains("<dc:creator>Zoë Writer</dc:creator>"),
        "{text}"
    );
    assert!(text.contains("Café \u{FFFD}"), "{text}");
    let mut bare = "Zoë ".as_bytes().to_vec();
    bare.push(0x80);
    assert_eq!(decode_text_file(&bare), "Zoë \u{FFFD}");
}

#[test]
fn a_text_in_utf16_is_no_binary_document() {
    assert!(!is_binary_document(&utf16le(PACKAGE)));
    assert!(is_binary_document(b"BOOKMOBI\0\0\0\x01 and more"));
    assert!(!is_binary_document(b"<html><body>text</body></html>"));
}

fn encoded(text: &str) -> String {
    String::from_utf8(encode_text_file(text.to_owned())).expect("a text in UTF-8")
}

#[test]
fn a_text_that_goes_out_in_utf8_declares_it() {
    let html = |encoding: &str| {
        format!(
            "<?xml version='1.0' encoding='{encoding}'?><html><head><meta charset=\"{encoding}\"/>\
             </head><body><p>charset=koi8-r</p></body></html>"
        )
    };
    assert_eq!(encoded(&html("windows-1251")), html("utf-8"));
    assert_eq!(encoded(&html("UTF-8")), html("UTF-8"));
    let unclosed = |encoding: &str| html(encoding).replace("?>", ">");
    assert_eq!(encoded(&unclosed("windows-1251")), unclosed("utf-8"));
    assert_eq!(
        encoded("@charset \"iso-8859-1\"; p { color: red; }"),
        "@charset \"utf-8\"; p { color: red; }"
    );
    assert_eq!(encoded("p { color: red; }"), "p { color: red; }");
}

#[test]
fn many_meta_elements_get_their_declaration_in_time() {
    // A change in place moves the body for each element.
    let html = |charset: &str| {
        let meta = format!("<meta charset={charset}>").repeat(5_000);
        format!("{meta}<body>{}", "x".repeat(4 << 20))
    };
    let text = html("a");
    let budget = std::time::Duration::from_millis(250);
    let out = ryn_test_rules::cpu::within(budget, "encode_text_file", move || encoded(&text));
    assert!(out == html("utf-8"), "a declaration is missing or wrong");
}

#[test]
fn declarations_inside_each_other_do_not_stop_the_change() {
    assert_eq!(
        encoded("@charset \"<meta charset=koi8-r>\";"),
        "@charset \"utf-8\";"
    );
    let late = "<?xml <meta charset=koi8-r> encoding='koi8-r'<p>é";
    assert!(encoded(late).ends_with("<p>é"));
    let crossed = "<?xml <meta charset=koi8-r> encoding='koi8-r'?><p>é";
    assert!(encoded(crossed).ends_with("<p>é"));
}
