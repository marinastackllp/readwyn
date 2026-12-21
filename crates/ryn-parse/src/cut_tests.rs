use super::*;

#[test]
fn a_long_text_is_cut_at_a_character_and_ends_in_an_ellipsis() {
    assert_eq!(cut_bytes(b"abc", 3), "abc");
    assert_eq!(cut_bytes(b"abcd", 3), "abc…");
    // "é" takes two bytes: a cut inside it drops it.
    assert_eq!(cut_bytes("aé".as_bytes(), 2), "a…");
    // A bad byte is U+FFFD, three bytes: it does not fit into 2 bytes.
    assert_eq!(cut_bytes(b"a\xffbcd", 2), "a…");
    assert_eq!(cut_bytes(b"\xff", 3), "\u{FFFD}");
}

#[test]
fn a_text_is_cut_as_its_bytes_are() {
    assert_eq!(cut_text("abc", 3), "abc");
    assert_eq!(cut_text("abcd", 3), "abc…");
    assert_eq!(cut_text("aé", 2), "a…");
    assert_eq!(cut_text("", 0), "");
    assert_eq!(cut_text("ab", 0), "…");
}

#[test]
fn sec_the_cut_of_a_long_text_keeps_only_its_head() {
    let long = "Line of a description. ".repeat(1_000_000);
    let cut = cut_text(&long, 1024);
    assert!(cut.len() <= 1024 + CUT_MARK.len_utf8(), "{}", cut.len());
    assert!(cut.ends_with(CUT_MARK));
    assert!(cut.starts_with("Line of a description. "));
}
