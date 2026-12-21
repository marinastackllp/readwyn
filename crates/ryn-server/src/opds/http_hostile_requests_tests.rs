//! Requests of a hostile reader app (`docs/security.md`, "The Readwyn server"): each one
//! that a proxy in front of the catalogue could read in another way is a bad request.

use super::*;

fn read(bytes: &[u8]) -> Result<Request, ReadError> {
    read_request(&mut io::BufReader::new(bytes))
}

fn is_bad(bytes: &[u8]) -> bool {
    matches!(read(bytes), Err(ReadError::Bad))
}

#[test]
fn sec_a_header_name_with_a_space_before_the_colon_is_refused() {
    assert!(is_bad(b"GET /opds HTTP/1.1\r\nHost : localhost\r\n\r\n"));
    // A folded line (obs-fold) is no header either.
    assert!(is_bad(
        b"GET /opds HTTP/1.1\r\nHost: localhost\r\n x: y\r\n\r\n"
    ));
    assert!(read(b"GET /opds HTTP/1.1\r\nHost: localhost\r\n\r\n").is_ok());
}

#[test]
fn sec_a_body_shorter_than_its_length_is_refused() {
    assert!(is_bad(
        b"GET /opds HTTP/1.1\r\nHost: localhost\r\nContent-Length: 1000\r\n\r\nshort"
    ));
}

#[test]
fn sec_a_method_that_is_not_a_token_is_refused() {
    // A byte order mark before GET.
    assert!(is_bad(
        b"\xef\xbb\xbfGET /opds HTTP/1.1\r\nHost: localhost\r\n\r\n"
    ));
}

#[test]
fn a_header_value_that_is_not_utf_8_is_read() {
    // A field value with obs-text (RFC 9110, 5.5).
    let request =
        read(b"GET /opds HTTP/1.1\r\nHost: localhost\r\nUser-Agent: Zo\xeb Reader/1.0\r\n\r\n")
            .ok()
            .unwrap();
    assert_eq!(request.header("User-Agent"), Some("Zo\u{fffd} Reader/1.0"));
    assert_eq!(request.header("Host"), Some("localhost"));
}

#[test]
fn sec_http_1_1_without_host_is_refused() {
    assert!(is_bad(
        b"GET /opds/l/search.xml HTTP/1.1\r\nAccept: */*\r\n\r\n"
    ));
    // HTTP/1.0 has no Host field.
    assert!(read(b"GET /opds HTTP/1.0\r\n\r\n").is_ok());
}

#[test]
fn sec_a_second_host_or_authorization_field_is_refused() {
    // Two Authorization fields, and 700 Host fields.
    assert!(is_bad(
        b"GET /opds HTTP/1.1\r\nHost: localhost\r\nAuthorization: Basic YTpi\r\nauthorization: Basic YWRtaW46eA==\r\n\r\n"
    ));
    let mut many = b"GET /opds HTTP/1.1\r\nHost: localhost\r\n".to_vec();
    for _ in 0..699 {
        many.extend_from_slice(b"Host: evil.example\r\n");
    }
    many.extend_from_slice(b"\r\n");
    assert!(is_bad(&many));
}

#[test]
fn sec_more_blank_lines_than_the_limit_before_a_request_are_refused() {
    // The limit of blank lines stands for a run of 100 million of them.
    let request = b"GET /opds HTTP/1.1\r\nHost: localhost\r\n\r\n";
    let mut few = b"\r\n".repeat(MAX_BLANK_LINES);
    few.extend_from_slice(request);
    assert!(read(&few).is_ok());
    let mut many = b"\r\n".repeat(MAX_BLANK_LINES + 1);
    many.extend_from_slice(request);
    assert!(is_bad(&many));
}
