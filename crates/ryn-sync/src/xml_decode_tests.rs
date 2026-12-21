//! The text of an XML answer by its encoding (`docs/security.md`, "Outbound connections").

use super::decode;

#[test]
fn utf_16_with_its_byte_order_mark_is_read() {
    let text = "<?xml version=\"1.0\" encoding=\"UTF-16\"?><a>Café</a>";
    let mut le = vec![0xFF, 0xFE];
    let mut be = vec![0xFE, 0xFF];
    for unit in text.encode_utf16() {
        le.extend_from_slice(&unit.to_le_bytes());
        be.extend_from_slice(&unit.to_be_bytes());
    }
    assert_eq!(decode(&le).unwrap(), text);
    assert_eq!(decode(&be).unwrap(), text);
}

#[test]
fn a_declared_latin_1_answer_is_read_as_latin_1() {
    let bytes = b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><a>f\xEAte, na\xEFve</a>";
    assert_eq!(
        decode(bytes).unwrap(),
        "<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><a>f\u{ea}te, na\u{ef}ve</a>"
    );
}

#[test]
fn sec_invalid_utf_8_and_characters_that_xml_does_not_allow_are_refused() {
    assert!(decode(b"<a>bad \xFF byte</a>").is_err());
    assert!(decode(b"<a>nul \0 byte</a>").is_err());
    assert!(decode("<a>\u{1b}[2J</a>".as_bytes()).is_err());
    assert!(decode("<a>\u{fffe}</a>".as_bytes()).is_err());
    // C1 controls are allowed by XML 1.0.
    assert!(decode("<a>\u{9b}2J</a>".as_bytes()).is_ok());
    assert_eq!(decode(b"\xEF\xBB\xBF<a/>").unwrap(), "<a/>");
}
