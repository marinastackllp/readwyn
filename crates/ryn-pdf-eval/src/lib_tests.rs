use super::*;

#[test]
fn finds_the_gutenberg_region() {
    let chars: Vec<char> =
        "head *** START OF THE BOOK X *** body text *** END OF THE BOOK *** tail"
            .chars()
            .collect();
    let region = gutenberg_region(&chars).unwrap();
    let text: String = chars[region].iter().collect();
    assert_eq!(text.trim(), "body text");
    assert!(gutenberg_region(&"no marks".chars().collect::<Vec<_>>()).is_none());
    let chars: Vec<char> = "x ***START OF THIS EBOOK*** body ***END OF THIS EBOOK***"
        .chars()
        .collect();
    let text: String = chars[gutenberg_region(&chars).unwrap()].iter().collect();
    assert_eq!(text.trim(), "body");
}

#[test]
fn splits_words_on_unicode_boundaries() {
    let mut interner = Interner::default();
    let chars: Vec<char> = "Don’t stop—well-known 3.5 e\u{301}te".chars().collect();
    let words = split_words(&chars, 0..chars.len(), &mut interner);
    let mut names: Vec<(&String, &u32)> = interner.ids.iter().collect();
    names.sort_by_key(|(_, id)| **id);
    let names: Vec<&str> = names.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["Don’t", "stop", "well", "known", "3.5", "\u{e9}te"]);
    assert_eq!(words.len(), 6);
    assert_eq!(words[1].start, 6);
}

fn epub_of(text: &str) -> Vec<u8> {
    let mut spec = ryn_fixtures::books::BookSpec::new("Numbers", "Ada Brook");
    spec.chapters = vec![vec![text.to_owned()]];
    ryn_fixtures::books::epub(&spec)
}

fn parts_of_the_report(reference: &str, output: &str) -> Vec<String> {
    diff_report(&epub_of(reference), &epub_of(output), 20)
        .unwrap()
        .lines()
        .filter(|line| line.starts_with("---") || line.starts_with("  out: "))
        .map(|line| line.trim_end().to_owned())
        .collect()
}

#[test]
fn the_diff_report_shows_the_words_before_the_first_match_and_after_the_last() {
    assert_eq!(
        parts_of_the_report("one two three", "nine one two three"),
        [
            "--- reference words 0..0, output words 0..1",
            "  out: nine one two three",
        ]
    );
    assert_eq!(
        parts_of_the_report("one two three", "one two three nine"),
        [
            "--- reference words 3..3, output words 3..4",
            "  out: one two three nine",
        ]
    );
    assert_eq!(
        parts_of_the_report("one two", "seven eight one six two nine"),
        [
            "--- reference words 0..0, output words 0..2",
            "  out: seven eight one six two",
            "--- reference words 1..1, output words 3..4",
            "  out: seven eight one six two nine",
            "--- reference words 2..2, output words 5..6",
            "  out: one six two nine",
        ]
    );
    assert!(parts_of_the_report("one two three", "one two three").is_empty());
}
