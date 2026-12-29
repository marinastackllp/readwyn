use ryn_api::{BlockPlace, CellPlace, InlinePicture, Length, TextAlignment, TextTransform};

use super::*;
use crate::test_tree::{picture, resolver, runs, text, texts};

fn blocks(css: &str, body: &str) -> Vec<RenderBlock> {
    let style_sheet = |_: &str| Some(css.to_owned());
    let html = format!(
        "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><head>\
         <link rel=\"stylesheet\" href=\"s.css\"/></head><body>{body}</body></html>"
    );
    build_chapter(
        &html,
        &Resolver {
            style_sheet: &style_sheet,
            image: &picture(400, 300),
            ..resolver()
        },
    )
    .blocks
}

const POEM_CSS: &str = "[epub|type~=\"z3998:poem\"] p { text-align: left; text-indent: 0 }\n\
    [epub|type~=\"z3998:poem\"] p > span { display: block; padding-left: 1em; \
    text-indent: -1em }\n\
    p span.i3 { padding-left: 4em }\n\
    [epub|type~=\"z3998:poem\"] p > span + br { display: none }";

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
    assert_eq!(
        lines,
        vec![
            ("Says Alice,".to_owned(), 3.0, -1.0),
            ("and so on.".to_owned(), 6.0, -1.0),
        ]
    );
}

#[test]
fn an_unknown_display_keeps_the_earlier_value_and_inline_joins_the_line() {
    let blocks = blocks(
        ".head { display: none; display: oeb-page-head }\n.run { display: inline }",
        "<div class=\"head\">Running head</div><div>One <p class=\"run\">two</p> three</div>",
    );
    let shown: Vec<String> = texts(&blocks).iter().map(|b| text(b)).collect();
    assert_eq!(shown, vec!["One two three".to_owned()]);
}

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

#[test]
fn only_the_white_space_of_css_collapses() {
    for (source, shown) in [
        (
            "One<br/>\u{a0}\u{a0}\u{a0}\u{a0}two\u{a0}\u{a0} three",
            "One|\u{a0}\u{a0}\u{a0}\u{a0}two\u{a0}\u{a0} three",
        ),
        (
            "poured\u{feff}\u{200a}\u{feff}\u{2026} and\t\n  more",
            "poured\u{feff}\u{200a}\u{feff}\u{2026} and more",
        ),
    ] {
        let blocks = blocks("", &format!("<p>{source}</p>"));
        assert_eq!(text(texts(&blocks)[0]), shown);
    }
}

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
    let greek = self::blocks(
        "ol { list-style-type: lower-greek }",
        "<ol start=\"17\"><li>x</li><li>y</li><li>z</li></ol>",
    );
    let markers: Vec<_> = texts(&greek)
        .into_iter()
        .map(|b| b.marker.as_deref())
        .collect();
    assert_eq!(markers, [Some("ρ."), Some("σ."), Some("τ.")]);
}

#[test]
fn text_outside_the_page_does_not_show() {
    for (css, shows) in [
        ("position: absolute; left: -999em", false),
        ("position: fixed; top: -50em", false),
        ("position: absolute; left: -49em", true),
        ("position: absolute; left: 60em", true),
        ("position: relative; left: -999em", true),
        ("position: absolute", true),
    ] {
        let blocks = blocks(&format!("h2 {{ {css} }}"), "<h2>Imprint</h2><p>Text</p>");
        assert_eq!(texts(&blocks).len(), if shows { 2 } else { 1 }, "{css}");
    }
}

#[test]
fn only_the_default_of_a_switch_shows() {
    let blocks = blocks(
        "",
        "<epub:switch><epub:case required-namespace=\"http://www.w3.org/1998/Math/MathML\">\
         <p>Case</p></epub:case><epub:default><p>Default</p></epub:default></epub:switch>",
    );
    let shown: Vec<String> = texts(&blocks).into_iter().map(text).collect();
    assert_eq!(shown, ["Default"]);
}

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

#[test]
fn a_size_of_a_font_is_absolute_or_of_the_text_around_it() {
    for (value, scale) in [
        ("12pt", 1.0),
        ("16px", 1.0),
        ("140%", 1.4),
        ("small", 13.0 / 16.0),
        ("smaller", 0.83),
        ("larger", 1.2),
    ] {
        let blocks = blocks(
            &format!("span {{ font-size: {value} }}"),
            "<p><span>Text</span></p>",
        );
        let shown = runs(texts(&blocks)[0])[0].style.scale;
        assert!((shown - scale).abs() < 1e-4, "{value}: {shown}");
    }
}

#[test]
fn the_font_shorthand_sets_its_parts_and_resets_the_others() {
    let style = |font: &str| {
        let blocks = blocks(
            &format!(
                "div {{ font-style: italic; font-weight: bold; font-variant: small-caps }} \
                 div span {{ font: {font} }}"
            ),
            "<div><p><span>Text</span></p></div>",
        );
        let style = runs(texts(&blocks)[0])[0].style;
        let part = |set: bool, name: &'static str| set.then_some(name);
        let parts: Vec<&str> = [
            part(style.italic, "italic"),
            part(style.bold, "bold"),
            part(style.medium, "medium"),
            part(style.small_caps, "small-caps"),
        ]
        .into_iter()
        .flatten()
        .collect();
        ((style.scale * 100.0).round() / 100.0, parts.join(" "))
    };
    for (font, scale, parts) in [
        ("140% Arial, sans-serif", 1.4, ""),
        ("italic 1.2em/1.5 Georgia", 1.2, "italic"),
        ("small-caps 600 1em serif", 1.0, "bold small-caps"),
        ("500 1em serif", 1.0, "medium"),
        ("bold 1em serif", 1.0, "bold"),
        ("oblique x-large serif", 1.5, "italic"),
        ("inherit", 1.0, "italic bold small-caps"),
    ] {
        assert_eq!(style(font), (scale, parts.to_owned()), "{font}");
    }
}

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

#[test]
fn a_right_to_left_text_keeps_left_and_right_and_turns_its_start_and_its_end() {
    use TextAlignment::{End, Start};
    let align = |css: &str| {
        let blocks = blocks(
            &format!("p {{ {css} }}"),
            "<div dir=\"rtl\"><p>נכנס</p><p dir=\"ltr\">Latin</p></div>",
        );
        let texts = texts(&blocks);
        [0, 1].map(|i| (texts[i].align, texts[i].align_last))
    };
    for (value, rtl, ltr) in [
        ("start", End, Start),
        ("left", Start, Start),
        ("right", End, End),
        ("end", Start, End),
    ] {
        assert_eq!(
            align(&format!("text-align: {value}")),
            [(rtl, None), (ltr, None)],
            "{value}"
        );
        assert_eq!(
            align(&format!("text-align-last: {value}")).map(|(_, last)| last),
            [Some(rtl), Some(ltr)],
            "the last line: {value}"
        );
    }
    assert_eq!(align("color: red").map(|(align, _)| align), [End, Start]);
    let inherited = blocks(
        "",
        "<body style=\"text-align:right\" dir=\"rtl\"><p>נכנס</p></body>",
    );
    assert_eq!(texts(&inherited)[0].align, End, "the right of the body");
}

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

#[test]
fn sec_a_row_of_many_wide_cells_gives_at_most_the_columns_of_a_browser() {
    let wide = "<td colspan=\"1000\"></td>".repeat(2_000);
    let blocks = blocks(
        "",
        &format!("<table><tr><td width=\"10%\">a</td>{wide}</tr></table>"),
    );
    let widths = &table_style(&blocks).widths;
    assert_eq!(widths.first(), Some(&Some(Length::Percent(10.0))));
    assert_eq!(widths.len(), MAX_SPAN as usize);
}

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
        "<p>where <img src=\"r.svg\" style=\"width: 8em\"/> is a constant.</p><p>Next.</p>",
    );
    let texts = texts(&blocks);
    assert_eq!(texts.len(), 3);
    assert_eq!(text(texts[0]).trim(), "where");
    assert_eq!(texts[0].text_indent, 1.5);
    assert_eq!(text(texts[1]).trim(), "is a constant.");
    assert_eq!(texts[1].text_indent, 0.0);
    assert_eq!(texts[2].text_indent, 1.5);
    assert!(matches!(blocks[1], RenderBlock::Image(_)));
}

#[test]
fn the_text_after_a_block_in_its_paragraph_has_no_indent_in_a_table_cell_too() {
    let paragraphs = "<p>If <span class=\"b\">x = y</span> then it ends.</p><p>Next.</p>";
    let css = "p { text-indent: 1.5em } .b { display: block; text-indent: 0 }";
    let indents =
        |blocks: &[TextBlock]| -> Vec<f32> { blocks.iter().map(|b| b.text_indent).collect() };
    let outside = blocks(css, paragraphs);
    let outside: Vec<TextBlock> = texts(&outside).into_iter().cloned().collect();
    let shown: Vec<String> = outside.iter().map(|b| text(b).trim().to_owned()).collect();
    assert_eq!(shown, ["If", "x = y", "then it ends.", "Next."]);
    assert_eq!(indents(&outside), [1.5, 0.0, 0.0, 1.5]);
    let table = blocks(
        css,
        &format!("<table><tr><td>{paragraphs}</td></tr></table>"),
    );
    let RenderBlock::Table { rows, .. } = &table[0] else {
        panic!("a table: {table:?}");
    };
    assert_eq!(indents(&rows[0][0]), [1.5, 0.0, 0.0, 1.5]);
}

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
    for (property, side) in [
        ("margin-right", 3),
        ("margin", 3),
        ("padding-left", 2),
        ("padding-right", 3),
        ("padding-top", 0),
        ("padding-bottom", 1),
    ] {
        let lengths = |value: &str| {
            let blocks = self::blocks(
                &format!("div {{ font-size: 0.5em; {property}: {value} }} p {{ margin: 0 }}"),
                "<div><p>Text.</p></div>",
            );
            let block = self::texts(&blocks)[0];
            [
                block.space_before,
                block.space_after,
                block.margin_left,
                block.margin_right,
            ][side]
        };
        assert!((lengths("4em") - 2.0).abs() < 1e-4, "{property}: 4em");
        assert!((lengths("64px") - 4.0).abs() < 1e-4, "{property}: 64px");
        if side > 1 {
            let tenth = lengths("10%");
            assert!((tenth - 2.95).abs() < 0.01, "{property}: 10% is {tenth}");
        }
    }
}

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

    let list = self::blocks(
        "section.d { text-align: center } section.d > * { display: inline-block; \
         margin: 0; max-width: 80% } ul { padding: 0; text-align: left }",
        "<section class=\"d\"><p>Dedicated to</p><ul><li><p>Mr. Harry Knight</p></li>\
         <li><p>Major Albert Bond Lambert</p></li></ul></section>",
    );
    let groups: Vec<Option<u32>> = texts(&list).iter().map(|b| b.shrink).collect();
    assert!(groups[1].is_some(), "the items of a list: {groups:?}");
    assert_eq!(groups[1], groups[2], "the items of a list");
    assert_ne!(groups[0], groups[1], "the text before a list");
}

#[test]
fn a_list_takes_the_padding_of_a_browser() {
    let blocks = blocks(
        "ol.tight { padding-left: 1em } ol.far { margin-left: 1em }",
        "<ol><li>One</li></ol><ol class=\"tight\"><li>Two</li></ol>\
         <ol class=\"far\"><li>Three</li></ol>",
    );
    let margins: Vec<f32> = texts(&blocks).iter().map(|b| b.margin_left).collect();
    assert_eq!(margins, vec![2.5, 1.0, 3.5]);
    let terms = self::blocks("", "<dl><dt>Term</dt><dd>Meaning</dd></dl>");
    let margins: Vec<f32> = texts(&terms).iter().map(|b| b.margin_left).collect();
    assert!(margins[0] == 0.0 && margins[1] > 0.0, "{margins:?}");
}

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

#[test]
fn a_cell_keeps_its_vertical_align() {
    let blocks = blocks(
        "tr.together td { vertical-align: middle } tr.mid { vertical-align: middle } \
         td.top { vertical-align: top } td.low { vertical-align: bottom }",
        "<table><tr class=\"together\"><td>Furies</td><td>Lines</td></tr>\
         <tr class=\"mid\"><td>A</td><td class=\"top\">B</td></tr>\
         <tr><td>C</td><td class=\"low\">D</td></tr></table>",
    );
    let RenderBlock::Table { style, .. } = &blocks[0] else {
        panic!("a table: {blocks:?}");
    };
    assert_eq!(
        style.cell_places,
        vec![
            vec![CellPlace::Middle, CellPlace::Middle],
            vec![CellPlace::Middle, CellPlace::Top],
            vec![CellPlace::Top, CellPlace::Bottom]
        ]
    );
}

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
    let drops: Vec<(&str, bool)> = runs_of(1)
        .iter()
        .map(|r| (r.text.as_str(), r.style.drop))
        .collect();
    assert_eq!(drops, vec![("And Sprawnik", true), (" then", false)]);
    assert!(runs_of(2).iter().all(|r| !r.style.drop));
}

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

    let outside = self::blocks(
        "ol { list-style-position: inside } ol.out { list-style: decimal outside }",
        "<ol class=\"out\"><li>One</li></ol>",
    );
    let item = texts(&outside)[0];
    assert_eq!(item.marker.as_deref(), Some("1."));
    assert_eq!(runs(item)[0].before, None);
}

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
    assert_eq!(spaces, vec![(0.5, 0.0), (1.0, 0.0), (0.0, 1.5)]);
}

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
    assert_eq!(
        style.cell_places,
        vec![
            vec![CellPlace::Middle, CellPlace::Top],
            vec![CellPlace::Top]
        ]
    );
}

#[test]
fn max_width_none_takes_back_a_max_width() {
    let blocks = blocks(
        "section > * { display: inline-block; margin: auto; max-width: 80% } \
         #d, #d * { display: block; max-width: none }",
        "<section id=\"d\"><p>To Freda</p></section>",
    );
    assert_eq!(texts(&blocks)[0].width, None);
}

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

#[test]
fn all_initial_gives_the_style_of_a_plain_text() {
    let styled = "font-style: italic; font-variant: small-caps; text-transform: uppercase; \
                  letter-spacing: 0.1em; white-space: pre; text-indent: 2em; direction: rtl; \
                  text-align: center";
    for weight in ["500", "bold"] {
        let css = format!(
            "p {{ {styled}; font-weight: {weight} }} p.plain {{ all: initial; display: block }} \
             p.kept {{ all: nonsense }}"
        );
        let blocks = blocks(
            &css,
            "<p class=\"plain\">One  two</p><p class=\"kept\">One  two</p>",
        );
        let blocks = texts(&blocks);
        let run = runs(blocks[0])[0];
        assert_eq!(run.text, "One two", "{weight}");
        let plain = RunStyle {
            scale: 1.0,
            ..RunStyle::default()
        };
        assert_eq!(run.style, plain, "{weight}");
        assert_eq!(blocks[0].text_indent, 0.0, "{weight}");
        assert_eq!(blocks[0].align, TextAlignment::Start, "{weight}");
        let kept = runs(blocks[1])[0];
        assert_eq!(text(blocks[1]), "One  two");
        assert!(kept.style.italic && kept.style.small_caps);
    }
    let inline = blocks(
        "p b { display: block } p li { display: list-item } p .x { all: initial }",
        "<p>One <b class=\"x\">two</b> three</p>",
    );
    let shown: Vec<String> = texts(&inline).into_iter().map(text).collect();
    assert_eq!(shown, ["One two three"]);
}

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

#[test]
fn only_all_inherit_gives_the_side_margins_of_the_parent() {
    for (all, margins) in [
        ("all: inherit; display: block; margin-left: 2em", (4.5, 5.0)),
        ("all: unset; display: block", (2.5, 2.5)),
        ("all: revert; display: block", (2.5, 2.5)),
    ] {
        let blocks = blocks(
            &format!("blockquote {{ margin: 1em 2.5em }} #f div {{ {all} }}"),
            "<div id=\"f\"><blockquote><div><p>Quoted</p></div></blockquote></div>",
        );
        let block = texts(&blocks)[0];
        assert_eq!((block.margin_left, block.margin_right), margins, "{all}");
    }
}

#[test]
fn a_quotation_has_a_right_margin() {
    let blocks = blocks("", "<blockquote><p>Quoted</p></blockquote>");
    let block = texts(&blocks)[0];
    assert_eq!(block.margin_right, block.margin_left);
    assert!(block.margin_right > 0.0);
}

#[test]
fn a_percentage_is_a_part_of_the_containing_block() {
    let blocks = blocks(
        "blockquote { margin: 1.5em 10% } div.line { margin-left: 20%; text-indent: -20% }",
        "<blockquote><blockquote><p>Ps. 143.</p></blockquote><div class=\"line\">PAR</div>\
         </blockquote>",
    );
    let blocks = texts(&blocks);
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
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
    assert_eq!(texts(&blocks)[1].margin_left, 7.5);
}

#[test]
fn the_br_of_an_empty_paragraph_is_an_empty_line_before_the_next_block() {
    for (next, css, body, expected) in [
        (
            "a paragraph and a rule",
            "p { text-indent: 1em }",
            "<p>A</p><p><br/></p><p>B</p><p><br/> <br/></p><hr/><p>C</p>",
            &["0 A", "1 B", "2 ", "rule", "0 C"][..],
        ),
        (
            "a heading",
            "",
            "<h1>WALDEN</h1>\n<p><br/></p>\n<h2>By Henry</h2>\n<p><br/>\n<br/></p>\n\
             <h2>Contents</h2>",
            &["0 WALDEN", "1 By Henry", "2 Contents"],
        ),
        (
            "a picture",
            "",
            "<div><table><tr><td>X</td></tr></table></div><p><br/>\n<br/>\n<br/>\n<br/></p>\
             <div class=\"c1\"><img alt=\"\" src=\"logo.png\" height=\"1038\" width=\"832\"/></div>",
            &["table", "4 ", "image"],
        ),
    ] {
        let blocks = blocks(css, body);
        let shown: Vec<String> = blocks
            .iter()
            .map(|b| match b {
                RenderBlock::Text(t) => format!("{} {}", t.lines_before, text(t)),
                RenderBlock::Rule { .. } => "rule".to_owned(),
                RenderBlock::Image(_) => "image".to_owned(),
                RenderBlock::Table { .. } => "table".to_owned(),
            })
            .collect();
        assert_eq!(shown, expected, "{next}");
        for block in texts(&blocks) {
            let indent = if css.is_empty() || text(block).is_empty() {
                0.0
            } else {
                1.0
            };
            assert_eq!(block.text_indent, indent, "{next}: {}", text(block));
        }
    }
}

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

    let taken_back = self::blocks(
        "b { vertical-align: sub } b.up { vertical-align: top } \
         i { vertical-align: 100% } i.up { vertical-align: top }",
        "<p><b>1</b> <b class=\"up\">2</b> <i>3</i> <i class=\"up\">4</i></p>",
    );
    let styles: Vec<(&str, bool, bool)> = runs(texts(&taken_back)[0])
        .into_iter()
        .filter(|run| !run.text.trim().is_empty())
        .map(|run| (run.text.trim(), run.style.subscript, run.style.drop))
        .collect();
    assert_eq!(
        styles,
        [
            ("1", true, false),
            ("2", false, false),
            ("3", false, true),
            ("4", false, false)
        ]
    );
}

#[test]
fn a_sub_and_a_sup_are_small_and_leave_the_line() {
    let blocks = blocks("", "<p>H<sub>2</sub>O<sup>3</sup></p>");
    let styles: Vec<(&str, bool, bool, bool)> = runs(texts(&blocks)[0])
        .into_iter()
        .map(|run| {
            let style = run.style;
            (
                run.text.as_str(),
                style.subscript,
                style.superscript,
                style.scale < 1.0,
            )
        })
        .collect();
    assert_eq!(
        styles,
        [
            ("H", false, false, false),
            ("2", true, false, true),
            ("O", false, false, false),
            ("3", false, true, true),
        ]
    );
}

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
        vec![
            ("T", 0, 1.1),
            ("By", 1, 2.29),
            ("A", 0, 0.75),
            ("B", 1, 1.5)
        ]
    );
}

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

#[test]
fn the_margin_of_an_element_around_an_hr_is_above_and_below_its_rule() {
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

#[test]
fn an_empty_cell_does_not_push_the_block_before_the_table() {
    let blocks = blocks(
        "h2 { margin: 1em 0 } td { padding: 0.25em }",
        "<h2>CONTENTS</h2><table><tr><td></td><td>ESSAY I</td><td></td></tr>\
         <tr><td></td><td>ESSAY II</td><td></td></tr></table>",
    );
    let heading = texts(&blocks)[0];
    assert_eq!(text(heading), "CONTENTS");
    assert_eq!((heading.space_after * 100.0).round() / 100.0, 1.4);
}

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

#[test]
fn the_paragraphs_of_an_element_take_its_text_align_last() {
    let blocks = blocks(
        "footer { text-align: justify; text-align-last: center } p.auto { text-align-last: auto }",
        "<footer><p>One.</p><p class=\"auto\">Two.</p></footer><p>Three.</p>",
    );
    let lasts: Vec<_> = texts(&blocks).iter().map(|b| b.align_last).collect();
    assert_eq!(lasts, vec![Some(TextAlignment::Center), None, None]);
}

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
        ..resolver()
    };
    let html = "<html><head><link rel=\"stylesheet\" href=\"v.css\"/>\
                <link rel=\"alternate stylesheet\" href=\"h.css\" title=\"h\"/></head>\
                <body><p>Text</p></body></html>";
    let blocks = build_chapter(html, &resolver).blocks;
    let block = texts(&blocks)[0];
    assert_eq!(block.align, ryn_api::TextAlignment::Center);
    assert!(!runs(block)[0].style.italic);
}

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
        vec!["One 0.6", "Two 1.1", "Three 4.0", "rule", "Four 0.6"]
    );
}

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

#[test]
fn the_right_line_of_a_box_of_a_width_is_beside_its_text() {
    let blocks = blocks(
        "blockquote { border: 1px solid; margin: 0 auto; padding: 1em; width: 40% }",
        "<blockquote><p>Fry's Tonic</p></blockquote>",
    );
    assert_eq!(texts(&blocks)[0].border.right_at, None);
}

#[test]
fn the_space_after_an_inline_formula_is_outside_the_formula() {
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
    let built = crate::test_tree::built(&html);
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
    assert_eq!(spaces, vec![(1.5, 0.0, 0.5, 0.5), (2.0, 1.5, 0.5, 0.5)]);
}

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
    assert_eq!(
        spaces,
        vec![vec![20, 20], vec![50], vec![0], vec![0], vec![25], vec![0]]
    );
}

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
    assert_eq!(spaces, vec![vec![13], vec![10, 20]]);
}

#[test]
fn only_the_first_annotation_of_a_base_shows() {
    for body in [
        "<p><ruby>漢<rt>かん</rt><rtc><rt>Chinese</rt></rtc></ruby></p>",
        "<p><ruby>漢<rt>かん</rt><rt>extra</rt></ruby></p>",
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

#[test]
fn a_semicolon_between_the_items_of_a_line_shows() {
    let blocks = blocks(
        "span.author::after { content: \"; \" }",
        "<p><span class=\"author\">Smith</span><span class=\"author\">Jones</span></p>",
    );
    let shown: String = runs(texts(&blocks)[0])
        .iter()
        .map(|run| {
            format!(
                "{}{}{}",
                run.before.as_deref().unwrap_or_default(),
                run.text,
                run.after.as_deref().unwrap_or_default()
            )
        })
        .collect();
    assert_eq!(shown, "Smith; Jones; ");
}

#[test]
fn a_later_rule_takes_back_that_an_element_is_hidden() {
    for hidden in ["display: none", "visibility: hidden"] {
        let property = hidden.split(':').next().expect("a property");
        for value in ["initial", "unset", "revert", "inherit"] {
            let blocks = blocks(
                &format!(".note {{ {hidden} }} .epub .note {{ {property}: {value} }}"),
                "<div class=\"epub\"><div class=\"note\">Text of the note</div></div>",
            );
            let shown: Vec<String> = texts(&blocks).into_iter().map(text).collect();
            assert_eq!(shown, ["Text of the note"], "{property}: {value}");
        }
    }
    for (value, marked) in [("revert", true), ("inherit", false)] {
        let items = blocks(
            &format!("li {{ display: block }} .epub li {{ display: {value} }}"),
            "<ul class=\"epub\"><li>One</li></ul>",
        );
        assert_eq!(texts(&items)[0].marker.is_some(), marked, "{value}");
    }
}

#[test]
fn a_style_that_an_element_inherits_is_the_style_around_it() {
    let styles = |css: &str, body: &str| -> Vec<(String, [bool; 3])> {
        let blocks = blocks(css, body);
        runs(texts(&blocks)[0])
            .iter()
            .map(|run| {
                let style = &run.style;
                (
                    run.text.trim().to_owned(),
                    [style.italic, style.bold, style.small_caps],
                )
            })
            .collect()
    };
    let all = "font-style: V; font-weight: V; font-variant: V";
    let around = "<p style=\"font-variant: small-caps\"><em><b>a <span>b</span></b></em></p>";
    let inside = "<p><em><b class=\"x\">b</b></em></p>";
    for value in ["inherit", "unset", "revert"] {
        let all = all.replace('V', value);
        assert_eq!(
            styles(&format!("span {{ {all} }}"), around),
            [("a b".to_owned(), [true; 3])],
            "{value}"
        );
        assert_eq!(
            styles(
                &format!(".x {{ font-style: normal; font-variant: small-caps }} b.x {{ {all} }}"),
                inside
            ),
            [("b".to_owned(), [true, value == "revert", false])],
            "{value}"
        );
    }
    let initial = all.replace('V', "initial");
    assert_eq!(
        styles(&format!("span {{ {initial} }}"), around)[1],
        ("b".to_owned(), [false; 3])
    );
    assert_eq!(
        styles("b { font-weight: inherit; font: bold 1em serif }", inside),
        [("b".to_owned(), [false, true, false])]
    );
}

#[test]
fn a_direction_that_a_paragraph_inherits_is_the_direction_around_it() {
    for value in ["inherit", "unset", "revert"] {
        let blocks = blocks(
            &format!("div {{ direction: rtl }} p {{ direction: {value} }}"),
            "<div><p>Text</p></div>",
        );
        assert_eq!(texts(&blocks)[0].align, TextAlignment::End, "{value}");
    }
}

#[test]
fn a_style_sheet_for_another_medium_does_not_apply() {
    let sheet = |_: &str| Some("p { display: none }".to_owned());
    let resolver = Resolver {
        style_sheet: &sheet,
        ..resolver()
    };
    let shown = |head: &str| {
        let html = format!("<html><head>{head}</head><body><p>Text</p></body></html>");
        texts(&build_chapter(&html, &resolver).blocks)
            .iter()
            .map(|b| text(b))
            .collect::<Vec<_>>()
    };
    let link = |media: &str| format!("<link rel=\"stylesheet\" media=\"{media}\" href=\"p.css\"/>");
    let style = |media: &str| format!("<style media=\"{media}\">p {{ display: none }}</style>");
    for media in ["print", "amzn-mobi", "Print, speech", "color"] {
        assert_eq!(shown(&link(media)), ["Text"], "{media}");
        assert_eq!(shown(&style(media)), ["Text"], "{media}");
    }
    for media in [
        "screen",
        "all",
        "",
        "print, screen",
        "only screen and (color)",
    ] {
        assert!(shown(&link(media)).is_empty(), "{media}");
        assert!(shown(&style(media)).is_empty(), "{media}");
    }
    let both = format!("{}{}", link("print"), link("screen"));
    assert!(shown(&both).is_empty());
    let both = format!("{}<style>p {{ display: none }}</style>", style("print"));
    assert!(shown(&both).is_empty());
}

#[test]
fn a_reversed_list_counts_down() {
    let blocks = blocks(
        "",
        "<ol reversed=\"\"><li>a</li><li>b<ol reversed=\"reversed\"><li>x</li><li>y</li></ol></li>\
         <li>c</li></ol>\
         <ol reversed=\"reversed\" start=\"10\"><li>d</li><li>e</li><li value=\"5\">f</li><li>g</li>\
         </ol><ol><li>h</li><li>i</li></ol>",
    );
    let markers: Vec<(String, Option<&str>)> = texts(&blocks)
        .iter()
        .map(|b| (text(b), b.marker.as_deref()))
        .collect();
    let markers: Vec<(&str, Option<&str>)> =
        markers.iter().map(|(t, m)| (t.as_str(), *m)).collect();
    assert_eq!(
        markers,
        vec![
            ("a", Some("3.")),
            ("b", Some("2.")),
            ("x", Some("2.")),
            ("y", Some("1.")),
            ("c", Some("1.")),
            ("d", Some("10.")),
            ("e", Some("9.")),
            ("f", Some("5.")),
            ("g", Some("4.")),
            ("h", Some("1.")),
            ("i", Some("2.")),
        ]
    );
}

#[test]
fn a_list_item_that_is_not_displayed_takes_no_number() {
    let css = ".gone { display: none } .unseen { visibility: hidden } \
               .inside { list-style-position: inside }";
    let shown = |body: &str| {
        let blocks = blocks(css, body);
        let texts = texts(&blocks);
        let last = *texts.last().expect("a block");
        assert_eq!(text(last), "C");
        (
            last.marker.clone(),
            runs(last)[0].before.clone(),
            last.lists[0].item,
            last.lists[0].items,
        )
    };
    for (item, number) in [
        ("<li hidden=\"hidden\">X</li>", 2),
        ("<li class=\"gone\">X</li>", 2),
        ("<div class=\"gone\"><li>X</li></div>", 2),
        ("<li class=\"unseen\">X</li>", 3),
    ] {
        assert_eq!(
            shown(&format!("<ol><li>A</li>{item}<li>C</li></ol>")),
            (Some(format!("{number}.")), None, number, number),
            "{item}"
        );
        assert_eq!(
            shown(&format!(
                "<ol class=\"inside\"><li>A</li>{item}<li>C</li></ol>"
            )),
            (None, Some(format!("{number}. ")), number, number),
            "{item}"
        );
    }
}

#[test]
fn the_text_of_a_before_of_an_empty_element_is_a_line_of_its_own() {
    let shown = |css: &str, body: &str| -> Vec<String> {
        blocks(css, body)
            .iter()
            .map(|b| match b {
                RenderBlock::Text(t) => t
                    .inlines
                    .iter()
                    .map(|i| match i {
                        Inline::Text(run) => format!(
                            "{}{}{}",
                            run.before.as_deref().unwrap_or_default(),
                            run.text,
                            run.after.as_deref().unwrap_or_default()
                        ),
                        Inline::LineBreak => "|".to_owned(),
                    })
                    .collect(),
                RenderBlock::Table { rows, .. } => rows
                    .iter()
                    .flatten()
                    .map(|cell| {
                        cell.iter()
                            .flat_map(runs)
                            .map(|run| {
                                format!("[{}{}]", run.before.as_deref().unwrap_or(""), run.text)
                            })
                            .collect::<String>()
                    })
                    .collect::<Vec<_>>()
                    .join(","),
                RenderBlock::Rule { .. } => "rule".to_owned(),
                RenderBlock::Image(_) => "image".to_owned(),
            })
            .collect()
    };
    let css = "hr { border: none } hr::before, .break::before { content: \"* * *\" } \
               .break::after { content: \"!\" } .room { margin-left: 2em } \
               ol { list-style-position: inside }";
    for (body, lines) in [
        ("<p>One.</p><hr/><p>Two.</p>", vec!["One.", "* * *", "Two."]),
        ("<div>One.<hr/>Two.</div>", vec!["One.", "* * *", "Two."]),
        (
            "<p>One.</p><p class=\"break\"></p><p>Two.</p>",
            vec!["One.", "* * *!", "Two."],
        ),
        (
            "<p>One.</p><p class=\"break\"><br/></p><p>Two.</p>",
            vec!["One.", "* * *|!", "Two."],
        ),
        (
            "<p>One.</p><p><span class=\"break\"></span></p><p>Two.</p>",
            vec!["One.", "* * *!", "Two."],
        ),
        (
            "<p>One. <span class=\"break\"></span></p><p>Two.</p>",
            vec!["One. * * *!", "Two."],
        ),
        (
            "<p><span class=\"break\"></span>One.</p><p>Two.</p>",
            vec!["* * *!One.", "Two."],
        ),
        (
            "<p>One.<span class=\"room\"></span></p><p>Two.</p>",
            vec!["One.", "Two."],
        ),
        ("<ol><li></li><li>One.</li></ol>", vec!["1. ", "2. One."]),
        (
            "<table><tr><td class=\"break\"></td><td>One.</td></tr></table><p>Two.</p>",
            vec!["[* * *],[One.]", "Two."],
        ),
        (
            "<table><tr class=\"break\"><td></td></tr></table><p>Two.</p>",
            vec!["", "Two."],
        ),
        ("<p>One.</p><hr/>", vec!["One.", "* * *"]),
        (
            "<div>One.<span class=\"break\"></span><p>Two.</p></div>",
            vec!["One.* * *!", "Two."],
        ),
        (
            "<div><span class=\"break\"></span><p>Two.</p></div>",
            vec!["* * *!", "Two."],
        ),
        (
            "<div><span class=\"break\"></span><img src=\"a.png\"/></div>",
            vec!["* * *!", "image"],
        ),
        (
            "<p class=\"break\"><img src=\"a.png\"/></p><p>Two.</p>",
            vec!["* * *", "image", "Two."],
        ),
        (
            "<ol><li><img src=\"a.png\"/></li><li>One.</li></ol>",
            vec!["1. ", "image", "2. One."],
        ),
        (
            "<div>One.<br/><span class=\"break\"></span><br/>Two.</div>",
            vec!["One.|* * *!|Two."],
        ),
        ("<p class=\"break\"><br/>One.</p>", vec!["* * *|One.!"]),
        (
            "<p>One.</p><p><br/><span class=\"break\"></span></p>",
            vec!["One.", "|* * *!"],
        ),
        ("<ol><li><br/>One.</li></ol>", vec!["1. |One."]),
        (
            "<pre><span class=\"break\"></span>\nOne.</pre>",
            vec!["* * *!|One."],
        ),
        (
            "<pre><span class=\"break\"></span>  One.</pre>",
            vec!["* * *!  One."],
        ),
    ] {
        assert_eq!(shown(css, body), lines, "{body}");
    }
}

#[test]
fn the_text_of_a_before_of_an_hr_keeps_the_place_and_the_margins_of_the_hr() {
    let blocks = blocks(
        "p { margin: 0 } hr { border: none; margin: 2em 0 3em; text-align: center } \
         hr::before { content: \"* * *\" }",
        "<p>One.</p><hr/><p>Two.</p>",
    );
    let blocks = texts(&blocks);
    assert_eq!(blocks.len(), 3);
    assert_eq!(blocks[1].align, TextAlignment::Center);
    assert_eq!((blocks[1].space_before, blocks[1].space_after), (2.0, 3.0));
    assert_eq!(blocks[2].space_before, 0.0);
}

#[test]
fn a_rule_that_tests_an_attribute_of_html_or_body_styles_the_text() {
    for (html, css) in [
        ("lang=\"en\"", "html[lang=\"en\"] .de { display: none }"),
        ("lang=\"en\"", ":root[lang|=\"en\"] .de { display: none }"),
        ("LANG=\"en\"", "[lang] > body > .de { display: none }"),
    ] {
        let sheet = |_: &str| Some(css.to_owned());
        let resolver = Resolver {
            style_sheet: &sheet,
            ..resolver()
        };
        let chapter = format!(
            "<html {html}><head><link rel=\"stylesheet\" href=\"s.css\"/></head>\
             <body><p class=\"de\">Hallo</p><p>Hello</p></body></html>"
        );
        let blocks = build_chapter(&chapter, &resolver).blocks;
        let shown: Vec<String> = texts(&blocks).into_iter().map(text).collect();
        assert_eq!(shown, ["Hello"], "{css}");
    }

    let blocks = crate::test_tree::built(
        "<html><body lang=\"en\"><style>body[lang=\"en\"] .de { display: none }</style>\
         <p class=\"de\">Hallo</p><p>Hello</p></body></html>",
    )
    .blocks;
    let shown: Vec<String> = texts(&blocks).into_iter().map(text).collect();
    assert_eq!(shown, ["Hello"], "a style sheet in the body");
}

#[test]
fn the_margin_below_a_picture_is_its_space_after() {
    let after = |css: &str, body: &str| -> Option<f32> {
        blocks(css, body).iter().find_map(|b| match b {
            RenderBlock::Image(image) => Some(image.space_after),
            _ => None,
        })?
    };
    let plate = "<figure><img src=\"a.png\"/></figure><p>Text</p>";
    assert_eq!(after("figure { margin: 1.5em 0 }", plate), Some(1.5));
    assert_eq!(after("figure { margin: 1.5em 0 0 }", plate), None);
    assert_eq!(
        after("figure { margin: 1em 0; padding-bottom: 1em }", plate),
        Some(2.0)
    );
    let caption = "<figure><img src=\"a.png\"/><figcaption>One</figcaption></figure>";
    assert_eq!(after("figure { margin: 1.5em 0 }", caption), None);
    let nested = "<div><p><img src=\"a.png\"/></p></div><p>Text</p>";
    assert_eq!(
        after("p { margin: 0 } div { margin-bottom: 2em }", nested),
        Some(2.0)
    );
}

#[test]
fn the_last_child_of_an_element_takes_its_own_style() {
    let css = "p { margin: 0 0 .8em } div p:last-child { margin-bottom: 0 } \
               p:only-child { font-style: italic } p:not(:last-child) { text-indent: 1em }";
    let blocks = blocks(
        css,
        "<div><p>One</p><p>Two <b>words</b></p></div><div><p>Three</p></div><p>Four</p>",
    );
    let texts = texts(&blocks);
    let found: Vec<(String, f32, bool, f32)> = texts
        .iter()
        .map(|b| {
            let italic = runs(b).iter().all(|run| run.style.italic);
            (text(b), b.space_after, italic, b.text_indent)
        })
        .collect();
    assert_eq!(
        found,
        vec![
            ("One".to_owned(), 0.8, false, 1.0),
            ("Two words".to_owned(), 0.0, false, 0.0),
            ("Three".to_owned(), 0.0, true, 0.0),
            ("Four".to_owned(), 0.8, false, 0.0),
        ]
    );
}

#[test]
fn a_negative_margin_above_takes_from_the_space() {
    let blocks = blocks(
        "p { margin: 0 0 1em } p.up { margin-top: -.75em } div { margin-top: 1em }",
        "<p>One</p><p class=\"up\">Two</p><div><p class=\"up\">Three</p></div>",
    );
    let befores: Vec<f32> = texts(&blocks).iter().map(|b| b.space_before).collect();
    assert_eq!(befores, vec![0.0, -0.75, 0.25]);
}

#[test]
fn small_capitals_inside_italics_stay_italic() {
    let blocks = blocks(
        ".sc { font-variant: small-caps }",
        "<p><i>By <span class=\"sc\">Name</span></i></p>",
    );
    let styles: Vec<(bool, bool)> = runs(texts(&blocks)[0])
        .iter()
        .map(|run| (run.style.italic, run.style.small_caps))
        .collect();
    assert_eq!(styles, vec![(true, false), (true, true)]);
}

fn marks(block: &TextBlock) -> Vec<(u32, InlinePicture)> {
    let runs = runs(block).into_iter();
    runs.filter_map(|run| Some((run.start, run.picture.as_deref()?.clone())))
        .collect()
}

#[test]
fn a_small_picture_in_a_sentence_stays_in_its_line() {
    let css = "img.mark { height: 1.5em; vertical-align: -0.1em }";
    let picture = |space_after: bool| InlinePicture {
        path: PathBuf::from("cross.png"),
        width: 2.0,
        height: 1.5,
        raise: -0.1,
        alt: Some("a cross".to_owned()),
        space_after,
    };
    let img = "<img class=\"mark\" src=\"cross.png\" alt=\"a cross\"/>";
    let one = |body: String| {
        let blocks = blocks(css, &body);
        assert_eq!(blocks.len(), 1, "{blocks:?}");
        let shown = texts(&blocks);
        (text(shown[0]), marks(shown[0]))
    };
    assert_eq!(
        one(format!("<p>his {img} mark.</p>")),
        ("his mark.".to_owned(), vec![(4, picture(true))])
    );
    assert_eq!(
        one(format!("<p>his{img} mark.</p>")),
        ("his mark.".to_owned(), vec![(3, picture(false))])
    );
    assert_eq!(
        one(format!("<p>his ({img}).</p>")),
        ("his ().".to_owned(), vec![(5, picture(false))])
    );
}

#[test]
fn a_picture_that_is_tall_or_floats_or_is_a_block_or_has_no_text_before_it_is_a_block() {
    let count = |img: &str| {
        let body = format!("<p>One {img} two.</p>");
        let blocks = blocks("", &body);
        let pictures = blocks.iter().filter(|b| matches!(b, RenderBlock::Image(_)));
        pictures.count()
    };
    assert_eq!(count("<img src=\"a.png\" style=\"height: 3em\"/>"), 0);
    assert_eq!(count("<img src=\"a.png\" height=\"16\"/>"), 0);
    assert_eq!(count("<img src=\"a.png\" style=\"height: 3.1em\"/>"), 1);
    assert_eq!(count("<img src=\"a.png\"/>"), 1);
    assert_eq!(count("<img src=\"a.png\" style=\"width: 5%\"/>"), 1);
    assert_eq!(
        count("<img src=\"a.png\" style=\"height: 1em; float: left\"/>"),
        1
    );
    assert_eq!(
        count("<img src=\"a.png\" style=\"height: 1em; display: block\"/>"),
        1
    );
    let alone = blocks("", "<p><img src=\"a.png\" height=\"16\"/></p>");
    assert!(matches!(alone[..], [RenderBlock::Image(_)]), "{alone:?}");
}

#[test]
fn a_picture_in_a_line_has_the_place_that_the_book_gives_it() {
    let raise = |align: &str| {
        let blocks = blocks(
            "",
            &format!(
                "<p>One <img src=\"a.png\" style=\"height: 1em; vertical-align: {align}\"/></p>"
            ),
        );
        marks(texts(&blocks)[0])[0].1.raise
    };
    assert_eq!(raise("baseline"), 0.0);
    assert_eq!(raise("4px"), 0.25);
    assert_eq!(raise("middle"), -0.25);
    assert!(
        (raise("50%") - 0.6).abs() < 1e-4,
        "half of a line of 1.2 em"
    );
    assert!(raise("super") > 0.0);
    assert!(raise("text-bottom") < 0.0);
}

#[test]
fn a_small_picture_in_a_table_cell_shows_in_its_line() {
    let blocks = blocks(
        "",
        "<table><tr><td>Sun <img src=\"sun.png\" height=\"16\"/></td></tr></table>",
    );
    let [RenderBlock::Table { rows, .. }] = &blocks[..] else {
        panic!("a table: {blocks:?}");
    };
    assert_eq!(marks(&rows[0][0][0]).len(), 1);
}
