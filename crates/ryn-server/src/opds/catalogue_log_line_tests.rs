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
    assert_eq!(
        log_line("G\nET", "/opds", "a\u{7}b"),
        "opds: G\\nET /opds: a\\u{7}b"
    );
}

#[test]
fn a_plain_request_logs_as_it_came() {
    assert_eq!(
        log_line("GET", "/opds/search?q=Klara", "the store is locked"),
        "opds: GET /opds/search?q=Klara: the store is locked"
    );
    assert_eq!(log_line("GET", "/opds/அறம்", "x"), "opds: GET /opds/அறம்: x");
}
