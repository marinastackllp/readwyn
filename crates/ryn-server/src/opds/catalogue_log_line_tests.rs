//! The log line of a request that failed escapes each control character of the request
//! (`docs/security.md`): a reader app cannot write lines or terminal codes into the log of
//! the server.

use super::*;

#[test]
fn sec_a_request_path_cannot_write_lines_or_terminal_codes_into_the_log() {
    let line = log_line(
        "GET",
        "/opds/books/1\nopds: GET /opds: \u{1b}[2Jfake\r",
        "the store is locked",
    );
    assert!(
        !line.chars().any(char::is_control),
        "a control character reached the log: {line:?}"
    );
    assert_eq!(
        line,
        "opds: GET /opds/books/1\\nopds: GET /opds: \\u{1b}[2Jfake\\r: the store is locked"
    );
}

#[test]
fn a_plain_request_logs_as_it_came() {
    assert_eq!(
        log_line("GET", "/opds/search?q=Klara", "the store is locked"),
        "opds: GET /opds/search?q=Klara: the store is locked"
    );
    // Letters of any script stay as they are.
    assert_eq!(log_line("GET", "/opds/அறம்", "x"), "opds: GET /opds/அறம்: x");
}

#[test]
fn a_method_and_a_message_with_control_characters_are_escaped_too() {
    let line = log_line("G\nET", "/opds", "a\u{7}b");
    assert_eq!(line, "opds: G\\nET /opds: a\\u{7}b");
}
