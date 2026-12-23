//! The styles of a book that carry a meaning reach the render tree:
//! the lines of a poem, the parentheses of a stage direction, the
//! no-break spaces of a verse, the line breaks of `white-space: pre`, the markers of a list,
//! and the text that a book hides.

use ryn_api::{BlockPlace, Length, TextAlignment, TextTransform};

use super::*;

fn no_link(_: &str) -> Option<ryn_api::LinkTarget> {
    None
}

fn no_footnote(_: &str, _: Option<&str>) -> Option<String> {
    None
}

fn image(src: &str) -> Option<ImageInfo> {
    Some(ImageInfo {
        path: PathBuf::from(src),
        width: Some(400),
        height: Some(300),
    })
}

/// The blocks of `body` with the style sheet `css`.
fn blocks(css: &str, body: &str) -> Vec<RenderBlock> {
    let css = css.to_owned();
    let sheet = move |_: &str| Some(css.clone());
    let resolver = Resolver {
        style_sheet: &sheet,
        link: &no_link,
        footnote: &no_footnote,
        image: &image,
    };
    let html = format!(
        "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><head>\
         <link rel=\"stylesheet\" href=\"s.css\"/></head><body>{body}</body></html>"
    );
    build_chapter(&html, &resolver).blocks
}

fn texts(blocks: &[RenderBlock]) -> Vec<&TextBlock> {
    blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => Some(t),
            _ => None,
        })
        .collect()
}

/// The text of a block, with `|` for a line break.
fn text(block: &TextBlock) -> String {
    block
        .inlines
        .iter()
        .map(|i| match i {
            Inline::Text(run) => run.text.clone(),
            Inline::LineBreak => "|".to_owned(),
        })
        .collect()
}

fn runs(block: &TextBlock) -> Vec<&StyledRun> {
    block
        .inlines
        .iter()
        .filter_map(|i| match i {
            Inline::Text(run) => Some(run),
            Inline::LineBreak => None,
        })
        .collect()
}

const POEM_CSS: &str = "[epub|type~=\"z3998:poem\"] p { text-align: left; text-indent: 0 }\n\
    [epub|type~=\"z3998:poem\"] p > span { display: block; padding-left: 1em; \
    text-indent: -1em }\n\
    p span.i3 { padding-left: 4em }\n\
    [epub|type~=\"z3998:poem\"] p > span + br { display: none }";

/// Each line of a poem of Standard Ebooks is a `span` of `display: block` in a `p`: one block
/// for each line, with its hanging indent.
#[test]
fn each_line_of_a_poem_is_a_block_with_its_hanging_indent() {
    let blocks = blocks(
        POEM_CSS,
        "<blockquote epub:type=\"z3998:poem\"><p><span>Says Alice,</span><br/>\
         <span class=\"i3\">and so on.</span></p></blockquote>",
    );
    let lines: Vec<(String, f32, f32)> = texts(&blocks)
        .iter()
        .map(|b| (text(b), b.margin_left, b.text_indent))
        .collect();
    // The `blockquote` gives 2 em.
    assert_eq!(
        lines,
        vec![
            ("Says Alice,".to_owned(), 3.0, -1.0),
            ("and so on.".to_owned(), 6.0, -1.0),
        ]
    );
}

/// A value of `display` that the reader does not know is invalid: the earlier value stays.
/// `display: inline` makes a block a part of the line of its parent.
#[test]
fn an_unknown_display_keeps_the_earlier_value_and_inline_joins_the_line() {
    let blocks = blocks(
        ".head { display: none; display: oeb-page-head }\n.run { display: inline }",
        "<div class=\"head\">Running head</div><div>One <p class=\"run\">two</p> three</div>",
    );
    let shown: Vec<String> = texts(&blocks).iter().map(|b| text(b)).collect();
    assert_eq!(shown, vec!["One two three".to_owned()]);
}

/// The parentheses of a stage direction come from `::before` and `::after`. They show around
/// the text, and they are no characters of the canonical text.
#[test]
fn the_text_of_before_and_after_shows_around_the_element() {
    let blocks = blocks(
        "[epub|type~=\"z3998:stage-direction\"] { font-style: italic }\n\
         [epub|type~=\"z3998:stage-direction\"]::before { content: \"(\"; font-style: normal }\n\
         [epub|type~=\"z3998:stage-direction\"]:after { content: \"\\29\" }",
        "<p>Go. <i epub:type=\"z3998:stage-direction\">Exit.</i> Next</p>",
    );
    let block = texts(&blocks)[0];
    assert_eq!(text(block), "Go. Exit. Next");
    let exit = runs(block)
        .into_iter()
        .find(|r| r.text == "Exit.")
        .expect("a run of the stage direction");
    assert_eq!(
        (exit.before.as_deref(), exit.after.as_deref()),
        (Some("("), Some(")"))
    );
    let others: Vec<&StyledRun> = runs(block)
        .into_iter()
        .filter(|r| r.text != "Exit.")
        .collect();
    assert!(
        others
            .iter()
            .all(|r| r.before.is_none() && r.after.is_none())
    );
}

/// The rule between two paragraphs of a colophon is a `::before` of no text with a border:
/// a rule of its width before the second paragraph.
#[test]
fn a_before_of_no_text_with_a_border_is_a_rule() {
    let blocks = blocks(
        "section.colophon p + p::before { border-top: 1px solid; content: \"\"; \
         display: block; margin: auto; width: 25% }",
        "<section class=\"colophon\"><p>One</p><p>Two</p></section>",
    );
    let kinds: Vec<String> = blocks
        .iter()
        .map(|b| match b {
            RenderBlock::Text(t) => text(t),
            RenderBlock::Rule { width, .. } => format!("rule {width:?}"),
            _ => "other".to_owned(),
        })
        .collect();
    assert_eq!(kinds, vec!["One", "rule Some(Percent(25.0))", "Two"]);
}

/// A run of no-break spaces does not collapse: it indents a line of verse.
#[test]
fn no_break_spaces_do_not_collapse() {
    let blocks = blocks(
        "",
        "<p>One<br/>\u{a0}\u{a0}\u{a0}\u{a0}two\u{a0}\u{a0} three</p>",
    );
    assert_eq!(
        text(texts(&blocks)[0]),
        "One|\u{a0}\u{a0}\u{a0}\u{a0}two\u{a0}\u{a0} three"
    );
}

/// `white-space: pre` keeps each space and each line break, also a blank line; `pre-line`
/// keeps the line breaks and collapses the spaces. The layout keeps the room of a space at
/// the start of a line or after another space.
#[test]
fn white_space_pre_keeps_the_spaces_and_the_line_breaks() {
    let blocks = blocks(
        ".pre { white-space: pre } .lines { white-space: pre-line }",
        "<div class=\"pre\">Line one\n   indented\n\nafter a blank</div>\
         <pre>\n  code\n</pre>\
         <div class=\"lines\">one   two\nthree</div>",
    );
    let shown: Vec<String> = texts(&blocks).iter().map(|b| text(b)).collect();
    assert_eq!(
        shown,
        vec![
            "Line one|   indented||after a blank".to_owned(),
            "  code".to_owned(),
            "one two|three".to_owned(),
        ]
    );
    let kept: Vec<&str> = texts(&blocks)
        .iter()
        .flat_map(|b| runs(b))
        .filter(|r| r.style.keep_spaces)
        .map(|r| r.text.as_str())
        .collect();
    assert_eq!(kept.concat(), " ".repeat(5));
}

#[test]
fn the_white_space_between_the_cells_of_a_table_never_shows() {
    let blocks = blocks(
        "",
        "<div style=\"white-space: pre-wrap\"><table>\n  <tr>\n    <td>a\n b</td>\n    <td>c</td>\n  </tr>\n  \
         <tbody>\n  <tr><td>d</td></tr>\n  </tbody>\n</table></div>",
    );
    let [RenderBlock::Table { rows, .. }] = blocks.as_slice() else {
        panic!("not one table: {blocks:?}");
    };
    assert_eq!(text(&rows[0][0][0]), "a| b");
}

/// Copy takes the characters of the book: code that is pasted must run. A no-break space
/// of the book stays one.
#[test]
fn the_text_of_a_code_block_has_the_spaces_of_the_book() {
    let code = "def f(a,  b):\n    if a:\n\t\treturn\u{a0}b\t# b\n\n    return\t\t1";
    let chapter = ryn_api::RenderChapter {
        blocks: blocks("", &format!("<pre>{code}</pre>")),
        ..Default::default()
    };
    assert_eq!(
        ryn_api::reading_place::range_text(&chapter, 0..u32::MAX),
        code
    );
}

/// The marker of a list item follows `list-style-type` and the `type` attribute of an `ol`;
/// `none` gives no marker. A `ul` in a list has circles, as in a browser.
#[test]
fn list_markers_follow_the_list_style() {
    let blocks = blocks(
        "ol.alpha { list-style-type: lower-alpha } ul.none { list-style: none outside }\n\
         ol.roman { list-style: upper-roman }",
        "<ol class=\"alpha\"><li>a</li><li>b</li></ol>\
         <ol class=\"roman\" start=\"3\"><li>c</li><li>d</li></ol>\
         <ol type=\"i\"><li>e</li></ol>\
         <ul class=\"none\"><li>f</li></ul>\
         <ol><li>g<ul><li>h</li></ul></li></ol>",
    );
    let markers: Vec<(String, Option<String>)> = texts(&blocks)
        .iter()
        .map(|b| (text(b), b.marker.clone()))
        .collect();
    let marker = |text: &str| {
        markers
            .iter()
            .find(|(t, _)| t == text)
            .unwrap_or_else(|| panic!("no block {text:?} in {markers:?}"))
            .1
            .clone()
    };
    assert_eq!(marker("a").as_deref(), Some("a."));
    assert_eq!(marker("b").as_deref(), Some("b."));
    assert_eq!(marker("c").as_deref(), Some("III."));
    assert_eq!(marker("d").as_deref(), Some("IV."));
    assert_eq!(marker("e").as_deref(), Some("i."));
    assert_eq!(marker("f"), None);
    assert_eq!(marker("g").as_deref(), Some("1."));
    assert_eq!(marker("h").as_deref(), Some("◦"));
}

/// A heading that a book moves far outside the page for screen readers alone does not show,
/// as in a browser. An `epub:case` of an `epub:switch` does not show; its `epub:default` does.
#[test]
fn text_outside_the_page_and_a_switch_case_do_not_show() {
    let blocks = blocks(
        "h2.hidden { position: absolute; left: -999em }",
        "<h2 class=\"hidden\">Imprint</h2><p>Shown</p>\
         <epub:switch><epub:case required-namespace=\"http://www.w3.org/1998/Math/MathML\">\
         <p>Case</p></epub:case><epub:default><p>Default</p></epub:default></epub:switch>",
    );
    let shown: Vec<String> = texts(&blocks).iter().map(|b| text(b)).collect();
    assert_eq!(shown, vec!["Shown".to_owned(), "Default".to_owned()]);
}

/// A percentage of a margin is a part of the column of the default settings, 29.5 em, for
/// a block of the body; a percentage of an indent is a part of the width of the block
/// itself. A padding adds to the margin of its side, also above a block.
#[test]
fn percentages_and_paddings_give_margins() {
    let blocks = blocks(
        "div.line { margin-left: 20%; text-indent: -20% }\n\
         header { padding: 3em 0 2em 0 }\n\
         div.note { margin-left: 10%; margin-right: 10%; padding: .5em }",
        "<div class=\"line\">Verse</div><header><h2>Title</h2></header>\
         <div class=\"note\">Note</div>",
    );
    let blocks = texts(&blocks);
    let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
    assert!(
        near(blocks[0].margin_left, 5.9),
        "{}",
        blocks[0].margin_left
    );
    assert!(
        near(blocks[0].text_indent, -0.2 * (29.5 - 5.9)),
        "{}",
        blocks[0].text_indent
    );
    assert!(blocks[1].space_before >= 3.0, "{}", blocks[1].space_before);
    assert!(
        near(blocks[2].margin_left, 3.45),
        "{}",
        blocks[2].margin_left
    );
    assert!(
        near(blocks[2].margin_right, 3.45),
        "{}",
        blocks[2].margin_right
    );
}

/// A size in points or pixels takes the 16 px of a browser, and the `font` shorthand sets
/// the size, and the weight and the style that it does not name.
#[test]
fn absolute_sizes_and_the_font_shorthand_give_scales() {
    let blocks = blocks(
        "h1 { font-size: 12pt } h2 { font: 140% Arial, sans-serif } .small { font-size: small }",
        "<h1>One</h1><h2>Two</h2><p><span class=\"small\">three</span></p>",
    );
    let blocks = texts(&blocks);
    assert_eq!(blocks[0].scale, 1.0);
    assert_eq!(blocks[1].scale, 1.4);
    assert!(
        !runs(blocks[1])[0].style.bold,
        "the shorthand resets the weight"
    );
    assert_eq!(runs(blocks[2])[0].style.scale, 13.0 / 16.0);
}

/// `text-transform` reaches the style of a run; the canonical text keeps its letters.
#[test]
fn text_transform_reaches_the_runs() {
    let blocks = blocks(
        ".persona { text-transform: uppercase } h2 { text-transform: capitalize }",
        "<h2>one two</h2><p><b class=\"persona\">Hamlet</b> speaks</p>",
    );
    let blocks = texts(&blocks);
    assert_eq!(
        runs(blocks[0])[0].style.transform,
        TextTransform::Capitalize
    );
    let paragraph = runs(blocks[1]);
    assert_eq!(paragraph[0].text, "Hamlet");
    assert_eq!(paragraph[0].style.transform, TextTransform::Uppercase);
    assert_eq!(paragraph[1].style.transform, TextTransform::None);
}

/// A block keeps its right margin, its width, and its place: `margin: auto` centres it, and
/// an `inline-block` goes where the text of its parent goes.
#[test]
fn a_block_keeps_its_width_and_its_place() {
    let blocks = blocks(
        ".box { max-width: 60%; margin: 0 auto } .right { margin-right: 2em }\n\
         header { text-align: center } .bridge { display: inline-block; max-width: 60%; \
         text-align: justify }",
        "<div class=\"box\">Box</div><p class=\"right\">Right</p>\
         <header><p class=\"bridge\">Summary</p></header>",
    );
    let blocks = texts(&blocks);
    assert_eq!(
        (blocks[0].width, blocks[0].place),
        (Some(Length::Percent(60.0)), BlockPlace::Center)
    );
    assert_eq!(blocks[1].margin_right, 2.0);
    assert_eq!(
        (blocks[2].width, blocks[2].place, blocks[2].align),
        (
            Some(Length::Percent(60.0)),
            BlockPlace::Center,
            TextAlignment::Justify
        )
    );
}

/// A picture keeps the sizes of the style of the book, its `float`, and the HTML attributes
/// of its size; a rule keeps its width.
#[test]
fn a_picture_and_a_rule_keep_their_sizes() {
    let blocks = blocks(
        "img.logo { max-width: 25%; width: 220px } div.figleft { float: left; width: 10% }\n\
         div.figleft img { width: 100% } hr { width: 25% }",
        "<p><img class=\"logo\" src=\"logo.png\" alt=\"\"/></p>\
         <div class=\"figleft\"><img src=\"cap.png\" alt=\"\"/></div>\
         <p><img src=\"plain.png\" width=\"48\" alt=\"\"/></p><hr/>",
    );
    let images: Vec<&ImageBlock> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Image(i) => Some(i),
            _ => None,
        })
        .collect();
    assert_eq!(
        (images[0].css_width, images[0].max_width, images[0].place),
        (Some(Length::Em(13.75)), Some(Length::Percent(25.0)), None)
    );
    assert_eq!(
        (images[1].css_width, images[1].place),
        (Some(Length::Percent(10.0)), Some(BlockPlace::Start))
    );
    assert_eq!(images[2].css_width, Some(Length::Em(3.0)));
    assert!(blocks.iter().any(|b| matches!(
        b,
        RenderBlock::Rule {
            width: Some(Length::Percent(25.0)),
            ..
        }
    )));
}

/// The left margin of an element in a line indents a line of verse after a `br`: em spaces
/// before its text, which are no characters of the canonical text.
#[test]
fn the_left_margin_of_an_element_in_a_line_is_room_before_its_text() {
    let blocks = blocks(
        "",
        "<div class=\"poem\">One<br/><span style=\"margin-left: 1.5em;\">two</span></div>",
    );
    let block = texts(&blocks)[0];
    assert_eq!(text(block), "One|two");
    let two = runs(block)
        .into_iter()
        .find(|r| r.text == "two")
        .expect("a run");
    assert_eq!(two.before.as_deref(), Some("\u{2003}\u{2002}"));
}

/// The text of a book in a language that runs from right to left starts at the right.
#[test]
fn a_right_to_left_text_starts_at_the_right() {
    let blocks = blocks(
        "p.left { text-align: left }",
        "<div dir=\"rtl\"><p>نص</p><p dir=\"ltr\">Latin</p></div>",
    );
    let aligns: Vec<TextAlignment> = texts(&blocks).iter().map(|b| b.align).collect();
    assert_eq!(aligns, vec![TextAlignment::End, TextAlignment::Start]);
}

/// `left` and `right` are sides of the page, not of the text: a Hebrew paragraph of
/// `text-align: right` is at the right, and one of `text-align: left` at the left. `start`
/// and `end` follow the direction of the text.
#[test]
fn a_right_to_left_text_of_text_align_right_is_at_the_right() {
    let blocks = blocks(
        "p.left { text-align: left } p.end { text-align: end }",
        "<body style=\"text-align:right\" dir=\"rtl\"><p>נכנס</p><p class=\"left\">נכנס</p>\
         <p class=\"end\">נכנס</p></body>",
    );
    let aligns: Vec<TextAlignment> = texts(&blocks).iter().map(|b| b.align).collect();
    assert_eq!(
        aligns,
        vec![
            TextAlignment::End,
            TextAlignment::Start,
            TextAlignment::Start
        ]
    );
}

/// The cover of a book of Project Gutenberg is an `image` in an `svg` of `width="100%"`: it
/// takes the whole column, not the units of the view box of the `svg`.
#[test]
fn an_image_of_an_svg_of_full_width_takes_the_column() {
    let blocks = blocks(
        "",
        "<div class=\"x-ebookmaker-cover\"><svg xmlns=\"http://www.w3.org/2000/svg\" \
         width=\"100%\" height=\"100%\" viewBox=\"0 0 744 1052\">\
         <image width=\"744\" height=\"1052\" xlink:href=\"cover.jpg\"/></svg></div>",
    );
    let image = blocks
        .iter()
        .find_map(|b| match b {
            RenderBlock::Image(i) => Some(i),
            _ => None,
        })
        .expect("a picture");
    assert_eq!(
        (image.css_width, image.css_height),
        (Some(Length::Percent(100.0)), None)
    );
}

fn table_style(blocks: &[RenderBlock]) -> &ryn_api::TableStyle {
    blocks
        .iter()
        .find_map(|b| match b {
            RenderBlock::Table { style, .. } => Some(style),
            _ => None,
        })
        .expect("a table")
}

/// The table of a play of Standard Ebooks: a narrow column of the names, a table of the
/// whole width in the centre, and no lines between the rows.
#[test]
fn a_table_keeps_the_widths_and_the_lines_of_the_book() {
    let blocks = blocks(
        "table { border-collapse: collapse; margin: 1em auto; width: 100% }\n\
         td.persona { text-align: right; width: 20% }",
        "<table><tr><td class=\"persona\">Lexy</td><td>I am afraid so.</td></tr>\
         <tr><td class=\"persona\">Morell</td><td>Ha!</td></tr></table>",
    );
    let style = table_style(&blocks);
    assert_eq!(style.widths, vec![Some(Length::Percent(20.0)), None]);
    assert_eq!(style.rules, Some(false));
    assert_eq!(
        (style.width, style.place),
        (Some(Length::Percent(100.0)), BlockPlace::Center)
    );
    assert!(style.spans.is_empty());
}

/// A border of the table, its rows, or its cells, or the attribute `border` draws the lines;
/// `colspan` and the widths of the `col` elements reach the table.
#[test]
fn borders_spans_and_cols_reach_the_table() {
    let blocks = blocks(
        "td { border: solid thin gray; padding: .2em }",
        "<table><col width=\"10%\"/><col span=\"2\" style=\"width: 3em\"/>\
         <tr><td colspan=\"2\">Wide</td><td>c</td></tr><tr><td>a</td><td>b</td><td>c</td></tr>\
         </table>\
         <table border=\"1\"><tr><td>x</td></tr></table>",
    );
    let style = table_style(&blocks);
    assert_eq!(style.rules, Some(true));
    assert_eq!(
        style.widths,
        vec![
            Some(Length::Percent(10.0)),
            Some(Length::Em(3.0)),
            Some(Length::Em(3.0))
        ]
    );
    assert_eq!(style.spans, vec![vec![2, 1], vec![1, 1, 1]]);
    let second = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Table { style, .. } => Some(style),
            _ => None,
        })
        .nth(1)
        .expect("a second table");
    assert_eq!(second.rules, Some(true));
}

/// A border of a block of the book reaches its blocks: the top on the first, the bottom on
/// the last, and the sides on each. A label that floats left keeps its side.
#[test]
fn borders_and_floats_reach_the_blocks() {
    let blocks = blocks(
        "div.tnote { border: dashed 1px; margin-left: 10%; padding: .5em }\n\
         blockquote { border-left: solid .48em #e4e4e4 }\n\
         dt.label { float: left; width: 3em; text-align: right }",
        "<div class=\"tnote\"><p>One</p><p>Two</p></div><blockquote><p>Quote</p></blockquote>\
         <dl><dt class=\"label\">1</dt><dd>Note</dd></dl>",
    );
    let blocks = texts(&blocks);
    let border = |i: usize| {
        let b = blocks[i].border;
        (b.top, b.bottom, b.left, b.right)
    };
    assert_eq!(border(0), (true, false, true, true));
    assert_eq!(border(1), (false, true, true, true));
    assert_eq!(border(2), (false, false, true, false));
    assert_eq!(
        (blocks[3].float, blocks[3].width),
        (Some(BlockPlace::Start), Some(Length::Em(3.0)))
    );
    assert_eq!(blocks[4].float, None);
}

#[test]
fn the_text_after_a_picture_in_its_paragraph_goes_on_without_an_indent() {
    let blocks = blocks(
        "p { text-indent: 1.5em }",
        "<p>where <img src=\"r.svg\" style=\"width: 1.7ex\"/> is a constant.</p><p>Next.</p>",
    );
    let texts = texts(&blocks);
    assert_eq!(texts.len(), 3);
    assert_eq!(text(texts[0]).trim(), "where");
    assert_eq!(texts[0].text_indent, 1.5);
    // The paragraph goes on after its picture.
    assert_eq!(text(texts[1]).trim(), "is a constant.");
    assert_eq!(texts[1].text_indent, 0.0);
    // The next paragraph has its indent.
    assert_eq!(texts[2].text_indent, 1.5);
    assert!(matches!(blocks[1], RenderBlock::Image(_)));
}

/// The reader keeps its own margins: the width and the side margins of the body of a book
/// of Project Gutenberg (`body { width: 85%; margin-left: 10% }`) do not narrow the text.
#[test]
fn the_width_and_the_margins_of_the_body_do_not_narrow_the_text() {
    let blocks = blocks(
        "body { width: 85%; margin-left: 10%; margin-right: 5%; padding-left: 2em }",
        "<p>Text.</p>",
    );
    let block = texts(&blocks)[0];
    assert_eq!(block.width, None);
    assert_eq!((block.margin_left, block.margin_right), (0.0, 0.0));
}

/// A margin in `em` is in the text size of its element, as in a browser: `3em` of a
/// heading of 1.5 times the body text is 4.5 ems of the body text. A margin in `px` stays.
#[test]
fn a_margin_in_em_is_in_the_text_size_of_its_element() {
    let blocks = blocks(
        "h2 { font-size: 1.5em; margin-top: 3em; margin-bottom: 3em } \
         h3 { font-size: 1.5em; margin-top: 24px } \
         blockquote { font-size: 0.5em; margin-left: 4em }",
        "<h2>Title</h2><p>Text.</p><h3>Part</h3><blockquote><p>Quoted.</p></blockquote>",
    );
    let texts = texts(&blocks);
    assert!(
        (texts[0].space_before - 4.5).abs() < 1e-4,
        "{}",
        texts[0].space_before
    );
    assert!(
        (texts[0].space_after - 4.5).abs() < 1e-4,
        "{}",
        texts[0].space_after
    );
    assert!(
        (texts[2].space_before - 1.5).abs() < 1e-4,
        "{}",
        texts[2].space_before
    );
    assert!(
        (texts[3].margin_left - 2.0).abs() < 1e-4,
        "{}",
        texts[3].margin_left
    );
}

/// The margin of an `hr` is the space above and below its rule; without a margin, the
/// rule keeps the space of the reader.
#[test]
fn the_margin_of_an_hr_is_the_space_around_its_rule() {
    let blocks = blocks(
        "hr { margin: 1.5em auto } hr.plain { margin: 0 }",
        "<p>One.</p><hr/><p>Two.</p><hr class=\"plain\"/><p>Three.</p><hr style=\"width: 2em\"/>",
    );
    let spaces: Vec<Option<[f32; 2]>> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Rule { space, .. } => Some(*space),
            _ => None,
        })
        .collect();
    // The third rule has the margin of `hr` too.
    assert_eq!(
        spaces,
        [Some([1.5, 1.5]), Some([0.0, 0.0]), Some([1.5, 1.5])]
    );
    let none = self::blocks("", "<p>One.</p><hr/>");
    assert!(
        none.iter()
            .any(|b| matches!(b, RenderBlock::Rule { space: None, .. }))
    );
}

/// An element as wide as its text (`display: inline-block`, `display: table`) gives its
/// blocks one group: the layout makes them one column, as wide as their widest line. An
/// `inline-block` goes where the text of its parent goes; a `table` goes by its auto
/// margins. A `width` of the book is no shrink.
#[test]
fn an_element_as_wide_as_its_text_groups_its_blocks() {
    let blocks = blocks(
        ".title { text-align: center } .epigraph { display: inline-block; text-align: left } \
         .dedication { display: table; margin: 0 auto } .wide { display: table; width: 50% }",
        "<div class=\"title\"><div class=\"epigraph\"><p>Line one</p><p>Line two</p></div></div>\
         <p>After</p><div class=\"dedication\">To my mother</div>\
         <div class=\"wide\">Wide</div>",
    );
    let blocks = texts(&blocks);
    let group = blocks[0].shrink;
    assert!(group.is_some());
    assert_eq!(blocks[1].shrink, group);
    assert_eq!(
        (blocks[0].place, blocks[0].align, blocks[0].width),
        (BlockPlace::Center, TextAlignment::Start, None)
    );
    assert_eq!(blocks[2].shrink, None);
    assert!(blocks[3].shrink.is_some() && blocks[3].shrink != group);
    assert_eq!(blocks[3].place, BlockPlace::Center);
    assert_eq!(
        (blocks[4].shrink, blocks[4].width),
        (None, Some(Length::Percent(50.0)))
    );
}

/// A list takes the padding of a browser, 40 px (2.5 em): the numbers of a long list stay
/// in the column. A `padding-left` of the book replaces it, and a `margin-left` adds to it.
#[test]
fn a_list_takes_the_padding_of_a_browser() {
    let blocks = blocks(
        "ol.tight { padding-left: 1em } ol.far { margin-left: 1em }",
        "<ol><li>One</li></ol><ol class=\"tight\"><li>Two</li></ol>\
         <ol class=\"far\"><li>Three</li></ol>",
    );
    let margins: Vec<f32> = texts(&blocks).iter().map(|b| b.margin_left).collect();
    assert_eq!(margins, vec![2.5, 1.0, 3.5]);
}

/// The marker of a list item whose first block is a quotation keeps the margin of the
/// item: the number goes before the item, not into the indent of the quotation.
#[test]
fn the_marker_of_an_item_that_starts_with_a_quotation_keeps_the_margin_of_the_item() {
    let blocks = blocks(
        "",
        "<ol><li><blockquote><p>And the poet</p></blockquote></li><li><p>Plain</p></li></ol>",
    );
    let blocks = texts(&blocks);
    assert_eq!(blocks[0].marker.as_deref(), Some("1."));
    assert_eq!(
        (blocks[0].margin_left, blocks[0].marker_indent),
        (4.5, Some(2.5))
    );
    assert_eq!(blocks[1].marker_indent, None);
}

/// The blocks of a table cell keep their margins: the stanzas of a song in a play.
#[test]
fn the_blocks_of_a_cell_keep_their_margins() {
    let blocks = blocks(
        "p { margin: 0 } td p + p { margin-top: 1em }",
        "<table><tr><td>Chorus</td><td><p>One</p><p>Two</p></td></tr></table>",
    );
    let RenderBlock::Table { rows, .. } = &blocks[0] else {
        panic!("a table: {blocks:?}");
    };
    let spaces: Vec<f32> = rows[0][1].iter().map(|b| b.space_before).collect();
    assert_eq!(spaces, vec![0.0, 1.0]);
}

/// A table in a quotation takes the margins of the quotation; its cells start at their
/// columns, without them.
#[test]
fn a_table_takes_the_margins_around_it() {
    let blocks = blocks(
        "blockquote { margin: 0 2.5em }",
        "<blockquote><table><tr><td>Ferdinand</td><td>Speak.</td></tr></table></blockquote>\
         <table><tr><td>Plain</td></tr></table>",
    );
    let RenderBlock::Table { rows, style, .. } = &blocks[0] else {
        panic!("a table: {blocks:?}");
    };
    assert_eq!(style.margins, Some([2.5, 2.5]));
    assert_eq!(rows[0][0][0].margin_left, 0.0);
    assert_eq!(rows[0][0][0].margin_right, 0.0);
    let RenderBlock::Table { style, .. } = &blocks[1] else {
        panic!("a table: {blocks:?}");
    };
    assert_eq!(style.margins, None);
}

/// A cell keeps its `rowspan`.
#[test]
fn a_cell_keeps_its_rowspan() {
    let blocks = blocks(
        "",
        "<table><tr><th rowspan=\"2\">Borough</th><th colspan=\"2\">Number</th></tr>\
         <tr><th>Men</th><th>Women</th></tr></table>",
    );
    let RenderBlock::Table { style, .. } = &blocks[0] else {
        panic!("a table: {blocks:?}");
    };
    assert_eq!(style.row_spans, vec![vec![2, 1], vec![1, 1]]);
    assert_eq!(style.spans, vec![vec![1, 2], vec![1, 1]]);
}

/// A cell keeps its `vertical-align: middle`, or the one of its row if it has none.
#[test]
fn a_cell_keeps_its_vertical_align() {
    let blocks = blocks(
        "tr.together td { vertical-align: middle } tr.mid { vertical-align: middle } \
         td.top { vertical-align: top }",
        "<table><tr class=\"together\"><td>Furies</td><td>Lines</td></tr>\
         <tr class=\"mid\"><td>A</td><td class=\"top\">B</td></tr>\
         <tr><td>C</td></tr></table>",
    );
    let RenderBlock::Table { style, .. } = &blocks[0] else {
        panic!("a table: {blocks:?}");
    };
    assert_eq!(
        style.middles,
        vec![vec![true, true], vec![true, false], vec![false]]
    );
}

/// The first part of a dropped line of a poem (`vertical-align: 100%`) is a raised run;
/// the text after it is not.
#[test]
fn the_first_part_of_a_dropped_line_is_raised() {
    let blocks = blocks(
        ".dl2 span.first-child { vertical-align: 100% } .dl2 span > span.lang { \
         vertical-align: initial } .jump { vertical-align: 1.5em }",
        "<p><span class=\"dl2\"><span class=\"first-child\">That should have lived.\u{201d}</span> \
         The kiss I fear\u{2014}</span></p>\
         <p><span class=\"dl2\"><span class=\"first-child\">And <span class=\"lang\">Sprawnik</span>\
         </span> then</span></p><p>If <span class=\"jump\">this</span> is</p>",
    );
    let blocks = texts(&blocks);
    let runs_of = |i: usize| runs(blocks[i]);
    assert_eq!(runs_of(0)[0].text, "That should have lived.\u{201d}");
    assert!(runs_of(0)[0].style.drop);
    assert!(!runs_of(0)[1].style.drop);
    // A child of the raised part with its own `vertical-align` stays raised.
    let drops: Vec<(&str, bool)> = runs_of(1)
        .iter()
        .map(|r| (r.text.as_str(), r.style.drop))
        .collect();
    assert_eq!(drops, vec![("And Sprawnik", true), (" then", false)]);
    // Words raised by a length stay in their line.
    assert!(runs_of(2).iter().all(|r| !r.style.drop));
}

/// The margin of the element that starts with a picture (the `header` of a logo) is the
/// space above the picture, not under it.
#[test]
fn the_margin_above_a_picture_is_its_space_before() {
    let blocks = blocks(
        "header { margin-top: 3em } p { margin-top: 1em }",
        "<section><header><img src=\"logo.png\" alt=\"\"/></header><p>Text</p></section>\
         <p><img src=\"plain.png\" alt=\"\"/></p>",
    );
    let RenderBlock::Image(logo) = &blocks[0] else {
        panic!("a picture: {blocks:?}");
    };
    assert_eq!(logo.space_before, Some(3.0));
    assert_eq!(texts(&blocks)[0].space_before, 1.0);
    let RenderBlock::Image(plain) = &blocks[2] else {
        panic!("a picture: {blocks:?}");
    };
    assert_eq!(plain.space_before, Some(1.0));
}

/// The marker of an item of `list-style-position: inside` is the first text of its line,
/// not a marker before it; the canonical text does not hold it.
#[test]
fn a_marker_inside_is_the_first_text_of_its_line() {
    let blocks = blocks(
        "ol.inline { list-style: upper-roman inside; padding-left: 0 } \
         ol.inline > li > p { display: inline }",
        "<ol class=\"inline\"><li><p>First, I say.</p></li><li><p>Second.</p></li></ol>",
    );
    let blocks = texts(&blocks);
    assert_eq!(blocks[0].marker, None);
    let first = runs(blocks[0])[0];
    assert_eq!(first.text, "First, I say.");
    assert_eq!(first.before.as_deref(), Some("I. "));
    assert_eq!(runs(blocks[1])[0].before.as_deref(), Some("II. "));
}

/// A picture in a `figure` with side margins keeps them.
#[test]
fn a_picture_keeps_the_side_margins_around_it() {
    let blocks = blocks(
        "figure { margin: 1em 2.5em }",
        "<figure><img src=\"score.png\" alt=\"\"/></figure><p><img src=\"plain.png\" alt=\"\"/></p>",
    );
    let pictures: Vec<&ImageBlock> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Image(i) => Some(i),
            _ => None,
        })
        .collect();
    assert_eq!(pictures[0].margins, Some([2.5, 2.5]));
    assert_eq!(pictures[1].margins, None);
}

/// The top and the bottom padding of a cell are the space before its first block and
/// after its last.
#[test]
fn the_padding_of_a_cell_is_the_space_of_its_blocks() {
    let blocks = blocks(
        "p { margin: 0 } td { padding: .5em }",
        "<table><tr><td><p>One</p><p>Two</p></td></tr></table>",
    );
    let RenderBlock::Table { rows, .. } = &blocks[0] else {
        panic!("a table: {blocks:?}");
    };
    let cell = &rows[0][0];
    assert_eq!((cell[0].space_before, cell[1].space_after), (0.5, 0.5));
}

/// A rule with a `width` in a box of a `max-width` takes the smaller: the rule of 25 % of a
/// dedication of at most 80 %.
#[test]
fn a_rule_takes_the_smaller_of_its_width_and_its_max_width() {
    let blocks = blocks(
        "hr { width: 25% } section > * { display: inline-block; max-width: 80% }",
        "<section><p>To my mother</p><hr/></section>",
    );
    assert!(
        blocks.iter().any(|b| matches!(
            b,
            RenderBlock::Rule {
                width: Some(Length::Percent(25.0)),
                ..
            }
        )),
        "{blocks:?}"
    );
}

/// Only the spaces of CSS collapse (space, tab, line break): a hair space before an
/// ellipsis, held by two zero-width no-break spaces, stays, so the ellipsis does not
/// start a line.
#[test]
fn a_hair_space_does_not_collapse() {
    let blocks = blocks(
        "",
        "<p>poured\u{feff}\u{200a}\u{feff}\u{2026} and\t\n  more</p>",
    );
    assert_eq!(
        text(texts(&blocks)[0]),
        "poured\u{feff}\u{200a}\u{feff}\u{2026} and more"
    );
}

/// A quotation after a paragraph in a cell keeps its top margin (a song in a play).
#[test]
fn a_quotation_in_a_cell_keeps_its_margin() {
    let blocks = blocks(
        "p { margin: 0 } blockquote { margin: 1em 2.5em } td { padding: .5em } \
         blockquote p > span { display: block; padding-left: 1em; text-indent: -1em } \
         p > span + br { display: none }",
        "<table><tr><td><p>Sings.</p>\n<blockquote>\n<p>\n<span>Line one,</span>\n<br/>\n\
         <span>line two.</span>\n</p>\n</blockquote>\n</td></tr></table>",
    );
    let RenderBlock::Table { rows, .. } = &blocks[0] else {
        panic!("a table: {blocks:?}");
    };
    let spaces: Vec<(f32, f32)> = rows[0][0]
        .iter()
        .map(|b| (b.space_before, b.space_after))
        .collect();
    // A padding does not join a margin: the bottom margin of the quotation and the
    // padding of the cell add up.
    assert_eq!(spaces, vec![(0.5, 0.0), (1.0, 0.0), (0.0, 1.5)]);
}

/// The margins of a quotation that fills a cell are inside the padding of the cell, as in
/// a browser: a padding does not join a margin. A cell of a padding of the book marks its
/// table (`TableStyle::padded`).
#[test]
fn a_padding_does_not_join_a_margin() {
    let blocks = blocks(
        "p { margin: 0 } blockquote { margin: 1em 2.5em } td { padding: .5em } \
         div { padding-top: 2em; margin-top: 1em } div p { margin-top: 1em }",
        "<table><tr><td><blockquote><p>Verse</p></blockquote></td></tr></table>\
         <div><p>Inside</p></div>",
    );
    let RenderBlock::Table { rows, style, .. } = &blocks[0] else {
        panic!("a table: {blocks:?}");
    };
    let cell = &rows[0][0];
    assert_eq!((cell[0].space_before, cell[0].space_after), (1.5, 1.5));
    assert!(style.padded);
    assert_eq!(texts(&blocks)[0].space_before, 4.0);
}

/// A cell of a row group (`tbody`, `thead`, `tfoot`) is centred in its row, as the style
/// of a browser gives it (`tbody { vertical-align: middle }`); a cell of a row outside a
/// row group and a cell of `vertical-align: top` are not.
#[test]
fn a_cell_of_a_row_group_is_in_the_middle_of_its_row() {
    let blocks = blocks(
        "td.top { vertical-align: top }",
        "<table><tbody><tr><td>A</td><td class=\"top\">B</td></tr></tbody>\
         <tr><td>C</td></tr></table>",
    );
    let RenderBlock::Table { style, .. } = &blocks[0] else {
        panic!("a table: {blocks:?}");
    };
    assert_eq!(style.middles, vec![vec![true, false], vec![false]]);
}

/// `max-width: none` takes back the `max-width` of a rule before it.
#[test]
fn max_width_none_takes_back_a_max_width() {
    let blocks = blocks(
        "section > * { display: inline-block; margin: auto; max-width: 80% } \
         #d, #d * { display: block; max-width: none }",
        "<section id=\"d\"><p>To Freda</p></section>",
    );
    assert_eq!(texts(&blocks)[0].width, None);
}

/// The lines of a table are the sides of its cells that have a border, and the sides of
/// the table that have one: a border of a row goes to the top or the bottom of its cells,
/// a border of a row group to the cells of its first or its last row.
#[test]
fn the_borders_of_a_cell_are_its_edges() {
    let blocks = blocks(
        "table.a { border: 1px solid; border-collapse: collapse } td.b { border-left: 1px solid } \
         tr.c { border-top: 1px solid } thead { border-bottom: 1px solid }",
        "<table class=\"a\"><thead><tr><th>H</th><th>I</th></tr></thead>\
         <tbody><tr class=\"c\"><td>A</td><td class=\"b\">B</td></tr></tbody></table>\
         <table border=\"1\"><tr><td>X</td></tr></table>",
    );
    let styles: Vec<&TableStyle> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Table { style, .. } => Some(style),
            _ => None,
        })
        .collect();
    let [top, right, bottom, left] = [
        TableStyle::TOP,
        TableStyle::RIGHT,
        TableStyle::BOTTOM,
        TableStyle::LEFT,
    ];
    assert_eq!(styles[0].frame, top | right | bottom | left);
    assert_eq!(
        styles[0].edges,
        vec![vec![bottom, bottom], vec![top, top | left]]
    );
    assert_eq!(styles[1].frame, top | right | bottom | left);
    assert_eq!(styles[1].edges, vec![vec![top | right | bottom | left]]);
}

/// The margins of a rule of a `::before` are the space above and below it; a side
/// without a margin has none, as a `::before` has no margin in a browser.
#[test]
fn the_margins_of_a_rule_of_a_before_are_its_space() {
    let blocks = blocks(
        "p, blockquote { margin: 0 } \
         blockquote + blockquote::before { border-top: 1px solid; content: \"\"; \
         display: block; margin: 1.5em auto; width: 25% } \
         p + p::before { border-top: 1px solid; content: \"\"; display: block; \
         margin: auto auto 1em; width: 25% }",
        "<blockquote><p>One</p></blockquote><blockquote><p>Two</p></blockquote>\
         <p>Three</p><p>Four</p>",
    );
    let spaces: Vec<Option<[f32; 2]>> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Rule { space, .. } => Some(*space),
            _ => None,
        })
        .collect();
    assert_eq!(spaces, vec![Some([1.5, 1.5]), Some([0.0, 1.0])]);
}

/// The rule of a `::before` is inside its element: the top margin of the element is above
/// the rule, and the text of the element starts after the space below the rule.
#[test]
fn the_margin_of_an_element_is_above_the_rule_of_its_before() {
    let blocks = blocks(
        ".e + .b { margin-top: 3em } .e + .b::before { border-top: 1px solid; \
         content: \"\"; display: block; margin: auto auto 1em; width: 25% }",
        "<p class=\"e\">Epigraph</p><p class=\"b\">Summary</p>",
    );
    let RenderBlock::Rule { space, .. } = &blocks[1] else {
        panic!("a rule: {blocks:?}");
    };
    assert_eq!(*space, Some([3.0, 1.0]));
    assert_eq!(texts(&blocks)[1].space_before, 0.0);
}

/// A list of `display: inline-block` (the names of a dedication) is as wide as its text:
/// its items share one column.
#[test]
fn a_list_as_wide_as_its_text_groups_its_items() {
    let blocks = blocks(
        "section.d { text-align: center } section.d > * { display: inline-block; \
         margin: 0; max-width: 80% } ul { padding: 0; text-align: left }",
        "<section class=\"d\"><p>Dedicated to</p><ul><li><p>Mr. Harry Knight</p></li>\
         <li><p>Major Albert Bond Lambert</p></li></ul></section>",
    );
    let groups: Vec<Option<u32>> = texts(&blocks).iter().map(|b| b.shrink).collect();
    assert!(groups[1].is_some(), "{groups:?}");
    assert_eq!(groups[1], groups[2]);
    assert_ne!(groups[0], groups[1]);
}

/// `all: initial` and `all: inherit` take back each declaration of the rules before them
/// and the defaults of the reader: the author line of the header of Project Gutenberg
/// loses the margin of `#pg-header div`, the heading loses the padding and the capitals
/// of `h2`, and an item of `display: block` has no marker.
#[test]
fn all_takes_back_the_rules_before_it() {
    let blocks = blocks(
        "#h div { margin-left: 2em } #h #a { all: initial; margin-top: 0 } \
         h2 { padding-top: 1em; margin-top: 1em; text-transform: uppercase } \
         #f { all: inherit; margin-top: 0; text-align: center } \
         ul { text-align: justify } #f li, #g li { all: initial; display: block }",
        "<div id=\"h\"><p>Title</p><div id=\"a\"><p>Author</p></div></div>\
         <h2 id=\"f\">Heading</h2><ul id=\"g\"><li>Item</li></ul>",
    );
    let blocks = texts(&blocks);
    assert_eq!(blocks[1].margin_left, blocks[0].margin_left);
    assert_eq!(blocks[2].space_before, 0.0);
    assert_eq!(runs(blocks[2])[0].style.transform, TextTransform::None);
    assert_eq!(blocks[3].marker, None);
    assert_eq!(blocks[3].align, TextAlignment::Start);
}

/// A `br` that ends no line of text is an empty line, as in a browser: a `br` between two
/// blocks and a `br` at the start of a block give an empty line at the start of the next
/// block, and a second `br` at the end of a block is an empty line. The `br` of a cell
/// stays in its cell.
#[test]
fn a_br_that_ends_no_text_is_an_empty_line() {
    let blocks = blocks(
        "",
        "<div><p>A</p><br/><p>B</p></div><p><br/><br/>C</p><p>D<br/><br/></p><p>E<br/></p>\
         <table><tr><td>X</td><td><br/></td></tr></table><p>F</p>",
    );
    let blocks = texts(&blocks);
    let shown: Vec<(String, u32)> = blocks.iter().map(|b| (text(b), b.lines_before)).collect();
    let shown: Vec<(&str, u32)> = shown.iter().map(|(t, n)| (t.as_str(), *n)).collect();
    // The `br` between two blocks is an empty line before the next block, outside it: the
    // first line of the block keeps its indent.
    assert_eq!(
        shown,
        vec![
            ("A", 0),
            ("B", 1),
            ("||C", 0),
            ("D|", 0),
            ("E", 0),
            ("F", 0)
        ]
    );
}

/// `all: inherit` gives an element the side margins of its parent: the quotation of the
/// licence of Project Gutenberg is narrower on the right by the margin of its
/// `blockquote` twice.
#[test]
fn all_inherit_gives_the_side_margins_of_the_parent() {
    let blocks = blocks(
        "blockquote { margin: 1em 2.5em } #f div { all: inherit; display: block; \
         margin-left: 2em }",
        "<div id=\"f\"><blockquote><div><p>Quoted</p></div></blockquote></div>",
    );
    let block = texts(&blocks)[0];
    assert_eq!((block.margin_left, block.margin_right), (4.5, 5.0));
}

/// A `blockquote` has a right margin as well as a left one, as in a browser.
#[test]
fn a_quotation_has_a_right_margin() {
    let blocks = blocks("", "<blockquote><p>Quoted</p></blockquote>");
    let block = texts(&blocks)[0];
    assert_eq!(block.margin_right, block.margin_left);
}

/// A percentage of a side margin is a part of the width of the containing block, and a
/// percentage of `text-indent` a part of the width of the block itself, as in a browser:
/// a quotation in a quotation, and the line of a title page with a hanging indent.
#[test]
fn a_percentage_is_a_part_of_the_containing_block() {
    let blocks = blocks(
        "blockquote { margin: 1.5em 10% } div.line { margin-left: 20%; text-indent: -20% }",
        "<blockquote><blockquote><p>Ps. 143.</p></blockquote><div class=\"line\">PAR</div>\
         </blockquote>",
    );
    let blocks = texts(&blocks);
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    // The column is 29.5 em; the outer quotation leaves 23.6 em.
    assert!(
        near(blocks[0].margin_left, 2.95 + 2.36),
        "{}",
        blocks[0].margin_left
    );
    assert!(
        near(blocks[1].margin_left, 2.95 + 4.72),
        "{}",
        blocks[1].margin_left
    );
    assert!(
        near(blocks[1].text_indent, -0.2 * (23.6 - 4.72)),
        "{}",
        blocks[1].text_indent
    );
}

/// `text-decoration` draws a line under the text of its element (`a[href] { text-decoration:
/// underline }`) or takes back the line of a `u`; a `del` keeps its line through the text.
#[test]
fn text_decoration_gives_the_line_under_the_text() {
    let blocks = blocks(
        "a[href] { text-decoration: underline } u.plain { text-decoration: none }\n\
         span.dotted { text-decoration: underline dotted red } span.through { text-decoration-line: line-through }",
        "<p><a href=\"x.html\">link</a> <u class=\"plain\">plain</u> <u>under</u> \
         <span class=\"dotted\">dotted</span> <span class=\"through\">through</span> \
         <del>gone</del> <a>name</a></p>",
    );
    let lines: Vec<(String, bool, bool)> = runs(texts(&blocks)[0])
        .iter()
        .filter(|r| !r.text.trim().is_empty())
        .map(|r| {
            (
                r.text.trim().to_owned(),
                r.style.underline,
                r.style.strikethrough,
            )
        })
        .collect();
    assert_eq!(
        lines,
        vec![
            ("link".to_owned(), true, false),
            ("plain".to_owned(), false, false),
            ("under".to_owned(), true, false),
            ("dotted".to_owned(), true, false),
            ("through".to_owned(), false, true),
            ("gone".to_owned(), false, true),
            ("name".to_owned(), false, false),
        ]
    );
}

/// The top and the bottom margin of a table are the space around it, as the margins of a
/// block; a table of the margins of the reader keeps the space of the reader.
#[test]
fn the_margins_of_a_table_are_its_space() {
    let blocks = blocks(
        "table.wide { margin: 1.5em 0 2em }",
        "<table class=\"wide\"><tr><td>A</td></tr></table>\
         <table><tr><td>B</td></tr></table>",
    );
    let spaces: Vec<Option<[f32; 2]>> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Table { style, .. } => Some(style.space),
            _ => None,
        })
        .collect();
    assert_eq!(spaces, vec![Some([1.5, 2.0]), None]);
}

/// The markers of empty items of nested lists show, on one line, as in a browser: the
/// signature "G. J. H." of a book of lists whose items have no text. The marker of an item
/// whose first text is in a nested item shows before the marker of the nested item.
#[test]
fn the_markers_of_empty_items_show() {
    let blocks = blocks(
        "ol.ua { list-style: upper-alpha }",
        "<p>Preface.</p>\
         <ol class=\"ua\" start=\"7\"><li><ol class=\"ua\" start=\"10\"><li>\
         <ol class=\"ua\" start=\"8\"><li></li></ol></li></ol></li></ol>\
         <p>After.</p>\
         <ol><li><ol type=\"a\"><li>Nested</li><li>Next</li></ol></li></ol>",
    );
    let markers: Vec<(String, Option<String>)> = texts(&blocks)
        .iter()
        .map(|b| (text(b), b.marker.clone()))
        .collect();
    assert_eq!(
        markers,
        vec![
            ("Preface.".to_owned(), None),
            (String::new(), Some("G. J. H.".to_owned())),
            ("After.".to_owned(), None),
            ("Nested".to_owned(), Some("1. a.".to_owned())),
            ("Next".to_owned(), Some("b.".to_owned())),
        ]
    );
    // The markers stand before the innermost empty item, three lists in: "G." stays in
    // the column.
    assert_eq!(texts(&blocks)[1].margin_left, 7.5);
}

/// The `br` of a paragraph of no text (`<p><br/></p>`) is an empty line between the two
/// blocks around it, not the first line of the next paragraph: the next paragraph keeps its
/// indent. Before a rule, the empty lines are a block of their own above the rule.
#[test]
fn the_br_of_an_empty_paragraph_is_an_empty_line_before_the_next_block() {
    let blocks = blocks(
        "p { text-indent: 1em }",
        "<p>A</p><p><br/></p><p>B</p><p><br/> <br/></p><hr/><p>C</p>",
    );
    let shown: Vec<(String, u32, f32)> = blocks
        .iter()
        .map(|b| match b {
            RenderBlock::Text(t) => (text(t), t.lines_before, t.text_indent),
            RenderBlock::Rule { .. } => ("rule".to_owned(), 0, 0.0),
            _ => ("other".to_owned(), 0, 0.0),
        })
        .collect();
    let shown: Vec<(&str, u32, f32)> = shown.iter().map(|(t, n, i)| (t.as_str(), *n, *i)).collect();
    assert_eq!(
        shown,
        vec![
            ("A", 0, 1.0),
            ("B", 1, 1.0),
            ("", 2, 0.0),
            ("rule", 0, 0.0),
            ("C", 0, 1.0)
        ]
    );
}

/// A `br` after an `inline-block` ends the line of the `inline-block`, as in a browser: it
/// is no empty line. A second `br` is.
#[test]
fn a_br_after_an_inline_block_ends_its_line() {
    let blocks = blocks(
        "span.i { display: inline-block; margin-left: 3em }",
        "<div><span class=\"i\">One</span><br/><span class=\"i\">Two</span><br/>\
         <span class=\"i\">Three</span><br/><br/>Four</div>",
    );
    let shown: Vec<(String, u32)> = texts(&blocks)
        .iter()
        .map(|b| (text(b), b.lines_before))
        .collect();
    let shown: Vec<(&str, u32)> = shown.iter().map(|(t, n)| (t.as_str(), *n)).collect();
    assert_eq!(
        shown,
        vec![("One", 0), ("Two", 0), ("Three", 0), ("Four", 1)]
    );
}

/// A list in a list has no top and no bottom margin, as in a browser (`ul ol { margin: 0
/// }`); a margin of the book stays.
#[test]
fn a_list_in_a_list_has_no_margin_of_the_reader() {
    let blocks = blocks(
        "ol.m { margin: 1em 0 }",
        "<ul><li>A<ol><li>B</li></ol>C</li></ul><ul><li>D<ol class=\"m\"><li>E</li></ol></li></ul>",
    );
    let spaces: Vec<(String, f32, f32)> = texts(&blocks)
        .iter()
        .map(|b| (text(b), b.space_before, b.space_after))
        .collect();
    let space = |t: &str| {
        spaces
            .iter()
            .find(|(text, _, _)| text == t)
            .map(|(_, before, after)| (*before, *after))
            .unwrap_or_else(|| panic!("no block {t:?} in {spaces:?}"))
    };
    assert_eq!(space("B"), (0.0, 0.0));
    assert_eq!(space("C").0, 0.0);
    assert_eq!(space("E").0, 1.0);
}

/// `text-decoration: overline` draws a line over the text (the vinculum of a formula).
#[test]
fn an_overline_reaches_the_run() {
    let blocks = blocks(
        "span.over { text-decoration: overline }",
        "<p>T <span class=\"over\">X</span></p>",
    );
    let lines: Vec<(String, bool)> = runs(texts(&blocks)[0])
        .iter()
        .map(|r| (r.text.clone(), r.style.overline))
        .collect();
    assert_eq!(
        lines,
        vec![("T ".to_owned(), false), ("X".to_owned(), true)]
    );
}

/// The text of a paragraph after a block in it (a centred equation of `display: block`) is
/// not the first line of the paragraph: it has no indent, as in a browser.
#[test]
fn the_text_after_a_block_in_a_paragraph_has_no_indent() {
    let blocks = blocks(
        "p { text-indent: 1em } span.b { display: block; text-indent: 0 }",
        "<p>Before <span class=\"b\">x = y</span> after.</p><p>Next.</p>",
    );
    let shown: Vec<(String, f32)> = texts(&blocks)
        .iter()
        .map(|b| (text(b).trim().to_owned(), b.text_indent))
        .collect();
    assert_eq!(
        shown,
        vec![
            ("Before".to_owned(), 1.0),
            ("x = y".to_owned(), 0.0),
            ("after.".to_owned(), 0.0),
            ("Next.".to_owned(), 1.0)
        ]
    );
}

/// The top margin of the element that holds an `hr` joins the margin of the rule: a rule in
/// a `div` of `margin: 2em 0` has 2 em above it.
#[test]
fn the_margin_around_an_hr_is_above_its_rule() {
    let blocks = blocks(
        "div.tb { margin: 2em 0 } p { margin: 1em 0 }",
        "<p>A</p><div class=\"tb\"><hr/></div><p>B</p>",
    );
    let spaces: Vec<Option<[f32; 2]>> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Rule { space, .. } => Some(*space),
            _ => None,
        })
        .collect();
    // The bottom margin of the `div` is below the rule
    // (`the_margin_below_an_hr_in_an_element_is_below_its_rule`).
    assert_eq!(spaces, vec![Some([2.0, 2.0])]);
}

/// `vertical-align: top` or `text-top` of a `sup` keeps it raised: a browser puts the top of
/// the small number at the top of the line (`sup { vertical-align: top }` of Project
/// Gutenberg). Of other text, `top` changes nothing.
#[test]
fn a_sup_of_vertical_align_top_stays_raised() {
    let blocks = blocks(
        "sup { vertical-align: top; font-size: 0.6em } span.t { vertical-align: text-top }",
        "<p>A<sup>1</sup> <span class=\"t\">B</span></p>",
    );
    let raised: Vec<(String, bool)> = runs(texts(&blocks)[0])
        .iter()
        .map(|r| (r.text.clone(), r.style.superscript))
        .collect();
    assert_eq!(
        raised,
        vec![
            ("A".to_owned(), false),
            ("1".to_owned(), true),
            (" B".to_owned(), false)
        ]
    );
}

/// Two `br` elements at the end of a block after a link, with a white space between them
/// (the contents of Project Gutenberg), give one empty line, as in a browser. The same
/// holds in a table cell.
#[test]
fn two_br_after_a_link_at_the_end_of_a_block_give_an_empty_line() {
    let blocks = blocks(
        ".toc2 { margin-left: 3%; margin-top: 1em; margin-bottom: 1em }",
        "<div class=\"toc2\"><a href=\"#w\"> One. </a><br/>\n<a href=\"#x\"> Critique. </a><br/>\n<br/>\n</div>\
         <a href=\"#z\"> <b>N</b></a><br/>\n<div class=\"toc2\"><a href=\"#v\"> M </a><br/></div>\
         <table><tr><td> <a href=\"#y\">Scene</a><br/>\n<br/>\n</td></tr></table>",
    );
    let mut shown: Vec<String> = texts(&blocks).iter().map(|b| text(b)).collect();
    for block in &blocks {
        if let RenderBlock::Table { rows, .. } = block {
            shown.extend(rows.iter().flatten().flatten().map(text));
        }
    }
    assert_eq!(shown, vec!["One.|Critique.|", "N", "M", "Scene|"]);
}

/// The empty lines of a paragraph of only `br` elements before a picture are above the
/// picture (the four empty lines around each picture of a book of Project Gutenberg).
#[test]
fn the_br_of_an_empty_paragraph_before_a_picture_are_above_it() {
    let blocks = blocks(
        "",
        "<div><table><tr><td>X</td></tr></table></div><p><br/>\n<br/>\n<br/>\n<br/></p>\
         <div class=\"c1\"><img alt=\"\" src=\"logo.png\" height=\"1038\" width=\"832\"/></div>",
    );
    let shown: Vec<String> = blocks
        .iter()
        .map(|b| match b {
            RenderBlock::Text(t) => format!("text {} {}", text(t), t.lines_before),
            RenderBlock::Image(_) => "image".to_owned(),
            RenderBlock::Table { .. } => "table".to_owned(),
            _ => "other".to_owned(),
        })
        .collect();
    assert_eq!(shown, vec!["table", "text  4", "image"]);
}

/// The blocks of an element of a border share the left edge of its box: the margin of the
/// element, before its padding (`BlockBorder::left_at`). A paragraph of a margin of its own
/// inside the box keeps that edge (`.tnote p { margin-left: 2em }`).
#[test]
fn the_blocks_of_a_border_share_its_left_edge() {
    let blocks = blocks(
        ".tnote { border: dashed 1px; padding: 1em; margin-left: 1em } .tnote p { margin-left: 2em }",
        "<div class=\"tnote\"><h2>Note</h2><p>Text.</p></div><p>After.</p>",
    );
    let edges: Vec<(String, f32, Option<f32>)> = texts(&blocks)
        .iter()
        .map(|b| (text(b), b.margin_left, b.border.left_at))
        .collect();
    assert_eq!(
        edges,
        vec![
            ("Note".to_owned(), 2.0, Some(1.0)),
            ("Text.".to_owned(), 4.0, Some(1.0)),
            ("After.".to_owned(), 0.0, None)
        ]
    );
}

/// The empty lines of a paragraph of only `br` elements before a heading are above the
/// heading: one for `<p><br/></p>`, two for `<p><br/><br/></p>` (the title page of a book
/// of Project Gutenberg).
#[test]
fn the_br_of_an_empty_paragraph_before_a_heading_are_above_it() {
    let blocks = blocks(
        "",
        "<h1>WALDEN</h1>\n<p><br/></p>\n<h2>By Henry</h2>\n<p><br/>\n<br/></p>\n<h2>Contents</h2>",
    );
    let shown: Vec<(String, u32)> = texts(&blocks)
        .iter()
        .map(|b| (text(b), b.lines_before))
        .collect();
    let shown: Vec<(&str, u32)> = shown.iter().map(|(t, n)| (t.as_str(), *n)).collect();
    assert_eq!(shown, vec![("WALDEN", 0), ("By Henry", 1), ("Contents", 2)]);
}

/// The margins of a paragraph of only `br` elements do not join across its empty lines, as
/// in a browser: its top margin is above the lines, and its bottom margin joins the margin
/// of the next block below them.
#[test]
fn the_margins_of_an_empty_paragraph_stay_around_its_lines() {
    let blocks = blocks(
        "p { margin: .75em 0 } h2 { margin: 1.1em 0 }",
        "<h1>T</h1><p><br/></p><h2>By</h2><p>A</p><p><br/></p><p>B</p>",
    );
    let shown: Vec<(String, u32, f32)> = texts(&blocks)
        .iter()
        .map(|b| {
            (
                text(b),
                b.lines_before,
                (b.space_before * 100.0).round() / 100.0,
            )
        })
        .collect();
    let shown: Vec<(&str, u32, f32)> = shown.iter().map(|(t, n, s)| (t.as_str(), *n, *s)).collect();
    assert_eq!(
        shown,
        // The margin of an `h2` is in its text size: 1.1 em of 1.4 is 1.54.
        vec![
            ("T", 0, 1.1),
            ("By", 1, 2.29),
            ("A", 0, 0.75),
            ("B", 1, 1.5)
        ]
    );
}

/// A keyword of a size (`x-large`, `large`, `medium`) is a size of the root, not of the
/// parent, as in a browser: the lines of a title in an `h1` of the sizes `x-large` and
/// `medium` are smaller than the `h1`, and an `x-large` block is 1.5 times the body text.
#[test]
fn a_keyword_of_a_size_is_of_the_root() {
    let blocks = blocks(
        ".ph2 { font-size: x-large } .ph4 { font-size: medium } div.big { font-size: x-large }",
        "<h1>THE <span class=\"ph2\">BOOK</span> <span class=\"ph4\">OF</span></h1>\
         <div class=\"big\">Big</div>",
    );
    let blocks = texts(&blocks);
    let title = blocks[0];
    let sizes: Vec<(String, f32)> = runs(title)
        .iter()
        .map(|r| {
            (
                r.text.trim().to_owned(),
                (title.scale * r.style.scale * 100.0).round() / 100.0,
            )
        })
        .collect();
    assert_eq!(
        sizes,
        vec![
            ("THE".to_owned(), 1.6),
            ("BOOK".to_owned(), 1.5),
            ("".to_owned(), 1.6),
            ("OF".to_owned(), 1.0)
        ]
    );
    assert_eq!(blocks[1].scale, 1.5);
}

/// The bottom margin of the element that holds an `hr` joins the space below the rule: a
/// rule in a `div` of `margin: 2em 0` has 2 em below it too, and sits in the middle.
#[test]
fn the_margin_below_an_hr_in_an_element_is_below_its_rule() {
    let blocks = blocks(
        "div.tb { margin: 2em 0 } p { margin: 1em 0 }",
        "<p>A</p><div class=\"tb\"><hr/></div><p>B</p><div><hr/></div>",
    );
    let spaces: Vec<Option<[f32; 2]>> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Rule { space, .. } => Some(*space),
            _ => None,
        })
        .collect();
    assert_eq!(spaces, vec![Some([2.0, 2.0]), None]);
}

/// An empty cell of a table gives its padding and its margin to no block outside the table:
/// the heading above a contents table of empty cells keeps its own space below it.
#[test]
fn an_empty_cell_does_not_push_the_block_before_the_table() {
    let blocks = blocks(
        "h2 { margin: 1em 0 } td { padding: 0.25em }",
        "<h2>CONTENTS</h2><table><tr><td></td><td>ESSAY I</td><td></td></tr>\
         <tr><td></td><td>ESSAY II</td><td></td></tr></table>",
    );
    let heading = texts(&blocks)[0];
    assert_eq!(text(heading), "CONTENTS");
    // 1 em of the `h2`, in its text size of 1.4.
    assert_eq!((heading.space_after * 100.0).round() / 100.0, 1.4);
}

/// The names of the persons of a play and the links of the imprint of Standard Ebooks:
/// `hyphens: none` of an element is of each run in it, and the runs outside keep the
/// hyphenation of the reader.
#[test]
fn hyphens_none_is_of_the_blocks_of_its_element() {
    let blocks = blocks(
        ".whole { -webkit-hyphens: none } .whole p { hyphens: auto }",
        "<p>Before</p><div class=\"whole\"><p>Again</p><div>Inside</div></div>\
         <p>A <a href=\"#x\" style=\"hyphens: none\">link</a></p>",
    );
    let flags: Vec<Vec<(String, bool)>> = texts(&blocks)
        .iter()
        .map(|b| {
            runs(b)
                .iter()
                .map(|r| (r.text.clone(), r.style.no_hyphenation))
                .collect()
        })
        .collect();
    let run = |text: &str, none: bool| (text.to_owned(), none);
    assert_eq!(
        flags,
        vec![
            vec![run("Before", false)],
            vec![run("Again", false)],
            vec![run("Inside", true)],
            vec![run("A ", false), run("link", true)],
        ]
    );
}

/// The text of an element of `visibility: hidden` does not show: the word of a button that
/// a script of the book shows.
#[test]
fn an_element_of_visibility_hidden_does_not_show() {
    let blocks = blocks(
        ".off { visibility: hidden }",
        "<p>play <button style=\"visibility:hidden\">MUTED</button><span class=\"off\">x</span>\
         pause</p>",
    );
    let text: String = runs(texts(&blocks)[0])
        .iter()
        .map(|r| r.text.as_str())
        .collect();
    assert_eq!(text, "play pause");
}

/// `text-align-last` is inherited: the paragraphs of a footer of `text-align-last: center`
/// centre their last lines; `auto` takes it back.
#[test]
fn the_paragraphs_of_an_element_take_its_text_align_last() {
    let blocks = blocks(
        "footer { text-align: justify; text-align-last: center } p.auto { text-align-last: auto }",
        "<footer><p>One.</p><p class=\"auto\">Two.</p></footer><p>Three.</p>",
    );
    let lasts: Vec<_> = texts(&blocks).iter().map(|b| b.align_last).collect();
    assert_eq!(lasts, vec![Some(TextAlignment::Center), None, None]);
}

/// A box as wide as its text that holds a table of `width: 100%` (the epigraph of a play
/// in a chapter header of Standard Ebooks) is as wide as its `max-width`: the table fills
/// the box, and the citation under it is at the right edge of the box.
#[test]
fn a_box_as_wide_as_its_text_that_holds_a_table_takes_its_most_width() {
    let blocks = blocks(
        ".epigraph { display: table; margin: auto; max-width: 80% } table { width: 100% } \
         cite { display: block; text-align: right }",
        "<blockquote class=\"epigraph\"><table><tr><td>Hamlet</td><td>To be.</td></tr>\
         </table><cite>Hamlet</cite></blockquote>",
    );
    let style = table_style(&blocks);
    assert_eq!(
        (style.width, style.place),
        (Some(Length::Percent(80.0)), BlockPlace::Center)
    );
    let cite = *texts(&blocks).last().expect("the citation");
    assert_eq!(cite.shrink, None);
    assert_eq!(
        (cite.width, cite.place),
        (Some(Length::Percent(80.0)), BlockPlace::Center)
    );
    assert_eq!(cite.align, TextAlignment::End);
}

/// The margins of a box as wide as its text (`inline-block`, `table`) do not join the
/// margins around it or the margins in it, as in a browser: the 1 em of a subtitle adds to
/// the 3 em of the heading before it and of the poem after it.
#[test]
fn the_margins_of_a_box_as_wide_as_its_text_do_not_join() {
    let blocks = blocks(
        "h3 { font-size: 1em; margin: 0 0 3em } .sub { display: inline-block; margin: 1em 0 } \
         .sub p { margin: 0.5em 0 } .poem { margin-top: 3em }",
        "<h3>France</h3><div class=\"sub\"><p>The 18th Year</p></div><p class=\"poem\">Poet</p>",
    );
    let texts = texts(&blocks);
    let spaces: Vec<(f32, f32)> = texts
        .iter()
        .map(|b| (b.space_before, b.space_after))
        .collect();
    assert_eq!(spaces, vec![(0.0, 0.0), (4.5, 0.0), (4.5, 0.6)]);
}

/// A line under an inline element (`ins { border-bottom: thin dotted gray }`, the
/// corrections of a transcriber) shows as a line under its text.
#[test]
fn a_bottom_border_of_an_inline_element_is_a_line_under_its_text() {
    let blocks = blocks(
        "ins { text-decoration: none; border-bottom: thin dotted gray }",
        "<p>a <ins>corrected</ins> word</p>",
    );
    let runs = runs(texts(&blocks)[0]);
    let under: Vec<(&str, bool)> = runs
        .iter()
        .map(|r| (r.text.as_str(), r.style.underline))
        .collect();
    assert_eq!(
        under,
        vec![("a ", false), ("corrected", true), (" word", false)]
    );
}

/// The padding of a box of a border is inside its lines, with the margins of the blocks
/// in it: a margin does not join through a border. `BlockBorder::pad_top` and `pad_bottom`
/// are the space between a line and the text.
#[test]
fn the_padding_of_a_box_is_inside_its_lines() {
    let blocks = blocks(
        "div.box { border: 1px solid; padding: 1em; margin: 2em 0 } p { margin: 0.5em 0 }",
        "<div class=\"box\"><p>A</p><p>B</p></div>",
    );
    let texts = texts(&blocks);
    let (first, last) = (texts[0], texts[1]);
    assert!(first.border.top && last.border.bottom);
    assert_eq!((first.space_before, first.border.pad_top), (3.5, 1.5));
    assert_eq!((last.space_after, last.border.pad_bottom), (3.5, 1.5));
    assert_eq!((first.border.pad_bottom, last.border.pad_top), (0.0, 0.0));
}

/// A line at the top of a box stops the join of the margins, as a padding does: the top
/// margin of a heading in a box of no padding is inside the line, below it, and the
/// margin of the box is outside it.
#[test]
fn the_top_margin_of_a_block_in_a_box_is_inside_its_line() {
    let blocks = blocks(
        "header { border-style: solid; border-width: 2px 0 1px 0; margin: 3em 0 } \
         h2 { margin: 0.75em 0; font-size: 2em }",
        "<header><h2>Welcome</h2></header>",
    );
    let heading = texts(&blocks)[0];
    assert!(heading.border.top && heading.border.bottom);
    assert!(!heading.border.left && !heading.border.right);
    assert_eq!((heading.space_before, heading.border.pad_top), (4.5, 1.5));
    assert_eq!((heading.space_after, heading.border.pad_bottom), (4.5, 1.5));
}

/// A `figure` has the side margins of a browser (`figure { margin: 1em 40px }`): its
/// caption and its table are 40 px (2.5 em) from the sides of the column. A margin of the
/// book replaces them.
#[test]
fn a_figure_has_the_side_margins_of_a_browser() {
    let figure = blocks(
        "",
        "<figure><p>List of Governors</p><table><tr><td>A</td></tr></table></figure>",
    );
    let caption = texts(&figure)[0];
    assert_eq!((caption.margin_left, caption.margin_right), (2.5, 2.5));
    assert_eq!(table_style(&figure).margins, Some([2.5, 2.5]));
    let flush = blocks("figure { margin: 1em 0 }", "<figure><p>Map</p></figure>");
    let caption = texts(&flush)[0];
    assert_eq!((caption.margin_left, caption.margin_right), (0.0, 0.0));
}

/// A picture in a line takes the `text-align` that the book gives its paragraph (a logo at
/// the end of a paragraph of `text-align: right`; the start of a line of `dir="rtl"` is at
/// the right). A picture under no alignment of the book stays in the centre, and a picture
/// of `display: block` or of a `float` keeps its own place.
#[test]
fn a_picture_takes_the_alignment_that_the_book_gives_its_line() {
    let blocks = blocks(
        "p.logo { text-align: right } div.l { text-align: left } img.b { display: block }\n\
         img.f { float: left } div.rtl { text-align: start }",
        "<p class=\"logo\"><img src=\"a.png\" alt=\"\"/></p>\
         <div class=\"l\"><p><img src=\"b.png\" alt=\"\"/></p></div>\
         <p><img src=\"c.png\" alt=\"\"/></p>\
         <p class=\"logo\"><img class=\"b\" src=\"d.png\" alt=\"\"/></p>\
         <p class=\"logo\"><img class=\"f\" src=\"e.png\" alt=\"\"/></p>\
         <div class=\"rtl\" dir=\"rtl\"><img src=\"f.png\" alt=\"\"/></div>",
    );
    let places: Vec<Option<BlockPlace>> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Image(i) => Some(i.place),
            _ => None,
        })
        .collect();
    assert_eq!(
        places,
        vec![
            Some(BlockPlace::End),
            Some(BlockPlace::Start),
            None,
            None,
            Some(BlockPlace::Start),
            Some(BlockPlace::End),
        ]
    );
}

/// A height in percent of a picture is a part of the height of its parent: the logo of a
/// book of a `span` of `height: 4em` with `img { height: 100% }` is 4 em high. Under a
/// parent of no height, the percentage stays, and the layout takes no height from it.
#[test]
fn a_height_in_percent_of_a_picture_is_a_part_of_its_parent() {
    let blocks = blocks(
        ".block { display: inline-block; height: 4em } .block img, img.free { height: 100% }",
        "<p><span class=\"block\"><img src=\"logo.png\" alt=\"\"/></span></p>\
         <p><img class=\"free\" src=\"b.png\" alt=\"\"/></p>",
    );
    let heights: Vec<Option<Length>> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Image(i) => Some(i.css_height),
            _ => None,
        })
        .collect();
    assert_eq!(
        heights,
        vec![Some(Length::Em(4.0)), Some(Length::Percent(100.0))]
    );
}

/// A style sheet of `rel="alternate stylesheet"` is a choice that a browser leaves off: the
/// reader reads only the style sheets of `rel="stylesheet"`.
#[test]
fn an_alternate_style_sheet_does_not_apply() {
    let sheet = |href: &str| {
        Some(match href {
            "v.css" => "p { text-align: center }".to_owned(),
            _ => "p { font-style: italic }".to_owned(),
        })
    };
    let resolver = Resolver {
        style_sheet: &sheet,
        link: &no_link,
        footnote: &no_footnote,
        image: &image,
    };
    let html = "<html><head><link rel=\"stylesheet\" href=\"v.css\"/>\
                <link rel=\"alternate stylesheet\" href=\"h.css\" title=\"h\"/></head>\
                <body><p>Text</p></body></html>";
    let blocks = build_chapter(html, &resolver).blocks;
    let block = texts(&blocks)[0];
    assert_eq!(block.align, ryn_api::TextAlignment::Center);
    assert!(!runs(block)[0].style.italic);
}

/// An indent in `pt` or `px` is a length of the page, as a margin is: a hanging indent of
/// a small paragraph starts its first line at the edge. An indent in `em` stays in the ems
/// of the paragraph.
#[test]
fn an_indent_in_points_is_as_long_as_a_margin_in_points() {
    let blocks = blocks(
        "p { font-size: 0.8em } p.hang { margin-left: 18pt; text-indent: -18pt } \
         p.em { text-indent: 2em }",
        "<p class=\"hang\">Hang</p><p class=\"em\">Em</p>",
    );
    let blocks = texts(&blocks);
    let hang = blocks[0];
    assert!(
        (hang.margin_left - 1.5).abs() < 1e-4,
        "{}",
        hang.margin_left
    );
    let first = hang.text_indent * ryn_api::font_scale(hang.scale);
    assert!((first + 1.5).abs() < 1e-4, "{first}");
    assert!(
        (blocks[1].text_indent - 2.0).abs() < 1e-4,
        "{}",
        blocks[1].text_indent
    );
}

/// An `hr` of width 0, or of borders of no style and no background, shows no line, as in a
/// browser: only its space stays. A background keeps the line.
#[test]
fn an_hr_of_no_width_or_no_border_style_shows_no_line() {
    let blocks = blocks(
        "hr.none { width: 0; margin: 0.5em 0 } hr.plain { border: 1px; margin: 2em 0 } \
         hr.filled { border: none; height: 1px; background-color: #000 }",
        "<p>One</p><hr class=\"none\"/><p>Two</p><hr class=\"plain\"/><p>Three</p>\
         <hr class=\"filled\"/><p>Four</p>",
    );
    let kinds: Vec<String> = blocks
        .iter()
        .map(|b| match b {
            RenderBlock::Text(t) => format!("{} {:.1}", text(t), t.space_before),
            RenderBlock::Rule { .. } => "rule".to_owned(),
            _ => "other".to_owned(),
        })
        .collect();
    assert_eq!(
        kinds,
        // The margins of an `hr` do not join each other, as in a browser (its `overflow:
        // hidden`): each joins the margin of the block on its side.
        vec!["One 0.6", "Two 1.1", "Three 4.0", "rule", "Four 0.6"]
    );
}

/// A table in a box of a border is inside the box: the sides of the box are beside the
/// table, the bottom line of the box is under a table at its end, and the top line is over
/// a table at its start.
#[test]
fn a_table_in_a_box_of_a_border_is_inside_its_lines() {
    let css = ".boxed { padding: 1em; border: 1px solid black }";
    let row = "<table><tr><td>a</td><td>b</td></tr></table>";
    let end = blocks(
        css,
        &format!("<div class=\"boxed\"><p>Notes:</p>{row}</div><p>After</p>"),
    );
    let border = |block: &RenderBlock| match block {
        RenderBlock::Text(t) => t.border,
        RenderBlock::Table { style, .. } => style.border,
        _ => Default::default(),
    };
    let sides = |b: ryn_api::BlockBorder| (b.top, b.bottom, b.left, b.right);
    let at_end: Vec<_> = end.iter().map(|b| sides(border(b))).collect();
    assert_eq!(
        at_end,
        vec![
            (true, false, true, true),
            (false, true, true, true),
            (false, false, false, false)
        ]
    );
    assert!(border(&end[1]).pad_bottom >= 1.0, "{:?}", border(&end[1]));
    let start = blocks(
        css,
        &format!("<div class=\"boxed\">{row}<p>Notes</p></div>"),
    );
    let at_start: Vec<_> = start.iter().map(|b| sides(border(b))).collect();
    assert_eq!(
        at_start,
        vec![(true, false, true, true), (false, true, true, true)]
    );
}

/// The right line of a box of a border is at the right edge of the box, outside its
/// padding (`BlockBorder::right_at`), as the left line is at its left edge.
#[test]
fn the_right_line_of_a_box_is_at_its_right_edge() {
    let blocks = blocks(
        ".boxed { padding: 1em; border: 1px solid black } .narrow { margin-right: 2em }",
        "<div class=\"boxed\"><p>One</p></div><div class=\"boxed narrow\"><p>Two</p></div>",
    );
    let edges: Vec<(Option<f32>, Option<f32>)> = texts(&blocks)
        .iter()
        .map(|t| (t.border.left_at, t.border.right_at))
        .collect();
    assert_eq!(edges, vec![(Some(0.0), Some(0.0)), (Some(0.0), Some(2.0))]);
}

/// A picture of `max-width: 100%` in a figure of a width is at most as wide as the figure:
/// `figure.left { width: 45% }` and `hgroup + figure { max-width: 70% }`.
#[test]
fn a_picture_is_at_most_as_wide_as_its_figure() {
    let blocks = blocks(
        "figure.left { width: 45% } figure.top { max-width: 70% } figure img { max-width: 100% }",
        "<figure class=\"left\"><img src=\"a.png\" alt=\"\"/></figure>\
         <figure class=\"top\"><img src=\"b.png\" alt=\"\"/></figure>",
    );
    let widths: Vec<Option<Length>> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Image(image) => Some(image.max_width),
            _ => None,
        })
        .collect();
    assert_eq!(
        widths,
        vec![Some(Length::Percent(45.0)), Some(Length::Percent(70.0))]
    );
}

/// The right line of a box of a width (`width: 40%; margin: auto`) is beside its text, not
/// at the right of the column: the box has no right edge in the margins of the column.
#[test]
fn the_right_line_of_a_box_of_a_width_is_beside_its_text() {
    let blocks = blocks(
        "blockquote { border: 1px solid; margin: 0 auto; padding: 1em; width: 40% }",
        "<blockquote><p>Fry's Tonic</p></blockquote>",
    );
    assert_eq!(texts(&blocks)[0].border.right_at, None);
}

/// White space between the elements of a formula is no text: the space after an inline
/// formula is between the formula and the next word, outside the formula, so the layout
/// shows it. A space inside the formula has no room in its drawing ("in aand b").
#[test]
fn the_space_after_an_inline_formula_is_outside_the_formula() {
    let css = String::new();
    let sheet = move |_: &str| Some(css.clone());
    let resolver = Resolver {
        style_sheet: &sheet,
        link: &no_link,
        footnote: &no_footnote,
        image: &image,
    };
    let math = |x: &str| {
        format!(
            "<span>\n <math xmlns=\"http://www.w3.org/1998/Math/MathML\">\n  <mi>{x}</mi>\n \
             </math>\n</span>"
        )
    };
    let html = format!(
        "<html><body><p>in {} and {}and verify</p></body></html>",
        math("a"),
        math("b")
    );
    let built = build_chapter(&html, &resolver);
    let runs: Vec<(&str, Option<u32>, u32)> = texts(&built.blocks)[0]
        .inlines
        .iter()
        .filter_map(|i| match i {
            Inline::Text(r) => Some((r.text.as_str(), r.formula, r.start)),
            _ => None,
        })
        .collect();
    assert_eq!(
        runs,
        vec![
            ("in ", None, 0),
            ("a", Some(0), 3),
            (" and ", None, 4),
            ("b", Some(1), 9),
            (" and verify", None, 10),
        ]
    );
    let ranges: Vec<(u32, u32)> = built.formulas.iter().map(|f| (f.start, f.end)).collect();
    assert_eq!(ranges, vec![(3, 4), (9, 10)]);
}

/// The top and the bottom line of a box without side lines start at the edge of the box,
/// not at the margin of a paragraph in it: the rules around the verses of an extract of
/// Moby-Dick (`.extract-verse-rw p { margin-left: 20pt; text-indent: -20pt }`) are as long
/// as the rules of the other extracts.
#[test]
fn the_top_and_bottom_lines_of_a_box_start_at_its_edge() {
    let blocks = blocks(
        "div.b { border-top: 2px solid #EEE; border-bottom: 2px solid #EEE } \
         div.b p { margin-left: 20pt; text-indent: -20pt }",
        "<div class=\"b\"><p>One</p><p>Two</p></div>",
    );
    let borders: Vec<(bool, bool, Option<f32>)> = texts(&blocks)
        .iter()
        .map(|b| (b.border.top, b.border.bottom, b.border.left_at))
        .collect();
    assert_eq!(
        borders,
        vec![(true, false, Some(0.0)), (false, true, Some(0.0))]
    );
}

/// The padding inside the bottom line of a box does not join the margin after the box:
/// two boxes of `padding: 6pt 0; margin: 1em 0` and a top and a bottom line are 1 em apart
/// between their lines, the joined margin, as in a browser (the extracts of Moby-Dick).
#[test]
fn the_padding_inside_the_line_of_a_box_does_not_join_the_margin_after_it() {
    let blocks = blocks(
        "p { margin: 0 } div.b { margin: 1em 0; padding: 6pt 0; \
         border-top: 2px solid #EEE; border-bottom: 2px solid #EEE }",
        "<div class=\"b\"><p>One</p></div><div class=\"b\"><p>Two</p></div>",
    );
    let spaces: Vec<(f32, f32, f32, f32)> = texts(&blocks)
        .iter()
        .map(|b| {
            (
                b.space_before,
                b.space_after,
                b.border.pad_top,
                b.border.pad_bottom,
            )
        })
        .collect();
    // The second box: 0.5 em of the padding of the first, the joined margin of 1 em, and
    // its own padding of 0.5 em; its line is 0.5 em above its text.
    assert_eq!(spaces, vec![(1.5, 0.0, 0.5, 0.5), (2.0, 1.5, 0.5, 0.5)]);
}

/// The bottom padding of a box without a line does not join the margin of the next block:
/// the 2 em under a heading of a play and the 1 em above its stage direction add up.
#[test]
fn the_bottom_padding_of_a_box_adds_to_the_margin_after_it() {
    let blocks = blocks(
        "p { margin: 0 } header { padding: 3em 0 2em 0 } p.d { margin: 1em 0 }",
        "<header><p>Act</p></header><p class=\"d\">Enter Ahab.</p>",
    );
    let befores: Vec<f32> = texts(&blocks).iter().map(|b| b.space_before).collect();
    assert_eq!(befores, vec![3.0, 3.0]);
    assert_eq!(texts(&blocks)[0].space_after, 0.0);
}

/// The top padding of a box adds to the margin of the block or the rule before it: the box
/// of a note of a transcriber of `padding-top: 0.5em` is 2 em under a rule of
/// `margin-bottom: 2em`, and its text 0.5 em under its top line.
#[test]
fn the_top_padding_of_a_box_adds_to_the_margin_before_it() {
    let blocks = blocks(
        "p { margin: 0 } p.a { margin-bottom: 1em } div.b { padding-top: 1em } \
         hr { margin-bottom: 2em } .tnote { border: dashed 1px; padding-top: 0.5em }",
        "<p class=\"a\">One</p><div class=\"b\"><p>Two</p></div><hr/>\
         <div class=\"tnote\"><p>Note</p></div>",
    );
    let spaces: Vec<String> = blocks
        .iter()
        .map(|b| match b {
            RenderBlock::Text(t) => {
                format!("{} {} {}", t.space_before, t.space_after, t.border.pad_top)
            }
            RenderBlock::Rule { space, .. } => format!("rule {space:?}"),
            _ => String::new(),
        })
        .collect();
    assert_eq!(
        spaces,
        vec!["0 0 0", "2 0 0", "rule Some([0.8, 0.0])", "2.5 0 0.5"]
    );
}

#[test]
fn the_letter_space_of_a_book_reaches_its_runs_at_most_half_an_em() {
    let blocks = blocks(
        "h1 { letter-spacing: 0.2em } .wide { letter-spacing: 3em } \
         .tight { letter-spacing: -0.05em } .normal { letter-spacing: normal } \
         .px { letter-spacing: 4px }",
        "<h1>Title <i>inner</i></h1><p class=\"wide\">Wide</p>\
         <p class=\"tight\">Tight</p><h1><span class=\"normal\">Plain</span></h1>\
         <p class=\"px\">Pixels</p><p>Body</p>",
    );
    let spaces: Vec<Vec<u8>> = texts(&blocks)
        .iter()
        .map(|block| {
            runs(block)
                .iter()
                .map(|run| run.style.letter_space)
                .collect()
        })
        .collect();
    // The space of an element is in the elements in it; `normal` takes it back; a
    // space below 0 is 0; 3 em is cut to 0.5 em; 4 px is a quarter of an em.
    assert_eq!(
        spaces,
        vec![vec![20, 20], vec![50], vec![0], vec![0], vec![25], vec![0]]
    );
}

/// The runs of the first block: their text, start, reading, and `after`.
fn ruby_runs(css: &str, body: &str) -> Vec<(String, u32, Option<String>, Option<String>)> {
    let blocks = blocks(css, body);
    runs(texts(&blocks)[0])
        .iter()
        .map(|run| {
            (
                run.text.clone(),
                run.start,
                run.ruby.clone(),
                run.after.clone(),
            )
        })
        .collect()
}

fn ruby_run(
    text: &str,
    start: u32,
    ruby: Option<&str>,
) -> (String, u32, Option<String>, Option<String>) {
    (text.to_owned(), start, ruby.map(str::to_owned), None)
}

#[test]
fn the_reading_of_ruby_goes_on_its_base_and_is_no_text_of_the_chapter() {
    let runs = ruby_runs(
        "",
        "<p>朝、私は <ruby>東京<rp>(</rp><rt>とうきょう</rt><rp>)</rp></ruby>へ\
         <ruby>行<rt> い </rt></ruby>きました。</p>",
    );
    assert_eq!(
        runs,
        vec![
            ruby_run("朝、私は ", 0, None),
            ruby_run("東京", 5, Some("とうきょう")),
            // The hidden text of `rt` and `rp` has its places in the canonical text.
            ruby_run("へ", 14, None),
            ruby_run("行", 15, Some("い")),
            ruby_run("きました。", 19, None),
        ]
    );
}

#[test]
fn each_base_of_a_ruby_has_its_own_reading() {
    let runs = ruby_runs("", "<p><ruby>東<rt>とう</rt>\n京<rt>きょう</rt></ruby></p>");
    assert_eq!(
        runs,
        vec![
            ruby_run("東", 0, Some("とう")),
            ruby_run("京", 4, Some("きょう"))
        ]
    );
    // The bases of `rb` elements before their readings share one base.
    let runs = ruby_runs(
        "",
        "<p><ruby><rb>漢</rb><rb>字</rb><rt>かん</rt><rt>じ</rt></ruby></p>",
    );
    assert_eq!(runs, vec![ruby_run("漢字", 0, Some("かんじ"))]);
}

#[test]
fn a_base_of_two_styles_has_one_reading_over_its_runs() {
    let runs = ruby_runs(
        "",
        "<p>水は<ruby>2H<sub>2</sub><rt>hydrogen</rt></ruby>へ</p>",
    );
    assert_eq!(
        runs,
        vec![
            ruby_run("水は", 0, None),
            ruby_run("2H", 2, Some("hydrogen")),
            // An empty reading: the run goes on with the base before it.
            ruby_run("2", 4, Some("")),
            ruby_run("へ", 13, None),
        ]
    );
}

#[test]
fn a_base_that_has_a_reading_shows_a_second_reading_after_it_in_parentheses() {
    let runs = ruby_runs(
        "",
        "<p><ruby><ruby>東<rt>ひがし</rt></ruby><rt>とう</rt></ruby></p>",
    );
    assert_eq!(
        runs,
        vec![(
            "東".to_owned(),
            0,
            Some("ひがし".to_owned()),
            Some("(とう)".to_owned())
        )]
    );
}

#[test]
fn a_reading_of_ruby_is_cut_at_its_limit() {
    let long = "か".repeat(MAX_RUBY_CHARS * 2);
    let runs = ruby_runs("", &format!("<p><ruby>漢<rt>{long}</rt></ruby></p>"));
    assert_eq!(
        runs[0].2.as_ref().map(|r| r.chars().count()),
        Some(MAX_RUBY_CHARS)
    );
}

#[test]
fn a_letter_space_in_pixels_is_a_length_of_the_page_and_an_em_is_of_its_element() {
    let blocks = blocks(
        "h1 { letter-spacing: 4px; font-size: 2em } p { letter-spacing: 0.1em } \
         span { font-size: 50% }",
        "<h1>Title</h1><p>Body <span>small</span></p>",
    );
    let spaces: Vec<Vec<u8>> = texts(&blocks)
        .iter()
        .map(|block| {
            runs(block)
                .iter()
                .map(|run| run.style.letter_space)
                .collect()
        })
        .collect();
    // 4 px is a quarter of an em of the page: an eighth of an em of a heading twice as
    // large. The 0.1 em of a paragraph is 0.2 em of a span half as large, as a browser
    // inherits the length.
    assert_eq!(spaces, vec![vec![13], vec![10, 20]]);
}

#[test]
fn only_the_first_annotation_of_a_base_shows() {
    for body in [
        // The `rt` of an `rtc` is a second annotation.
        "<p><ruby>漢<rt>かん</rt><rtc><rt>Chinese</rt></rtc></ruby></p>",
        // A second `rt` without `rb` elements has no base of its own.
        "<p><ruby>漢<rt>かん</rt><rt>extra</rt></ruby></p>",
        // A `ruby` of no base does not reach the base of the `ruby` before it.
        "<p><ruby>漢<rt>かん</rt></ruby><ruby><span></span><rt>x</rt></ruby></p>",
    ] {
        assert_eq!(
            ruby_runs("", body),
            vec![ruby_run("漢", 0, Some("かん"))],
            "{body}"
        );
    }
}

#[test]
fn the_space_before_the_first_base_of_a_ruby_shows() {
    let runs = ruby_runs("", "<p><i>前</i><ruby> 漢<rt>かん</rt></ruby></p>");
    let shown: Vec<(&str, Option<&str>)> = runs
        .iter()
        .map(|(text, _, ruby, _)| (text.as_str(), ruby.as_deref()))
        .collect();
    assert_eq!(shown, vec![("前", None), (" ", None), ("漢", Some("かん"))]);
}
