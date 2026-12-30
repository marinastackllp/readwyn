use super::*;

#[test]
fn normalizes_dates() {
    assert_eq!(normalize_date("2015").as_deref(), Some("2015-01-01"));
    assert_eq!(normalize_date("2015-07").as_deref(), Some("2015-07-01"));
    assert_eq!(normalize_date("2015-07-04").as_deref(), Some("2015-07-04"));
    assert_eq!(
        normalize_date_at("2015-07-04T05:00:00+00:00", |_| 0).as_deref(),
        Some("2015-07-04")
    );
    assert_eq!(
        normalize_date_at(" 2015-07-04T05:00:00Z ", |_| 0).as_deref(),
        Some("2015-07-04")
    );
    assert_eq!(
        normalize_date("D:20150704120000Z").as_deref(),
        Some("2015-07-04")
    );
    assert_eq!(normalize_date("D:2015").as_deref(), Some("2015-01-01"));
    assert_eq!(normalize_date("20150704").as_deref(), Some("2015-07-04"));
}

#[test]
fn a_calibre_instant_gives_the_date_that_the_user_entered() {
    let kolkata = |_: i64| 19_800;
    assert_eq!(
        normalize_date_at("2014-12-31T18:30:00+00:00", kolkata).as_deref(),
        Some("2015-01-01")
    );
    assert_eq!(
        normalize_date_at("2024-05-01T00:00:00+00:00", kolkata).as_deref(),
        Some("2024-05-01")
    );
    assert_eq!(
        normalize_date_at("2014-12-31T18:30:00", kolkata).as_deref(),
        Some("2014-12-31")
    );
    assert_eq!(
        normalize_date_at("0101-01-01T00:00:00+00:00", kolkata),
        None
    );
}

#[test]
fn a_date_with_its_own_offset_keeps_its_written_day() {
    let new_york = |_: i64| -18_000;
    for (text, day) in [
        ("2020-01-01T00:00:00+05:30", "2020-01-01"),
        ("2015-01-01T00:00:00+01:00", "2015-01-01"),
        ("2015-06-01T09:00:00+10:00", "2015-06-01"),
        ("2015-06-01t00:00:00+02:00", "2015-06-01"),
        ("2020-01-01T05:00:00Z", "2020-01-01"),
        ("2020-01-01T05:00:00-00:00", "2020-01-01"),
        ("2020-01-01T02:00:00+00:00", "2019-12-31"),
    ] {
        assert_eq!(
            normalize_date_at(text, new_york).as_deref(),
            Some(day),
            "{text}"
        );
    }
    let kolkata = |_: i64| 19_800;
    assert_eq!(
        normalize_date_at("2019-12-31T22:00:00-05:00", kolkata).as_deref(),
        Some("2019-12-31")
    );
}

#[test]
fn rejects_invalid_dates() {
    assert_eq!(normalize_date(""), None);
    assert_eq!(normalize_date("soon"), None);
    assert_eq!(normalize_date("2015-13-01"), None);
    assert_eq!(normalize_date("2015-02-30"), None);
    assert_eq!(normalize_date("0101-01-01T00:00:00+00:00"), None);
    assert_eq!(normalize_date("२०१५"), None);
}

#[test]
fn normalizes_isbns() {
    assert_eq!(
        normalize_isbn("978-0-306-40615-7").as_deref(),
        Some("9780306406157")
    );
    assert_eq!(
        normalize_isbn("urn:isbn:9780306406157").as_deref(),
        Some("9780306406157")
    );
    assert_eq!(
        normalize_isbn("ISBN: 0-8044-2957-x").as_deref(),
        Some("080442957X")
    );
    assert_eq!(
        normalize_isbn("ISBN-13: 978-0-306-40615-7").as_deref(),
        Some("9780306406157")
    );
    assert_eq!(
        normalize_isbn("ISBN 10 0-8044-2957-x").as_deref(),
        Some("080442957X")
    );
    assert_eq!(
        normalize_isbn("ISBN 1000000001").as_deref(),
        Some("1000000001")
    );
    assert_eq!(normalize_isbn("13: 978-0-306-40615-7"), None);
    assert_eq!(normalize_isbn("12345"), None);
    assert_eq!(normalize_isbn("978-0-306-40615-7-1"), None);
}

#[test]
fn only_an_isbn_with_its_check_digit_and_prefix_is_checked() {
    for (case, text, expected) in [
        ("an ISBN-13", "978-0-306-40615-7", Some("9780306406157")),
        (
            "an ISBN-10 that ends with X",
            "0-8044-2957-x",
            Some("080442957X"),
        ),
        ("a wrong digit of an ISBN-13", "9780306406158", None),
        ("a wrong digit of an ISBN-10", "0804429571", None),
        ("a prefix that is not 978 or 979", "9770306406158", None),
        ("ten zeros", "0000000000", None),
        ("thirteen zeros", "0000000000000", None),
        ("another text", "javascript:alert(1)", None),
        ("no text", "", None),
    ] {
        assert_eq!(checked_isbn(text).as_deref(), expected, "{case}");
    }
    assert!(is_valid_isbn("9770306406158"), "only its prefix is wrong");
}

fn id(scheme: Option<&str>, value: &str) -> Option<(String, String)> {
    classify_identifier(scheme, value)
}

fn pair(scheme: &str, value: &str) -> Option<(String, String)> {
    Some((scheme.to_owned(), value.to_owned()))
}

#[test]
fn a_scheme_of_each_script_is_lower_case() {
    for scheme in ["КНИГА", "ΣΟΦΟΣ", "İD"] {
        let (key, value) = id(Some(scheme), "11").unwrap();
        assert_eq!(key, scheme.to_lowercase());
        assert_eq!(id(Some(&key), "11"), Some((key, value)));
    }
}

#[test]
fn classifies_identifiers() {
    assert_eq!(
        id(Some("ISBN"), "978-0-306-40615-7"),
        pair("isbn", "9780306406157")
    );
    assert_eq!(
        id(Some("15"), "9780306406157"),
        pair("isbn", "9780306406157")
    );
    assert_eq!(
        id(None, "urn:isbn:9780306406157"),
        pair("isbn", "9780306406157")
    );
    assert_eq!(id(None, "urn:uuid:AbC-1"), pair("uuid", "AbC-1"));
    assert_eq!(id(Some("uuid"), "urn:uuid:abc"), pair("uuid", "abc"));
    assert_eq!(id(None, "goodreads:12345"), pair("goodreads", "12345"));
    assert_eq!(id(Some("calibre"), "42"), pair("calibre", "42"));
    assert_eq!(id(Some("GOODREADS"), "7"), pair("goodreads", "7"));
    assert_eq!(id(None, "9780306406157"), pair("isbn", "9780306406157"));
    assert_eq!(id(None, "9780306406158"), None);
    assert_eq!(id(None, "5901234123457"), None);
    assert_eq!(id(None, "0000000000"), None);
    assert_eq!(id(None, "http://example.com/book"), None);
    assert_eq!(id(None, "  "), None);
    assert_eq!(id(Some("isbn"), "not an isbn"), None);
}

#[test]
fn decodes_cp1252_and_text_files() {
    assert_eq!(
        decode_cp1252(b"caf\xE9 \x93q\x94 \x80"),
        "café \u{201C}q\u{201D} €"
    );
    assert_eq!(decode_text_file("அறம்".as_bytes()), "அறம்");
    assert_eq!(decode_text_file(b"\xEF\xBB\xBFabc"), "abc");
    assert_eq!(decode_text_file(b"\xFF\xFEa\0b\0"), "ab");
    assert_eq!(decode_text_file(b"\xFE\xFF\0a\0b"), "ab");
    assert_eq!(
        decode_text_file(b"caf\xE9 \x93q\x94"),
        "café \u{201C}q\u{201D}"
    );
}

#[test]
fn detects_image_magic() {
    assert_eq!(image_extension(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpg"));
    assert_eq!(image_extension(b"\x89PNG\r\n\x1a\n...."), Some("png"));
    assert_eq!(image_extension(b"GIF89a..."), Some("gif"));
    assert_eq!(image_extension(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
    assert_eq!(image_extension(b"<svg"), None);
    assert_eq!(image_extension(b""), None);
}
