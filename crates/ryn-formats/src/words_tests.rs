use super::*;

#[test]
fn counts_whitespace_separated_words() {
    assert_eq!(count_words("The quick  brown\tfox\njumps."), 5);
    assert_eq!(count_words(""), 0);
    assert_eq!(count_words("   \n\t "), 0);
}

#[test]
fn counts_tamil_words_separated_by_whitespace() {
    // Tamil combining marks must not split a word.
    assert_eq!(count_words("அறம் ஒரு கதை"), 3);
    assert_eq!(count_words("ஜெயமோகன் எழுதிய நூல்கள்"), 3);
}

#[test]
fn counts_each_cjk_ideograph_as_one_word() {
    assert_eq!(count_words("我爱你"), 3);
    assert_eq!(count_words("中文 text"), 3);
    assert_eq!(count_words("abc中文def"), 4);
    // CJK punctuation alone does not count as a word next to ideographs.
    assert_eq!(count_words("你好。"), 2);
    // An ideograph from CJK Extension B.
    assert_eq!(count_words("\u{20000}\u{20001}"), 2);
}

#[test]
fn non_breaking_space_separates_words() {
    assert_eq!(count_words("one\u{00A0}two"), 2);
}

#[test]
fn estimates_pages_rounding_up() {
    assert_eq!(estimate_pages(0), 0);
    assert_eq!(estimate_pages(1), 1);
    assert_eq!(estimate_pages(249), 1);
    assert_eq!(estimate_pages(250), 1);
    assert_eq!(estimate_pages(251), 2);
    assert_eq!(estimate_pages(100_000), 400);
    assert_eq!(estimate_pages(u64::MAX), u32::MAX);
}
