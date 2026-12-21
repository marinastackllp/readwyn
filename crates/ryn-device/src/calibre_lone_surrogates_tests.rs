//! An escape of a lone surrogate in `metadata.calibre` reads as U+FFFD, and the other
//! entries of the list stay (`docs/security.md`, "A connected Kobo or Kindle").

use super::*;

#[test]
fn a_lone_surrogate_does_not_drop_the_list() {
    let list = r#"[
      {"lpath": "Books/Nul.epub", "title": "Nul\u0000Star", "application_id": 7},
      {"lpath": "Books/Lone.epub", "title": "\ud800 Lone", "application_id": 8},
      {"lpath": "Books/Split.epub", "title": "Split \ud83d \ude00 Pair", "application_id": 9},
      {"lpath": "Books/Low.epub", "title": "Low \udc00", "application_id": 10},
      {"lpath": "Books/Pair.epub", "title": "Pair 😀", "application_id": 11},
      {"lpath": "Books/Kept.epub", "title": "Zoo Book", "application_id": 1}
    ]"#;
    let entries = parse_calibre_list(list.as_bytes(), false);
    let titles: Vec<(&str, &str)> = entries
        .iter()
        .map(|e| (e.lpath.as_str(), e.title.as_str()))
        .collect();
    assert_eq!(
        titles,
        [
            ("Books/Nul.epub", "Nul\u{0}Star"),
            ("Books/Lone.epub", "\u{FFFD} Lone"),
            ("Books/Split.epub", "Split \u{FFFD} \u{FFFD} Pair"),
            ("Books/Low.epub", "Low \u{FFFD}"),
            ("Books/Pair.epub", "Pair \u{1F600}"),
            ("Books/Kept.epub", "Zoo Book"),
        ]
    );
}

#[test]
fn an_escaped_backslash_before_u_is_no_escape_of_a_surrogate() {
    // `\\ud800` is a backslash and the letters `ud800`: the bytes stay as they are.
    let list = br#"[{"lpath": "Books/A.epub", "title": "a\\ud800"}]"#;
    assert!(matches!(mend_surrogates(list), Cow::Borrowed(_)));
    assert_eq!(parse_calibre_list(list, false)[0].title, "a\\ud800");
}
