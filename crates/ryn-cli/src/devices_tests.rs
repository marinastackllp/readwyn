use super::*;

#[test]
fn a_key_reads_from_two_lines_or_from_json() {
    let key = read_key("abc\n  xyz \n").unwrap();
    assert_eq!((key.key.as_str(), key.secret.as_str()), ("abc", "xyz"));
    let key = read_key(r#"{"key":"abc","secret":"xyz"}"#).unwrap();
    assert_eq!((key.key.as_str(), key.secret.as_str()), ("abc", "xyz"));
}

#[test]
fn a_key_without_its_secret_is_a_usage_error() {
    for text in ["abc", "", "a\nb\nc", r#"{"key":"abc"}"#, "{nothing"] {
        let error = read_key(text).unwrap_err();
        assert_eq!(crate::status_of(error.kind), 2, "{text}");
    }
}
