use super::*;
use crate::query_chars;

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn find(chapters: &[&str], query: &str) -> Vec<(u32, u32, String)> {
    let texts: Vec<Vec<char>> = chapters.iter().map(|c| chars(c)).collect();
    let refs: Vec<&[char]> = texts.iter().map(Vec::as_slice).collect();
    super::find(&refs, &query_chars(query))
        .into_iter()
        .map(|m| {
            let text = &texts[m.chapter as usize][m.start as usize..m.end as usize];
            (m.chapter, m.start, text.iter().collect())
        })
        .collect()
}

fn starts_of(text: &str, query: &str) -> Vec<u32> {
    find(&[text], query).into_iter().map(|m| m.1).collect()
}

#[test]
fn the_query_matches_inside_words() {
    assert_eq!(
        find(&["potsss and sss."], "sss"),
        [(0, 3, "sss".to_string()), (0, 11, "sss".to_string())]
    );
    assert_eq!(
        find(&["the hearth of a Sweetheart"], "heart"),
        [(0, 4, "heart".to_string()), (0, 21, "heart".to_string())]
    );
    assert_eq!(starts_of("Mississippi", "ss"), [2, 5]);
    assert!(starts_of("Mississippi", "sss").is_empty());
}

#[test]
fn case_does_not_matter() {
    for (text, query, starts) in [
        ("HEARTH, Heart, heart", "hEaRt", &[0, 8, 15][..]),
        ("Война, ВОЙНА", "война", &[0, 7]),
        ("ǅ ǆ Ǆ", "ǆ", &[0, 2, 4]),
        ("ẞ ß", "ß", &[0, 2]),
        ("\u{212a} K k", "K", &[0, 2, 4]),
        ("İstanbul istanbul ISTANBUL", "Istanbul", &[9, 18]),
    ] {
        assert_eq!(starts_of(text, query), starts, "{query} in {text}");
    }
}

#[test]
fn a_letter_is_found_after_another_letter_with_its_place_in_the_memo() {
    for (text, query, starts) in [
        // U+0100 and U+0500, U+0101 and U+0501.
        ("ĀԀāԁĀԀĀԀ", "āԁ", &[0, 2, 4, 6][..]),
        // U+5929 and U+0129.
        ("天ĩ天Ĩ天", "天", &[0, 2, 4]),
        ("天ĩ天Ĩ天", "ĩ", &[1, 3]),
    ] {
        assert_eq!(starts_of(text, query), starts, "{query} in {text}");
    }
}

#[test]
fn accents_and_punctuation_match_as_typed() {
    assert!(find(&["villé"], "ville").is_empty());
    assert_eq!(find(&["VILLÉ"], "villé").len(), 1);
    assert!(find(&["gave—up, gaveup"], "gave up").is_empty());
    assert_eq!(find(&["gave up"], "gave up").len(), 1);
    assert_eq!(find(&["don't"], "n't").len(), 1);
}

#[test]
fn matches_do_not_overlap() {
    assert_eq!(
        find(&["ssss"], "ss"),
        [(0, 0, "ss".to_string()), (0, 2, "ss".to_string())]
    );
    assert_eq!(find(&["sssss"], "ss").len(), 2);
    assert_eq!(find(&["abababa"], "aba").len(), 2);
}

#[test]
fn the_final_sigma_matches_the_other_sigmas() {
    assert_eq!(find(&["ΛΌΓΟΣ"], "λόγος").len(), 1);
    assert_eq!(find(&["λόγος"], "ΛΌΓΟΣ").len(), 1);
    assert_eq!(find(&["λόγος"], "λόγοσ").len(), 1);
    assert_eq!(find(&["λόγοσ"], "λόγος").len(), 1);
    assert_eq!(find(&["ΣΟΦΙΑ"], "ςοφια").len(), 1);
}

#[test]
fn a_match_does_not_cross_a_chapter() {
    assert!(find(&["the end", " of it"], "end of").is_empty());
}

#[test]
fn an_empty_query_finds_nothing() {
    assert!(find(&["some text"], "").is_empty());
    assert!(find(&["some text"], "xyzzy").is_empty());
}

#[test]
fn the_fold_keeps_the_number_of_characters() {
    assert_eq!(fold('\u{130}'), '\u{130}');
    assert_eq!(fold('Σ'), 'σ');
    assert_eq!(fold('A'), 'a');
    assert_eq!(fold('é'), 'é');
    assert_eq!(find(&["\u{130}stanbul"], "\u{130}st").len(), 1);
}

#[test]
fn snippet_cuts_at_spaces() {
    let text = chars("one two three four five six seven eight nine");
    let m = 14..18;
    let s = snippet(&text, m.start, m.end, 8);
    assert_eq!(s.text, "four");
    assert_eq!(s.before, "…three ");
    assert_eq!(s.after, " five…");
    let text = chars("aaa bbb ccc ddd");
    for context in [8, 9] {
        let s = snippet(&text, 12, 15, context);
        assert_eq!(s.before, "…bbb ccc ", "a context of {context} characters");
        assert_eq!((s.text.as_str(), s.after.as_str()), ("ddd", ""));
    }
}

#[test]
fn a_snippet_of_a_text_without_word_spaces_keeps_its_length() {
    let text = chars(&format!("{} 本対象本 {}", "前".repeat(60), "後".repeat(60)));
    let s = snippet(&text, 62, 64, 40);
    assert_eq!(s.text, "対象");
    assert_eq!(s.before, format!("…{} 本", "前".repeat(38)));
    assert_eq!(s.after, format!("本 {}…", "後".repeat(38)));
}

#[test]
fn snippet_at_the_chapter_ends_has_no_ellipsis() {
    let text = chars("alpha  beta\n gamma");
    let s = snippet(&text, 7, 11, 40);
    assert_eq!(s.before, "alpha ");
    assert_eq!(s.text, "beta");
    assert_eq!(s.after, " gamma");
}

#[test]
fn a_letter_with_its_mark_apart_is_the_composed_letter() {
    let apart = "Un cafe\u{301} noir";
    for query in ["café", "CAFÉ", "cafe\u{301}"] {
        assert_eq!(
            find(&[apart], query),
            [(0, 3, "cafe\u{301}".to_string())],
            "{query}"
        );
        assert_eq!(
            find(&["Un café noir"], query),
            [(0, 3, "café".to_string())],
            "{query}"
        );
    }
    assert_eq!(
        find(&[apart], "é noir"),
        [(0, 6, "e\u{301} noir".to_string())]
    );
    assert_eq!(find(&[apart], "noir"), [(0, 9, "noir".to_string())]);
    assert_eq!(
        find(&["e\u{301}e\u{301}e\u{301}"], "é")
            .iter()
            .map(|m| m.1)
            .collect::<Vec<_>>(),
        [0, 2, 4]
    );
    assert_eq!(find(&["한국"], "한").len(), 1);
    assert_eq!(
        find(&["\u{1112}\u{1161}\u{11ab}\u{1100}\u{116e}\u{11a8}"], "국"),
        [(0, 3, "\u{1100}\u{116e}\u{11a8}".to_string())]
    );
}

#[test]
fn a_letter_does_not_match_without_its_mark() {
    assert!(find(&["Un cafe\u{301} noir"], "cafe").is_empty());
    assert!(find(&["Un cafe\u{301} noir"], "e").is_empty());
    assert!(find(&["Un cafe\u{301} noir"], "\u{301} noir").is_empty());
    assert!(find(&["за\u{301}мок"], "за").is_empty());
    assert_eq!(find(&["за\u{301}мок"], "за\u{301}").len(), 1);
}

#[test]
fn marks_in_another_order_are_the_same_letter() {
    let text = "a e\u{302}\u{323} b";
    for query in ["ệ", "e\u{323}\u{302}", "e\u{302}\u{323}"] {
        assert_eq!(
            find(&[text], query),
            [(0, 2, "e\u{302}\u{323}".to_string())],
            "{query}"
        );
    }
}

#[test]
fn a_vowel_sign_of_two_parts_is_the_whole_sign() {
    assert_eq!(
        find(&["க\u{bc6}\u{bbe}டி"], "க\u{bca}டி"),
        [(0, 0, "க\u{bc6}\u{bbe}டி".to_string())]
    );
    assert_eq!(find(&["க\u{bc6}\u{bbe}டி"], "க").len(), 1);
}
