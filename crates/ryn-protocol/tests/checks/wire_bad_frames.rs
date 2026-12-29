use std::io::ErrorKind;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use ryn_protocol::wire::{
    Call, Hello, MAX_HANDSHAKE_HEADER, Opening, Reply, read_frame, read_handshake_frame,
};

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
fn fuzz_a_damaged_frame_is_an_error() {
    let ping = br#"{"call":"ping"}"#;
    for (what, bytes) in [
        ("a header over the limit", frame(u32::MAX, b"", 0, b"")),
        ("a body over the limit", frame(15, ping, u64::MAX, b"")),
        (
            "a header that is not UTF-8",
            whole(b"\xff\xfe{\"call\":\"ping\"}", b""),
        ),
    ] {
        let error = read_frame::<Call>(&mut &bytes[..]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidData, "{what}: {error}");
    }
}

#[test]
fn fuzz_a_frame_that_ends_before_its_length_is_an_eof() {
    let ping = br#"{"call":"ping"}"#;
    for (what, bytes) in [
        (
            "a header",
            frame(200 << 20, b"{\"cal", 0, b"")[..9].to_vec(),
        ),
        ("a body of 3 GB", frame(15, ping, 3 << 30, b"abc")),
        ("a body without its last bytes", frame(15, ping, 5, b"123")),
    ] {
        let error = within_10_s(move || read_frame::<Call>(&mut &bytes[..]).unwrap_err());
        assert_eq!(error.kind(), ErrorKind::UnexpectedEof, "{what}: {error}");
    }
}

#[test]
fn fuzz_a_handshake_frame_over_its_limits_is_an_error() {
    let hello = br#"{"protocol":2,"mac_id":"a","mac_name":"b"}"#;
    let mut long = hello.to_vec();
    long.resize(MAX_HANDSHAKE_HEADER as usize, b' ');
    read_handshake_frame::<Hello>(&mut &whole(&long, b"")[..]).unwrap();
    long.push(b' ');
    for (what, bytes) in [
        ("a header over the limit", whole(&long, b"")),
        ("a body", whole(hello, b"x")),
    ] {
        let error = read_handshake_frame::<Hello>(&mut &bytes[..]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidData, "{what}: {error}");
    }
}

#[test]
fn fuzz_deeply_nested_json_is_an_error() {
    fn nested(before: &str, depth: usize, after: &str) -> Vec<u8> {
        let (open, close) = ("[".repeat(depth), "]".repeat(depth));
        whole(format!("{before}{open}{close}{after}").as_bytes(), b"")
    }
    let reply = nested(r#"{"ok":"#, 100_000, "}");
    let call = nested(r#"{"x":"#, 100_000, r#","call":"ping"}"#);
    let opening = nested(r#"{"kind":"local","x":{"a":"#, 30_000, "}}");
    let errors = within_10_s(move || {
        [
            read_frame::<Reply>(&mut &reply[..]).unwrap_err(),
            read_frame::<Call>(&mut &call[..]).unwrap_err(),
            read_handshake_frame::<Opening>(&mut &opening[..]).unwrap_err(),
        ]
    });
    for (what, error) in ["a reply", "a call", "an opening"].iter().zip(errors) {
        assert_eq!(error.kind(), ErrorKind::InvalidData, "{what}: {error}");
    }
}
