use super::tests::FakeMeasure;
use super::*;
use ryn_api::{Formula, RunStyle, StyledRun};

fn config() -> LayoutConfig {
    LayoutConfig {
        width: 100.0,
        height: 200.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: true,
    }
}

fn text(text: &str, start: u32, formula: Option<u32>) -> Inline {
    Inline::Text(StyledRun {
        text: text.into(),
        start,
        style: RunStyle {
            scale: 1.0,
            ..RunStyle::default()
        },
        formula,
        ..Default::default()
    })
}

fn formula(start: u32, text: &str, mathml: &str, block: bool) -> Formula {
    Formula {
        start,
        end: start + text.chars().count() as u32,
        mathml: mathml.into(),
        description: None,
        block,
    }
}

fn inline_chapter(mathml: &str) -> RenderChapter {
    RenderChapter {
        blocks: vec![RenderBlock::Text(TextBlock {
            scale: 1.0,
            text_indent: 1.5,
            inlines: vec![
                text("Let ", 0, None),
                text("x + 1", 4, Some(0)),
                text(" be.", 9, None),
            ],
            ..TextBlock::default()
        })],
        formulas: vec![formula(4, "x + 1", mathml, false)],
        length: 13,
        ..RenderChapter::default()
    }
}

const SUM: &str = "<math><mi>x</mi><mo>+</mo><mn>1</mn></math>";
const FRACTION: &str =
    "<math><mfrac><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mn>2</mn></mfrac></math>";

fn fragments(page: &Page) -> Vec<&Fragment> {
    page.lines.iter().flat_map(|l| &l.fragments).collect()
}

#[test]
fn a_formula_is_one_fragment_with_its_text_and_its_drawing() {
    let layout = paginate(&inline_chapter(SUM), &config(), &FakeMeasure);
    let page = &layout.pages[0];
    let texts: Vec<&str> = fragments(page).iter().map(|f| f.text.as_str()).collect();
    assert_eq!(texts, ["Let", "x + 1", "be."]);
    let f = fragments(page)[1];
    assert_eq!((f.start, f.end()), (4, 9));
    let drawing = f.math.as_ref().expect("the drawing of the formula");
    assert_eq!(f.width, drawing.width);
    assert!(f.width < 25.0, "{}", f.width);
    assert_eq!(page.start, 0);
    assert_eq!(page.end, 13);
}

#[test]
fn the_text_of_before_and_after_stands_around_a_formula() {
    let mut chapter = inline_chapter(SUM);
    let RenderBlock::Text(block) = &mut chapter.blocks[0] else {
        panic!("a block of text");
    };
    block.text_indent = 0.0;
    block.inlines.remove(0);
    let mut parts = [text("x +", 4, Some(0)), text(" 1", 7, Some(0))];
    let [Inline::Text(first), Inline::Text(last)] = &mut parts else {
        panic!("two runs");
    };
    first.before = Some("1. ".into());
    last.after = Some(")".into());
    block.inlines.splice(0..1, parts);
    chapter.highlights = vec![ryn_api::PlacedHighlight {
        id: "noted".into(),
        start: 4,
        end: 9,
        color: ryn_api::HighlightColor::Yellow,
        note: Some("A note.".into()),
    }];
    let layout = paginate(&chapter, &config(), &FakeMeasure);
    let page = &layout.pages[0];
    let line = &page.lines[0];
    let generated: Vec<(&str, f32, u32)> = line
        .generated
        .iter()
        .map(|f| (f.text.as_str(), f.x, f.start))
        .collect();
    let formula = &line.fragments[0];
    let mark = note_mark(page, 4..9, &FakeMeasure).expect("the note mark");
    assert_eq!(formula.x, 15.0);
    assert_eq!(formula.text, "x + 1");
    assert_eq!(generated, [("1. ", 0.0, 4), (")", mark.x + mark.width, 9)]);
    assert_eq!(line.fragments[1].text, "be.");
}

#[test]
fn a_formula_is_one_unit_for_a_selection_and_a_hit_test() {
    let layout = paginate(&inline_chapter(SUM), &config(), &FakeMeasure);
    let page = &layout.pages[0];
    let f = fragments(page)[1].clone();
    let rects = range_rects(page, 5..6, &FakeMeasure);
    assert_eq!(rects.len(), 1);
    assert_eq!((rects[0].x, rects[0].width), (f.x, f.width));
    let line = &page.lines[0];
    let y = line.top + line.height / 2.0;
    assert_eq!(char_at(page, f.x + f.width * 0.9, y, &FakeMeasure), Some(4));
    assert_eq!(offset_at(page, f.x + 1.0, y, &FakeMeasure), Some(4));
    assert_eq!(
        offset_at(page, f.x + f.width - 1.0, y, &FakeMeasure),
        Some(9)
    );
}

#[test]
fn a_line_with_a_tall_formula_grows_and_the_other_lines_keep_their_height() {
    let plain = paginate(&inline_chapter(SUM), &config(), &FakeMeasure);
    let tall = paginate(&inline_chapter(FRACTION), &config(), &FakeMeasure);
    let plain_line = &plain.pages[0].lines[0];
    let tall_line = &tall.pages[0].lines[0];
    assert_eq!(plain_line.height, 15.0);
    assert!(tall_line.height > plain_line.height, "{}", tall_line.height);
    let drawing = fragments(&tall.pages[0])[1]
        .math
        .clone()
        .expect("a drawing");
    assert!(tall_line.baseline >= drawing.ascent);
    assert!(tall_line.height - tall_line.baseline >= drawing.descent);
}

#[test]
fn a_display_formula_is_centred_without_an_indent_with_half_a_line_around_it() {
    let chapter = RenderChapter {
        blocks: vec![
            RenderBlock::Text(TextBlock {
                scale: 1.0,
                inlines: vec![text("Before", 0, None)],
                ..TextBlock::default()
            }),
            RenderBlock::Text(TextBlock {
                scale: 1.0,
                text_indent: 1.5,
                inlines: vec![text("x+1", 6, Some(0))],
                ..TextBlock::default()
            }),
            RenderBlock::Text(TextBlock {
                scale: 1.0,
                inlines: vec![text("after", 9, None)],
                ..TextBlock::default()
            }),
        ],
        formulas: vec![formula(
            6,
            "x+1",
            "<math display=\"block\"><mi>x</mi><mo>+</mo><mn>1</mn></math>",
            true,
        )],
        length: 14,
        ..RenderChapter::default()
    };
    let layout = paginate(&chapter, &config(), &FakeMeasure);
    let lines = &layout.pages[0].lines;
    assert_eq!(lines.len(), 3);
    let f = &lines[1].fragments[0];
    let middle = f.x + f.width / 2.0;
    assert!((middle - 50.0).abs() < 0.01, "{middle}");
    assert_eq!(lines[1].top - (lines[0].top + lines[0].height), 7.5);
    assert_eq!(lines[2].top - (lines[1].top + lines[1].height), 7.5);
}

#[test]
fn a_formula_wider_than_the_column_scales_down_to_fit() {
    let long: String =
        "<math>".to_owned() + &"<mi>a</mi><mo>+</mo>".repeat(12) + "<mi>b</mi></math>";
    let chars: String = "a+".repeat(12) + "b";
    let chapter = RenderChapter {
        blocks: vec![RenderBlock::Text(TextBlock {
            scale: 1.0,
            inlines: vec![text(&chars, 0, Some(0))],
            ..TextBlock::default()
        })],
        formulas: vec![formula(0, &chars, &long, false)],
        length: chars.chars().count() as u32,
        ..RenderChapter::default()
    };
    let layout = paginate(&chapter, &config(), &FakeMeasure);
    let page = &layout.pages[0];
    assert_eq!(page.lines.len(), 1);
    let f = fragments(page)[0];
    assert!(f.width <= 100.0 + 0.01, "{}", f.width);
    let drawing = f.math.as_ref().expect("a drawing");
    assert!((drawing.width - f.width).abs() < 0.01);
}

#[test]
fn a_formula_that_does_not_parse_shows_its_text() {
    let layout = paginate(&inline_chapter("<p>not maths</p>"), &config(), &FakeMeasure);
    let texts: Vec<&str> = fragments(&layout.pages[0])
        .iter()
        .map(|f| f.text.as_str())
        .collect();
    assert_eq!(texts, ["Let", "x", "+", "1", "be."]);
    assert!(fragments(&layout.pages[0]).iter().all(|f| f.math.is_none()));
}

#[test]
fn a_word_with_a_formula_never_breaks_inside_the_formula() {
    let chapter = RenderChapter {
        blocks: vec![RenderBlock::Text(TextBlock {
            scale: 1.0,
            inlines: vec![
                text("Seventeen letters (", 0, None),
                text("x + 1", 19, Some(0)),
                text("),", 24, None),
            ],
            ..TextBlock::default()
        })],
        formulas: vec![formula(19, "x + 1", SUM, false)],
        length: 26,
        ..RenderChapter::default()
    };
    let layout = paginate(&chapter, &config(), &FakeMeasure);
    let page = &layout.pages[0];
    let math: Vec<&Fragment> = fragments(page)
        .into_iter()
        .filter(|f| f.math.is_some())
        .collect();
    assert_eq!(math.len(), 1);
    assert_eq!(math[0].text, "x + 1");
}
