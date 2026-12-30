use super::tests::{FakeMeasure, paragraph};
use super::*;
use ryn_api::{
    BlockPlace, CellPlace, ImageBlock, InlinePicture, Length, RunStyle, StyledRun, TextAlignment,
    TextTransform,
};

fn config() -> LayoutConfig {
    LayoutConfig {
        width: 100.0,
        height: 200.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: false,
        scroll: false,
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

fn cell_text_widths(
    blocks: &[TextBlock],
    config: &LayoutConfig,
    measure: &dyn Measure,
) -> (f32, f32) {
    let own = super::cell_text_widths(blocks, config, measure, &Formulas::default());
    assert_eq!(own.narrowest_with_scaled_formulas, own.narrowest);
    (own.narrowest, own.widest)
}

fn table_grid(
    rows: &[Vec<Vec<TextBlock>>],
    style: &ryn_api::TableStyle,
    config: &LayoutConfig,
    measure: &dyn Measure,
    pad: f32,
) -> TableGrid {
    super::table_grid(rows, style, config, measure, pad, &Formulas::default())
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
    assert_eq!(texts, vec![("Go.", 0.0), ("Exit.", 25.0), ("Next", 60.0)]);
    let generated: Vec<(&str, f32, u32)> = line
        .generated
        .iter()
        .map(|f| (f.text.as_str(), f.x, f.start))
        .collect();
    assert_eq!(generated, vec![("(", 20.0, 4), (")", 50.0, 9)]);
    assert_eq!(char_at(&layout.pages[0], 21.0, 5.0, &FakeMeasure), None);
}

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
    assert_eq!(block_column(&end, 0.0, 100.0, 10.0), (50.0, 50.0));
    let huge = TextBlock {
        margin_right: 99.0,
        ..paragraph("x", 0)
    };
    assert_eq!(block_column(&huge, 0.0, 100.0, 10.0), (0.0, 40.0));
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

#[test]
fn a_picture_takes_the_sizes_of_the_style_of_the_book() {
    let logo = ImageBlock {
        width: Some(400),
        height: Some(200),
        css_width: Some(Length::Em(22.0)),
        max_width: Some(Length::Percent(25.0)),
        ..ImageBlock::default()
    };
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
    let plain = ImageBlock {
        width: Some(800),
        height: Some(400),
        ..ImageBlock::default()
    };
    assert_eq!(image_rect(&plain, 400.0, 1000.0, 10.0), (0.0, 400.0, 200.0));
}

#[test]
fn a_rule_takes_its_width() {
    let layout = paginate(
        &chapter(vec![
            RenderBlock::Rule {
                offset: 0,
                width: Some(Length::Percent(25.0)),
                space: None,
                before_notes: false,
            },
            RenderBlock::Rule {
                offset: 1,
                width: None,
                space: None,
                before_notes: false,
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

#[test]
fn a_rule_takes_its_space() {
    let rule_y = |space: Option<[f32; 2]>| {
        let layout = paginate(
            &chapter(vec![
                RenderBlock::Rule {
                    offset: 0,
                    width: None,
                    space,
                    before_notes: false,
                },
                RenderBlock::Rule {
                    offset: 1,
                    width: None,
                    space,
                    before_notes: false,
                },
            ]),
            &config(),
            &FakeMeasure,
        );
        let rules = &layout.pages[0].rules;
        rules[1].y - rules[0].y
    };
    let em = config().font_size;
    assert!((rule_y(None) - (0.8 * em + 1.0)).abs() < 0.01);
    assert!((rule_y(Some([2.0, 3.0])) - (3.0 * em + 1.0)).abs() < 0.01);
}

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
    assert_eq!(answer.x, 41.0);
}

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
    assert_eq!(grid.widths, vec![48.0, 52.0]);
}

#[test]
fn columns_that_are_wider_than_the_page_together_shrink_by_one_scale() {
    let rows = vec![vec![cell("a", 0), cell("b", 2)]];
    let style = ryn_api::TableStyle {
        widths: vec![Some(Length::Percent(90.0)), Some(Length::Percent(60.0))],
        rules: Some(false),
        ..Default::default()
    };
    let grid = table_grid(&rows, &style, &config(), &FakeMeasure, 4.0);
    let [first, second] = grid.widths[..] else {
        panic!("two columns: {:?}", grid.widths);
    };
    assert!((first - 60.0).abs() < 0.01 && (second - 40.0).abs() < 0.01);
}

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
    assert_eq!(grid.widths, vec![68.0, 32.0]);
}

#[test]
fn a_word_as_wide_as_its_line_stays_whole() {
    let name = TextBlock {
        inlines: vec![styled("Montmorency", 0, plain())],
        ..paragraph("", 0)
    };
    let lines = layout_block(&name, 0.0, 55.0 - 1e-5, &config(), &FakeMeasure);
    assert_eq!(lines.len(), 1);
    let lines = layout_block(&name, 0.0, 54.0, &config(), &FakeMeasure);
    assert_eq!(lines.len(), 2);
}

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
    assert_eq!(
        (lines[0].fragments[0].x, lines[1].fragments[0].x),
        (35.0, 45.0)
    );
}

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
    assert_eq!(grid.widths, vec![14.0, 86.0]);
    let short = vec![vec![cell("a", 0), cell("bb", 2)]];
    let centred = ryn_api::TableStyle {
        place: BlockPlace::Center,
        ..style.clone()
    };
    let grid = table_grid(&short, &centred, &config(), &FakeMeasure, 2.0);
    assert_eq!(grid.widths, vec![9.0, 14.0]);
    assert_eq!(grid.left, (100.0 - 23.0) / 2.0);
    let old = table_grid(&long, &Default::default(), &config(), &FakeMeasure, 2.0);
    assert_eq!(old.widths, vec![50.0, 50.0]);
}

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

#[test]
fn the_columns_of_a_spanning_cell_hold_its_text() {
    let style = |width: Option<Length>, spans: Vec<Vec<u32>>| ryn_api::TableStyle {
        spans,
        rules: Some(false),
        width,
        ..Default::default()
    };
    let grid = |rows: &[Vec<Vec<TextBlock>>], style: &ryn_api::TableStyle| {
        table_grid(rows, style, &config(), &FakeMeasure, 2.0)
    };
    let alone = [vec![cell("Title", 0)]];
    let own = grid(&alone, &style(None, vec![vec![2]]));
    assert_eq!(own.cell(0, 0), (0.0, 29.0));
    let full = grid(&alone, &style(Some(Length::Percent(100.0)), vec![vec![2]]));
    assert_eq!(full.cell(0, 0), (0.0, 100.0));

    let title = |text: &str| [vec![cell(text, 0)], vec![cell("1", 30), cell("2", 32)]];
    let spans = || vec![vec![2], vec![1, 1]];
    let short = grid(&title("The persons"), &style(None, spans()));
    assert_eq!(short.widths, vec![29.5, 29.5]);
    let long = grid(&title("The persons of the play"), &style(None, spans()));
    assert_eq!(long.width(), 100.0);
    let narrow = grid(&title("persons"), &style(Some(Length::Em(1.0)), spans()));
    assert_eq!(narrow.width(), 10.0);
    let one_width = ryn_api::TableStyle {
        widths: vec![Some(Length::Em(2.0)), None],
        ..style(None, spans())
    };
    let one_width = grid(&title("The persons"), &one_width);
    assert_eq!(one_width.widths, vec![20.0, 39.0]);
    let book_widths = ryn_api::TableStyle {
        widths: vec![Some(Length::Em(1.0)), Some(Length::Em(1.0))],
        ..style(None, spans())
    };
    let word = grid(&title("persons"), &book_widths);
    assert_eq!(word.width(), 39.0);
}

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
    let (one, two) = (&page.lines[0], &page.lines[1]);
    assert_eq!(one.top, 2.5);
    assert_eq!(
        rules,
        vec![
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
    assert_eq!(
        caption.fragments[0].x, 52.5,
        "45 px of text in the middle of the 50 px at the right"
    );
    assert!(caption.top >= picture.y + picture.height);
    let next = line("After");
    assert!(next.top >= caption.top + caption.height);
}

#[test]
fn the_blocks_of_a_shrink_group_share_one_column() {
    let line = |text: &str, start: u32| TextBlock {
        shrink: Some(1),
        place: BlockPlace::Center,
        ..paragraph(text, start)
    };
    let layout = paginate(
        &chapter(vec![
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
    assert_eq!(x("Line"), 12.0);
    assert_eq!(lines[1].fragments[0].x, 12.0);
    assert_eq!(x("longer") + 30.0, 12.0 + 75.0);
    assert_eq!(x("After"), 0.0);
}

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
    assert_eq!(marker.x, 5.0);
    assert_eq!(layout.pages[0].lines[0].fragments[0].x, 40.0);
}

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
    assert_eq!(top("One") - top("Side"), 20.0);
    assert_eq!(top("Two") - top("One"), 25.0);
}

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
    let huge = ryn_api::TableStyle {
        margins: Some([16.0, 16.0]),
        ..style
    };
    let grid = table_grid(&rows, &huge, &config(), &FakeMeasure, 2.0);
    assert_eq!((grid.left, grid.width()), (60.0, 40.0));
}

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

#[test]
fn a_cell_stands_at_the_top_the_middle_or_the_bottom_of_its_row() {
    for (place, beside) in [
        (CellPlace::Top, "One"),
        (CellPlace::Middle, "Two"),
        (CellPlace::Bottom, "Three"),
    ] {
        let rows = vec![vec![
            cell("FURIES", 0),
            vec![
                paragraph("One", 7),
                paragraph("Two", 11),
                paragraph("Three", 15),
            ],
        ]];
        let style = ryn_api::TableStyle {
            cell_places: vec![vec![place, CellPlace::Top]],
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
        assert_eq!(
            top_of(&layout, "FURIES"),
            top_of(&layout, beside),
            "{place:?}"
        );
    }
}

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
    assert_eq!(
        (lines[1].fragments[0].text.as_str(), lines[1].fragments[0].x),
        ("two", 40.0)
    );
}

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

#[test]
fn the_widths_of_a_box_are_the_widths_that_the_reader_shows() {
    let hyphen = paragraph("CROSS-EXAMINED", 0);
    assert_eq!(
        cell_text_widths(&[hyphen], &config(), &FakeMeasure),
        (40.0, 70.0)
    );
    let mut two_lines = paragraph("ab cd", 0);
    two_lines.inlines.push(Inline::LineBreak);
    two_lines.inlines.push(styled("efgh", 6, plain()));
    assert_eq!(
        cell_text_widths(&[two_lines], &config(), &FakeMeasure),
        (20.0, 25.0),
        "the wider of the two lines, and the widest word"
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

fn top_of(layout: &ChapterLayout, text: &str) -> f32 {
    layout.pages[0]
        .lines
        .iter()
        .find(|l| l.fragments.iter().any(|f| f.text == text))
        .map(|l| l.top)
        .unwrap_or_else(|| panic!("no line of {text}"))
}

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
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    assert!(near(top_of(&layout, "6") - top_of(&layout, "5"), 17.0));
    assert!(near(top_of(&layout, "7") - top_of(&layout, "6"), 17.0));
    assert!(near(top_of(&layout, "One"), top_of(&layout, "5")));
    assert!(near(top_of(&layout, "8") - top_of(&layout, "7"), 17.0));
}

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
        cell_places: vec![vec![CellPlace::Top; 2], vec![CellPlace::Bottom]],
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
    assert!(
        near(top_of(&layout, "6"), top_of(&layout, "Three")),
        "the last line of the tall cell and of the last row are beside each other"
    );
    assert!(near(top_of(&layout, "8") - top_of(&layout, "One"), 47.0));
}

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

#[test]
fn the_edges_of_a_cell_are_at_its_own_row() {
    use ryn_api::TableStyle;
    let rows = vec![
        vec![cell("a", 0), cell("b", 2)],
        vec![cell("c", 4), cell("d", 6)],
    ];
    let style = TableStyle {
        widths: vec![Some(Length::Percent(50.0)), Some(Length::Percent(50.0))],
        width: Some(Length::Percent(100.0)),
        edges: vec![vec![TableStyle::BOTTOM, 0], vec![0, TableStyle::RIGHT]],
        rules: Some(true),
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
    let (first, second) = (top_of(&layout, "a") - 1.0, top_of(&layout, "c") - 1.0);
    assert_eq!(second - first, 17.0);
    let rules: Vec<(f32, f32, f32, f32)> = layout.pages[0]
        .rules
        .iter()
        .map(|r| (r.x, r.y, r.width, r.height))
        .collect();
    assert_eq!(
        rules,
        [(0.0, second, 50.0, 1.0), (99.0, second, 1.0, 17.0)],
        "under `a` and right of `d`"
    );
}

#[test]
fn the_frame_of_a_row_that_goes_over_two_pages_is_open_at_the_page_break() {
    let lines = (0..6).map(|i| paragraph("line", i * 5)).collect();
    let style = ryn_api::TableStyle {
        frame: 0b1111,
        rules: Some(true),
        ..Default::default()
    };
    let small = LayoutConfig {
        height: 60.0,
        ..config()
    };
    let layout = paginate(
        &chapter(vec![RenderBlock::Table {
            rows: vec![vec![lines]],
            headers: Vec::new(),
            style,
        }]),
        &small,
        &FakeMeasure,
    );
    assert_eq!(layout.pages.len(), 2);
    let across = |page: &Page| -> Vec<bool> {
        let (first, last) = (&page.lines[0], page.lines.last().unwrap());
        let rules = page.rules.iter().filter(|r| r.height == 1.0);
        rules
            .map(|r| {
                assert!(r.y < first.top || r.y >= last.top + last.height, "{r:?}");
                r.y < first.top
            })
            .collect()
    };
    assert_eq!(across(&layout.pages[0]), [true], "the top only");
    assert_eq!(across(&layout.pages[1]), [false], "the bottom only");
    for page in &layout.pages {
        let sides: Vec<&Rect> = page.rules.iter().filter(|r| r.width == 1.0).collect();
        assert_eq!(sides.len(), 2, "{:?}", page.rules);
        let (first, last) = (&page.lines[0], page.lines.last().unwrap());
        for side in sides {
            assert!(side.y < first.top + 0.25 * first.height, "{side:?}");
            assert!(side.y + side.height >= last.top + last.height, "{side:?}");
        }
    }
}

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
    assert_eq!(top_of(&layout, "Two") - top_of(&layout, "One"), 17.0 + 15.0);
}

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

#[test]
fn a_line_of_the_book_over_through_or_under_a_run_is_at_that_run_only() {
    type Has = fn(&Fragment) -> bool;
    let over = RunStyle {
        overline: true,
        ..plain()
    };
    let through = RunStyle {
        strikethrough: true,
        ..plain()
    };
    let under = RunStyle {
        underline: true,
        ..plain()
    };
    for (name, style, has) in [
        ("over", over, (|f| f.overline) as Has),
        ("through", through, |f| f.strikethrough),
        ("under", under, |f| f.underline),
    ] {
        let mut block = paragraph("T ", 0);
        block.inlines.push(styled("X", 2, style));
        let lines = layout_block(&block, 0.0, 100.0, &config(), &FakeMeasure);
        let shown: Vec<(&str, bool)> = lines[0]
            .fragments
            .iter()
            .map(|f| (f.text.as_str(), has(f)))
            .collect();
        assert_eq!(shown, [("T", false), ("X", true)], "{name}");
    }
}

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

#[test]
fn a_break_at_the_end_of_a_block_is_an_empty_line() {
    let mut block = paragraph("D", 0);
    block.inlines.push(Inline::LineBreak);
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

#[test]
fn a_floating_label_stands_beside_its_note_and_keeps_its_narrow_width() {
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
        &chapter(vec![
            RenderBlock::Text(label),
            RenderBlock::Text(note),
            RenderBlock::Text(paragraph("After.", 30)),
        ]),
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
    assert_eq!(at("1").1, 30.0);
    assert_eq!(at("The").1 - 15.0, 40.0);
    assert_eq!(at("The").2, at("1").2);
    assert_eq!(at("text").1 - 20.0, 40.0);
    assert_eq!(at("After.").1 - 30.0, 0.0);
    assert!(at("After.").2 > at("on.").2);
}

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

#[test]
fn a_box_at_the_top_of_a_page_keeps_the_space_inside_its_line() {
    for (case, lines_above, space_before, pad_top, top) in [
        ("a padding", 0, 4.5, 1.5, 15.0),
        ("no padding: a quarter of an em", 0, 4.5, 0.0, 2.5),
        (
            "the box does not fit on the page before",
            12,
            2.0,
            1.0,
            10.0,
        ),
    ] {
        let above = (0..lines_above).map(|i| RenderBlock::Text(paragraph("line", i * 5)));
        let boxed = RenderBlock::Text(TextBlock {
            space_before,
            border: ryn_api::BlockBorder {
                top: true,
                pad_top,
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
        assert_eq!((page.lines[0].top, rule), (top, Some(0.0)), "{case}");
    }
}

#[test]
fn a_box_with_more_space_than_a_page_shows_its_first_line() {
    let border = ryn_api::BlockBorder {
        top: true,
        pad_top: 30.0,
        ..Default::default()
    };
    let title = RenderBlock::Text(TextBlock {
        border,
        ..paragraph("The Title", 0)
    });
    let row = |start: u32| vec![cell("one", start), cell("two two two two", start + 4)];
    let table = RenderBlock::Table {
        rows: vec![row(0), row(20)],
        headers: Vec::new(),
        style: ryn_api::TableStyle {
            border,
            ..Default::default()
        },
    };
    for block in [title, table] {
        let layout = paginate(
            &chapter(vec![block, RenderBlock::Text(paragraph("Author", 50))]),
            &config(),
            &FakeMeasure,
        );
        assert!(layout.pages[0].lines[0].top > 100.0, "the space of the box");
        for line in layout.pages.iter().flat_map(|p| &p.lines) {
            assert!(
                line.top + line.height <= config().height + 0.5,
                "{line:?} is below the page"
            );
        }
    }
}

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
    let sides: Vec<f32> = layout.pages[0]
        .rules
        .iter()
        .filter(|r| r.width == 1.0)
        .map(|r| r.x)
        .collect();
    assert_eq!(sides, vec![10.0, 10.0]);
}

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

#[test]
fn a_page_ends_below_the_float_beside_its_last_text() {
    let mut blocks: Vec<RenderBlock> = (0..10)
        .map(|i| RenderBlock::Text(paragraph("line", i * 5)))
        .collect();
    blocks.push(RenderBlock::Text(TextBlock {
        width: Some(Length::Em(3.0)),
        float: Some(BlockPlace::End),
        ..paragraph("aaaa bbbb cccc", 50)
    }));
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
    assert_eq!(place(&whole), (1, 35.0, 0.0));
    assert_eq!(place(&parts), place(&whole));
}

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
    let across = |x: f32| {
        let sides = page
            .rules
            .iter()
            .filter(move |r| r.width == 1.0 && r.x == x);
        sides.map(|r| r.y + r.height).fold(0.0f32, f32::max)
    };
    let box_end = table_bottom + 10.0;
    assert_eq!(across(5.0), box_end, "the left line: {:?}", page.rules);
    assert_eq!(across(94.0), box_end, "the right line: {:?}", page.rules);
    let bottom = page.rules.iter().rfind(|r| r.height == 1.0);
    let bottom = bottom.expect("the line below the table");
    assert_eq!((bottom.x, bottom.y, bottom.width), (5.0, box_end, 90.0));
}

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
            right_at: Some(0.5),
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
    assert_eq!(right, 94.0, "{rules:?}");
    let top = rules
        .iter()
        .find(|r| r.height == 1.0)
        .expect("the top line");
    assert_eq!((top.x, top.width), (0.0, 95.0));
}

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

#[test]
fn a_hyphen_of_an_address_that_does_not_fit_goes_to_the_next_line() {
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

#[test]
fn a_picture_takes_its_space_after() {
    let gap = |space_after| {
        let picture = ImageBlock {
            path: "a.png".into(),
            width: Some(40),
            height: Some(20),
            space_after,
            ..ImageBlock::default()
        };
        let layout = paginate(
            &chapter(vec![
                RenderBlock::Image(picture),
                RenderBlock::Text(paragraph("Below", 0)),
            ]),
            &config(),
            &FakeMeasure,
        );
        let page = &layout.pages[0];
        page.lines[0].top - (page.images[0].rect.y + page.images[0].rect.height)
    };
    assert_eq!(gap(None), 6.0);
    assert_eq!(gap(Some(1.5)), 15.0);
}

#[test]
fn a_negative_space_above_takes_from_the_space_and_never_covers_a_line() {
    let gap = |after: f32, before: f32| {
        let above = TextBlock {
            space_after: after,
            ..paragraph("Above", 0)
        };
        let below = TextBlock {
            space_before: before,
            ..paragraph("Below", 6)
        };
        let layout = paginate(
            &chapter(vec![RenderBlock::Text(above), RenderBlock::Text(below)]),
            &config(),
            &FakeMeasure,
        );
        let lines = &layout.pages[0].lines;
        lines[1].top - (lines[0].top + lines[0].height)
    };
    assert_eq!(gap(1.0, -0.5), 5.0);
    assert_eq!(gap(1.0, -3.0), 0.0);
    assert_eq!(gap(1.0, 0.5), 10.0);
}

#[test]
fn a_narrow_cell_keeps_its_padding() {
    let padded = |text: &str, start: u32| {
        vec![TextBlock {
            margin_left: 1.2,
            ..paragraph(text, start)
        }]
    };
    let rows = vec![vec![padded("1,500", 0), padded("li", 6)]];
    let style = ryn_api::TableStyle {
        rules: Some(false),
        padded: true,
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
    let lines = &layout.pages[0].lines;
    assert_eq!(lines.len(), 2);
    let places: Vec<(f32, f32)> = lines
        .iter()
        .map(|l| (l.fragments[0].x, l.fragments[0].width))
        .collect();
    assert_eq!(places, vec![(12.0, 25.0), (49.0, 10.0)]);
}

#[test]
fn the_first_column_has_room_for_the_later_lines_of_a_hanging_indent() {
    let hanging = TextBlock {
        margin_left: 1.2,
        text_indent: -1.2,
        ..paragraph("a stockings", 0)
    };
    assert_eq!(
        cell_text_widths(&[hanging], &config(), &FakeMeasure),
        (57.0, 57.0)
    );
}

#[test]
fn a_short_line_of_verse_starts_where_a_long_one_starts() {
    let starts = |text: &str| {
        let line = TextBlock {
            margin_left: 3.5,
            text_indent: -1.5,
            shrink: Some(1),
            ..paragraph(text, 0)
        };
        let layout = paginate(
            &chapter(vec![RenderBlock::Text(line)]),
            &config(),
            &FakeMeasure,
        );
        let page = &layout.pages[0];
        assert_eq!(page.lines.len(), 1, "{text}");
        page.lines[0].fragments[0].x
    };
    assert_eq!(starts("Go!"), 20.0);
    assert_eq!(starts("I"), 20.0);
    assert_eq!(starts("A longer one"), 20.0);
}

fn mark(start: u32, width: f32, height: f32) -> Inline {
    raised_mark(start, width, height, 0.0)
}

fn raised_mark(start: u32, width: f32, height: f32, raise: f32) -> Inline {
    Inline::Text(StyledRun {
        start,
        style: plain(),
        picture: Some(Box::new(InlinePicture {
            path: "mark.png".into(),
            width,
            height,
            raise,
            space_after: true,
            ..InlinePicture::default()
        })),
        ..StyledRun::default()
    })
}

fn signed(before: &str, picture: Inline, after: &str) -> TextBlock {
    let mut block = paragraph(before, 0);
    let start = before.chars().count() as u32;
    block.inlines.push(picture);
    block.inlines.push(styled(after, start, plain()));
    block
}

fn rects(page: &Page) -> Vec<(f32, f32, f32, f32)> {
    let images = page.images.iter();
    images
        .map(|i| (i.rect.x, i.rect.y, i.rect.width, i.rect.height))
        .collect()
}

#[test]
fn a_picture_in_a_sentence_stands_between_its_words() {
    let block = signed("his ", mark(4, 2.0, 1.0), "mark.");
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    assert_eq!(page.lines.len(), 1);
    let line = &page.lines[0];
    let words: Vec<(&str, f32)> = line
        .fragments
        .iter()
        .map(|f| (f.text.as_str(), f.x))
        .collect();
    assert_eq!(words, vec![("his", 0.0), ("mark.", 45.0)]);
    assert_eq!(
        rects(page),
        vec![(20.0, line.top + line.baseline - 10.0, 20.0, 10.0)]
    );
    assert!(page.images[0].in_line);
}

#[test]
fn a_picture_at_the_end_of_the_last_sentence_does_not_move_the_end_of_its_page() {
    let mut block = paragraph("his ", 0);
    block.inlines.push(mark(4, 2.0, 1.0));
    let mut chapter = chapter(vec![RenderBlock::Text(block)]);
    chapter.length = 4;
    let layout = paginate(&chapter, &config(), &FakeMeasure);
    let page = &layout.pages[0];
    assert!(page.images[0].in_line);
    assert_eq!(page.end, chapter.length);
}

#[test]
fn a_raised_picture_stands_that_much_over_the_base_of_its_line() {
    for (raise, over) in [(0.5, 5.0), (-0.2, -2.0)] {
        let block = signed("his ", raised_mark(4, 2.0, 1.0, raise), "mark.");
        let layout = paginate(
            &chapter(vec![RenderBlock::Text(block)]),
            &config(),
            &FakeMeasure,
        );
        let page = &layout.pages[0];
        let line = &page.lines[0];
        let (_, y, _, height) = rects(page)[0];
        assert_eq!(line.top + line.baseline - (y + height), over, "{raise} em");
        assert!(y >= line.top, "{raise} em: the line has room for it");
        assert!(y + height <= line.top + line.height, "{raise} em");
    }
}

#[test]
fn a_tall_picture_makes_its_line_higher_and_covers_no_other_line() {
    let block = signed("aaaa aaaa ", mark(10, 2.0, 3.0), "bbbb bbbb bbbb bbbb");
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    let (_, y, _, height) = rects(page)[0];
    assert_eq!(height, 30.0);
    assert!(y > page.lines[0].top);
    assert!(y + height <= page.lines[1].top);
}

#[test]
fn a_picture_with_no_room_goes_to_the_next_line_and_a_wide_one_gets_smaller() {
    let at = |width: f32| {
        let block = signed("aaaa aaaa aaaa ", mark(15, width, 1.0), "b");
        let layout = paginate(
            &chapter(vec![RenderBlock::Text(block)]),
            &config(),
            &FakeMeasure,
        );
        let (x, y, width, height) = rects(&layout.pages[0])[0];
        assert!(y > layout.pages[0].lines[1].top);
        (x, width, height)
    };
    assert_eq!(at(4.0), (0.0, 40.0, 10.0));
    assert_eq!(at(20.0), (0.0, 100.0, 5.0));
}

#[test]
fn a_picture_goes_to_the_page_of_its_line() {
    let small = LayoutConfig {
        height: 16.0,
        ..config()
    };
    let block = signed("aaaaaaaaaaaaaaa ", mark(16, 6.0, 1.0), "b");
    let layout = paginate(
        &chapter(vec![RenderBlock::Text(block)]),
        &small,
        &FakeMeasure,
    );
    let images: Vec<usize> = layout.pages.iter().map(|p| p.images.len()).collect();
    assert_eq!(images, vec![0, 1]);
}

#[test]
fn a_picture_in_a_table_cell_takes_room_in_its_column() {
    let block = signed("Sun ", mark(4, 2.0, 1.0), "x");
    assert_eq!(
        cell_text_widths(std::slice::from_ref(&block), &config(), &FakeMeasure),
        (20.0, 50.0)
    );
    let layout = paginate(
        &chapter(vec![RenderBlock::Table {
            rows: vec![vec![vec![paragraph("Day", 10)], vec![block]]],
            headers: Vec::new(),
            style: ryn_api::TableStyle::default(),
        }]),
        &config(),
        &FakeMeasure,
    );
    let page = &layout.pages[0];
    let sun = page.lines.iter().find(|l| l.fragments[0].text == "Sun");
    let sun = &sun.expect("the line of the picture").fragments[0];
    assert_eq!(rects(page)[0].0, sun.x + sun.width + 5.0);
}

#[test]
fn a_picture_from_another_mac_with_no_real_size_stays_on_the_page() {
    for size in [f32::INFINITY, f32::NAN, -1.0, f32::MAX] {
        let block = signed("his ", raised_mark(4, size, size, size), "mark.");
        let layout = paginate(
            &chapter(vec![RenderBlock::Text(block)]),
            &config(),
            &FakeMeasure,
        );
        let pages = || layout.pages.iter();
        let words: Vec<&str> = pages()
            .flat_map(|p| p.lines.iter().flat_map(|l| &l.fragments))
            .map(|f| f.text.as_str())
            .collect();
        assert_eq!(words, ["his", "mark."], "{size}");
        let [(x, y, width, height)] = pages().flat_map(|p| rects(p)).collect::<Vec<_>>()[..] else {
            panic!("{size}: not one picture");
        };
        assert!(x >= 0.0 && x + width <= 100.5, "{size}: {x} {width}");
        assert!(y >= 0.0 && y + height <= 200.5, "{size}: {y} {height}");
    }
}
