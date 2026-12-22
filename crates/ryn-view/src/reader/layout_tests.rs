use super::*;
use ryn_api::{BlockRole, ImageBlock, RunStyle, StyledRun};

/// Every character is half the size wide; ascent 0.8, descent 0.2 of the size.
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
    // 10 px text: 5 px per character, 20 characters per line, 4 lines per page.
    LayoutConfig {
        width: 100.0,
        height: 60.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: false,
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
    // 10 px text: 5 px per letter, and 1 px after each letter.
    assert_eq!(spaced.width("abcd", font, 10.0), 24.0);
    // A space has the letter space and the word space.
    assert_eq!(spaced.width(" ", font, 10.0), 5.0 + 1.0 + 5.0);
    // A no-break space inside a piece of text is a space between words too.
    assert_eq!(spaced.width("a\u{a0}b", font, 10.0), 15.0 + 3.0 + 5.0);
    // A word at another size has the space of its own size.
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
        // A combining mark has no boundary of its own: "é" is two characters here.
        let found = spaced.char_at_x(text, font, 10.0, x);
        assert_eq!(
            spaced.x_for_char(text, font, 10.0, found),
            x,
            "the hit test of boundary {index} gave {found}"
        );
    }
    // The last boundary is the width of the text, apart from the mark of "é", which
    // the fake measure gives a width of its own.
    assert_eq!(
        spaced.x_for_char(text, font, 10.0, chars),
        spaced.width(text, font, 10.0)
    );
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

/// Spacing moves the line breaks and the pages. It never moves a character to another
/// offset: the fragments still spell the canonical text at their own offsets.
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
}

#[test]
fn spacing_makes_a_chapter_longer_and_each_page_keeps_its_offsets() {
    let text = "word ".repeat(200);
    let chapter = RenderChapter {
        index: 0,
        path: "c.xhtml".into(),
        blocks: vec![RenderBlock::Text(paragraph(text.trim_end(), 0))],
        highlights: Vec::new(),
        length: text.trim_end().chars().count() as u32,
        ..Default::default()
    };
    let plain = paginate(&chapter, &config(), &FakeMeasure);
    let spaced = Spaced::new(FakeMeasure, WIDE);
    let wide = paginate(&chapter, &config(), &spaced);
    assert!(wide.pages.len() > plain.pages.len());
    assert_eq!(wide.pages.last().unwrap().end, chapter.length);
    for offset in [0, 57, 333, chapter.length - 1] {
        let page = &wide.pages[wide.page_for_offset(offset)];
        assert!(page.start <= offset && offset < page.end + 1);
    }
}

/// The hit tests and the marks of a page measure with the spacing of its layout, so a
/// click on a letter gives that letter, and a range covers exactly its letters.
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
    // "five" is at canonical offset 100 + 19.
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
        }],
        marker: None,
        hyphen: None,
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
    // Without hyphenation the word goes whole to the next line.
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    assert_eq!(line_texts(&lines[0]), "aaaa|bbbb");
    assert!(lines[0].hyphen.is_none());
}

#[test]
fn a_word_with_a_hyphen_breaks_after_it_without_another() {
    let mut block = paragraph("aaaa bbbb magic-lantern", 0);
    block.align = TextAlignment::Justify;
    let hyphenated = LayoutConfig {
        hyphenate: true,
        ..config()
    };
    let lines = layout_block(&block, 0.0, 100.0, &hyphenated, &FakeMeasure);
    assert_eq!(line_texts(&lines[0]), "aaaa|bbbb|magic-");
    assert!(lines[0].hyphen.is_none());
    assert_eq!(line_texts(&lines[1]), "lantern");
}

/// The break after a hyphen is the rule of every line of the app
/// (`ryn_text::line_break::breaks_after_hyphen`): a book that is not hyphenated breaks
/// "heart-" / "beats" too. The hyphen is no gap of the justification.
#[test]
fn a_word_with_a_hyphen_breaks_after_it_in_every_book() {
    let mut block = paragraph("aaaa bbbb heart-beats", 0);
    block.align = TextAlignment::Justify;
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    assert_eq!(line_texts(&lines[0]), "aaaa|bbbb|heart-");
    assert!(lines[0].hyphen.is_none());
    assert_eq!(line_texts(&lines[1]), "beats");
    // A line that holds the whole compound keeps it as one word: the justification
    // puts its room at the two spaces, none after the hyphen.
    let mut block = paragraph("aa heart-beats bb cccccccc", 0);
    block.align = TextAlignment::Justify;
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    assert_eq!(line_texts(&lines[0]), "aa|heart-beats|bb");
    let last = lines[0].fragments.last().unwrap();
    assert!((last.x + last.width - 100.0).abs() < 0.01);
    // No break before a digit.
    let block = paragraph("aaaa bbbb cc 1990-1995", 0);
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    assert_eq!(line_texts(&lines[0]), "aaaa|bbbb|cc");
    assert_eq!(line_texts(&lines[1]), "1990-1995");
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
fn alignment_indent_and_justification() {
    let mut block = paragraph("ab cd", 0);
    block.align = TextAlignment::Center;
    let line = &layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure)[0];
    assert_eq!(line.fragments[0].x, (100.0 - 25.0) / 2.0);
    block.align = TextAlignment::End;
    let line = &layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure)[0];
    assert_eq!(line.fragments[1].x + line.fragments[1].width, 100.0);
    let mut block = paragraph("one two three four five six seven", 0);
    block.align = TextAlignment::Justify;
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let last = lines[0].fragments.last().unwrap();
    assert!((last.x + last.width - 100.0).abs() < 0.01);
    assert_eq!(
        lines[1].fragments[1].x, 25.0,
        "the last line is not justified"
    );
    let mut block = paragraph("one two", 0);
    block.text_indent = 2.0;
    block.margin_left = 1.0;
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    assert_eq!(lines[0].fragments[0].x, 30.0);
}

#[test]
fn line_breaks_markers_small_caps_and_superscripts() {
    let mut block = paragraph("one", 0);
    block.inlines.push(Inline::LineBreak);
    block.inlines.push(run("two", 4));
    block.marker = Some("•".into());
    block.margin_left = 2.0;
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    assert_eq!(lines.len(), 2);
    let marker = lines[0].marker.as_ref().unwrap();
    assert!(marker.x < 20.0 && marker.x >= 0.0);
    assert!(lines[1].marker.is_none());
    let mut caps = paragraph("Other", 0);
    if let Inline::Text(run) = &mut caps.inlines[0] {
        run.style.small_caps = true;
    }
    let line = &layout_block(&caps, 0.0, 100.0, &config(), &FakeMeasure)[0];
    assert_eq!(line_texts(line), "O|THER");
    assert_eq!(line.fragments[1].start, 1);
    assert!(line.fragments[1].size < line.fragments[0].size);
    let mut sup = paragraph("Vale", 0);
    sup.inlines.push(Inline::Text(StyledRun {
        text: "47".into(),
        start: 4,
        style: RunStyle {
            superscript: true,
            scale: 0.7,
            ..RunStyle::default()
        },
        link: None,
        ..Default::default()
    }));
    let line = &layout_block(&sup, 0.0, 100.0, &config(), &FakeMeasure)[0];
    assert_eq!(line_texts(line), "Vale|47");
    assert!(line.fragments[1].shift < 0.0);
    assert_eq!(line.height, 15.0);
}

/// A run of weight 500 lays out in the medium face (the chapter title of `.prose h2`). A
/// run that is bold and medium is bold only.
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
    // 30 px hold 6 characters: "unaccountableness" breaks at its syllables, each
    // line but the last with a hyphen.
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
    // Each piece is whole syllables of the patterns: no piece of 6 letters cut
    // between characters ("unacco").
    assert_ne!(line_texts(&lines[0]), "unacco");
    // A word of letters without a break that fits splits between two letters,
    // with a hyphen too; a book that is not hyphenated splits without one.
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
    // 30 px hold 6 characters. A token with digits fills each line: no room is
    // kept for a hyphen that is not drawn.
    let block = paragraph("1234567890123", 0);
    let lines = layout_block(&block, 0.0, 30.0, &hyphenated, &FakeMeasure);
    let texts: Vec<String> = lines.iter().map(line_texts).collect();
    assert_eq!(texts, ["123456", "789012", "3"]);
    assert!(lines.iter().all(|l| l.hyphen.is_none()));
    // An address breaks without a hyphen, after a "/" or a "." where one fits.
    let url = "example.com/library/books";
    let block = paragraph(url, 0);
    let lines = layout_block(&block, 0.0, 60.0, &hyphenated, &FakeMeasure);
    let texts: Vec<String> = lines.iter().map(line_texts).collect();
    assert!(lines.iter().all(|l| l.hyphen.is_none()), "{texts:?}");
    assert_eq!(texts.concat(), url);
    assert_eq!(texts, ["example.com/", "library/", "books"]);
}

#[test]
fn a_word_wider_than_a_table_cell_breaks_with_a_hyphen() {
    // Five columns of 40 px with 4 px of padding: 32 px of text, 6 characters.
    let config = LayoutConfig {
        width: 200.0,
        hyphenate: true,
        ..config()
    };
    let layout = paginate(
        &chapter(vec![table(&["Incongruities", "a", "b", "c", "d"])]),
        &config,
        &FakeMeasure,
    );
    let cell: Vec<&Line> = layout.pages[0]
        .lines
        .iter()
        .filter(|l| l.fragments.first().is_some_and(|f| f.start < 13))
        .collect();
    assert!(cell.len() >= 2, "{cell:?}");
    for line in &cell[..cell.len() - 1] {
        assert!(line.hyphen.is_some(), "{line:?}");
    }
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
    // A break at the end is an empty line: `ryn-reader` has dropped the last `br`.
    let mut block = paragraph("a", 0);
    block.inlines.push(Inline::LineBreak);
    assert_eq!(
        layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure).len(),
        2
    );
}

#[test]
fn a_deep_left_indent_keeps_the_text_in_the_column() {
    // 8 em of indent on a column of 10 em: at least 4 em stay for the text.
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

fn table(cells: &[&str]) -> RenderBlock {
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
    // Five columns of 20 px: 12 px of text width in each, less than 4 em.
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
    // A cell of 20 lines; a page holds 4 lines.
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
            // The column of the view Scroll holds the row.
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
    // Inside "right", 1 character in.
    let x = right.x + 6.0;
    assert_eq!(char_at(page, x, y, &FakeMeasure), Some(right.start + 1));
    assert_eq!(offset_at(page, x, y, &FakeMeasure), Some(right.start + 1));
    let left = &page.lines[0].fragments[0];
    assert_eq!(
        char_at(page, left.x + 1.0, y, &FakeMeasure),
        Some(left.start)
    );
}

fn chapter(blocks: Vec<RenderBlock>) -> RenderChapter {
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
    // Ten paragraphs of one line each: four lines fit on a page.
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

/// A chapter of 120 paragraphs of 3 lines: 90 pages.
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

/// Pages put edge to edge keep the distances of one long column: a line that a page
/// break moved keeps the space before it.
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
    // One block at least, so each call makes progress.
    let layout = paginator.layout();
    assert!(!layout.complete);
    assert!(layout.pages.len() <= 2, "{}", layout.pages.len());
}

#[test]
fn images_fit_the_page_and_tables_keep_rows_whole() {
    let image = RenderBlock::Image(ImageBlock {
        path: "i.jpg".into(),
        width: Some(400),
        height: Some(300),
        alt: None,
        offset: 5,
        ..ImageBlock::default()
    });
    let cell = |text: &str, start| vec![paragraph(text, start)];
    let table = RenderBlock::Table {
        headers: Vec::new(),
        rows: vec![
            vec![cell("a", 10), cell("b", 12)],
            vec![cell("c", 14), cell("d", 16)],
        ],
        style: ryn_api::TableStyle::default(),
    };
    let layout = paginate(
        &chapter(vec![
            image,
            RenderBlock::Rule {
                offset: 8,
                width: None,
                space: None,
            },
            table,
        ]),
        &config(),
        &FakeMeasure,
    );
    let placed = &layout.pages[0].images[0];
    // 400 x 300 fits the width as 100 x 75, then the height limit (85 % of 60).
    assert_eq!(placed.rect.height, 51.0);
    assert!((placed.rect.width - 68.0).abs() < 0.01);
    assert_eq!(layout.pages[0].start, 5);
    let table_page = layout.pages.iter().find(|p| !p.lines.is_empty()).unwrap();
    let xs: Vec<f32> = table_page.lines.iter().map(|l| l.fragments[0].x).collect();
    assert_eq!(xs.len(), 4);
    assert!(xs[1] > 50.0 && xs[0] < 50.0);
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
    // "three four five" spans the end of line 1 and the start of line 2.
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
    // "three" is at x 40 to 65, 5 px for each character.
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
    // A note on "two" (x 20 to 35): the mark takes 14 px after the word, so "three"
    // moves right, and "four" no longer fits on the first line.
    let with_note = RenderChapter {
        highlights: vec![noted(4..7)],
        ..plain.clone()
    };
    let layout = paginate(&with_note, &config(), &FakeMeasure);
    let page = &layout.pages[0];
    assert_eq!(three(&layout), 54.0);
    assert_eq!(line_texts(&page.lines[0]), "one|two|three");
    // The mark is 2 px after the word, 12 px square, in the upper part of the letters
    // (`.nm`, `vertical-align: super`): the letters of the 15 px line start at 2.5 px.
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
    // The ascent (8 px) and the descent (2 px) of 10 px text around the baseline.
    assert_eq!(rects[0].y, line.top + line.baseline - 8.0);
    assert_eq!(rects[0].height, 10.0);
    assert_eq!((rects[0].x, rects[0].width), (40.0, 50.0));
    assert_eq!((rects[1].x, rects[1].width), (0.0, 20.0));
}

#[test]
fn a_selection_widens_to_whole_words() {
    let mut block = paragraph("one two three", 0);
    // "Vale" and a footnote mark that touches it are one word.
    block.inlines.push(run("Vale", 14));
    block.inlines.push(run("47", 18));
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    // From inside "two" to inside "three".
    assert_eq!(word_range(&[page], 5..10), 4..13);
    assert_eq!(word_range(&[page], 0..1), 0..3);
    assert_eq!(word_range(&[page], 15..16), 14..20);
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

/// The head of the printed notes (`ReaderFootnoteEnd.dc.html`): the rule that `ryn-reader`
/// puts before the notes is 120 px of the board long at the left of the column, and the
/// heading "Notes" follows it as a line without text of the book. A rule of the book (`hr`)
/// stays in the middle of the column.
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
        },
        RenderBlock::Text(TextBlock {
            marker: Some("1".into()),
            ..paragraph("The tide tables.", 43)
        }),
        RenderBlock::Rule {
            offset: 60,
            width: None,
            space: None,
        },
        RenderBlock::Text(paragraph("After.", 61)),
    ]);
    // The size of the text of the board: 1 px of the board is 1 px.
    let config = LayoutConfig {
        width: 190.0,
        height: 2000.0,
        font_size: 19.0,
        line_spacing: 1.5,
        hyphenate: false,
    };
    let layout = paginate(&chapter, &config, &FakeMeasure);
    let page = &layout.pages[0];
    assert_eq!(page.rules.len(), 2, "{:?}", page.rules);
    let notes_rule = page.rules[0];
    assert_eq!((notes_rule.x, notes_rule.width), (0.0, 120.0));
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
    assert!(heading.top > notes_rule.y);
    let note = page
        .lines
        .iter()
        .find(|line| line.fragments.first().is_some_and(|f| f.start == 43))
        .expect("the note");
    assert!(note.top >= heading.top + heading.height);
    // The heading is no text of the book: the page keeps the offsets of its text.
    assert_eq!((page.start, page.end), (0, 67));
}

/// The wash of the note that "Go to the note" reached (`.fnote.go`): the lines of its
/// block, 6 px wider than the column on each side.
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
    // 10 px text: 5 px per letter and 2 px of the book after each letter.
    assert_eq!(
        Spaced::new(FakeMeasure, Spacing::NONE).width("abcd", font, 10.0),
        28.0
    );
    // The panel gives 1 px more after each letter.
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
    // Each letter is half the size wide, with half the size after it.
    assert_eq!(fragment.width, 4.0 * fragment.size);
}

/// A paragraph of `parts`: each a text and the reading of ruby over it.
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
    // The reading (12.5 px) is wider than its base (10 px): the base has 1.25 px of room
    // at each side.
    let placed: Vec<(&str, f32)> = line
        .fragments
        .iter()
        .map(|f| (f.text.as_str(), f.x))
        .collect();
    // Japanese breaks between its characters, but not inside the base.
    assert_eq!(
        placed,
        vec![("私", 0.0), ("は", 5.0), ("東京", 11.25), ("へ", 22.5)]
    );
    let readings: Vec<(&str, f32, f32, f32)> = line
        .generated
        .iter()
        .map(|f| (f.text.as_str(), f.x, f.size, f.shift))
        .collect();
    // 5 px text, centred; its descent (1 px) is 0.5 px above the ascent of the base (8 px).
    assert_eq!(readings, vec![("とうきょう", 10.0, 5.0, -9.5)]);
    // The top of the reading is 13.5 px above the baseline: 3 px over the 10.5 px of a line
    // of 15 px.
    assert_eq!((line.baseline, line.height), (13.5, 18.0));
    // A line without ruby keeps its height.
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
    let mut block = ruby_paragraph(&[("2H", Some("hydrogen")), ("2", Some("")), (" x", None)]);
    if let Inline::Text(run) = &mut block.inlines[1] {
        run.style.subscript = true;
    }
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let line = &lines[0];
    // The base is 15 px wide; the reading (8 letters of 5 px, 20 px) gives it 2.5 px of
    // room at each side.
    let placed: Vec<(&str, f32)> = line
        .fragments
        .iter()
        .map(|f| (f.text.as_str(), f.x))
        .collect();
    assert_eq!(placed, vec![("2H", 2.5), ("2", 12.5), ("x", 25.0)]);
    let reading = &line.generated[0];
    assert_eq!((reading.text.as_str(), reading.x), ("hydrogen", 0.0));
    // The base starts a word: the space before "x" stays a space between words.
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
    // The base keeps its place in the column.
    assert!(line.fragments[0].x + line.fragments[0].width <= 100.0);
    let reading = &line.generated[0];
    assert!(reading.x >= 0.0 && reading.x + reading.width <= 100.0 + 0.01);
    assert!(reading.size < 5.0);
}
