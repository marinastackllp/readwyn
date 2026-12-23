use super::*;

fn chapter(paragraphs: &[&str]) -> ChapterText {
    let body: String = paragraphs.iter().map(|p| format!("<p>{p}</p>")).collect();
    ChapterText::parse(&format!("<html><body>{body}</body></html>"))
}

const FIRST: [&str; 3] = [
    "The old woman waited by the door while the boy slept.",
    "I must not fear. Fear is the mind-killer. Fear is the little-death.",
    "He said the words again, and the pain faded at last.",
];

fn anchored(text: &ChapterText, quote: &str) -> AnnotationAnchor {
    let start = text.text().find(quote).unwrap();
    let start = text.text()[..start].chars().count();
    make_anchor(
        "OEBPS/ch1.xhtml",
        text,
        start..start + quote.chars().count(),
        "aaaa",
    )
}

#[test]
fn an_anchor_records_the_rules_the_hash_and_the_text_around() {
    let text = chapter(&FIRST);
    let anchor = anchored(&text, "Fear is the mind-killer.");
    assert_eq!(anchor.rules, CANONICAL_RULES);
    assert_eq!(anchor.book_hash, "aaaa");
    assert_eq!(anchor.before, "the boy slept. I must not fear. ");
    assert_eq!(anchor.after, " Fear is the little-death. He sa");
    let start = anchored(&text, "The old woman");
    assert_eq!(start.before, "");
}

#[test]
fn the_same_book_uses_the_stored_offsets() {
    let text = chapter(&FIRST);
    let quote = "Fear is the mind-killer.";
    let anchor = anchored(&text, quote);
    let placed = place(&text, "aaaa", &anchor, quote);
    assert_eq!(
        placed,
        Placement::Stored(anchor.start as usize..anchor.end as usize)
    );
}

#[test]
fn an_anchor_made_in_another_file_of_the_group_uses_the_stored_offsets() {
    let text = chapter(&FIRST);
    let quote = "Fear is the mind-killer.";
    let anchor = anchored(&text, quote);
    let stored = anchor.start as usize..anchor.end as usize;
    assert_eq!(
        place_in_group(&text, &["cccc", "aaaa"], &anchor, quote),
        Placement::Stored(stored.clone())
    );
    assert_eq!(
        place_in_group(&text, &["cccc"], &anchor, quote),
        Placement::Found(stored)
    );
}

#[test]
fn another_edition_uses_the_only_match() {
    let quote = "Fear is the mind-killer.";
    let anchor = anchored(&chapter(&FIRST), quote);
    let mut second = vec!["A new foreword by the editor, added in this edition."];
    second.extend(FIRST);
    let text = chapter(&second);
    let placed = place(&text, "bbbb", &anchor, quote);
    let start = text.text().find(quote).unwrap();
    assert_eq!(placed, Placement::Found(start..start + quote.len()));
    assert_ne!(start, anchor.start as usize);
    let first = chapter(&FIRST);
    let mut other = anchor.clone();
    other.rules = CANONICAL_RULES + 1;
    assert_eq!(
        place(&first, "aaaa", &other, quote),
        Placement::Found(anchor.start as usize..anchor.end as usize)
    );
}

#[test]
fn another_edition_with_several_matches_uses_the_closest() {
    let litany = "I must not fear. Fear is the mind-killer.";
    let repeated = [litany, litany, litany, litany];
    let quote = "Fear is the mind-killer.";
    let first = chapter(&repeated);
    let third = first.text().match_indices(quote).nth(2).unwrap().0;
    let anchor = make_anchor("ch.xhtml", &first, third..third + quote.len(), "aaaa");
    let mut moved = vec!["Note."];
    moved.extend(repeated);
    let text = chapter(&moved);
    let starts: Vec<usize> = text.text().match_indices(quote).map(|(i, _)| i).collect();
    assert_eq!(starts.len(), 4);
    let placed = place(&text, "bbbb", &anchor, quote);
    assert_eq!(placed, Placement::Found(starts[2]..starts[2] + quote.len()));
}

#[test]
fn occurrences_finds_every_match_also_where_matches_overlap() {
    let chars = |s: &str| s.chars().collect::<Vec<char>>();
    let windows = |h: &[char], n: &[char]| -> Vec<usize> {
        if n.is_empty() || n.len() > h.len() {
            return Vec::new();
        }
        h.windows(n.len())
            .enumerate()
            .filter(|(_, w)| *w == n)
            .map(|(i, _)| i)
            .collect()
    };
    let cases = [
        ("aaaa", "aa"),
        ("abababa", "aba"),
        ("abcabcabd", "abcabd"),
        ("aabaabaaab", "aabaaab"),
        ("xyz", "xyzz"),
        ("abc", ""),
        ("ábcábá", "áb"),
        ("the cat and the hat", "the"),
    ];
    for (haystack, needle) in cases {
        let (h, n) = (chars(haystack), chars(needle));
        assert_eq!(
            occurrences(&h, &n),
            windows(&h, &n),
            "{needle:?} in {haystack:?}"
        );
    }
    assert_eq!(occurrences(&chars("aaaa"), &chars("aa")), vec![0, 1, 2]);
    assert_eq!(
        occurrences(&chars("aabaabaaab"), &chars("aabaaab")),
        vec![3]
    );
}

#[test]
fn without_a_match_the_highlight_is_unplaced() {
    let quote = "Fear is the mind-killer.";
    let anchor = anchored(&chapter(&FIRST), quote);
    let mut changed = FIRST;
    changed[1] = "I shall not fear. Fear kills the mind. Fear is the little-death.";
    let placed = place(&chapter(&changed), "bbbb", &anchor, quote);
    assert_eq!(placed, Placement::Unplaced);
    assert_eq!(placed.range(), None);
}

#[test]
fn a_text_without_the_soft_hyphens_of_the_book_places_in_each_edition() {
    let soft = "Fear is the mind-kil\u{ad}ler, \u{200b} they\u{2060} said.";
    let text = "Fear is the mind-killer, they said.";
    let (one, two) = (["A won\u{ad}der.", soft], ["A won\u{ad}der.", text]);
    let (one, two) = (chapter(&one), chapter(&two));
    let anchor = anchored(&one, soft);
    let stored = anchor.start as usize..anchor.end as usize;
    let same = place(&one, &anchor.book_hash, &anchor, text);
    assert_eq!(same, Placement::Stored(stored.clone()));
    assert_eq!(place(&one, "bbbb", &anchor, text), Placement::Found(stored));
    let without = place(&two, "bbbb", &anchor, text).range().unwrap();
    assert_eq!(two.slice(without), text);
    assert_eq!(place(&one, "bbbb", &anchor, "Fear."), Placement::Unplaced);
}

#[test]
fn an_unseen_character_and_a_space_at_the_edge_of_a_text_are_not_in_its_place() {
    for (paragraph, text) in [
        ("One \u{200b} word", "\u{200b} word"),
        ("One \u{200b} word next.", "\u{200b} word"),
        ("One word \u{200b} next.", "word \u{200b}"),
    ] {
        let one = chapter(&[paragraph]);
        let anchor = anchored(&one, text);
        let other = chapter(&["Another start.", &paragraph.replace('\u{200b}', "")]);
        for edition in [&one, &other] {
            let placed = place(edition, "bbbb", &anchor, text).range();
            let shown = placed.map(|r| edition.slice(r)).expect(paragraph);
            assert_eq!(
                shown.replace('\u{200b}', "").trim(),
                "word",
                "{paragraph:?}"
            );
            assert!(!shown.ends_with(' '), "{paragraph:?}: {shown:?}");
        }
    }
}
