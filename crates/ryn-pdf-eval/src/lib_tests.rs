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
