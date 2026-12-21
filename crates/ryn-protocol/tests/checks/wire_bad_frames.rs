// Hardening tests of the frame reader of the protocol (`crates/ryn-protocol/src/wire.rs`)
// with input that a fuzzer can make. A bad frame must give an error: no panic, no stack
// overflow, and no buffer from an announced length.

use std::io::ErrorKind;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use ryn_protocol::wire::{
    Call, Hello, MAX_HANDSHAKE_HEADER, Reply, read_frame, read_handshake_frame,
};

/// One frame: the announced header length, the header, the announced body length, and
/// the body.
fn frame(header_len: u32, header: &[u8], body_len: u64, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&header_len.to_be_bytes());
    out.extend_from_slice(header);
    out.extend_from_slice(&body_len.to_be_bytes());
    out.extend_from_slice(body);
    out
}

fn whole(header: &[u8], body: &[u8]) -> Vec<u8> {
    frame(header.len() as u32, header, body.len() as u64, body)
}

fn within_10_s<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(value) => value,
        Err(RecvTimeoutError::Timeout) => panic!("the read did not end within 10 s"),
        Err(RecvTimeoutError::Disconnected) => panic!("the read panicked"),
    }
}

#[test]
fn fuzz_a_header_length_over_the_limit_is_an_error() {
    let bytes = frame(u32::MAX, b"", 0, b"");
    let error = read_frame::<Call>(&mut &bytes[..]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[test]
fn fuzz_a_body_length_over_the_limit_is_an_error() {
    let bytes = frame(15, br#"{"call":"ping"}"#, u64::MAX, b"");
    let error = read_frame::<Call>(&mut &bytes[..]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[test]
fn fuzz_an_announced_header_without_its_bytes_is_an_eof() {
    // 200 MB announced, 5 bytes sent: the reader must not wait or keep a buffer of the
    // announced size.
    let bytes = frame(200 << 20, b"{\"cal", 0, b"");
    let bytes = bytes[..9].to_vec();
    let error = within_10_s(move || read_frame::<Call>(&mut &bytes[..]).unwrap_err().kind());
    assert_eq!(error, ErrorKind::UnexpectedEof);
}

#[test]
fn fuzz_an_announced_body_without_its_bytes_is_an_eof() {
    // 3 GB announced (under the limit of 4 GB), 3 bytes sent.
    let bytes = frame(15, br#"{"call":"ping"}"#, 3 << 30, b"abc");
    let error = within_10_s(move || read_frame::<Call>(&mut &bytes[..]).unwrap_err().kind());
    assert_eq!(error, ErrorKind::UnexpectedEof);
}

#[test]
fn fuzz_a_handshake_header_over_its_limit_is_an_error() {
    let bytes = frame(MAX_HANDSHAKE_HEADER + 1, b"", 0, b"");
    let error = read_handshake_frame::<Hello>(&mut &bytes[..]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[test]
fn fuzz_a_handshake_frame_with_a_body_is_an_error() {
    let hello = br#"{"protocol":2,"mac_id":"a","mac_name":"b"}"#;
    let bytes = whole(hello, b"x");
    let error = read_handshake_frame::<Hello>(&mut &bytes[..]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[test]
fn fuzz_a_header_that_is_not_utf8_json_is_an_error() {
    let bytes = whole(b"\xff\xfe{\"call\":\"ping\"}", b"");
    let error = read_frame::<Call>(&mut &bytes[..]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[test]
fn fuzz_an_unknown_call_is_an_error() {
    let bytes = whole(br#"{"call":"no_such_call"}"#, b"");
    let error = read_frame::<Call>(&mut &bytes[..]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[test]
fn fuzz_deeply_nested_json_in_a_reply_is_an_error() {
    // The value of a reply is any JSON: 100,000 nested arrays must give an error, not a
    // stack overflow.
    let depth = 100_000;
    let mut header = b"{\"ok\":".to_vec();
    header.extend(std::iter::repeat_n(b'[', depth));
    header.extend(std::iter::repeat_n(b']', depth));
    header.push(b'}');
    let bytes = whole(&header, b"");
    let error = within_10_s(move || read_frame::<Reply>(&mut &bytes[..]).unwrap_err().kind());
    assert_eq!(error, ErrorKind::InvalidData);
}

#[test]
fn fuzz_deeply_nested_json_in_a_call_is_an_error() {
    // A call is a tagged enum: its fields are buffered before the tag picks the variant.
    // An unknown field with 100,000 nested arrays must give an error, not a stack
    // overflow.
    let depth = 100_000;
    let mut header = b"{\"x\":".to_vec();
    header.extend(std::iter::repeat_n(b'[', depth));
    header.extend(std::iter::repeat_n(b']', depth));
    header.extend_from_slice(b",\"call\":\"ping\"}");
    let bytes = whole(&header, b"");
    let error = within_10_s(move || read_frame::<Call>(&mut &bytes[..]).unwrap_err().kind());
    assert_eq!(error, ErrorKind::InvalidData);
}

#[test]
fn fuzz_deeply_nested_json_in_a_handshake_is_an_error() {
    let depth = 30_000;
    let mut header = b"{\"kind\":\"local\",\"x\":".to_vec();
    header.extend(std::iter::repeat_n(b'{', 1));
    header.extend_from_slice(b"\"a\":");
    header.extend(std::iter::repeat_n(b'[', depth));
    header.extend(std::iter::repeat_n(b']', depth));
    header.extend_from_slice(b"}}");
    let bytes = whole(&header, b"");
    let error = within_10_s(move || {
        read_handshake_frame::<ryn_protocol::wire::Opening>(&mut &bytes[..])
            .unwrap_err()
            .kind()
    });
    assert_eq!(error, ErrorKind::InvalidData);
}
