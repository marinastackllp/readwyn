//! Frames of a hostile peer (`docs/security.md`, "The Readwyn server"): a header over the
//! limit of the level is answered before its bytes come, a header of many short values
//! is not decoded, and the ID of a Mac is plain.

use super::*;

/// The length field and the first bytes of a header.
fn announced(len: u32, start: &[u8]) -> Vec<u8> {
    let mut bytes = len.to_be_bytes().to_vec();
    bytes.extend_from_slice(start);
    bytes
}

/// One frame with the header `json` and no body.
fn frame(json: &[u8]) -> Vec<u8> {
    let mut bytes = (json.len() as u32).to_be_bytes().to_vec();
    bytes.extend_from_slice(json);
    bytes.extend_from_slice(&0u64.to_be_bytes());
    bytes
}

/// A JSON array of `count` copies of `value`, inside `before` and `after`.
fn many(before: &str, value: &str, count: usize, after: &str) -> Vec<u8> {
    let mut json = Vec::with_capacity(before.len() + (value.len() + 1) * count + after.len());
    json.extend_from_slice(before.as_bytes());
    json.push(b'[');
    for i in 0..count {
        if i > 0 {
            json.push(b',');
        }
        json.extend_from_slice(value.as_bytes());
    }
    json.push(b']');
    json.extend_from_slice(after.as_bytes());
    json
}

#[test]
fn sec_a_guest_header_at_the_limit_is_answered_before_its_bytes_come() {
    // 256 MiB announced, 14 bytes sent, then the end.
    let bytes = announced(MAX_HEADER, b"{\"call\":\"ping\"");
    let mut stream = &bytes[..];
    let head = read_call_head(&mut stream, || Level::Guest).unwrap();
    assert_eq!(
        head,
        CallHead::TooLarge {
            level: Level::Guest,
            len: MAX_HEADER,
        }
    );
    assert_eq!(stream.len(), 14, "the header was read before the answer");
    let error = skip_call(&mut stream, MAX_HEADER).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
}

#[test]
fn sec_a_call_of_many_empty_terms_is_not_decoded() {
    // An Admin sends WordsSaved with more terms than
    // MAX_VALUES; each empty term would take a node of about 32 bytes.
    let json = many(
        "{\"call\":\"words_saved\",\"terms\":",
        "\"\"",
        MAX_VALUES + 1,
        "}",
    );
    let mut bytes = frame(&json);
    bytes.extend_from_slice(&frame(br#"{"call":"ping"}"#));
    let mut stream = &bytes[..];
    let head = read_call_head(&mut stream, || Level::Admin).unwrap();
    assert_eq!(head, CallHead::TooManyValues { body: 0 });
    // The stream stays in step: the next call reads.
    let head = read_call_head(&mut stream, || Level::Admin).unwrap();
    assert!(
        matches!(&head, CallHead::Call { call, body: 0 } if **call == Call::Ping),
        "{head:?}"
    );
}

#[test]
fn sec_a_reply_of_many_zeros_is_refused_before_the_decode() {
    // Reply::Ok holds a serde_json::Value of 32 bytes for each zero.
    let json = many("{\"ok\":", "0", MAX_VALUES + 1, "}");
    let bytes = frame(&json);
    let error = read_frame::<Reply>(&mut &bytes[..]).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    let json = many("{\"ok\":", "0", 1000, "}");
    let bytes = frame(&json);
    let (reply, _) = read_frame::<Reply>(&mut &bytes[..]).unwrap();
    assert!(matches!(reply, Reply::Ok(_)), "{reply:?}");
}

#[test]
fn values_within_counts_the_values_outside_strings() {
    assert!(values_within(b"[0,0,0]", 3));
    assert!(!values_within(b"[0,0,0,0]", 3));
    // Commas, colons, and brackets in a string do not count, also after an escaped quote.
    assert!(values_within(br#"["a,b:c[d{e\",f,g,h"]"#, 1));
    assert!(values_within(b"{\"a\":1}", 2));
    assert!(!values_within(b"{\"a\":1,\"b\":2}", 3));
}

#[test]
fn sec_a_plain_id_is_lower_case_letters_digits_and_dashes() {
    assert!(plain_id("0123456789abcdef0123456789abcdef"));
    assert!(plain_id("zoo-bidi-mac"));
    assert!(plain_id("mac_b"));
    assert!(plain_id(&"a".repeat(MAX_ID)));
    assert!(!plain_id(&"a".repeat(MAX_ID + 1)));
    assert!(!plain_id(""));
    // A Mac ID with a line break, a NUL, and a path.
    assert!(!plain_id("zoo-mac\nzoo-other-mac\u{0}/../x"));
    assert!(!plain_id("a/b"));
    assert!(!plain_id("a.b"));
    assert!(!plain_id("Mac"));
    assert!(!plain_id("é"));
}
