//! The line breaks of Japanese, Chinese, and Korean in the layout of the reader
//! (`docs/reading/reader.md`, "Japanese, Chinese, and Korean").

use super::tests::{FakeMeasure, paragraph};
use super::*;

fn config() -> LayoutConfig {
    // 10 px text: 5 px per character, 20 characters per line.
    LayoutConfig {
        width: 100.0,
        height: 600.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: false,
    }
}

/// The text of each line, without the spaces between its words.
fn texts(block: &TextBlock) -> Vec<String> {
    layout_block(block, 0.0, 100.0, &config(), &FakeMeasure)
        .iter()
        .map(|line| line.fragments.iter().map(|f| f.text.as_str()).collect())
        .collect()
}

#[test]
fn a_japanese_line_breaks_between_characters_where_the_next_does_not_fit() {
    // "abcdefghij" and a space take 11 characters: 9 characters of Japanese follow them
    // on the first line, not on the next line as one word.
    let text = "abcdefghij 日本語日本語日本語日本語";
    assert_eq!(
        texts(&paragraph(text, 0)),
        ["abcdefghij日本語日本語日本語", "日本語"]
    );
}

#[test]
fn an_opening_bracket_never_ends_a_line_and_a_full_stop_never_starts_one() {
    // The 20th character is "「": it goes to the next line with "本".
    let text = format!("{}「本」です。", "あ".repeat(19));
    assert_eq!(
        texts(&paragraph(&text, 0)),
        ["あ".repeat(19), "「本」です。".to_owned()]
    );
    // The 21st character is "。": "す" goes to the next line with it.
    let text = format!("{}す。", "あ".repeat(19));
    assert_eq!(
        texts(&paragraph(&text, 0)),
        ["あ".repeat(19), "す。".to_owned()]
    );
    // The prolonged sound mark stays with the kana before it.
    let text = format!("{}コーヒー", "あ".repeat(19));
    assert_eq!(
        texts(&paragraph(&text, 0)),
        ["あ".repeat(19), "コーヒー".to_owned()]
    );
}

#[test]
fn a_number_in_japanese_text_stays_whole() {
    let text = format!("{}12345冊", "あ".repeat(17));
    assert_eq!(
        texts(&paragraph(&text, 0)),
        ["あ".repeat(17), "12345冊".to_owned()]
    );
}

#[test]
fn korean_breaks_at_the_spaces_between_its_words() {
    let text = "가나다라 마바사아 자차카타 파하가나 다라마바";
    assert_eq!(
        texts(&paragraph(text, 0)),
        ["가나다라마바사아자차카타파하가나", "다라마바"]
    );
}

#[test]
fn the_characters_of_a_japanese_line_keep_their_offsets() {
    let text = format!("前書き {}「本」です。", "あ".repeat(15));
    let lines = layout_block(&paragraph(&text, 100), 0.0, 100.0, &config(), &FakeMeasure);
    let chars: Vec<char> = text.chars().collect();
    for fragment in lines.iter().flat_map(|l| &l.fragments) {
        let at = (fragment.start - 100) as usize;
        let expected: String = chars[at..at + fragment.chars() as usize].iter().collect();
        assert_eq!(fragment.text, expected);
    }
    // The next line starts with "「" at its offset.
    assert_eq!(lines[1].fragments[0].text.chars().next(), Some('「'));
    assert_eq!(lines[1].fragments[0].start, 100 + 4 + 15);
}

#[test]
fn a_justified_japanese_line_spreads_its_space_between_the_characters() {
    let text = format!("{}「本」です。", "あ".repeat(19));
    let mut block = paragraph(&text, 0);
    block.align = TextAlignment::Justify;
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    // 19 characters of 5 px in 100 px: 5 px spread over 18 gaps.
    let first = &lines[0].fragments;
    assert_eq!(first.len(), 19, "one fragment for each character");
    let last = first.last().expect("a character");
    assert!((last.x + last.width - 100.0).abs() < 0.01);
    let gap = 5.0 / 18.0;
    for pair in first.windows(2) {
        assert!((pair[1].x - pair[0].x - pair[0].width - gap).abs() < 0.01);
    }
    // The last line is not justified.
    let end = &lines[1].fragments;
    assert_eq!(end[0].x, 0.0);
    assert!(end.windows(2).all(|p| p[1].x == p[0].x + p[0].width));
}
