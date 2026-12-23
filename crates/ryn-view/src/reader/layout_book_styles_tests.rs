//! The layout of the styles of a book: the text of a `::before` and an `::after`,
//! `text-transform`, the width, the right margin, and the place of a block, the sizes of a
//! picture, and the width of a rule.

use super::tests::{FakeMeasure, paragraph};
use super::*;
use ryn_api::{BlockPlace, ImageBlock, Length, RunStyle, StyledRun, TextAlignment, TextTransform};

/// 10 px text: 5 px per character, 20 characters per line.
fn config() -> LayoutConfig {
    LayoutConfig {
        width: 100.0,
        height: 200.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: false,
    }
}

fn chapter(blocks: Vec<RenderBlock>) -> RenderChapter {
    RenderChapter {
        index: 0,
        path: "c.xhtml".into(),
        blocks,
        length: 1000,
        ..Default::default()
    }
}

fn styled(text: &str, start: u32, style: RunStyle) -> Inline {
    Inline::Text(StyledRun {
        text: text.into(),
        start,
        style,
        ..StyledRun::default()
    })
}

fn plain() -> RunStyle {
    RunStyle {
        scale: 1.0,
        ..RunStyle::default()
    }
}

fn kept_spaces() -> RunStyle {
    RunStyle {
        keep_spaces: true,
        ..plain()
    }
}

/// The parentheses of a stage direction take their room on the line, around the text of the
/// run, and they are not in the fragments of the text: a hit test and a selection do not
/// reach them.
#[test]
fn the_text_of_before_and_after_takes_room_and_is_no_text() {
    let mut block = paragraph("Go. ", 0);
    block.inlines.push(Inline::Text(StyledRun {
        text: "Exit.".into(),
        start: 4,
        style: plain(),
        before: Some("(".into()),
        after: Some(")".into()),
        ..StyledRun::default()
    }));
    block.inlines.push(styled(" Next", 9, plain()));
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let line = &layout.pages[0].lines[0];
    let texts: Vec<(&str, f32)> = line
        .fragments
        .iter()
        .map(|f| (f.text.as_str(), f.x))
        .collect();
    // "Go." 0..15, a space, "(" at 20, "Exit." at 25, ")" at 50, a space, "Next" at 60.
    assert_eq!(texts, vec![("Go.", 0.0), ("Exit.", 25.0), ("Next", 60.0)]);
    let generated: Vec<(&str, f32, u32)> = line
        .generated
        .iter()
        .map(|f| (f.text.as_str(), f.x, f.start))
        .collect();
    assert_eq!(generated, vec![("(", 20.0, 4), (")", 50.0, 9)]);
    assert_eq!(char_at(&layout.pages[0], 21.0, 5.0, &FakeMeasure), None);
}

/// `text-transform` changes the shown letters, one for one: the canonical offsets stay.
#[test]
fn text_transform_shows_other_letters_at_the_same_offsets() {
    let upper = RunStyle {
        transform: TextTransform::Uppercase,
        ..plain()
    };
    let capital = RunStyle {
        transform: TextTransform::Capitalize,
        ..plain()
    };
    let block = TextBlock {
        scale: 1.0,
        inlines: vec![styled("Hamlet", 0, upper), styled(" don't go", 6, capital)],
        ..TextBlock::default()
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let fragments: Vec<(&str, u32)> = layout.pages[0].lines[0]
        .fragments
        .iter()
        .map(|f| (f.text.as_str(), f.start))
        .collect();
    assert_eq!(fragments, vec![("HAMLET", 0), ("Don't", 7), ("Go", 13)]);
}

/// A block of a width in its centre, a block with a right margin, and a block at the end of
/// its column take their room; at least 4 em stay for the text.
#[test]
fn a_block_takes_its_width_its_right_margin_and_its_place() {
    let centred = TextBlock {
        width: Some(Length::Percent(50.0)),
        place: BlockPlace::Center,
        ..paragraph("x", 0)
    };
    assert_eq!(block_column(&centred, 0.0, 100.0, 10.0), (25.0, 50.0));
    let right = TextBlock {
        margin_right: 2.0,
        ..paragraph("x", 0)
    };
    assert_eq!(block_column(&right, 0.0, 100.0, 10.0), (0.0, 80.0));
    let end = TextBlock {
        width: Some(Length::Em(3.0)),
        place: BlockPlace::End,
        margin_left: 1.0,
        ..paragraph("x", 0)
    };
    // The width is at least 4 em, and the left margin is a part of the block.
    assert_eq!(block_column(&end, 0.0, 100.0, 10.0), (50.0, 50.0));
    let huge = TextBlock {
        margin_right: 99.0,
        ..paragraph("x", 0)
    };
    assert_eq!(block_column(&huge, 0.0, 100.0, 10.0), (0.0, 40.0));
    // The lines of the centred block start at its left edge.
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(TextBlock {
            width: Some(Length::Percent(50.0)),
            place: BlockPlace::Center,
            ..paragraph("one two three four five", 0)
        })]),
        &config(),
        &FakeMeasure,
    );
    let lines = &layout.pages[0].lines;
    assert_eq!(lines[0].fragments[0].x, 25.0);
    assert!(
        lines
            .iter()
            .flat_map(|l| &l.fragments)
            .all(|f| f.x + f.width <= 75.0)
    );
}

/// A picture takes the width of the style of the book, at most its `max-width`, in its
/// proportions, and goes to the side of its `float`.
#[test]
fn a_picture_takes_the_sizes_of_the_style_of_the_book() {
    let logo = ImageBlock {
        width: Some(400),
        height: Some(200),
        css_width: Some(Length::Em(22.0)),
        max_width: Some(Length::Percent(25.0)),
        ..ImageBlock::default()
    };
    // 220 px wide by the style, at most 25 % of 400 px: 100 px, in the centre.
    assert_eq!(image_rect(&logo, 400.0, 1000.0, 10.0), (150.0, 100.0, 50.0));
    let left = ImageBlock {
        width: Some(100),
        height: Some(100),
        css_width: Some(Length::Percent(10.0)),
        place: Some(BlockPlace::Start),
        ..ImageBlock::default()
    };
    assert_eq!(image_rect(&left, 400.0, 1000.0, 10.0), (0.0, 40.0, 40.0));
    let right = ImageBlock {
        width: Some(100),
        height: Some(50),
        css_height: Some(Length::Em(2.0)),
        place: Some(BlockPlace::End),
        ..ImageBlock::default()
    };
    assert_eq!(image_rect(&right, 400.0, 1000.0, 10.0), (360.0, 40.0, 20.0));
    // Without a style, the picture keeps the size of its file, in the column.
    let plain = ImageBlock {
        width: Some(800),
        height: Some(400),
        ..ImageBlock::default()
    };
    assert_eq!(image_rect(&plain, 400.0, 1000.0, 10.0), (0.0, 400.0, 200.0));
}

/// A rule takes the width of the style of the book in the centre of the column; a rule
/// without one keeps the 40 % of the reader.
#[test]
fn a_rule_takes_its_width() {
    let layout = paginate(
        &chapter(vec![
            RenderBlock::Rule {
                offset: 0,
                width: Some(Length::Percent(25.0)),
                space: None,
            },
            RenderBlock::Rule {
                offset: 1,
                width: None,
                space: None,
            },
        ]),
        &config(),
        &FakeMeasure,
    );
    let rules: Vec<(f32, f32)> = layout.pages[0]
        .rules
        .iter()
        .map(|r| (r.x, r.width))
        .collect();
    assert_eq!(rules, vec![(37.5, 25.0), (30.0, 40.0)]);
}

/// A rule takes the space of the book above and below it (the `margin` of an `hr`); a
/// rule without one keeps the 0.8 em of the reader.
#[test]
fn a_rule_takes_its_space() {
    let rule_y = |space: Option<[f32; 2]>| {
        let layout = paginate(
            &chapter(vec![
                RenderBlock::Rule {
                    offset: 0,
                    width: None,
                    space,
                },
                RenderBlock::Rule {
                    offset: 1,
                    width: None,
                    space,
                },
            ]),
            &config(),
            &FakeMeasure,
        );
        let rules = &layout.pages[0].rules;
        rules[1].y - rules[0].y
    };
    let em = config().font_size;
    // The space between two rules is the larger of the space below the first and the
    // space above the second, and the 1 px of the first rule.
    assert!((rule_y(None) - (0.8 * em + 1.0)).abs() < 0.01);
    assert!((rule_y(Some([2.0, 3.0])) - (3.0 * em + 1.0)).abs() < 0.01);
}

/// A blank line of `white-space: pre` (two line breaks) stays an empty line, and the spaces
/// at the start of a line stay.
#[test]
fn a_blank_line_and_leading_spaces_of_preformatted_text_stay() {
    let block = TextBlock {
        scale: 1.0,
        inlines: vec![
            styled("one", 0, plain()),
            Inline::LineBreak,
            Inline::LineBreak,
            styled("   ", 4, kept_spaces()),
            styled("two", 5, plain()),
        ],
        ..TextBlock::default()
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let lines = &layout.pages[0].lines;
    assert_eq!(lines.len(), 3);
    assert!(lines[1].fragments.is_empty());
    let two = &lines[2].fragments[1];
    assert_eq!(
        (two.x, two.width),
        (15.0, 15.0),
        "three spaces before `two`"
    );
}

/// A tab after a word of preformatted text is a space for the lines: the line breaks there.
#[test]
fn a_line_breaks_at_a_tab_after_a_word() {
    let block = paragraph("twelve chars\tand ten more", 0);
    assert_eq!(
        cell_text_widths(std::slice::from_ref(&block), &config(), &FakeMeasure),
        (30.0, 125.0)
    );
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let lines: Vec<String> = layout.pages[0]
        .lines
        .iter()
        .map(|l| {
            let words: Vec<&str> = l.fragments.iter().map(|f| f.text.as_str()).collect();
            words.join(" ")
        })
        .collect();
    assert_eq!(lines, ["twelve chars and ten", "more"]);
}

/// The spaces of preformatted text take their room in a cell of a table.
#[test]
fn a_cell_is_as_wide_as_its_preformatted_text() {
    let block = TextBlock {
        scale: 1.0,
        inlines: vec![styled("  ", 0, kept_spaces()), styled("two", 1, plain())],
        ..TextBlock::default()
    };
    assert_eq!(
        cell_text_widths(&[block], &config(), &FakeMeasure),
        (25.0, 25.0)
    );
}

fn cell(text: &str, start: u32) -> Vec<TextBlock> {
    vec![paragraph(text, start)]
}

/// A column of a width of the book takes it; the other column takes the rest of a table of
/// the whole width. A table of the book without borders draws no lines.
#[test]
fn a_table_takes_the_widths_of_the_book_and_draws_its_lines_only() {
    let rows = vec![
        vec![cell("Lexy", 0), cell("I am afraid so.", 5)],
        vec![cell("Morell", 21), cell("Ha! ha!", 28)],
    ];
    let style = ryn_api::TableStyle {
        widths: vec![Some(Length::Percent(40.0)), None],
        rules: Some(false),
        width: Some(Length::Percent(100.0)),
        place: BlockPlace::Center,
        ..Default::default()
    };
    let grid = table_grid(&rows, &style, &config(), &FakeMeasure, 4.0);
    assert_eq!((grid.left, grid.widths.clone()), (0.0, vec![40.0, 60.0]));
    let layout = paginate(
        &chapter(vec![RenderBlock::Table {
            rows,
            headers: Vec::new(),
            style,
        }]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    assert!(page.rules.is_empty(), "{:?}", page.rules);
    let answer = page
        .lines
        .iter()
        .flat_map(|l| &l.fragments)
        .find(|f| f.text == "Ha!")
        .expect("the text of the second cell");
    // The padding of a browser, 0.1 em, after the column of 40 px.
    assert_eq!(answer.x, 41.0);
}

/// A column of a width of the book is at least as wide as its widest word, as in a
/// browser: the name of a speaker of a play does not break in a column of 20 %.
#[test]
fn a_column_of_a_width_is_at_least_as_wide_as_its_widest_word() {
    let rows = vec![
        vec![cell("WATCHMAN", 0), cell("I pray the gods.", 9)],
        vec![cell("CHORUS", 26), cell("Ten years.", 33)],
    ];
    let style = ryn_api::TableStyle {
        widths: vec![Some(Length::Percent(20.0)), None],
        rules: Some(false),
        width: Some(Length::Percent(100.0)),
        ..Default::default()
    };
    let grid = table_grid(&rows, &style, &config(), &FakeMeasure, 4.0);
    // "WATCHMAN" is 40 px, and 8 px of padding.
    assert_eq!(grid.widths, vec![48.0, 52.0]);
}

/// A word of two runs is one word in the width of its column: the name of a person of a
/// play of Standard Ebooks (`<abbr>Mrs.</abbr>&#160;Elvsted`) stays in its cell.
#[test]
fn a_word_of_two_runs_is_one_word_of_its_column() {
    let name = TextBlock {
        inlines: vec![
            styled("Mrs.", 0, plain()),
            styled("\u{a0}Elvsted", 4, plain()),
        ],
        ..paragraph("", 0)
    };
    let rows = vec![vec![vec![name], cell("Good morning.", 12)]];
    let style = ryn_api::TableStyle {
        widths: vec![Some(Length::Percent(20.0)), None],
        rules: Some(false),
        width: Some(Length::Percent(100.0)),
        ..Default::default()
    };
    let grid = table_grid(&rows, &style, &config(), &FakeMeasure, 4.0);
    // "Mrs. Elvsted" is 12 characters of 5 px, and 8 px of padding.
    assert_eq!(grid.widths, vec![68.0, 32.0]);
}

/// A word as wide as its line stays whole when the width of the line is a rounding below
/// the word: a column of a play exactly as wide as "Montmorency" (the width of the column
/// less its padding and margins) does not break the name before its last letter.
#[test]
fn a_word_as_wide_as_its_line_stays_whole() {
    let name = TextBlock {
        inlines: vec![styled("Montmorency", 0, plain())],
        ..paragraph("", 0)
    };
    // 11 characters of 5 px, and the width of the line 0.00001 px less.
    let lines = layout_block(&name, 0.0, 55.0 - 1e-5, &config(), &FakeMeasure);
    assert_eq!(lines.len(), 1);
    let lines = layout_block(&name, 0.0, 54.0, &config(), &FakeMeasure);
    assert_eq!(lines.len(), 2);
}

/// The lines of a box as wide as its text keep their indents: the box fits each line with
/// its indent, so a deep step of a shaped poem (the tail of the mouse in Alice) stays one
/// em right of the step before it, not at the indent of the step before it.
#[test]
fn the_deep_lines_of_a_box_as_wide_as_its_text_keep_their_indents() {
    let step = |text: &str, margin: f32| {
        RenderBlock::Text(TextBlock {
            margin_left: margin,
            text_indent: -1.0,
            shrink: Some(1),
            ..paragraph(text, 0)
        })
    };
    let layout = paginate(
        &chapter(vec![step("nothing", 4.5), step("For", 5.5)]),
        &config(),
        &FakeMeasure,
    );
    let lines = &layout.pages[0].lines;
    // "nothing" at 4.5 em less 1 em, "For" 1 em further.
    assert_eq!(
        (lines[0].fragments[0].x, lines[1].fragments[0].x),
        (35.0, 45.0)
    );
}

/// An address in small capitals that is wider than its line breaks after a "/" or a "-"
/// of an earlier fragment of the word, as a browser does: the small capitals make a
/// fragment of each run of lower-case letters, and the "/" is a fragment of its own. The
/// link of the colophon of Standard Ebooks does not break between two letters.
#[test]
fn an_address_in_small_capitals_breaks_after_its_slash() {
    let caps = RunStyle {
        small_caps: true,
        no_hyphenation: true,
        ..plain()
    };
    let block = TextBlock {
        inlines: vec![styled("ebooks/aeschylus/the-eumenides", 0, caps)],
        ..paragraph("", 0)
    };
    let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
    let texts: Vec<String> = lines
        .iter()
        .map(|l| l.fragments.iter().map(|f| f.text.as_str()).collect())
        .collect();
    assert!(texts.len() > 1, "{texts:?}");
    for text in &texts[..texts.len() - 1] {
        assert!(text.ends_with(['/', '-']), "{texts:?}");
    }
}

/// The last line of a block takes `TextBlock::align_last`: a justified dedication of
/// `text-align-last: justify` fills its last line too, and a footer of `center` centres it.
/// A block without it leaves the last line of a justified block at the start.
#[test]
fn the_last_line_of_a_block_takes_its_own_alignment() {
    let lines_of = |last: Option<TextAlignment>| {
        let block = TextBlock {
            align: TextAlignment::Justify,
            align_last: last,
            ..paragraph("aaaa bbbb cccc dddd eeee ffff gggg", 0)
        };
        layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure)
    };
    let edges = |line: &Line| {
        let first = &line.fragments[0];
        let last = line.fragments.last().expect("a word");
        (first.x, last.x + last.width)
    };
    let start = lines_of(None);
    assert_eq!(edges(&start[1]), (0.0, 70.0));
    let centred = lines_of(Some(TextAlignment::Center));
    assert_eq!(edges(&centred[1]), (15.0, 85.0));
    let justified = lines_of(Some(TextAlignment::Justify));
    assert_eq!(edges(&justified[1]), (0.0, 100.0));
}

/// Without widths of the book, a column takes the room that its text needs: a column of a
/// short word stays narrow, and a table of short text is narrower than the page, in its
/// place.
#[test]
fn a_column_takes_the_room_of_its_text() {
    let style = ryn_api::TableStyle {
        rules: Some(true),
        ..Default::default()
    };
    let long = vec![vec![
        cell("1.", 0),
        cell("one two three four five six seven", 3),
    ]];
    let grid = table_grid(&long, &style, &config(), &FakeMeasure, 2.0);
    // "1." is 10 px and 4 px of padding; the other column takes the rest.
    assert_eq!(grid.widths, vec![14.0, 86.0]);
    let short = vec![vec![cell("a", 0), cell("bb", 2)]];
    let centred = ryn_api::TableStyle {
        place: BlockPlace::Center,
        ..style.clone()
    };
    let grid = table_grid(&short, &centred, &config(), &FakeMeasure, 2.0);
    assert_eq!(grid.widths, vec![9.0, 14.0]);
    assert_eq!(grid.left, (100.0 - 23.0) / 2.0);
    // A table without a style of the book keeps the equal columns of the reader.
    let old = table_grid(&long, &Default::default(), &config(), &FakeMeasure, 2.0);
    assert_eq!(old.widths, vec![50.0, 50.0]);
}

/// A cell of two columns takes both; a `colspan` past the most columns of a table stays in
/// the table.
#[test]
fn a_cell_of_two_columns_takes_both() {
    let rows = vec![vec![cell("Title", 0)], vec![cell("a", 6), cell("b", 8)]];
    let style = ryn_api::TableStyle {
        spans: vec![vec![2], vec![1, 1]],
        rules: Some(true),
        width: Some(Length::Percent(100.0)),
        ..Default::default()
    };
    let grid = table_grid(&rows, &style, &config(), &FakeMeasure, 2.0);
    assert_eq!(grid.cell(0, 0), (0.0, 100.0));
    assert_eq!(grid.cell(1, 1).0, grid.widths[0]);
    let huge = ryn_api::TableStyle {
        spans: vec![vec![u32::MAX, u32::MAX]],
        rules: Some(true),
        ..Default::default()
    };
    let grid = table_grid(
        &[vec![cell("a", 0), cell("b", 2)]],
        &huge,
        &config(),
        &FakeMeasure,
        2.0,
    );
    assert_eq!(grid.widths.len(), MAX_COLUMNS);
}

/// The blocks of one border of the book (a box of a note) draw a box: the top line above
/// the first block, the bottom line below the last, and the sides along both, joined.
#[test]
fn the_blocks_of_a_border_draw_a_box() {
    let side = ryn_api::BlockBorder {
        left: true,
        right: true,
        ..Default::default()
    };
    let first = TextBlock {
        margin_left: 1.0,
        margin_right: 1.0,
        border: ryn_api::BlockBorder { top: true, ..side },
        ..paragraph("One.", 0)
    };
    let last = TextBlock {
        margin_left: 1.0,
        margin_right: 1.0,
        space_before: 1.0,
        border: ryn_api::BlockBorder {
            bottom: true,
            ..side
        },
        ..paragraph("Two.", 5)
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(first), RenderBlock::Text(last)]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    let rules: Vec<(f32, f32, f32, f32)> = page
        .rules
        .iter()
        .map(|r| (r.x, r.y, r.width, r.height))
        .collect();
    // Lines of 15 px; the box is 5 px left of the text (at 10 px) and right of its column
    // (at 90 px), 2.5 px above the first line and below the last.
    let (one, two) = (&page.lines[0], &page.lines[1]);
    assert_eq!(one.top, 2.5);
    assert_eq!(
        rules,
        vec![
            // At the top of the page, the top line is at its top, and the first line is
            // the gap below it.
            (5.0, 0.0, 90.0, 1.0),
            (5.0, 0.0, 1.0, one.top + one.height),
            (94.0, 0.0, 1.0, one.top + one.height),
            (5.0, two.top + 15.0 + 2.5, 90.0, 1.0),
            (
                5.0,
                one.top + one.height,
                1.0,
                two.top + 17.5 - one.top - one.height
            ),
            (
                94.0,
                one.top + one.height,
                1.0,
                two.top + 17.5 - one.top - one.height
            ),
        ]
    );
}

/// The label of a note that floats left starts its line beside the text of the note, as the
/// notes of a TEI book show; the page goes on below the taller of the two.
#[test]
fn a_floated_label_is_beside_the_next_block() {
    let label = TextBlock {
        float: Some(BlockPlace::Start),
        width: Some(Length::Em(3.0)),
        align: TextAlignment::End,
        ..paragraph("12", 0)
    };
    let note = TextBlock {
        margin_left: 5.0,
        ..paragraph("The text of the note.", 3)
    };
    let after = paragraph("After.", 25);
    let layout = paginate(
        &chapter(vec![
            RenderBlock::Text(label),
            RenderBlock::Text(note),
            RenderBlock::Text(after),
        ]),
        &config(),
        &FakeMeasure,
    );
    let lines = &layout.pages[0].lines;
    let top = |text: &str| {
        lines
            .iter()
            .find(|l| l.fragments.iter().any(|f| f.text == text))
            .map(|l| (l.top, l.fragments[0].x))
            .unwrap_or_else(|| panic!("no line of {text}"))
    };
    assert_eq!(top("12").0, top("The").0);
    // The note keeps its own margin of 50 px: the 4 em of the label and its gap reach
    // 45 px.
    assert_eq!(top("The").1, 50.0);
    assert!(top("After.").0 > top("The").0);
}

/// The caption of a picture that floats right is under the picture at the right, and the
/// next paragraph starts under the caption: no text is drawn over another.
#[test]
fn the_caption_of_a_floating_picture_is_under_it_and_the_text_goes_on_below() {
    let picture = ImageBlock {
        path: "a.png".into(),
        width: Some(40),
        height: Some(40),
        place: Some(BlockPlace::End),
        ..ImageBlock::default()
    };
    let caption = TextBlock {
        float: Some(BlockPlace::End),
        width: Some(Length::Em(5.0)),
        align: TextAlignment::Center,
        ..paragraph("Curiouser", 0)
    };
    let next = paragraph("After a time.", 9);
    let layout = paginate(
        &chapter(vec![
            RenderBlock::Image(picture),
            RenderBlock::Text(caption),
            RenderBlock::Text(next),
        ]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    let picture = page.images[0].rect;
    let line = |text: &str| {
        page.lines
            .iter()
            .find(|l| l.fragments.iter().any(|f| f.text == text))
            .unwrap_or_else(|| panic!("no line of {text}"))
    };
    let caption = line("Curiouser");
    // The caption is at the right, under the picture.
    assert!(caption.fragments[0].x >= config().width - 50.0);
    assert!(caption.top >= picture.y + picture.height);
    // The next paragraph is under the caption.
    let next = line("After");
    assert!(next.top >= caption.top + caption.height);
}

/// The blocks of an element as wide as its text (`TextBlock::shrink`) share one column, as
/// wide as their widest line, in their place: an epigraph is centred as one box, and its
/// lines start at one left edge.
#[test]
fn the_blocks_of_a_shrink_group_share_one_column() {
    let line = |text: &str, start: u32| TextBlock {
        shrink: Some(1),
        place: BlockPlace::Center,
        ..paragraph(text, start)
    };
    let layout = paginate(
        &chapter(vec![
            // 8 and 15 characters: 40 px and 75 px.
            RenderBlock::Text(line("Line one", 0)),
            RenderBlock::Text(line("Line two longer", 9)),
            RenderBlock::Text(paragraph("After", 25)),
        ]),
        &config(),
        &FakeMeasure,
    );
    let lines = &layout.pages[0].lines;
    let x = |text: &str| {
        lines
            .iter()
            .flat_map(|l| &l.fragments)
            .find(|f| f.text == text)
            .map(|f| f.x)
            .unwrap_or_else(|| panic!("no fragment {text}"))
    };
    // A column of 76 px (75 px and 1 px of slack) in 100 px: 12 px at each side.
    assert_eq!(x("Line"), 12.0);
    assert_eq!(lines[1].fragments[0].x, 12.0);
    assert_eq!(x("longer") + 30.0, 12.0 + 75.0);
    assert_eq!(x("After"), 0.0);
}

/// The marker of a block deeper in its list item (`TextBlock::marker_indent`) goes before
/// the item, not before the block.
#[test]
fn a_marker_goes_before_its_list_item() {
    let quote = TextBlock {
        margin_left: 4.0,
        marker: Some("1.".into()),
        marker_indent: Some(2.0),
        ..paragraph("Verse", 0)
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(quote)]),
        &config(),
        &FakeMeasure,
    );
    let marker = layout.pages[0].lines[0].marker.as_ref().expect("a marker");
    // The item starts at 20 px; "1." is 10 px, and 5 px of gap.
    assert_eq!(marker.x, 5.0);
    assert_eq!(layout.pages[0].lines[0].fragments[0].x, 40.0);
}

/// The blocks of a cell keep the space between them (`p + p { margin-top: 1em }` of the
/// stanzas of a song in a play), and the space before the first and after the last (the
/// padding of the cell), as in a browser.
#[test]
fn the_blocks_of_a_cell_keep_the_space_between_them() {
    let stanza = TextBlock {
        space_before: 1.0,
        ..paragraph("Two", 4)
    };
    let rows = vec![vec![
        vec![
            TextBlock {
                space_before: 2.0,
                ..paragraph("One", 0)
            },
            stanza,
        ],
        cell("Side", 8),
    ]];
    let style = ryn_api::TableStyle {
        rules: Some(false),
        ..Default::default()
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Table {
            rows,
            headers: Vec::new(),
            style,
        }]),
        &config(),
        &FakeMeasure,
    );
    let top = |text: &str| {
        layout.pages[0]
            .lines
            .iter()
            .find(|l| l.fragments.iter().any(|f| f.text == text))
            .map(|l| l.top)
            .unwrap_or_else(|| panic!("no line of {text}"))
    };
    // The 2 em before the first block of the cell.
    assert_eq!(top("One") - top("Side"), 20.0);
    // A line of 15 px, then 10 px of space.
    assert_eq!(top("Two") - top("One"), 25.0);
}

/// A table takes its margins (`TableStyle::margins`): it is between them, and a width in
/// percent is of the room between them.
#[test]
fn a_table_is_between_its_margins() {
    let rows = vec![vec![cell("a", 0), cell("b", 2)]];
    let style = ryn_api::TableStyle {
        widths: vec![Some(Length::Percent(50.0)), None],
        rules: Some(false),
        width: Some(Length::Percent(100.0)),
        margins: Some([2.0, 2.0]),
        ..Default::default()
    };
    let grid = table_grid(&rows, &style, &config(), &FakeMeasure, 2.0);
    assert_eq!((grid.left, grid.widths.clone()), (20.0, vec![30.0, 30.0]));
    // Margins wider than the page keep 4 em for the table.
    let huge = ryn_api::TableStyle {
        margins: Some([16.0, 16.0]),
        ..style
    };
    let grid = table_grid(&rows, &huge, &config(), &FakeMeasure, 2.0);
    assert_eq!((grid.left, grid.width()), (60.0, 40.0));
}

/// The cells of the rows under a cell of two rows (`rowspan`) skip its column: the
/// second row of a header stays under its header.
#[test]
fn the_cells_under_a_cell_of_two_rows_skip_its_column() {
    let rows = vec![
        vec![cell("Borough", 0), cell("Number", 8)],
        vec![cell("Men", 15), cell("Women", 19)],
        vec![cell("A", 25), cell("1", 27), cell("2", 29)],
    ];
    let style = ryn_api::TableStyle {
        spans: vec![vec![1, 2], vec![1, 1], vec![1, 1, 1]],
        row_spans: vec![vec![2, 1], vec![1, 1], vec![1, 1, 1]],
        rules: Some(true),
        ..Default::default()
    };
    let grid = table_grid(&rows, &style, &config(), &FakeMeasure, 2.0);
    assert_eq!(grid.cells[1], vec![(1, 1), (2, 1)]);
    assert_eq!(grid.cells[2], vec![(0, 1), (1, 1), (2, 1)]);
}

/// A cell of `vertical-align: middle` (`TableStyle::middles`) is centred in the height
/// of its row.
#[test]
fn a_middle_cell_is_centred_in_its_row() {
    let rows = vec![vec![
        cell("FURIES", 0),
        vec![
            paragraph("One", 7),
            paragraph("Two", 11),
            paragraph("Three", 15),
        ],
    ]];
    let style = ryn_api::TableStyle {
        middles: vec![vec![true, false]],
        rules: Some(false),
        ..Default::default()
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Table {
            rows,
            headers: Vec::new(),
            style,
        }]),
        &config(),
        &FakeMeasure,
    );
    let top = |text: &str| {
        layout.pages[0]
            .lines
            .iter()
            .find(|l| l.fragments.iter().any(|f| f.text == text))
            .map(|l| l.top)
            .unwrap_or_else(|| panic!("no line of {text}"))
    };
    // Three lines of 15 px: the one line of the persona is beside the second.
    assert_eq!(top("FURIES"), top("Two"));
}

/// A raised run (`RunStyle::drop`) ends its line, and the text after it starts on the
/// next line where the run ends: the dropped line of a poem.
#[test]
fn the_text_after_a_raised_run_starts_where_the_run_ends() {
    let raised = RunStyle {
        drop: true,
        ..plain()
    };
    let block = TextBlock {
        inlines: vec![styled("Half one", 0, raised), styled(" two", 8, plain())],
        ..paragraph("", 0)
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let lines = &layout.pages[0].lines;
    assert_eq!(lines.len(), 2);
    let texts: Vec<&str> = lines[0].fragments.iter().map(|f| f.text.as_str()).collect();
    assert_eq!(texts, vec!["Half", "one"]);
    // "Half one" is 40 px.
    assert_eq!(
        (lines[1].fragments[0].text.as_str(), lines[1].fragments[0].x),
        ("two", 40.0)
    );
}

/// A picture takes the space above it of the book (`ImageBlock::space_before`).
#[test]
fn a_picture_takes_its_space_before() {
    let picture = |space_before| ImageBlock {
        path: "a.png".into(),
        width: Some(40),
        height: Some(40),
        space_before,
        ..ImageBlock::default()
    };
    let gap = |space_before| {
        let layout = paginate(
            &chapter(vec![
                RenderBlock::Text(paragraph("Above", 0)),
                RenderBlock::Image(picture(space_before)),
            ]),
            &config(),
            &FakeMeasure,
        );
        let page = &layout.pages[0];
        page.images[0].rect.y - (page.lines[0].top + page.lines[0].height)
    };
    assert_eq!(gap(None), 6.0);
    assert_eq!(gap(Some(3.0)), 30.0);
}

/// The widths of the text of a box (a cell, an element as wide as its text) are the
/// widths that the reader shows: a word breaks after its hyphen, small capitals take
/// their own size, and a first line that hangs left of its margin starts there.
#[test]
fn the_widths_of_a_box_are_the_widths_that_the_reader_shows() {
    let hyphen = paragraph("CROSS-EXAMINED", 0);
    assert_eq!(
        cell_text_widths(&[hyphen], &config(), &FakeMeasure),
        (40.0, 70.0)
    );
    let small = TextBlock {
        inlines: vec![styled(
            "To Her",
            0,
            RunStyle {
                small_caps: true,
                ..plain()
            },
        )],
        ..paragraph("", 0)
    };
    // "T", "H": 5 px each; "o", "e", "r" as capitals of 0.78 the size.
    let (_, widest) = cell_text_widths(&[small], &config(), &FakeMeasure);
    assert!((widest - (10.0 + 5.0 + 3.0 * 3.9)).abs() < 0.01, "{widest}");
    let hanging = TextBlock {
        margin_left: 1.0,
        text_indent: -1.0,
        ..paragraph("abc", 0)
    };
    assert_eq!(
        cell_text_widths(&[hanging], &config(), &FakeMeasure),
        (15.0, 15.0)
    );
}

/// A picture is between its margins (`ImageBlock::margins`): it fits the room between
/// them, in its centre.
#[test]
fn a_picture_is_between_its_margins() {
    let picture = ImageBlock {
        path: "a.png".into(),
        width: Some(400),
        height: Some(100),
        margins: Some([2.0, 2.0]),
        ..ImageBlock::default()
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Image(picture)]),
        &config(),
        &FakeMeasure,
    );
    let rect = layout.pages[0].images[0].rect;
    assert_eq!((rect.x, rect.width), (20.0, 60.0));
    assert!((rect.height - 15.0).abs() < 1e-3);
}

/// The top of the line of `text` on the first page of `layout`.
fn top_of(layout: &ChapterLayout, text: &str) -> f32 {
    layout.pages[0]
        .lines
        .iter()
        .find(|l| l.fragments.iter().any(|f| f.text == text))
        .map(|l| l.top)
        .unwrap_or_else(|| panic!("no line of {text}"))
}

/// The rows beside a cell of more rows (`rowspan`) share its height: each keeps the
/// height of its own text, and the tall cell runs beside all of them.
#[test]
fn the_rows_beside_a_cell_of_more_rows_keep_their_heights() {
    let rows = vec![
        vec![
            vec![
                paragraph("One", 0),
                paragraph("Two", 4),
                paragraph("Three", 8),
            ],
            cell("5", 14),
        ],
        vec![cell("6", 16)],
        vec![cell("7", 18)],
        vec![cell("8", 20), cell("9", 22)],
    ];
    let style = ryn_api::TableStyle {
        row_spans: vec![vec![3, 1], vec![1], vec![1], vec![1, 1]],
        rules: Some(false),
        ..Default::default()
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Table {
            rows,
            headers: Vec::new(),
            style,
        }]),
        &config(),
        &FakeMeasure,
    );
    // Rows of one line of 15 px and a padding of 1 px above and below.
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    assert!(near(top_of(&layout, "6") - top_of(&layout, "5"), 17.0));
    assert!(near(top_of(&layout, "7") - top_of(&layout, "6"), 17.0));
    assert!(near(top_of(&layout, "One"), top_of(&layout, "5")));
    // The three lines of the tall cell (45 px) fit in the three rows (51 px).
    assert!(near(top_of(&layout, "8") - top_of(&layout, "7"), 17.0));
}

/// A cell of more rows that is taller than its rows makes the last of them taller.
#[test]
fn a_cell_taller_than_its_rows_makes_its_last_row_taller() {
    let rows = vec![
        vec![
            vec![
                paragraph("One", 0),
                paragraph("Two", 4),
                paragraph("Three", 8),
            ],
            cell("5", 14),
        ],
        vec![cell("6", 16)],
        vec![cell("8", 20), cell("9", 22)],
    ];
    let style = ryn_api::TableStyle {
        row_spans: vec![vec![2, 1], vec![1], vec![1, 1]],
        rules: Some(false),
        ..Default::default()
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Table {
            rows,
            headers: Vec::new(),
            style,
        }]),
        &config(),
        &FakeMeasure,
    );
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    assert!(near(top_of(&layout, "6") - top_of(&layout, "5"), 17.0));
    // The rows of the tall cell end below its 45 px and its padding.
    assert!(near(top_of(&layout, "8") - top_of(&layout, "One"), 47.0));
}

/// The lines of a table are the sides of its cells that have a border
/// (`TableStyle::edges`) and the sides of the table (`TableStyle::frame`), not a line
/// above and below each row.
#[test]
fn a_table_draws_the_edges_of_its_cells_and_its_frame() {
    let rows = vec![vec![cell("Lexy", 0), cell("Ha!", 5)]];
    let edges = ryn_api::TableStyle {
        edges: vec![vec![0, ryn_api::TableStyle::TOP]],
        rules: Some(true),
        ..Default::default()
    };
    let table = |style: &ryn_api::TableStyle| {
        paginate(
            &chapter(vec![RenderBlock::Table {
                rows: rows.clone(),
                headers: Vec::new(),
                style: style.clone(),
            }]),
            &config(),
            &FakeMeasure,
        )
    };
    let grid = table_grid(&rows, &edges, &config(), &FakeMeasure, 1.0);
    let (x, width) = grid.cell(0, 1);
    let rules = table(&edges).pages[0].rules.clone();
    assert_eq!(rules.len(), 1, "{rules:?}");
    assert_eq!(
        (rules[0].x, rules[0].width, rules[0].height),
        (x, width, 1.0)
    );

    let frame = ryn_api::TableStyle {
        frame: 0b1111,
        rules: Some(true),
        ..Default::default()
    };
    let rules = table(&frame).pages[0].rules.clone();
    let row_top = top_of(&table(&frame), "Lexy") - 1.0;
    let mut sides: Vec<(f32, f32, f32, f32)> = rules
        .iter()
        .map(|r| (r.x, r.y - row_top, r.width, r.height))
        .collect();
    sides.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let grid = table_grid(&rows, &frame, &config(), &FakeMeasure, 1.0);
    let (left, right) = (grid.left, grid.left + grid.width());
    let mut expected = vec![
        (left, 0.0, grid.width(), 1.0),
        (left, 17.0, grid.width(), 1.0),
        (left, 0.0, 1.0, 17.0),
        (right - 1.0, 0.0, 1.0, 17.0),
    ];
    expected.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(sides, expected);
}

/// A table whose cells have a padding of the book (`TableStyle::padded`) adds no padding
/// of its own: the padding of the book replaces the small padding of a browser.
#[test]
fn a_cell_of_a_padding_of_the_book_has_no_other_padding() {
    let rows = vec![vec![cell("One", 0)], vec![cell("Two", 4)]];
    let style = ryn_api::TableStyle {
        padded: true,
        rules: Some(false),
        ..Default::default()
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Table {
            rows,
            headers: Vec::new(),
            style,
        }]),
        &config(),
        &FakeMeasure,
    );
    assert_eq!(top_of(&layout, "Two") - top_of(&layout, "One"), 15.0);
}

/// The empty lines of `br` elements between two blocks (`TextBlock::lines_before`) are
/// above the block: each is one line of the text.
#[test]
fn the_empty_lines_before_a_block_are_above_it() {
    let with = TextBlock {
        lines_before: 2,
        ..paragraph("Two", 4)
    };
    let layout = paginate(
        &chapter(vec![
            RenderBlock::Text(paragraph("One", 0)),
            RenderBlock::Text(paragraph("Mid", 8)),
            RenderBlock::Text(with),
        ]),
        &config(),
        &FakeMeasure,
    );
    let gap = top_of(&layout, "Mid") - top_of(&layout, "One");
    assert_eq!(top_of(&layout, "Two") - top_of(&layout, "Mid"), gap + 30.0);
}

/// The space of a table of the book (`TableStyle::space`) replaces the space of the reader
/// around it: two tables of a margin of 1.5 em are 1.5 em apart.
#[test]
fn the_space_of_a_table_is_its_margin() {
    let style = ryn_api::TableStyle {
        rules: Some(false),
        space: Some([1.5, 1.5]),
        ..Default::default()
    };
    let table = |text: &str, start: u32| RenderBlock::Table {
        rows: vec![vec![cell(text, start)]],
        headers: Vec::new(),
        style: style.clone(),
    };
    let layout = paginate(
        &chapter(vec![table("One", 0), table("Two", 4)]),
        &config(),
        &FakeMeasure,
    );
    // A row of one line of 15 px and a padding of 1 px above and below, then 15 px.
    assert_eq!(top_of(&layout, "Two") - top_of(&layout, "One"), 17.0 + 15.0);
}

/// A block of no text with a marker (the markers of empty items of a list) is one line with
/// its marker.
#[test]
fn a_marker_of_an_empty_item_has_its_line() {
    let empty = TextBlock {
        marker: Some("G. J. H.".into()),
        ..paragraph("", 4)
    };
    let layout = paginate(
        &chapter(vec![
            RenderBlock::Text(paragraph("One", 0)),
            RenderBlock::Text(empty),
            RenderBlock::Text(paragraph("Two", 4)),
        ]),
        &config(),
        &FakeMeasure,
    );
    let lines = &layout.pages[0].lines;
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert_eq!(
        lines[1].marker.as_ref().map(|m| m.text.as_str()),
        Some("G. J. H.")
    );
}

/// A run of an overline (`RunStyle::overline`) gives fragments with a line over the text.
#[test]
fn an_overline_reaches_the_fragments() {
    let mut block = paragraph("T ", 0);
    block.inlines.push(styled(
        "X",
        2,
        RunStyle {
            overline: true,
            ..plain()
        },
    ));
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let lines: Vec<(String, bool)> = layout.pages[0].lines[0]
        .fragments
        .iter()
        .map(|f| (f.text.clone(), f.overline))
        .collect();
    assert_eq!(lines, vec![("T".to_owned(), false), ("X".to_owned(), true)]);
}

/// The line under the words of one underlined run goes on over the spaces between them, as
/// in a browser: a link of the contents has one line. The space before an underlined word
/// of another run has no line.
#[test]
fn the_line_under_a_run_goes_over_its_spaces() {
    let mut block = paragraph("See ", 0);
    let underline = RunStyle {
        underline: true,
        ..plain()
    };
    block.inlines.push(styled("one two", 4, underline));
    block.inlines.push(styled(" end", 11, plain()));
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let line = &layout.pages[0].lines[0];
    let gaps: Vec<(String, f32)> = (0..line.fragments.len())
        .map(|i| (line.fragments[i].text.clone(), line.rule_gap(i)))
        .collect();
    assert_eq!(
        gaps,
        vec![
            ("See".to_owned(), 0.0),
            ("one".to_owned(), 5.0),
            ("two".to_owned(), 0.0),
            ("end".to_owned(), 0.0)
        ]
    );
}

/// A break at the end of a block is an empty line: `ryn-reader` drops the last `br` of a
/// block, so a break that stays is a `br` before the last one (`D<br/><br/>`), an empty
/// line in a browser. A block whose words fill its last line has no empty line after it.
#[test]
fn a_break_at_the_end_of_a_block_is_an_empty_line() {
    let mut block = paragraph("D", 0);
    block.inlines.push(Inline::LineBreak);
    // 20 characters fill the line of 100 px.
    let full = paragraph("aaaaaaaaaaaaaaaaaaaa", 2);
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block), RenderBlock::Text(full)]),
        &config(),
        &FakeMeasure,
    );
    let lines: Vec<String> = layout.pages[0]
        .lines
        .iter()
        .map(|l| l.fragments.iter().map(|f| f.text.as_str()).collect())
        .collect();
    assert_eq!(lines, vec!["D", "", "aaaaaaaaaaaaaaaaaaaa"]);
}

/// The empty lines of a block of no text (`<p><br/><br/></p>` before a picture) are space
/// above the next block: 4 empty lines of 15 px push the picture 60 px down.
#[test]
fn the_empty_lines_of_a_block_of_no_text_are_above_a_picture() {
    let picture = || {
        RenderBlock::Image(ImageBlock {
            path: "a.png".into(),
            width: Some(40),
            height: Some(40),
            ..ImageBlock::default()
        })
    };
    let top = |blank: Option<u32>| {
        let mut blocks = vec![RenderBlock::Text(paragraph("Above", 0))];
        if let Some(lines) = blank {
            blocks.push(RenderBlock::Text(TextBlock {
                lines_before: lines,
                ..paragraph("", 5)
            }));
        }
        blocks.push(picture());
        let layout = paginate(&chapter(blocks), &config(), &FakeMeasure);
        layout.pages[0].images[0].rect.y
    };
    assert_eq!(top(Some(4)) - top(None), 60.0);
}

/// A floating label keeps the width of the book, also below 4 em: the number of a note of
/// 3 em (`dt { float: left; width: 3em; text-align: right }`) ends at 3 em, and its note
/// text (`dd { margin-left: 4em }`) starts at 4 em, on the line of the number.
#[test]
fn a_floating_label_keeps_its_narrow_width() {
    let label = TextBlock {
        width: Some(Length::Em(3.0)),
        float: Some(BlockPlace::Start),
        align: TextAlignment::End,
        ..paragraph("1", 0)
    };
    let note = TextBlock {
        margin_left: 4.0,
        ..paragraph("The note text goes on.", 1)
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(label), RenderBlock::Text(note)]),
        &config(),
        &FakeMeasure,
    );
    let placed: Vec<(String, f32, f32)> = layout.pages[0]
        .lines
        .iter()
        .flat_map(|l| {
            l.fragments
                .iter()
                .map(move |f| (f.text.clone(), f.x + f.width, l.top))
        })
        .collect();
    let at = |t: &str| {
        placed
            .iter()
            .find(|(text, _, _)| text == t)
            .cloned()
            .unwrap()
    };
    // The number ends at 30 px (3 em of 10 px).
    assert_eq!(at("1").1, 30.0);
    // The note starts at 40 px (4 em), on the line of the number, and its next lines too.
    assert_eq!(at("The").1 - 15.0, 40.0);
    assert_eq!(at("The").2, at("1").2);
    assert_eq!(at("text").1 - 20.0, 40.0);
}

/// The lines of a box are its padding away from its text (`BlockBorder::pad_top`,
/// `pad_bottom`); a box without a padding keeps the small gap of the reader (0.25 em).
#[test]
fn the_lines_of_a_box_are_outside_its_padding() {
    let lines_of = |pad: f32| {
        let block = TextBlock {
            space_before: 3.0,
            space_after: 3.0,
            border: ryn_api::BlockBorder {
                top: true,
                bottom: true,
                pad_top: pad,
                pad_bottom: pad,
                ..Default::default()
            },
            ..paragraph("text", 5)
        };
        let first = TextBlock {
            ..paragraph("above", 0)
        };
        let layout = paginate(
            &chapter(vec![RenderBlock::Text(first), RenderBlock::Text(block)]),
            &config(),
            &FakeMeasure,
        );
        let page = &layout.pages[0];
        let line = &page.lines[1];
        let mut across: Vec<f32> = page
            .rules
            .iter()
            .filter(|r| r.height == 1.0)
            .map(|r| r.y)
            .collect();
        across.sort_by(f32::total_cmp);
        (line.top, line.top + line.height, across)
    };
    let (top, bottom, across) = lines_of(1.0);
    assert_eq!(across, vec![top - 10.0, bottom + 10.0]);
    let (top, bottom, across) = lines_of(0.0);
    assert_eq!(across, vec![top - 2.5, bottom + 2.5]);
}

/// A box at the top of a page keeps the space inside its top line: the line is at the top
/// of the page, and the text is its padding (else the small gap of the reader) below it.
/// The margins outside the box go, as for each block at the top of a page.
#[test]
fn a_box_at_the_top_of_a_page_keeps_the_space_inside_its_line() {
    let lines_of = |pad: f32| {
        let block = TextBlock {
            space_before: 4.5,
            border: ryn_api::BlockBorder {
                top: true,
                pad_top: pad,
                ..Default::default()
            },
            ..paragraph("text", 5)
        };
        let layout = paginate(
            &chapter(vec![RenderBlock::Text(block)]),
            &config(),
            &FakeMeasure,
        );
        let page = &layout.pages[0];
        let rule = page.rules.iter().find(|r| r.height == 1.0).map(|r| r.y);
        (page.lines[0].top, rule)
    };
    assert_eq!(lines_of(1.5), (15.0, Some(0.0)));
    assert_eq!(lines_of(0.0), (2.5, Some(0.0)));
}

/// A box whose first line goes to the next page keeps the space inside its top line there
/// too: the line of the last block of a playbill is at the top of the new page, and its text
/// is its padding below the line.
#[test]
fn a_box_that_starts_a_new_page_keeps_the_space_inside_its_line() {
    let above = (0..12).map(|i| RenderBlock::Text(paragraph("line", i * 5)));
    let boxed = RenderBlock::Text(TextBlock {
        space_before: 2.0,
        border: ryn_api::BlockBorder {
            top: true,
            pad_top: 1.0,
            ..Default::default()
        },
        ..paragraph("theater", 100)
    });
    let layout = paginate(
        &chapter(above.chain([boxed]).collect()),
        &config(),
        &FakeMeasure,
    );
    let page = layout.pages.last().expect("a page");
    let rule = page.rules.iter().find(|r| r.height == 1.0).map(|r| r.y);
    assert_eq!((page.lines[0].top, rule), (10.0, Some(0.0)));
}

/// A box of lines at its top and its bottom only (a playbill between two rules) has lines
/// as wide as the box, not 0.5 em wider on each side: the room beside the text is for a
/// box with lines at its sides.
#[test]
fn the_lines_of_a_box_without_sides_are_as_wide_as_the_box() {
    let lines_of = |sides: bool| {
        let block = TextBlock {
            margin_left: 2.0,
            margin_right: 2.0,
            border: ryn_api::BlockBorder {
                top: true,
                bottom: true,
                left: sides,
                right: sides,
                ..Default::default()
            },
            ..paragraph("text", 0)
        };
        let layout = paginate(
            &chapter(vec![RenderBlock::Text(block)]),
            &config(),
            &FakeMeasure,
        );
        let rule = layout.pages[0].rules[0];
        (rule.x, rule.x + rule.width)
    };
    assert_eq!(lines_of(false), (20.0, 80.0));
    assert_eq!(lines_of(true), (15.0, 85.0));
}

/// The left line of a box is at the edge of the box (`BlockBorder::left_at`) for each of its
/// blocks, also for a block of a larger margin: one straight line, not a step.
#[test]
fn the_left_line_of_a_box_is_at_its_edge() {
    let side = ryn_api::BlockBorder {
        left: true,
        left_at: Some(1.0),
        ..Default::default()
    };
    let first = TextBlock {
        margin_left: 2.0,
        border: ryn_api::BlockBorder { top: true, ..side },
        ..paragraph("One.", 0)
    };
    let last = TextBlock {
        margin_left: 4.0,
        border: ryn_api::BlockBorder {
            bottom: true,
            ..side
        },
        ..paragraph("Two.", 5)
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(first), RenderBlock::Text(last)]),
        &config(),
        &FakeMeasure,
    );
    // The lines at a side: 1 px wide. Both are at 10 px (1 em).
    let sides: Vec<f32> = layout.pages[0]
        .rules
        .iter()
        .filter(|r| r.width == 1.0)
        .map(|r| r.x)
        .collect();
    assert_eq!(sides, vec![10.0, 10.0]);
}

/// `hyphens: none` of a book (`RunStyle::no_hyphenation`): a long word of the run goes
/// whole to the next line in a hyphenated book, and still breaks after its own hyphen.
#[test]
fn a_run_without_hyphenation_keeps_its_words_whole() {
    let hyphenated = LayoutConfig {
        hyphenate: true,
        ..config()
    };
    let block = paragraph("aaaa bbbb incongruities ccc", 0);
    let lines = layout_block(&block, 0.0, 100.0, &hyphenated, &FakeMeasure);
    assert!(lines[0].hyphen.is_some(), "the reader hyphenates the word");
    let whole = RunStyle {
        no_hyphenation: true,
        ..plain()
    };
    let block = TextBlock {
        inlines: vec![
            styled("aaaa bbbb ", 0, plain()),
            styled("incongruities ccc", 10, whole),
        ],
        ..block
    };
    let lines = layout_block(&block, 0.0, 100.0, &hyphenated, &FakeMeasure);
    let texts: Vec<String> = lines
        .iter()
        .map(|l| l.fragments.iter().map(|f| f.text.as_str()).collect())
        .collect();
    assert_eq!(texts[0], "aaaabbbb");
    assert!(lines.iter().all(|l| l.hyphen.is_none()));
    assert!(texts[1].starts_with("incongruities"));
    let block = TextBlock {
        inlines: vec![styled("aaaa bbbb heart-beats", 0, whole)],
        ..paragraph("", 0)
    };
    let lines = layout_block(&block, 0.0, 100.0, &hyphenated, &FakeMeasure);
    assert!(lines[0].fragments.last().unwrap().text.ends_with("heart-"));
}

/// A page ends below a float, also if the text beside the float goes on to the next page:
/// in the view Scroll, the pages stand edge to edge, and the last line of a shoulder note
/// of three small lines beside a paragraph of tall lines stays on its page.
#[test]
fn a_page_ends_below_the_float_beside_its_last_text() {
    let mut blocks: Vec<RenderBlock> = (0..10)
        .map(|i| RenderBlock::Text(paragraph("line", i * 5)))
        .collect();
    // Three lines of 15 px from y 150: the float ends at 195.
    blocks.push(RenderBlock::Text(TextBlock {
        width: Some(Length::Em(3.0)),
        float: Some(BlockPlace::End),
        ..paragraph("aaaa bbbb cccc", 50)
    }));
    // Lines of 30 px beside it: the second line (180 to 210) goes to the next page.
    blocks.push(RenderBlock::Text(TextBlock {
        scale: 2.0,
        ..paragraph("xxxx yyyy zzzz", 65)
    }));
    let layout = paginate(&chapter(blocks), &config(), &FakeMeasure);
    let first = &layout.pages[0];
    let float_end = first
        .lines
        .iter()
        .filter(|l| l.fragments.iter().any(|f| f.text == "cccc"))
        .map(|l| l.top + l.height)
        .next()
        .expect("the last line of the float is on the first page");
    assert_eq!(float_end, 195.0);
    assert!(first.height >= float_end, "page height {}", first.height);
    assert!(layout.pages.len() > 1);
}

/// A float at the top of a page keeps the next block beside it when the layout goes a part
/// at a time: the [`Paginator`] finishes the pages before the page of the float, and the
/// float still knows its page.
#[test]
fn a_paginator_keeps_the_block_beside_a_float_of_a_later_page() {
    let mut blocks: Vec<RenderBlock> = (0..13)
        .map(|i| RenderBlock::Text(paragraph("line", i * 5)))
        .collect();
    blocks.push(RenderBlock::Text(TextBlock {
        width: Some(Length::Em(3.0)),
        float: Some(BlockPlace::Start),
        ..paragraph("NOTE", 65)
    }));
    blocks.push(RenderBlock::Text(paragraph("The note text.", 70)));
    let chapter = std::sync::Arc::new(chapter(blocks));
    let whole = paginate(&chapter, &config(), &FakeMeasure);
    let mut paginator = Paginator::new(chapter.clone(), config());
    paginator.advance(&FakeMeasure, Need::All, None);
    let parts = paginator.layout();
    let place = |layout: &ChapterLayout| {
        layout
            .pages
            .iter()
            .enumerate()
            .flat_map(|(page, p)| p.lines.iter().map(move |l| (page, l)))
            .find_map(|(page, l)| {
                let f = l.fragments.first()?;
                (f.text == "The").then_some((page, f.x, l.top))
            })
            .expect("the note text")
    };
    // The note text starts beside the number, at the top of the second page.
    assert_eq!(place(&whole), (1, 35.0, 0.0));
    assert_eq!(place(&parts), place(&whole));
}

/// The sides of a box of a border go on beside a table in the box, and the bottom line of
/// the box is under the table at its end.
#[test]
fn the_lines_of_a_box_go_around_its_table() {
    let side = ryn_api::BlockBorder {
        left: true,
        right: true,
        ..Default::default()
    };
    let notes = TextBlock {
        margin_left: 1.0,
        margin_right: 1.0,
        border: ryn_api::BlockBorder { top: true, ..side },
        ..paragraph("Notes:", 0)
    };
    let rows = vec![
        vec![cell("one", 7), cell("two", 11)],
        vec![cell("three", 15), cell("four", 21)],
    ];
    let style = ryn_api::TableStyle {
        rules: Some(false),
        width: Some(Length::Percent(80.0)),
        place: BlockPlace::Center,
        border: ryn_api::BlockBorder {
            bottom: true,
            pad_bottom: 1.0,
            ..side
        },
        ..Default::default()
    };
    let layout = paginate(
        &chapter(vec![
            RenderBlock::Text(notes),
            RenderBlock::Table {
                rows,
                headers: Vec::new(),
                style,
            },
        ]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    let table_bottom = page
        .lines
        .iter()
        .filter(|l| l.fragments.iter().any(|f| f.text == "three"))
        .map(|l| l.top + l.height)
        .fold(0.0f32, f32::max);
    // The left side of the box reaches the end of the table.
    let left_end = page
        .rules
        .iter()
        .filter(|r| r.width == 1.0 && r.x < 10.0)
        .map(|r| r.y + r.height)
        .fold(0.0f32, f32::max);
    assert!(
        left_end >= table_bottom + 10.0,
        "{left_end} {:?}",
        page.rules
    );
    // The bottom line of the box is 1 em under the table.
    let bottom = page
        .rules
        .iter()
        .filter(|r| r.height == 1.0 && r.width > 50.0)
        .map(|r| r.y)
        .fold(0.0f32, f32::max);
    assert!(bottom >= table_bottom + 10.0, "{bottom} {:?}", page.rules);
}

/// The right line of a box is at the right edge of the box (`BlockBorder::right_at`), not
/// 0.5 em right of its text.
#[test]
fn the_right_line_of_a_box_is_at_its_edge() {
    let block = TextBlock {
        margin_left: 1.0,
        margin_right: 1.0,
        border: ryn_api::BlockBorder {
            top: true,
            bottom: true,
            left: true,
            right: true,
            left_at: Some(0.0),
            right_at: Some(0.0),
            ..Default::default()
        },
        ..paragraph("One.", 0)
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let rules = &layout.pages[0].rules;
    let right = rules
        .iter()
        .filter(|r| r.width == 1.0)
        .map(|r| r.x)
        .fold(0.0f32, f32::max);
    assert_eq!(right, 99.0, "{rules:?}");
    let top = rules
        .iter()
        .find(|r| r.height == 1.0)
        .expect("the top line");
    assert_eq!((top.x, top.width), (0.0, 100.0));
}

/// The text that the style of the book shows before a word (the em spaces of a left margin
/// of a `span`) is a part of the width of the word: the column of the word is wide enough
/// for both, and a number stays whole.
#[test]
fn a_column_is_as_wide_as_a_word_and_the_space_before_it() {
    let mut number = paragraph("2,692.60", 0);
    if let Some(Inline::Text(run)) = number.inlines.first_mut() {
        run.before = Some("\u{2003}\u{2003}".into());
    }
    let rows = vec![vec![
        cell("Total of the exports of each kind of good in the year", 9),
        vec![number],
    ]];
    let style = ryn_api::TableStyle {
        rules: Some(false),
        ..Default::default()
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Table {
            rows,
            headers: Vec::new(),
            style,
        }]),
        &config(),
        &FakeMeasure,
    );
    let words: Vec<&str> = layout.pages[0]
        .lines
        .iter()
        .flat_map(|l| &l.fragments)
        .map(|f| f.text.as_str())
        .filter(|t| t.contains("692") || *t == "60")
        .collect();
    assert_eq!(words, vec!["2,692.60"]);
}

/// A line may break between two Japanese characters, so a long Japanese run of a cell is
/// no word of its own width: the narrowest width of its column is one character, and a
/// Latin word of the next column stays whole.
#[test]
fn a_japanese_cell_leaves_room_for_a_latin_word_beside_it() {
    let rows = vec![vec![
        cell(
            "日本語の文章は単語の間に空白を書かないので行はどこでも折れる",
            0,
        ),
        cell("Editions", 40),
    ]];
    let style = ryn_api::TableStyle {
        rules: Some(false),
        ..Default::default()
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Table {
            rows,
            headers: Vec::new(),
            style,
        }]),
        &config(),
        &FakeMeasure,
    );
    let words: Vec<&str> = layout
        .pages
        .iter()
        .flat_map(|p| &p.lines)
        .flat_map(|l| &l.fragments)
        .map(|f| f.text.as_str())
        .filter(|t| t.is_ascii())
        .collect();
    assert_eq!(words, vec!["Editions"]);
}

/// An address in small capitals is one fragment for each run of letters, and a "-" or a
/// "/" is a fragment of its own. A "-" that does not fit at the end of the line does not
/// run out of the column: the address breaks after an earlier "-" of the word, and every
/// "-" shows (the colophon of Standard Ebooks: ".../can-such-" / "things-be.").
#[test]
fn a_hyphen_of_an_address_that_does_not_fit_goes_to_the_next_line() {
    // 95 px up to "cccccc"; the "-" after it, of 7.5 px, does not fit.
    let parts = ["aaaaaaa", "/", "bbbb", "-", "cccccc", "-", "dd."];
    let mut start = 0;
    let inlines = parts
        .iter()
        .enumerate()
        .map(|(i, text)| {
            let run = Inline::Text(StyledRun {
                text: (*text).into(),
                start,
                style: RunStyle {
                    scale: if *text == "-" { 1.5 } else { 1.0 },
                    italic: i % 2 == 1,
                    ..RunStyle::default()
                },
                ..Default::default()
            });
            start += text.chars().count() as u32;
            run
        })
        .collect();
    let block = TextBlock {
        scale: 1.0,
        inlines,
        ..TextBlock::default()
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let lines: Vec<String> = layout.pages[0]
        .lines
        .iter()
        .map(|l| l.fragments.iter().map(|f| f.text.as_str()).collect())
        .collect();
    assert_eq!(lines, vec!["aaaaaaa/bbbb-", "cccccc-dd."]);
    for line in &layout.pages[0].lines {
        for f in &line.fragments {
            assert!(f.x + f.width <= 100.0 + 0.01, "{} at {}", f.text, f.x);
        }
    }
}
