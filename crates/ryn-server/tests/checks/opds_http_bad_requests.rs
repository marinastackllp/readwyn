// Hardening tests of the HTTP of the OPDS catalogue (`crates/ryn-server/src/opds/http.rs`)
// with input that a fuzzer can make. The request of a reader app comes from any device
// on the network, before the authentication. Bad input must give an error.

use ryn_parse::percent;
use ryn_server::opds::http::{ReadError, read_request};

fn read(text: &[u8]) -> Result<ryn_server::opds::http::Request, ReadError> {
    let mut input: &[u8] = text;
    read_request(&mut input)
}

/// RFC 3986 makes an escape of "%" and two hexadecimal digits. A sign is not a digit.
#[test]
fn fuzz_percent_decode_refuses_a_sign_in_an_escape() {
    assert_eq!(percent::decode_strict("%+A"), None);
    assert_eq!(percent::decode_strict("AC%+2FDC"), None);
}

#[test]
fn fuzz_a_request_target_with_a_broken_escape_or_bytes_that_are_not_utf_8_is_refused() {
    for head in [
        &b"GET /opds/%zz HTTP/1.1\r\n\r\n"[..],
        b"GET /opds/a% HTTP/1.1\r\n\r\n",
        b"GET /opds/%ff HTTP/1.1\r\n\r\n",
        b"GET /opds?q=%4 HTTP/1.1\r\n\r\n",
        b"GET /opds?q=%ff HTTP/1.1\r\n\r\n",
    ] {
        assert!(matches!(read(head), Err(ReadError::Bad)), "{head:?}");
    }
    // In a query, the caller makes `+` a space. In a path, `+` stays.
    let request = read(b"GET /opds/a+b?q=c+d%2Be HTTP/1.1\r\nHost: x\r\n\r\n")
        .ok()
        .unwrap();
    assert_eq!(request.path, "/opds/a+b");
    assert_eq!(request.query, [("q".to_owned(), "c d+e".to_owned())]);
}

#[test]
fn fuzz_a_request_target_with_a_sign_in_an_escape_is_refused() {
    assert!(matches!(
        read(b"GET /opds/%+A HTTP/1.1\r\n\r\n"),
        Err(ReadError::Bad)
    ));
    assert!(matches!(
        read(b"GET /opds?q=%+4 HTTP/1.1\r\n\r\n"),
        Err(ReadError::Bad)
    ));
}

/// RFC 9110, 8.6: Content-Length is one or more digits.
#[test]
fn fuzz_a_content_length_with_a_sign_is_refused() {
    assert!(matches!(
        read(b"POST / HTTP/1.1\r\nContent-Length: +3\r\n\r\nabc"),
        Err(ReadError::Bad)
    ));
}

/// RFC 9112, 6.3: Content-Length fields with different values make the framing invalid,
/// and a request with Transfer-Encoding and Content-Length is an error for a server
/// that reads no chunked body. Otherwise the body of one reading is the next request of
/// another.
#[test]
fn fuzz_conflicting_content_lengths_are_refused() {
    assert!(matches!(
        read(b"POST / HTTP/1.1\r\nContent-Length: 0\r\nContent-Length: 5\r\n\r\nabcde"),
        Err(ReadError::Bad)
    ));
}

#[test]
fn fuzz_transfer_encoding_with_content_length_is_refused() {
    assert!(matches!(
        read(b"POST / HTTP/1.1\r\nContent-Length: 0\r\nTransfer-Encoding: chunked\r\n\r\n"),
        Err(ReadError::Bad)
    ));
}

/// Fields of one value frame the body as one field does (RFC 9112, 6.3), and the next
/// request starts after the body.
#[test]
fn fuzz_repeated_equal_content_lengths_frame_the_body() {
    let mut input: &[u8] =
        b"POST /a HTTP/1.1\r\nHost: x\r\nContent-Length: 3\r\ncontent-length: 3\r\n\r\nabcGET /b HTTP/1.1\r\nHost: x\r\n\r\n";
    assert_eq!(read_request(&mut input).unwrap().path, "/a");
    assert_eq!(read_request(&mut input).unwrap().path, "/b");
}

#[test]
fn fuzz_a_content_length_that_is_not_digits_is_refused() {
    for head in [
        &b"POST / HTTP/1.1\r\nContent-Length: -0\r\n\r\n"[..],
        b"POST / HTTP/1.1\r\nContent-Length: \r\n\r\n",
        b"POST / HTTP/1.1\r\nContent-Length: 1 1\r\n\r\nab",
        b"POST / HTTP/1.1\r\nContent-Length: 99999999999999999999999\r\n\r\n",
        b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\nContent-Length: 0\r\n\r\n",
    ] {
        assert!(matches!(read(head), Err(ReadError::Bad)), "{head:?}");
    }
}

#[test]
fn fuzz_percent_decode_takes_exactly_two_hexadecimal_digits() {
    assert_eq!(percent::decode_strict("AC%2fDC").as_deref(), Some("AC/DC"));
    assert_eq!(
        percent::decode_strict("%e2%80%99").as_deref(),
        Some("\u{2019}")
    );
    assert_eq!(percent::decode_strict("%-1"), None);
    assert_eq!(percent::decode_strict("% A"), None);
    assert_eq!(percent::decode_strict("%A"), None);
    assert_eq!(percent::decode_strict("%"), None);
    // A multi-byte character after "%" is no escape, and must not split the character.
    assert_eq!(percent::decode_strict("%é"), None);
}
