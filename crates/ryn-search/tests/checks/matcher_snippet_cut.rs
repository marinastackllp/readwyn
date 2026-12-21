use ryn_search::snippet;

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

/// The cut test of the start of the context reads the character before the cut
/// (`chars[lo - 1]`), not the character at the cut (`chars[lo]`).
#[test]
fn mut_snippet_start_cut_reads_the_character_before_the_cut() {
    let text = chars("aaa bbb ccc ddd");
    // "ddd" is 12..15. With a context of 8, the cut is at 4, after a space: the
    // context keeps the whole word "bbb".
    let s = snippet(&text, 12, 15, 8);
    assert_eq!(s.text, "ddd");
    assert_eq!(s.before, "…bbb ccc ");
    assert_eq!(s.after, "");
    // With a context of 9, the cut is at 3, inside "aaa": the context starts after the
    // space at 3, with no space after the "…".
    let s = snippet(&text, 12, 15, 9);
    assert_eq!(s.before, "…bbb ccc ");
}
