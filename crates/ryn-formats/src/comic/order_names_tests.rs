//! The name of a page: the clean text rule, and a backslash as a folder separator.

use super::*;

#[test]
fn a_page_name_loses_its_hidden_characters() {
    assert_eq!(
        normalize_entry_name("002 \u{202e}gnp.exe\u{2067}\t\u{feff}.png").as_deref(),
        Some("002 gnp.exe .png")
    );
    assert_eq!(
        normalize_entry_name("\u{200b}a/\u{202d}p1.jpg").as_deref(),
        Some("a/p1.jpg")
    );
}

#[test]
fn hidden_characters_do_not_hide_a_parent_part() {
    assert_eq!(normalize_entry_name(".\u{200b}./p1.jpg"), None);
    assert_eq!(normalize_entry_name("a\\.\u{feff}.\\p1.jpg"), None);
}

#[test]
fn a_backslash_becomes_a_slash() {
    for (raw, name) in [
        ("zoo\\deep\\p01.jpg", "zoo/deep/p01.jpg"),
        ("C:\\zoo\\deep\\p02.jpg", "zoo/deep/p02.jpg"),
        (".\\a\\p1.jpg", "a/p1.jpg"),
        ("a/b\\c.jpg", "a/b/c.jpg"),
    ] {
        assert_eq!(normalize_entry_name(raw).as_deref(), Some(name), "{raw}");
    }
    assert_eq!(normalize_entry_name("..\\..\\zoo-up\\p03.jpg"), None);
}
