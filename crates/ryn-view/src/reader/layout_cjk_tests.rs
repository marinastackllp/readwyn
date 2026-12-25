use super::tests::{FakeMeasure, chapter, paragraph};
use super::*;

fn config() -> LayoutConfig {
    LayoutConfig {
        width: 100.0,
        height: 600.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: false,
        scroll: false,
    }
}

fn texts(block: &TextBlock) -> Vec<String> {
    layout_block(block, 0.0, 100.0, &config(), &FakeMeasure)
        .iter()
        .map(|line| line.fragments.iter().map(|f| f.text.as_str()).collect())
        .collect()
}

#[test]
fn a_japanese_line_breaks_between_characters_where_the_next_does_not_fit() {
    let text = "abcdefghij 日本語日本語日本語日本語";
    assert_eq!(
        texts(&paragraph(text, 0)),
        ["abcdefghij日本語日本語日本語", "日本語"]
    );
}

#[test]
fn an_opening_bracket_never_ends_a_line_and_a_full_stop_never_starts_one() {
    let text = format!("{}「本」です。", "あ".repeat(19));
    assert_eq!(
        texts(&paragraph(&text, 0)),
        ["あ".repeat(19), "「本」です。".to_owned()]
    );
    let text = format!("{}す。", "あ".repeat(19));
    assert_eq!(
        texts(&paragraph(&text, 0)),
        ["あ".repeat(19), "す。".to_owned()]
    );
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
    assert_eq!(lines[1].fragments[0].text.chars().next(), Some('「'));
    assert_eq!(lines[1].fragments[0].start, 100 + 4 + 15);
}

#[test]
fn a_justified_japanese_line_spreads_its_space_between_the_characters() {
    let text = format!("{}「本」です。", "あ".repeat(19));
    let mut block = paragraph(&text, 0);
    block.align = TextAlignment::Justify;
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let first = &lines[0].fragments;
    assert_eq!(first.len(), 19, "one fragment for each character");
    let last = first.last().expect("a character");
    assert!((last.x + last.width - 100.0).abs() < 0.01);
    let gap = 5.0 / 18.0;
    for pair in first.windows(2) {
        assert!((pair[1].x - pair[0].x - pair[0].width - gap).abs() < 0.01);
    }
    let end = &lines[1].fragments;
    assert_eq!(end[0].x, 0.0);
    assert!(end.windows(2).all(|p| p[1].x == p[0].x + p[0].width));
}

#[test]
fn a_drag_over_japanese_text_takes_its_characters_and_a_latin_word_whole() {
    let words = |text: &str, range: std::ops::Range<u32>| {
        let layout = paginate(
            &chapter(vec![RenderBlock::Text(paragraph(text, 0))]),
            &config(),
            &FakeMeasure,
        );
        word_range(&[&layout.pages[0]], range)
    };
    let text = "今日は天気がいいです。明日は雨です。";
    assert_eq!(words(text, 3..5), 3..5);
    assert_eq!(words(text, 0..11), 0..11);
    let mixed = "私はReadwynを使う";
    assert_eq!(words(mixed, 4..6), 2..9);
    assert_eq!(words(mixed, 9..10), 9..10);
}
