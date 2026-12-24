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
}

#[test]
fn mississippi_has_no_sss() {
    assert!(find(&["Mississippi"], "sss").is_empty());
    assert_eq!(find(&["Mississippi"], "ss").len(), 2);
}

#[test]
fn case_does_not_matter() {
    assert_eq!(
        find(&["HEARTH, Heart, heart"], "hEaRt")
            .into_iter()
            .map(|m| m.2)
            .collect::<Vec<_>>(),
        ["HEART", "Heart", "heart"]
    );
}

#[test]
fn accents_spaces_and_punctuation_match_as_typed() {
    assert!(find(&["villé"], "ville").is_empty());
    assert_eq!(find(&["VILLÉ"], "villé").len(), 1);
    assert!(find(&["gave—up, gave  up"], "gave up").is_empty());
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

fn reference_find(chapters: &[&[char]], query: &[char]) -> Vec<Match> {
    let mut matches = Vec::new();
    let Some((&first, rest)) = query.split_first() else {
        return matches;
    };
    let len = query.len();
    for (chapter, text) in chapters.iter().enumerate() {
        let mut i = 0;
        while i + len <= text.len() {
            if fold(text[i]) == first
                && text[i + 1..i + len]
                    .iter()
                    .zip(rest)
                    .all(|(&c, &q)| fold(c) == q)
            {
                matches.push(Match {
                    chapter: chapter as u32,
                    start: i as u32,
                    end: (i + len) as u32,
                });
                i += len;
            } else {
                i += 1;
            }
        }
    }
    matches
}

#[test]
fn the_memo_gives_the_fold_of_every_character() {
    let mut memo = FoldMemo::new();
    for slot in 0..1024u32 {
        let mut first = None;
        let mut previous: Option<char> = None;
        for code in (slot..=char::MAX as u32).step_by(1024) {
            let Some(c) = char::from_u32(code) else {
                continue;
            };
            assert_eq!(memo.fold(c), fold(c), "U+{code:04X}, first");
            assert_eq!(memo.fold(c), fold(c), "U+{code:04X}, again");
            if let Some(p) = previous {
                assert_eq!(
                    memo.fold(p),
                    fold(p),
                    "U+{:04X} after U+{code:04X}",
                    p as u32
                );
                assert_eq!(
                    memo.fold(c),
                    fold(c),
                    "U+{code:04X} after U+{:04X}",
                    p as u32
                );
            }
            first.get_or_insert(c);
            previous = Some(c);
        }
        if let Some(f) = first {
            assert_eq!(memo.fold(f), fold(f), "U+{:04X} at the end", f as u32);
        }
    }
}

#[test]
fn the_memoized_scan_finds_what_the_plain_scan_finds() {
    let chapters = [
        "பொன்னியின் செல்வன் ஒரு நாள் ஆடித் திங்கள் பதினெட்டாம் நாள் ஒரு",
        "天地玄黄，宇宙洪荒。日月盈昃，辰宿列张。天地天地",
        "ΛΌΓΟΣ λόγος λόγοσ ΣΟΦΙΑ ςοφια σοφία Σσς ςςς",
        "İstanbul istanbul ISTANBUL ıi Iı K k K 273K ǅ ǆ Ǆ ẞ ß ŉ ΐ",
        // Characters of one slot of the memo: U+0100 and U+0500, U+012A and U+212A.
        "ĀԀāԁĀԀĀԀ ĪKīKĪK ĀĀԀԀāā",
        "VILLÉ villé ville ssss sssss abababa ÉÉÉÉ éééé",
        "",
    ];
    let texts: Vec<Vec<char>> = chapters.iter().map(|c| chars(c)).collect();
    let refs: Vec<&[char]> = texts.iter().map(Vec::as_slice).collect();
    let mut queries: Vec<String> = [
        "ஒரு",
        "நாள்",
        "天地",
        "λόγος",
        "ΛΌΓΟΣ",
        "σ",
        "ς",
        "Σσ",
        "ςς",
        "İ",
        "i̇",
        "istanbul",
        "ı",
        "I",
        "K",
        "k",
        "\u{212A}",
        "ǅ",
        "ß",
        "ẞ",
        "ŉ",
        "ΐ",
        "āԁ",
        "ĀԀĀ",
        "īk",
        "ĪK",
        "ss",
        "sss",
        "aba",
        "éé",
        "ÉÉÉ",
        "villé",
        "xyzzy",
    ]
    .iter()
    .map(|q| q.to_string())
    .collect();
    for text in &texts {
        for start in 0..text.len() {
            for len in 1..=3 {
                if start + len <= text.len() {
                    let piece: String = text[start..start + len].iter().collect();
                    queries.push(piece.to_uppercase());
                    queries.push(piece);
                }
            }
        }
    }
    for query in &queries {
        let folded = query_chars(query);
        assert_eq!(
            super::find(&refs, &folded),
            reference_find(&refs, &folded),
            "{query:?}"
        );
    }
}

#[test]
fn snippet_cuts_at_spaces() {
    let text = chars("one two three four five six seven eight nine");
    let m = 14..18;
    let s = snippet(&text, m.start, m.end, 8);
    assert_eq!(s.text, "four");
    assert_eq!(s.before, "…three ");
    assert_eq!(s.after, " five…");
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
