use super::tests::{FakeMeasure, paragraph};
use super::*;

struct CountsLetters(std::cell::Cell<usize>);

impl CountsLetters {
    fn count(&self, text: &str) {
        self.0.set(self.0.get() + text.chars().count());
    }
}

impl Measure for CountsLetters {
    fn width(&self, text: &str, font: FragmentFont, size: f32) -> f32 {
        self.count(text);
        FakeMeasure.width(text, font, size)
    }
    fn metrics(&self, font: FragmentFont, size: f32) -> (f32, f32) {
        FakeMeasure.metrics(font, size)
    }
    fn x_for_char(&self, text: &str, font: FragmentFont, size: f32, index: usize) -> f32 {
        self.count(text);
        FakeMeasure.x_for_char(text, font, size, index)
    }
    fn char_at_x(&self, text: &str, font: FragmentFont, size: f32, x: f32) -> usize {
        self.count(text);
        FakeMeasure.char_at_x(text, font, size, x)
    }
}

fn lines_and_letters(word: &str, hyphenate: bool) -> (Vec<Line>, usize) {
    let config = LayoutConfig {
        width: 95.0,
        height: 60.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate,
        scroll: false,
    };
    let measure = CountsLetters(Default::default());
    let lines = layout_block(&paragraph(word, 7), 0.0, 95.0, &config, &measure);
    (lines, measure.0.get())
}

#[test]
fn the_work_for_a_very_long_word_grows_with_its_length_only() {
    for (part, hyphenate) in [("hyphenation", true), ("01234567890", false)] {
        let (_, short) = lines_and_letters(&part.repeat(200), hyphenate);
        let (_, long) = lines_and_letters(&part.repeat(400), hyphenate);
        assert!(long <= 3 * short, "{part}: {long} letters after {short}");
    }
}

#[test]
fn a_very_long_word_fills_each_line_and_keeps_each_letter() {
    for (part, hyphenate) in [
        ("hyphenation", true),
        ("01234567890", false),
        ("e\u{301}", false),
    ] {
        let word = part.repeat(600);
        let (lines, _) = lines_and_letters(&word, hyphenate);
        let mut at = 7;
        for (index, line) in lines.iter().enumerate() {
            for f in &line.fragments {
                assert_eq!(f.start, at, "line {index}");
                at = f.end();
            }
            let last = line.hyphen.as_ref().or(line.fragments.last());
            let end = last.map_or(0.0, |f| f.x + f.width);
            assert!(end <= 95.01, "line {index} ends at {end}");
            if index + 1 < lines.len() {
                assert!(end > 70.0, "line {index} ends at {end}");
                assert_eq!(line.hyphen.is_some(), hyphenate, "line {index}");
            }
        }
        let shown: String = lines
            .iter()
            .flat_map(|l| &l.fragments)
            .map(|f| f.text.as_str())
            .collect();
        assert_eq!(shown, word);
    }
}

#[test]
fn a_note_after_a_broken_word_changes_nothing_on_the_line_of_its_first_part() {
    let config = LayoutConfig {
        width: 95.0,
        height: 60.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: true,
        scroll: false,
    };
    let first_line = |note: Option<String>| {
        let chapter = RenderChapter {
            blocks: vec![RenderBlock::Text(TextBlock {
                align: TextAlignment::Justify,
                ..paragraph("one two three hyphenation four", 0)
            })],
            highlights: vec![ryn_api::PlacedHighlight {
                id: "noted".into(),
                start: 14,
                end: 25,
                color: ryn_api::HighlightColor::Yellow,
                note,
            }],
            length: 30,
            ..RenderChapter::default()
        };
        paginate(&chapter, &config, &FakeMeasure).pages[0].lines[0].clone()
    };
    let plain = first_line(None);
    assert!(plain.hyphen.is_some(), "{plain:?}");
    assert_eq!(first_line(Some("A note.".into())), plain);
}
