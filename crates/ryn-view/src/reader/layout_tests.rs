use super::*;
use ryn_api::{BlockRole, ImageBlock, RunStyle, StyledRun};

pub struct FakeMeasure;

impl Measure for FakeMeasure {
    fn width(&self, text: &str, _: FragmentFont, size: f32) -> f32 {
        text.chars().count() as f32 * size * 0.5
    }
    fn metrics(&self, _: FragmentFont, size: f32) -> (f32, f32) {
        (size * 0.8, size * 0.2)
    }
    fn x_for_char(&self, _: &str, _: FragmentFont, size: f32, index: usize) -> f32 {
        index as f32 * size * 0.5
    }
    fn char_at_x(&self, text: &str, _: FragmentFont, size: f32, x: f32) -> usize {
        ((x / (size * 0.5)).round().max(0.0) as usize).min(text.chars().count())
    }
}

pub fn run(text: &str, start: u32) -> Inline {
    Inline::Text(StyledRun {
        text: text.into(),
        start,
        style: RunStyle {
            scale: 1.0,
            ..RunStyle::default()
        },
        link: None,
        ..Default::default()
    })
}

pub fn paragraph(text: &str, start: u32) -> TextBlock {
    TextBlock {
        scale: 1.0,
        inlines: vec![run(text, start)],
        ..TextBlock::default()
    }
}

fn config() -> LayoutConfig {
    LayoutConfig {
        width: 100.0,
        height: 60.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: false,
        scroll: false,
    }
}

fn line_texts(line: &Line) -> String {
    line.fragments
        .iter()
        .map(|f| f.text.as_str())
        .collect::<Vec<_>>()
        .join("|")
}

const WIDE: Spacing = Spacing {
    letter: 0.1,
    word: 0.5,
};

#[test]
fn letter_space_is_in_the_width_of_a_piece_of_text() {
    let spaced = Spaced::new(FakeMeasure, WIDE);
    let font = FragmentFont::default();
    assert_eq!(spaced.width("abcd", font, 10.0), 24.0);
    assert_eq!(spaced.width(" ", font, 10.0), 5.0 + 1.0 + 5.0);
    assert_eq!(spaced.width("a\u{a0}b", font, 10.0), 15.0 + 3.0 + 5.0);
    assert_eq!(spaced.width("ab", font, 20.0), 24.0);
    assert_eq!(
        Spaced::new(FakeMeasure, Spacing::NONE).width("ab", font, 10.0),
        10.0
    );
}

#[test]
fn a_position_and_a_hit_test_agree_at_every_boundary_of_spaced_text() {
    let spaced = Spaced::new(FakeMeasure, WIDE);
    let font = FragmentFont::default();
    let text = "wörd\u{a0}e\u{301}x";
    let chars = text.chars().count();
    let mut last = -1.0;
    for index in 0..=chars {
        let x = spaced.x_for_char(text, font, 10.0, index);
        assert!(x >= last, "the positions do not go back: {x} after {last}");
        last = x;
        let found = spaced.char_at_x(text, font, 10.0, x);
        assert_eq!(
            spaced.x_for_char(text, font, 10.0, found),
            x,
            "the hit test of boundary {index} gave {found}"
        );
    }
    assert_eq!(
        spaced.x_for_char(text, font, 10.0, chars),
        spaced.width(text, font, 10.0)
    );
}

struct CountsPlaces(std::cell::Cell<usize>);

impl Measure for CountsPlaces {
    fn width(&self, text: &str, font: FragmentFont, size: f32) -> f32 {
        FakeMeasure.width(text, font, size)
    }
    fn metrics(&self, font: FragmentFont, size: f32) -> (f32, f32) {
        FakeMeasure.metrics(font, size)
    }
    fn x_for_char(&self, text: &str, font: FragmentFont, size: f32, index: usize) -> f32 {
        self.0.set(self.0.get() + 1);
        FakeMeasure.x_for_char(text, font, size, index)
    }
    fn char_at_x(&self, text: &str, font: FragmentFont, size: f32, x: f32) -> usize {
        FakeMeasure.char_at_x(text, font, size, x)
    }
}

#[test]
fn a_hit_test_of_a_very_long_spaced_word_measures_few_places() {
    let spaced = Spaced::new(CountsPlaces(Default::default()), WIDE);
    let digits = "0123456789".repeat(1_000);
    let font = FragmentFont::default();
    for (x, index) in [
        (-5.0, 0),
        (300.0, 50),
        (59_998.0, 10_000),
        (70_000.0, 10_000),
    ] {
        spaced.natural.0.set(0);
        assert_eq!(spaced.char_at_x(&digits, font, 10.0, x), index);
        let places = spaced.natural.0.get();
        assert!(places <= 100, "{places} places for {x}");
    }
}

struct MarksWithoutWidth;

impl Measure for MarksWithoutWidth {
    fn width(&self, text: &str, font: FragmentFont, size: f32) -> f32 {
        self.x_for_char(text, font, size, text.chars().count())
    }
    fn metrics(&self, font: FragmentFont, size: f32) -> (f32, f32) {
        FakeMeasure.metrics(font, size)
    }
    fn x_for_char(&self, text: &str, _: FragmentFont, size: f32, index: usize) -> f32 {
        let letters = text.chars().take(index).filter(|c| *c != '\u{301}');
        letters.count() as f32 * size * 0.5
    }
    fn char_at_x(&self, _: &str, _: FragmentFont, _: f32, _: f32) -> usize {
        unreachable!("the space decides the place")
    }
}

#[test]
fn a_hit_test_of_spaced_text_gives_the_first_of_the_nearest_places() {
    let spaced = Spaced::new(MarksWithoutWidth, WIDE);
    let font = FragmentFont::default();
    for text in [
        "",
        "a",
        "one\u{a0}two",
        "e\u{301}\u{301}ab\u{301}c",
        "שלום\u{a0}עולם\u{301}",
    ] {
        let places: Vec<f32> = (0..=text.chars().count())
            .map(|index| spaced.x_for_char(text, font, 10.0, index))
            .collect();
        for x in (-10..=200).map(|x| x as f32 * 0.5) {
            let nearest = places
                .iter()
                .map(|place| (place - x).abs())
                .fold(f32::INFINITY, f32::min);
            let first = places.iter().position(|place| (place - x).abs() == nearest);
            assert_eq!(
                Some(spaced.char_at_x(text, font, 10.0, x)),
                first,
                "{text:?} at {x}"
            );
        }
    }
}

#[test]
fn a_mark_gets_no_letter_space_of_its_own_and_a_cursive_script_gets_none() {
    let spacing = Spacing {
        letter: 1.0,
        word: 0.0,
    };
    let gaps = spacing.gaps("e\u{301}a", 10.0);
    assert_eq!(gaps, [(3, 10.0), (4, 10.0)]);
    assert_eq!(Spacing::before(&gaps, 1), 0.0, "inside the letter");
    assert_eq!(Spacing::before(&gaps, 3), 10.0);
    assert!(spacing.gaps("كتاب", 10.0).is_empty());
    assert!(spacing.gaps("שלום", 10.0).is_empty());
    assert_eq!(spacing.gaps("கல்", 10.0).len(), 2, "two clusters of Tamil");
}

#[test]
fn spacing_changes_the_line_breaks_and_keeps_the_canonical_offsets() {
    let text = "one two three four five six seven eight nine ten eleven twelve";
    let block = paragraph(text, 100);
    let plain = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let spaced = Spaced::new(FakeMeasure, WIDE);
    let wide = layout_block(&block, 0.0, 100.0, &config(), &spaced);
    assert!(wide.len() > plain.len(), "wide text takes more lines");
    for lines in [&plain, &wide] {
        for fragment in lines.iter().flat_map(|l| &l.fragments) {
            let at = (fragment.start - 100) as usize;
            assert_eq!(&text[at..at + fragment.text.len()], fragment.text);
        }
    }
    for line in &wide {
        let last = line.fragments.last().unwrap();
        assert!(
            last.x + last.width <= 100.0,
            "the line is {}",
            last.x + last.width
        );
        for pair in line.fragments.windows(2) {
            let gap = pair[1].x - (pair[0].x + pair[0].width);
            assert_eq!(gap, 11.0, "a space: 5 px, a letter space, and a word space");
        }
    }
    let chapter = chapter(vec![RenderBlock::Text(block)]);
    let pages = |measure: &dyn Measure| paginate(&chapter, &config(), measure).pages;
    let (plain, wide) = (pages(&FakeMeasure), pages(&spaced));
    assert!(wide.len() > plain.len(), "wide text takes more pages");
    for pages in [plain, wide] {
        assert_eq!(pages.last().unwrap().end, 100 + text.len() as u32);
    }
}

#[test]
fn hit_tests_and_ranges_are_exact_on_a_spaced_page() {
    let block = paragraph("alpha beta gamma", 40);
    let spaced = Spaced::new(FakeMeasure, WIDE);
    let lines = layout_block(&block, 0.0, 300.0, &config(), &spaced);
    let page = Page {
        lines,
        start: 40,
        end: 56,
        ..Page::default()
    };
    let line = &page.lines[0];
    let y = line.top + 1.0;
    let beta = &line.fragments[1];
    assert_eq!(beta.text, "beta");
    assert_eq!(beta.x, 41.0, "\"alpha\" and a space");
    for (index, offset) in (46..50).enumerate() {
        let x = beta.x + 6.0 * index as f32 + 2.5;
        assert_eq!(char_at(&page, x, y, &spaced), Some(offset));
        let x = beta.x + 6.0 * index as f32;
        assert_eq!(offset_at(&page, x, y, &spaced), Some(offset));
    }
    let rects = range_rects(&page, 47..49, &spaced);
    assert_eq!(rects.len(), 1);
    assert_eq!(rects[0].x, beta.x + 6.0);
    assert_eq!(rects[0].width, 12.0);
    assert_eq!(char_at(&page, beta.x - 1.0, y, &spaced), None);
}

#[test]
fn lines_break_between_words_and_keep_offsets() {
    let block = paragraph("one two three four five six seven", 100);
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let texts: Vec<String> = lines.iter().map(line_texts).collect();
    assert_eq!(texts, ["one|two|three|four", "five|six|seven"]);
    assert_eq!(lines[1].fragments[0].start, 119);
    assert_eq!(lines[1].fragments[0].x, 0.0);
    assert_eq!(lines[0].fragments[1].x, 20.0, "one, then a space");
    assert_eq!(lines[1].top, 15.0);
}

#[test]
fn a_point_beside_the_lines_finds_the_nearest_line() {
    let measure = FakeMeasure;
    let line = |top: f32, start: u32| Line {
        top,
        height: 30.0,
        baseline: 24.0,
        fragments: vec![Fragment {
            text: "word".into(),
            start,
            x: 0.0,
            width: 40.0,
            size: 19.0,
            font: FragmentFont::default(),
            shift: 0.0,
            underline: false,
            strikethrough: false,
            overline: false,
            link: None,
            math: None,
            generated: false,
            ruby: None,
            picture: None,
        }],
        marker: None,
        hyphen: None,
        goes_on: false,
        generated: Vec::new(),
    };
    let page = Page {
        lines: vec![line(0.0, 0), line(60.0, 10)],
        ..Page::default()
    };
    assert_eq!(offset_near(&page, 0.0, -20.0, &measure), Some(0));
    assert_eq!(offset_near(&page, 0.0, 40.0, &measure), Some(0));
    assert_eq!(offset_near(&page, 0.0, 50.0, &measure), Some(10));
    assert_eq!(offset_near(&page, 0.0, 500.0, &measure), Some(10));
    assert_eq!(offset_near(&Page::default(), 0.0, 0.0, &measure), None);
}

#[test]
fn a_long_english_word_is_hyphenated_at_the_end_of_a_line() {
    let mut block = paragraph("aaaa bbbb incongruities ccc", 50);
    block.align = TextAlignment::Justify;
    let hyphenated = LayoutConfig {
        hyphenate: true,
        ..config()
    };
    let lines = layout_block(&block, 0.0, 100.0, &hyphenated, &FakeMeasure);
    let first = &lines[0];
    let head = first.fragments.last().unwrap();
    let hyphen = first.hyphen.as_ref().expect("the line ends with a hyphen");
    assert_eq!(hyphen.text, "-");
    assert!(head.text.len() >= 2 && "incongruities".starts_with(&head.text));
    assert_eq!(hyphen.x, head.x + head.width);
    assert_eq!(hyphen.x + hyphen.width, 100.0);
    let tail = &lines[1].fragments[0];
    assert_eq!(format!("{}{}", head.text, tail.text), "incongruities");
    assert_eq!(tail.start, head.start + head.chars());
    assert_eq!(tail.x, 0.0);
    assert!(lines[1].hyphen.is_none());
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    assert_eq!(line_texts(&lines[0]), "aaaa|bbbb");
    assert!(lines[0].hyphen.is_none());
}

#[test]
fn a_word_with_a_hyphen_breaks_after_it_in_every_book() {
    let lines = |text: &str, align: TextAlignment, hyphenate: bool| {
        let block = TextBlock {
            align,
            ..paragraph(text, 0)
        };
        let config = LayoutConfig {
            hyphenate,
            ..config()
        };
        layout_block(&block, 0.0, 100.0, &config, &FakeMeasure)
    };
    for (text, hyphenate, expected) in [
        (
            "aaaa bbbb heart-beats",
            false,
            ["aaaa|bbbb|heart-", "beats"],
        ),
        (
            "aaaa bbbb magic-lantern",
            true,
            ["aaaa|bbbb|magic-", "lantern"],
        ),
        (
            "aaaa bbbb cc 1990-1995",
            false,
            ["aaaa|bbbb|cc", "1990-1995"],
        ),
    ] {
        let lines = lines(text, TextAlignment::Start, hyphenate);
        let texts: Vec<String> = lines.iter().map(line_texts).collect();
        assert_eq!(texts, expected);
        assert!(lines[0].hyphen.is_none(), "{text}: no second hyphen");
    }
    let lines = lines("aa heart-beats bb cccccccc", TextAlignment::Justify, false);
    assert_eq!(line_texts(&lines[0]), "aa|heart-beats|bb");
    let last = lines[0].fragments.last().unwrap();
    assert!((last.x + last.width - 100.0).abs() < 0.01);
}

#[test]
fn only_english_books_are_hyphenated() {
    for language in ["eng", "en", "en-GB", "EN-us"] {
        assert!(hyphenates(Some(language)), "{language}");
    }
    for language in [None, Some("tam"), Some("fra"), Some("enm")] {
        assert!(!hyphenates(language), "{language:?}");
    }
}

#[test]
fn a_line_stands_at_the_side_of_its_alignment() {
    for (align, x) in [
        (TextAlignment::Start, 0.0),
        (TextAlignment::Center, 37.5),
        (TextAlignment::End, 75.0),
    ] {
        let block = TextBlock {
            align,
            ..paragraph("ab cd", 0)
        };
        let line = &layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure)[0];
        assert_eq!(line.fragments[0].x, x, "{align:?}: 25 px of text in 100 px");
        assert_eq!(line.fragments[1].x, x + 15.0, "{align:?}");
    }
}

#[test]
fn a_justified_line_fills_its_width_and_the_last_line_does_not() {
    let block = TextBlock {
        align: TextAlignment::Justify,
        ..paragraph("one two three four five six seven", 0)
    };
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let last = lines[0].fragments.last().unwrap();
    assert!((last.x + last.width - 100.0).abs() < 0.01);
    assert_eq!(lines[1].fragments[1].x, 25.0, "one space after `five`");
}

#[test]
fn the_first_line_starts_after_the_margin_and_the_indent_and_the_next_after_the_margin() {
    let block = TextBlock {
        text_indent: 2.0,
        margin_left: 1.0,
        ..paragraph("one two three four five six seven", 0)
    };
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let starts: Vec<f32> = lines.iter().map(|line| line.fragments[0].x).collect();
    assert_eq!(starts[..2], [30.0, 10.0]);
}

#[test]
fn a_marker_stands_before_the_first_line_of_its_item() {
    let mut block = paragraph("one", 0);
    block.inlines.push(Inline::LineBreak);
    block.inlines.push(run("two", 4));
    block.marker = Some("•".into());
    block.margin_left = 2.0;
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    assert_eq!(lines.len(), 2);
    let marker = lines[0].marker.as_ref().unwrap();
    assert_eq!(marker.x, 10.0, "5 px of marker and a space before the text");
    assert!(lines[1].marker.is_none());
}

fn styled_run(text: &str, start: u32, style: RunStyle) -> Inline {
    Inline::Text(StyledRun {
        text: text.into(),
        start,
        style,
        ..StyledRun::default()
    })
}

#[test]
fn small_capitals_are_smaller_capital_letters_at_the_offsets_of_the_text() {
    let mut block = paragraph("", 0);
    let style = RunStyle {
        small_caps: true,
        scale: 1.0,
        ..RunStyle::default()
    };
    block.inlines = vec![styled_run("Other", 0, style)];
    let line = &layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure)[0];
    assert_eq!(line_texts(line), "O|THER");
    assert_eq!(line.fragments[1].start, 1);
    assert!(line.fragments[1].size < line.fragments[0].size);
}

#[test]
fn a_raised_and_a_lowered_run_leave_the_line_and_keep_its_height() {
    let shift = |superscript: bool| {
        let style = RunStyle {
            superscript,
            subscript: !superscript,
            scale: 0.7,
            ..RunStyle::default()
        };
        let mut block = paragraph("Vale", 0);
        block.inlines.push(styled_run("47", 4, style));
        let line = &layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure)[0];
        assert_eq!(line_texts(line), "Vale|47");
        assert_eq!(line.height, 15.0);
        assert_eq!(line.fragments[0].shift, 0.0);
        line.fragments[1].shift
    };
    let (up, down) = (shift(true), shift(false));
    assert!((-5.0..=-3.0).contains(&up), "{up} of 10 px");
    assert!((1.0..=3.0).contains(&down), "{down} of 10 px");
}

#[test]
fn a_medium_run_has_the_medium_font_and_bold_wins() {
    let font = |bold: bool, medium: bool| {
        let mut block = paragraph("Chapter", 0);
        if let Inline::Text(run) = &mut block.inlines[0] {
            run.style.bold = bold;
            run.style.medium = medium;
        }
        layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure)[0].fragments[0].font
    };
    assert_eq!(
        font(false, true),
        FragmentFont {
            medium: true,
            ..FragmentFont::default()
        }
    );
    assert_eq!(
        font(true, true),
        FragmentFont {
            bold: true,
            ..FragmentFont::default()
        }
    );
    assert_eq!(font(false, false), FragmentFont::default());
}

#[test]
fn a_word_wider_than_the_line_is_split() {
    let block = paragraph(&"x".repeat(50), 0);
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let counts: Vec<u32> = lines.iter().map(|l| l.fragments[0].chars()).collect();
    assert_eq!(counts, [20, 20, 10]);
    assert_eq!(lines[1].fragments[0].start, 20);
}

#[test]
fn a_word_wider_than_the_line_breaks_with_hyphens_in_an_english_book() {
    let block = paragraph("unaccountableness", 0);
    let hyphenated = LayoutConfig {
        hyphenate: true,
        ..config()
    };
    let lines = layout_block(&block, 0.0, 30.0, &hyphenated, &FakeMeasure);
    assert!(lines.len() >= 3, "{lines:?}");
    let mut word = String::new();
    for (index, line) in lines.iter().enumerate() {
        let text: String = line.fragments.iter().map(|f| f.text.as_str()).collect();
        word.push_str(&text);
        let end = line.hyphen.as_ref().map_or_else(
            || line.fragments.last().map_or(0.0, |f| f.x + f.width),
            |h| h.x + h.width,
        );
        assert!(end <= 30.0, "line {index} runs past the column: {line:?}");
        if index + 1 < lines.len() {
            assert!(line.hyphen.is_some(), "line {index} has no hyphen: {text}");
        } else {
            assert!(line.hyphen.is_none());
        }
    }
    assert_eq!(word, "unaccountableness");
    assert_ne!(line_texts(&lines[0]), "unacco");
    let block = paragraph(&"x".repeat(12), 0);
    let lines = layout_block(&block, 0.0, 30.0, &hyphenated, &FakeMeasure);
    let texts: Vec<String> = lines.iter().map(line_texts).collect();
    assert_eq!(texts, ["xxxxx", "xxxxx", "xx"]);
    assert!(lines[0].hyphen.is_some() && lines[1].hyphen.is_some());
    let lines = layout_block(&block, 0.0, 30.0, &config(), &FakeMeasure);
    assert!(lines.iter().all(|l| l.hyphen.is_none()));
}

#[test]
fn a_url_or_a_number_wider_than_the_line_breaks_without_a_hyphen() {
    let hyphenated = LayoutConfig {
        hyphenate: true,
        ..config()
    };
    let block = paragraph("1234567890123", 0);
    let lines = layout_block(&block, 0.0, 30.0, &hyphenated, &FakeMeasure);
    let texts: Vec<String> = lines.iter().map(line_texts).collect();
    assert_eq!(texts, ["123456", "789012", "3"]);
    assert!(lines.iter().all(|l| l.hyphen.is_none()));
    let url = "example.com/library/books";
    let block = paragraph(url, 0);
    let lines = layout_block(&block, 0.0, 60.0, &hyphenated, &FakeMeasure);
    let texts: Vec<String> = lines.iter().map(line_texts).collect();
    assert!(lines.iter().all(|l| l.hyphen.is_none()), "{texts:?}");
    assert_eq!(texts.concat(), url);
    assert_eq!(texts, ["example.com/", "library/", "books"]);
}

#[test]
fn consecutive_line_breaks_keep_the_blank_line_between_them() {
    let mut block = paragraph("a", 0);
    block.inlines.push(Inline::LineBreak);
    block.inlines.push(Inline::LineBreak);
    block.inlines.push(run("b", 3));
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let texts: Vec<String> = lines.iter().map(line_texts).collect();
    assert_eq!(texts, ["a", "", "b"]);
    assert_eq!(lines[2].top, 30.0);
    let mut block = paragraph("a", 0);
    block.inlines.push(Inline::LineBreak);
    assert_eq!(
        layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure).len(),
        2
    );
}

#[test]
fn a_deep_left_indent_keeps_the_text_in_the_column() {
    let mut block = paragraph("one two three four five six seven", 0);
    block.margin_left = 8.0;
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    for f in lines.iter().flat_map(|l| &l.fragments) {
        assert!(f.x + f.width <= 100.0, "{f:?}");
        assert!(f.x >= 60.0, "{f:?}");
    }
    let mut block = paragraph("one two", 0);
    block.text_indent = 20.0;
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    for f in lines.iter().flat_map(|l| &l.fragments) {
        assert!(f.x + f.width <= 100.0, "{f:?}");
    }
}

pub fn table(cells: &[&str]) -> RenderBlock {
    let mut start = 0;
    RenderBlock::Table {
        headers: Vec::new(),
        rows: vec![
            cells
                .iter()
                .map(|text| {
                    let cell = vec![paragraph(text, start)];
                    start += text.chars().count() as u32 + 1;
                    cell
                })
                .collect(),
        ],
        style: ryn_api::TableStyle::default(),
    }
}

#[test]
fn text_in_a_narrow_table_column_stays_in_its_column() {
    let words = "alpha beta gamma";
    let layout = paginate(&chapter(vec![table(&[words; 5])]), &config(), &FakeMeasure);
    let column = 100.0 / 5.0;
    let mut seen = 0;
    for page in &layout.pages {
        for f in page.lines.iter().flat_map(|l| &l.fragments) {
            let c = (f.start / (words.len() as u32 + 1)) as f32;
            assert!(f.x >= c * column, "{f:?} starts before column {c}");
            assert!(
                f.x + f.width <= (c + 1.0) * column + 0.01,
                "{f:?} runs past column {c}"
            );
            seen += 1;
        }
    }
    assert!(seen > 10);
}

#[test]
fn a_table_row_taller_than_a_page_continues_on_the_next_pages() {
    let long = vec!["word word word word"; 20].join(" ");
    let layout = paginate(
        &chapter(vec![table(&[long.as_str(), "short"])]),
        &config(),
        &FakeMeasure,
    );
    assert!(layout.pages.len() >= 5, "{} pages", layout.pages.len());
    let mut words = 0;
    for page in &layout.pages {
        for line in &page.lines {
            assert!(
                line.top >= 0.0 && line.top + line.height <= config().height + 0.01,
                "{line:?} is outside the page"
            );
            assert!(
                line.top + line.height <= page.height,
                "{line:?} is under the page"
            );
            words += line.fragments.len();
        }
    }
    assert_eq!(words, 80 + 1);
}

#[test]
fn a_place_in_the_second_column_of_a_tall_row_opens_the_page_that_shows_it() {
    let long = vec!["word word word word"; 20].join(" ");
    let layout = paginate(
        &chapter(vec![table(&[long.as_str(), "short cell"])]),
        &config(),
        &FakeMeasure,
    );
    let second = long.chars().count() as u32 + 1;
    assert!(layout.pages.len() >= 5, "{} pages", layout.pages.len());
    assert_eq!(layout.page_for_offset(second), 0, "its first word");
    assert_eq!(layout.page_for_offset(second + 5), 0, "the space");
    assert_eq!(layout.page_for_offset(second + 8), 0, "inside a word");
    for (index, page) in layout.pages.iter().enumerate() {
        for f in page.lines.iter().flat_map(|l| &l.fragments) {
            assert_eq!(layout.page_for_offset(f.start), index, "{f:?}");
        }
    }
}

#[test]
fn a_picture_after_a_tall_row_opens_its_page() {
    let long = vec!["word word word word"; 20].join(" ");
    let offset = long.chars().count() as u32 + 11;
    for height in [30, 300] {
        let picture = RenderBlock::Image(ImageBlock {
            path: "plate.jpg".into(),
            width: Some(40),
            height: Some(height),
            offset,
            ..ImageBlock::default()
        });
        let layout = paginate(
            &chapter(vec![table(&[long.as_str(), "short cell"]), picture]),
            &config(),
            &FakeMeasure,
        );
        let shown = layout.pages.iter().position(|p| !p.images.is_empty());
        assert_eq!(Some(layout.page_for_offset(offset)), shown);
    }
}

#[test]
fn a_layout_in_part_reaches_the_rest_of_the_first_column() {
    let long = ["word"; 5].join(" ");
    let row = table(&[long.as_str(), "short cell"]);
    let after = (0..40).map(|i| RenderBlock::Text(paragraph("word word", 100 + i * 10)));
    let chapter = std::sync::Arc::new(chapter([row].into_iter().chain(after).collect()));
    let full = paginate(&chapter, &config(), &FakeMeasure);
    assert!(full.page_for_offset(long.len() as u32 - 1) > 0);
    for offset in 0..long.len() as u32 {
        let mut paginator = Paginator::new(chapter.clone(), config());
        paginator.advance(&FakeMeasure, Need::Offset(offset), None);
        let part = paginator.layout();
        assert!(!part.complete);
        assert_eq!(
            part.page_for_offset(offset),
            full.page_for_offset(offset),
            "{offset}"
        );
    }
}

#[test]
fn a_broken_word_of_a_cell_does_not_go_on_in_another_cell() {
    let left = format!("Monday {}", ["unaccountableness"; 12].join(" "));
    let right = format!("Friday {}", ["incomprehensibility"; 12].join(" "));
    let layout = paginate(
        &chapter(vec![table(&[&left, &right])]),
        &LayoutConfig {
            hyphenate: true,
            ..config()
        },
        &FakeMeasure,
    );
    assert!(layout.pages.len() >= 3, "{} pages", layout.pages.len());
    let lines: Vec<&Line> = layout.pages.iter().flat_map(|p| &p.lines).collect();
    let (mut goes_on, mut other_cell) = (0, 0);
    for pair in lines.windows(2) {
        let (line, next) = (pair[0], pair[1]);
        if line.hyphen.is_none() {
            continue;
        }
        let meets =
            line.fragments.last().map(Fragment::end) == next.fragments.first().map(|f| f.start);
        assert_eq!(line.breaks_word_into(next), meets, "{line:?} {next:?}");
        if meets {
            goes_on += 1;
        } else {
            other_cell += 1;
        }
    }
    assert!(goes_on > 0 && other_cell > 0, "{goes_on} {other_cell}");
}

#[test]
fn a_point_in_the_second_column_of_a_table_finds_its_text() {
    let layout = paginate(
        &chapter(vec![table(&["left cell", "right cell"])]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    let right = page
        .lines
        .iter()
        .flat_map(|l| &l.fragments)
        .find(|f| f.text == "right")
        .unwrap()
        .clone();
    let line = page
        .lines
        .iter()
        .find(|l| l.fragments.contains(&right))
        .unwrap();
    let y = line.top + line.height / 2.0;
    let x = right.x + 6.0;
    assert_eq!(char_at(page, x, y, &FakeMeasure), Some(right.start + 1));
    assert_eq!(offset_at(page, x, y, &FakeMeasure), Some(right.start + 1));
    let left = &page.lines[0].fragments[0];
    assert_eq!(
        char_at(page, left.x + 1.0, y, &FakeMeasure),
        Some(left.start)
    );
}

pub fn chapter(blocks: Vec<RenderBlock>) -> RenderChapter {
    RenderChapter {
        index: 0,
        path: "c.xhtml".into(),
        blocks,
        highlights: Vec::new(),
        length: 1000,
        ..Default::default()
    }
}

#[test]
fn pages_hold_whole_lines_and_know_their_offsets() {
    let blocks = (0..10)
        .map(|i| RenderBlock::Text(paragraph("word word", i * 10)))
        .collect();
    let layout = paginate(&chapter(blocks), &config(), &FakeMeasure);
    assert_eq!(layout.pages.len(), 3);
    assert_eq!(layout.pages[0].lines.len(), 4);
    assert_eq!(layout.pages[1].start, 40);
    assert_eq!(layout.pages[1].end, 79);
    assert_eq!(layout.page_for_offset(0), 0);
    assert_eq!(layout.page_for_offset(45), 1);
    assert_eq!(layout.page_for_offset(999), 2);
    assert_eq!(layout.pages[1].lines[0].top, 0.0);
}

fn long_chapter() -> std::sync::Arc<RenderChapter> {
    let text = "one two three four five six seven eight nine ten eleven twelve";
    let blocks = (0..120u32)
        .map(|i| RenderBlock::Text(paragraph(text, i * 100)))
        .collect();
    std::sync::Arc::new(RenderChapter {
        index: 0,
        path: "c.xhtml".into(),
        blocks,
        highlights: Vec::new(),
        length: 12_000,
        ..Default::default()
    })
}

#[test]
fn a_paginator_lays_out_only_the_pages_asked_for() {
    let chapter = long_chapter();
    let full = paginate(&chapter, &config(), &FakeMeasure);
    assert!(full.complete && full.pages.len() > 60);
    let mut paginator = Paginator::new(chapter.clone(), config());
    paginator.advance(&FakeMeasure, Need::Pages(4), None);
    let partial = paginator.layout();
    assert!(!partial.complete);
    assert!(
        partial.pages.len() >= 4 && partial.pages.len() < 8,
        "{}",
        partial.pages.len()
    );
    assert_eq!(partial.pages[..], full.pages[..partial.pages.len()]);
    paginator.advance(&FakeMeasure, Need::Offset(5_000), None);
    let partial = paginator.layout();
    let page = partial.page_for_offset(5_000);
    assert_eq!(page, full.page_for_offset(5_000));
    assert_eq!(partial.pages[page], full.pages[page]);
    assert!(partial.pages.len() < full.pages.len());
    paginator.advance(&FakeMeasure, Need::All, None);
    assert_eq!(paginator.layout(), full);
}

#[test]
fn pages_edge_to_edge_are_one_column() {
    let blocks = (0..10)
        .map(|i| {
            let mut block = paragraph("word word", i * 10);
            block.space_before = 1.0;
            RenderBlock::Text(block)
        })
        .collect();
    let tall = LayoutConfig {
        height: 100_000.0,
        ..config()
    };
    let chapter = chapter(blocks);
    let one = paginate(&chapter, &tall, &FakeMeasure);
    assert_eq!(one.pages.len(), 1);
    let column: Vec<f32> = one.pages[0].lines.iter().map(|l| l.top).collect();
    let pages = paginate(&chapter, &config(), &FakeMeasure);
    assert!(pages.pages.len() > 1);
    let mut top = 0.0;
    let mut tops = Vec::new();
    for page in &pages.pages {
        tops.extend(page.lines.iter().map(|l| top + l.top));
        top += page.height;
    }
    assert_eq!(tops, column);
    assert_eq!(
        top,
        column.last().unwrap() + one.pages[0].lines.last().unwrap().height
    );
}

#[test]
fn a_paginator_shares_the_pages_that_it_finished() {
    let mut paginator = Paginator::new(long_chapter(), config());
    paginator.advance(&FakeMeasure, Need::Pages(4), None);
    let first = paginator.layout();
    paginator.advance(&FakeMeasure, Need::Pages(8), None);
    let later = paginator.layout();
    assert!(later.pages.len() > first.pages.len());
    for (a, b) in first.pages.iter().zip(&later.pages) {
        assert!(std::sync::Arc::ptr_eq(a, b));
    }
}

#[test]
fn a_paginator_stops_at_its_deadline() {
    let mut paginator = Paginator::new(long_chapter(), config());
    let past = std::time::Instant::now() - std::time::Duration::from_millis(1);
    paginator.advance(&FakeMeasure, Need::All, Some(past));
    let layout = paginator.layout();
    assert!(!layout.complete);
    assert!(layout.pages.len() <= 2, "{}", layout.pages.len());
}

#[test]
fn a_picture_larger_than_the_page_gets_smaller_and_keeps_its_shape() {
    let image = RenderBlock::Image(ImageBlock {
        path: "i.jpg".into(),
        width: Some(400),
        height: Some(300),
        alt: None,
        offset: 5,
        ..ImageBlock::default()
    });
    let layout = paginate(&chapter(vec![image]), &config(), &FakeMeasure);
    let placed = &layout.pages[0].images[0];
    assert_eq!(placed.rect.height, 51.0, "85 % of the page");
    assert!((placed.rect.width - 68.0).abs() < 0.01);
    assert_eq!(layout.pages[0].start, 5);
}

#[test]
fn a_table_row_that_does_not_fit_goes_to_the_next_page_as_a_whole() {
    let above = |start| RenderBlock::Text(paragraph("line", start));
    let mut row = table(&["one two three", "b"]);
    if let RenderBlock::Table { rows, .. } = &mut row {
        rows[0][0] = vec![paragraph("one two three", 100)];
        rows[0][1] = vec![paragraph("b", 120)];
    }
    let layout = paginate(
        &chapter(vec![above(0), above(10), row]),
        &config(),
        &FakeMeasure,
    );
    let texts = |page: &Page| -> Vec<String> { page.lines.iter().map(line_texts).collect() };
    let pages: Vec<Vec<String>> = layout.pages.iter().map(|page| texts(page)).collect();
    assert_eq!(
        pages,
        [vec!["line", "line"], vec!["one|two", "three", "b"]],
        "the first line of the row has room on the first page"
    );
}

#[test]
fn a_table_without_a_style_has_a_line_above_and_below_each_row() {
    let mut two_rows = table(&["one"]);
    if let RenderBlock::Table { rows, .. } = &mut two_rows {
        rows.push(vec![vec![paragraph("two", 4)]]);
    }
    let layout = paginate(&chapter(vec![two_rows]), &config(), &FakeMeasure);
    let page = &layout.pages[0];
    assert_eq!(page.lines.len(), 2);
    const PADDING: f32 = 4.0;
    for line in &page.lines {
        for y in [line.top - PADDING, line.top + line.height + PADDING] {
            let has_rule = page
                .rules
                .iter()
                .any(|rule| (rule.x, rule.width) == (0.0, 100.0) && (rule.y - y).abs() < 0.01);
            assert!(has_rule, "no line at {y}: {:?}", page.rules);
        }
    }
}

#[test]
fn rects_cover_a_range_across_lines_and_points_give_offsets() {
    let block = paragraph("one two three four five six seven", 0);
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    let rects = range_rects(page, 8..23, &FakeMeasure);
    assert_eq!(rects.len(), 2);
    assert_eq!(rects[0].x, 40.0);
    assert_eq!(rects[0].x + rects[0].width, 90.0);
    assert_eq!(rects[1].x, 0.0);
    assert_eq!(rects[1].width, 20.0);
    assert_eq!(offset_at(page, 41.0, 5.0, &FakeMeasure), Some(8));
    assert_eq!(offset_at(page, 1.0, 16.0, &FakeMeasure), Some(19));
    assert_eq!(offset_at(page, 1.0, 59.0, &FakeMeasure), None);
}

#[test]
fn the_character_under_a_point_is_inside_a_word() {
    let block = paragraph("one two three four five six seven", 0);
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    assert_eq!(char_at(page, 41.0, 5.0, &FakeMeasure), Some(8));
    assert_eq!(char_at(page, 44.9, 5.0, &FakeMeasure), Some(8));
    assert_eq!(char_at(page, 46.0, 5.0, &FakeMeasure), Some(9));
    assert_eq!(char_at(page, 37.0, 5.0, &FakeMeasure), None);
    assert_eq!(char_at(page, 1.0, 59.0, &FakeMeasure), None);
}

fn noted(range: Range<u32>) -> ryn_api::PlacedHighlight {
    ryn_api::PlacedHighlight {
        id: "h".into(),
        start: range.start,
        end: range.end,
        color: ryn_api::HighlightColor::Blue,
        note: Some("A note.".into()),
    }
}

#[test]
fn the_note_mark_takes_room_after_the_last_word() {
    let block = paragraph("one two three four five six seven", 0);
    let plain = chapter(vec![RenderBlock::Text(block)]);
    let layout = paginate(&plain, &config(), &FakeMeasure);
    let three = |layout: &ChapterLayout| layout.pages[0].lines[0].fragments[2].x;
    assert_eq!(three(&layout), 40.0);
    let with_note = RenderChapter {
        highlights: vec![noted(4..7)],
        ..plain.clone()
    };
    let layout = paginate(&with_note, &config(), &FakeMeasure);
    let page = &layout.pages[0];
    assert_eq!(three(&layout), 54.0);
    assert_eq!(line_texts(&page.lines[0]), "one|two|three");
    let line = &page.lines[0];
    assert_eq!(
        note_mark(page, 4..7, &FakeMeasure),
        Some(Rect {
            x: 37.0,
            y: line.top + 3.5,
            width: NOTE_MARK_SIZE,
            height: NOTE_MARK_SIZE,
        })
    );
    let without = RenderChapter {
        highlights: vec![ryn_api::PlacedHighlight {
            note: None,
            ..noted(4..7)
        }],
        ..plain
    };
    assert_eq!(three(&paginate(&without, &config(), &FakeMeasure)), 40.0);
}

#[test]
fn the_note_mark_is_on_the_page_where_the_highlight_ends() {
    let words = vec!["word"; 30].join(" ");
    let block = paragraph(&words, 0);
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    assert!(layout.pages.len() >= 2);
    let (first, second) = (&layout.pages[0], &layout.pages[1]);
    let range = first.end - 10..second.start + 9;
    assert_eq!(note_mark(first, range.clone(), &FakeMeasure), None);
    assert!(note_mark(second, range, &FakeMeasure).is_some());
}

#[test]
fn text_rects_cover_the_letters_of_each_line() {
    let block = paragraph("one two three four five six seven", 0);
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    let rects = text_rects(page, 8..23, &FakeMeasure);
    assert_eq!(rects.len(), 2);
    let line = &page.lines[0];
    assert_eq!(rects[0].y, line.top + line.baseline - 8.0);
    assert_eq!(rects[0].height, 10.0);
    assert_eq!((rects[0].x, rects[0].width), (40.0, 50.0));
    assert_eq!((rects[1].x, rects[1].width), (0.0, 20.0));
}

#[test]
fn a_selection_widens_to_whole_words() {
    let mut block = paragraph("one two three", 0);
    block.inlines.push(run("Vale", 14));
    block.inlines.push(run("47", 18));
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    assert_eq!(word_range(&[page], 5..10), 4..13);
    assert_eq!(word_range(&[page], 0..1), 0..3);
    assert_eq!(word_range(&[page], 15..16), 14..20);
}

#[test]
fn a_line_breaks_after_an_em_dash() {
    let texts = |text: &str| -> Vec<String> {
        layout_block(&paragraph(text, 0), 0.0, 100.0, &config(), &FakeMeasure)
            .iter()
            .map(line_texts)
            .collect()
    };
    assert_eq!(
        texts("for three reasons,—first"),
        ["for|three|reasons,—", "first"]
    );
    assert_eq!(texts("he looked at him—”"), ["he|looked|at|him—”"]);
    assert_eq!(texts("then he said to “—Go”"), ["then|he|said|to", "“—Go”"]);
}

#[test]
fn a_note_mark_after_an_em_dash_stays_on_its_line() {
    let mut block = paragraph("so he told them—", 0);
    block.inlines.push(Inline::Text(StyledRun {
        text: "22222".into(),
        start: 16,
        style: RunStyle {
            scale: 1.0,
            superscript: true,
            ..RunStyle::default()
        },
        ..StyledRun::default()
    }));
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let texts: Vec<String> = lines.iter().map(line_texts).collect();
    assert_eq!(texts, ["so|he|told", "them—|22222"]);
}

#[test]
fn the_hyphen_of_a_divided_link_is_part_of_the_link() {
    let mut block = paragraph("See the ", 0);
    block.inlines.push(Inline::Text(StyledRun {
        text: "unaccountableness".into(),
        start: 8,
        style: RunStyle {
            scale: 1.0,
            ..RunStyle::default()
        },
        link: Some(Arc::new(LinkTarget::default())),
        ..StyledRun::default()
    }));
    let hyphenated = LayoutConfig {
        hyphenate: true,
        ..config()
    };
    let lines = layout_block(&block, 0.0, 100.0, &hyphenated, &FakeMeasure);
    let hyphen = lines[0].hyphen.as_ref().expect("a divided word");
    assert_eq!(hyphen.link, lines[1].fragments[0].link);
    assert!(hyphen.link.is_some());
}

#[test]
fn a_click_beside_a_small_note_mark_opens_the_note() {
    let link = |start: u32, text: &str, footnote: Option<&str>| {
        Inline::Text(StyledRun {
            text: text.into(),
            start,
            style: RunStyle {
                scale: 1.0,
                ..RunStyle::default()
            },
            link: Some(Arc::new(LinkTarget {
                offset: start,
                footnote: footnote.map(str::to_owned),
                ..LinkTarget::default()
            })),
            ..StyledRun::default()
        })
    };
    let mut block = paragraph("Words", 0);
    block.inlines.push(link(5, "1", Some("A note.")));
    block.inlines.push(run(" more ", 6));
    block.inlines.push(link(12, "a", None));
    block.inlines.push(run(" b", 13));
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    let at = |x: f32| link_at(page, x, 5.0).map(|l| l.offset);
    assert_eq!(at(27.0), Some(5));
    assert_eq!(at(18.0), Some(5));
    assert_eq!(at(37.0), Some(5));
    assert_eq!(at(15.0), None);
    assert_eq!(at(40.0), None);
    let (text, rect) = link_reference_at(page, 18.0, 5.0).expect("the mark");
    assert_eq!((text.as_str(), rect.x, rect.width), ("1", 25.0, 5.0));
    assert_eq!(at(62.0), Some(12));
    assert_eq!(at(67.0), None, "a link that is no note keeps its size");
}

#[test]
fn links_are_found_under_the_pointer() {
    let mut block = paragraph("See ", 0);
    block.inlines.push(Inline::Text(StyledRun {
        text: "note".into(),
        start: 4,
        style: RunStyle {
            scale: 1.0,
            ..RunStyle::default()
        },
        link: Some(std::sync::Arc::new(LinkTarget {
            chapter: 2,
            offset: 7,
            footnote: Some("The note.".into()),
            web: None,
            ..LinkTarget::default()
        })),
        ..Default::default()
    }));
    block.role = BlockRole::Paragraph;
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    assert_eq!(
        link_at(page, 22.0, 5.0).and_then(|l| l.footnote.as_deref()),
        Some("The note.")
    );
    assert!(link_at(page, 2.0, 5.0).is_none());
    let (text, rect) = link_reference_at(page, 22.0, 5.0).unwrap();
    assert_eq!(text, "note");
    let line = &page.lines[0];
    assert_eq!(
        rect,
        Rect {
            x: 20.0,
            y: line.top,
            width: 20.0,
            height: line.height,
        }
    );
    assert!(link_reference_at(page, 2.0, 5.0).is_none());
}

#[test]
fn printed_notes_start_with_a_short_rule_at_the_left_and_the_heading_notes() {
    let mut reference = paragraph("The keeper checked them every morning 1.", 0);
    if let Some(Inline::Text(run)) = reference.inlines.first_mut() {
        run.link = Some(std::sync::Arc::new(LinkTarget {
            chapter: 0,
            offset: 41,
            footnote: Some("The tide tables.".into()),
            ..LinkTarget::default()
        }));
    }
    let chapter = chapter(vec![
        RenderBlock::Text(reference),
        RenderBlock::Rule {
            offset: 41,
            width: None,
            space: None,
            before_notes: true,
        },
        RenderBlock::Text(TextBlock {
            marker: Some("1".into()),
            ..paragraph("The tide tables.", 43)
        }),
        RenderBlock::Rule {
            offset: 60,
            width: None,
            space: None,
            before_notes: false,
        },
        RenderBlock::Text(paragraph("After.", 61)),
    ]);
    let config = LayoutConfig {
        width: 380.0,
        height: 2000.0,
        font_size: 38.0,
        line_spacing: 1.5,
        hyphenate: false,
        scroll: false,
    };
    let layout = paginate(&chapter, &config, &FakeMeasure);
    let page = &layout.pages[0];
    assert_eq!(page.rules.len(), 2, "{:?}", page.rules);
    let text = page
        .lines
        .iter()
        .rfind(|line| line.fragments.first().is_some_and(|f| f.start < 41));
    let text = text.expect("the text above the notes");
    let notes_rule = page.rules[0];
    assert_eq!((notes_rule.x, notes_rule.width), (0.0, 240.0));
    assert_eq!(notes_rule.y - (text.top + text.height), 56.0);
    assert!(
        page.rules[1].x > 0.0,
        "the rule of the book stays in the middle"
    );
    let heading = page
        .lines
        .iter()
        .find(|line| line.fragments.is_empty())
        .expect("the heading");
    assert_eq!(
        heading.marker.as_ref().map(|m| m.text.as_str()),
        Some("Notes")
    );
    assert_eq!(heading.marker.as_ref().map(|m| m.size), Some(29.0));
    assert_eq!(heading.top - notes_rule.y, 25.0);
    assert_eq!(heading.height, 46.0);
    let note = page
        .lines
        .iter()
        .find(|line| line.fragments.first().is_some_and(|f| f.start == 43))
        .expect("the note");
    assert_eq!(note.top - (heading.top + heading.height), 12.0);
    assert_eq!((page.start, page.end), (0, 67));
}

#[test]
fn the_wash_of_a_note_covers_the_lines_of_its_block() {
    let chapter = chapter(vec![
        RenderBlock::Text(paragraph("one two three four five six seven", 0)),
        RenderBlock::Text(paragraph("eight nine", 40)),
    ]);
    let layout = paginate(&chapter, &config(), &FakeMeasure);
    let page = &layout.pages[0];
    let rect = wash_rect(page, &(0..33), 100.0).expect("the wash");
    assert_eq!((rect.x, rect.width), (-6.0, 112.0));
    assert_eq!(rect.y, page.lines[0].top);
    assert_eq!(rect.height, 30.0, "two lines");
    let eight = page
        .lines
        .iter()
        .find(|line| line.fragments.first().is_some_and(|f| f.start == 40))
        .expect("the second paragraph");
    assert!(rect.y + rect.height <= eight.top + 0.01);
    assert_eq!(wash_rect(page, &(500..600), 100.0), None);
}

#[test]
fn the_letter_space_of_a_book_adds_to_the_letter_space_of_the_text_panel() {
    let font = FragmentFont {
        letter_space: 20,
        ..FragmentFont::default()
    };
    assert_eq!(
        Spaced::new(FakeMeasure, Spacing::NONE).width("abcd", font, 10.0),
        28.0
    );
    let spaced = Spaced::new(FakeMeasure, WIDE);
    assert_eq!(spaced.width("abcd", font, 10.0), 32.0);
    assert_eq!(spaced.x_for_char("abcd", font, 10.0, 2), 16.0);
    assert_eq!(spaced.char_at_x("abcd", font, 10.0, 16.0), 2);
}

#[test]
fn a_run_of_a_letter_space_of_a_book_is_wider_on_its_line() {
    let mut block = paragraph("abcd", 0);
    if let Inline::Text(run) = &mut block.inlines[0] {
        run.style.letter_space = 50;
    }
    let measure = Spaced::new(FakeMeasure, Spacing::NONE);
    let lines = layout_block(&block, 0.0, 100.0, &config(), &measure);
    let fragment = &lines[0].fragments[0];
    assert_eq!(fragment.font.letter_space, 50);
    assert_eq!(fragment.width, 4.0 * fragment.size);
}

fn ruby_paragraph(parts: &[(&str, Option<&str>)]) -> TextBlock {
    let mut start = 0;
    let inlines = parts
        .iter()
        .map(|(text, reading)| {
            let mut inline = run(text, start);
            if let Inline::Text(run) = &mut inline {
                run.ruby = reading.map(str::to_owned);
            }
            start += text.chars().count() as u32;
            inline
        })
        .collect();
    TextBlock {
        scale: 1.0,
        inlines,
        ..TextBlock::default()
    }
}

#[test]
fn the_reading_of_ruby_stands_centred_over_its_base_and_the_line_grows_for_it() {
    let block = ruby_paragraph(&[("私は", None), ("東京", Some("とうきょう")), ("へ", None)]);
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let line = &lines[0];
    let placed: Vec<(&str, f32)> = line
        .fragments
        .iter()
        .map(|f| (f.text.as_str(), f.x))
        .collect();
    assert_eq!(
        placed,
        vec![("私", 0.0), ("は", 5.0), ("東京", 11.25), ("へ", 22.5)]
    );
    let readings: Vec<(&str, f32, f32, f32)> = line
        .generated
        .iter()
        .map(|f| (f.text.as_str(), f.x, f.size, f.shift))
        .collect();
    assert_eq!(readings, vec![("とうきょう", 10.0, 5.0, -9.5)]);
    assert_eq!((line.baseline, line.height), (13.5, 18.0));
    let plain = layout_block(&paragraph("私は", 0), 0.0, 100.0, &config(), &FakeMeasure);
    assert_eq!((plain[0].baseline, plain[0].height), (10.5, 15.0));
}

#[test]
fn a_line_does_not_break_inside_a_base_of_ruby() {
    let plain = ruby_paragraph(&[("私は", None), ("東京", None), ("へ", None)]);
    let ruby = ruby_paragraph(&[("私は", None), ("東京", Some("とう")), ("へ", None)]);
    let texts = |block: &TextBlock| {
        layout_block(block, 0.0, 15.0, &config(), &FakeMeasure)
            .iter()
            .map(line_texts)
            .collect::<Vec<_>>()
    };
    assert_eq!(texts(&plain), vec!["私|は|東", "京|へ"]);
    assert_eq!(texts(&ruby), vec!["私|は", "東京|へ"]);
}

#[test]
fn the_reading_of_a_base_of_two_runs_stands_over_both() {
    let mut block = ruby_paragraph(&[
        ("a ", None),
        ("2H", Some("hydrogen")),
        ("2", Some("")),
        (" x", None),
    ]);
    if let Inline::Text(run) = &mut block.inlines[2] {
        run.style.subscript = true;
    }
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let line = &lines[0];
    let placed: Vec<(&str, f32)> = line
        .fragments
        .iter()
        .map(|f| (f.text.as_str(), f.x))
        .collect();
    assert_eq!(
        placed,
        vec![("a", 0.0), ("2H", 12.5), ("2", 22.5), ("x", 35.0)]
    );
    let reading = &line.generated[0];
    assert_eq!((reading.text.as_str(), reading.x), ("hydrogen", 10.0));
    assert_eq!(line.generated.len(), 1);
}

#[test]
fn a_base_of_ruby_shows_in_the_case_of_its_run() {
    let mut block = ruby_paragraph(&[("abc", Some("x"))]);
    if let Inline::Text(run) = &mut block.inlines[0] {
        run.style.transform = TextTransform::Uppercase;
    }
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    assert_eq!(line_texts(&lines[0]), "ABC");
}

#[test]
fn a_reading_wider_than_the_column_gets_smaller_and_stays_in_it() {
    let reading = "か".repeat(64);
    let block = ruby_paragraph(&[("漢", Some(&reading))]);
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let line = &lines[0];
    assert!(line.fragments[0].x + line.fragments[0].width <= 100.0);
    let reading = &line.generated[0];
    assert!(reading.x >= 0.0 && reading.x + reading.width <= 100.0 + 0.01);
    assert!(reading.size < 5.0);
}
