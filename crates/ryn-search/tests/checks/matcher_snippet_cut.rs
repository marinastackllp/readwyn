use ryn_search::snippet;

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

#[test]
fn mut_snippet_start_cut_reads_the_character_before_the_cut() {
    let text = chars("aaa bbb ccc ddd");
    let s = snippet(&text, 12, 15, 8);
    assert_eq!(s.text, "ddd");
    assert_eq!(s.before, "…bbb ccc ");
    assert_eq!(s.after, "");
    let s = snippet(&text, 12, 15, 9);
    assert_eq!(s.before, "…bbb ccc ");
}
