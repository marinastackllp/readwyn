use super::*;

fn announced(len: u32, start: &[u8]) -> Vec<u8> {
    let mut bytes = len.to_be_bytes().to_vec();
    bytes.extend_from_slice(start);
    bytes
}

fn frame(json: &[u8]) -> Vec<u8> {
    let mut bytes = (json.len() as u32).to_be_bytes().to_vec();
    bytes.extend_from_slice(json);
    bytes.extend_from_slice(&0u64.to_be_bytes());
    bytes
}

fn too_many_values_in(before: &str, after: &str) -> Vec<u8> {
    let mut json = before.as_bytes().to_vec();
    json.resize(json.len() + MAX_VALUES + 1, b',');
    json.extend_from_slice(after.as_bytes());
    frame(&json)
}

#[test]
fn sec_a_guest_header_at_the_limit_is_answered_before_its_bytes_come() {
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
    let mut bytes = too_many_values_in("{\"call\":\"words_saved\",\"terms\":[", "]}");
    bytes.extend_from_slice(&frame(br#"{"call":"ping"}"#));
    let mut stream = &bytes[..];
    let head = read_call_head(&mut stream, || Level::Admin).unwrap();
    assert_eq!(head, CallHead::TooManyValues { body: 0 });
    let head = read_call_head(&mut stream, || Level::Admin).unwrap();
    assert!(
        matches!(&head, CallHead::Call { call, body: 0 } if **call == Call::Ping),
        "{head:?}"
    );
}

#[test]
fn sec_a_reply_of_many_zeros_is_refused_before_the_decode() {
    let bytes = too_many_values_in("{\"ok\":[", "]}");
    let error = read_frame::<Reply>(&mut &bytes[..]).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(error.to_string(), "the message holds too many values");
    let bytes = frame(format!("{{\"ok\":[{}0]}}", "0,".repeat(999)).as_bytes());
    let (reply, _) = read_frame::<Reply>(&mut &bytes[..]).unwrap();
    assert!(matches!(reply, Reply::Ok(_)), "{reply:?}");
}

#[test]
fn values_within_counts_the_values_outside_strings() {
    assert!(values_within(b"[0,0,0]", 3));
    assert!(!values_within(b"[0,0,0,0]", 3));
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
    assert!(!plain_id("zoo-mac\nzoo-other-mac\u{0}/../x"));
    assert!(!plain_id("a/b"));
    assert!(!plain_id("a.b"));
    assert!(!plain_id("Mac"));
    assert!(!plain_id("é"));
}
