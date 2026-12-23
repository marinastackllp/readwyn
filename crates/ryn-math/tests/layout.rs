//! The drawing of a formula without a window (`docs/engine/maths.md`, "The drawing").

use ryn_math::layout::{
    AXIS, FRACTION_GAP, FRACTION_OVERHANG, GlyphStyle, INLINE_FRACTION_SCALE, Item, LIMIT_GAP,
    MathBox, MathMeasure, RULE, SCRIPT_SCALE, SUBSCRIPT_DROP, SUM_LIMIT_GAP, SUPERSCRIPT_RAISE,
    layout,
};

/// Each character is half an em wide. The ascent is 0.8 em and the descent 0.2 em, so a
/// token box is 1 em high.
struct Fake;

impl MathMeasure for Fake {
    fn width(&self, text: &str, _style: GlyphStyle, size: f32) -> f32 {
        text.chars().count() as f32 * size * 0.5
    }

    fn metrics(&self, _style: GlyphStyle, size: f32) -> (f32, f32) {
        (size * 0.8, size * 0.2)
    }
}

const SIZE: f32 = 20.0;

fn draw(source: &str) -> MathBox {
    let formula = ryn_math::parse(source).expect("a formula");
    layout(&formula, SIZE, &Fake)
}

fn glyphs(b: &MathBox) -> Vec<(&str, f32, f32, f32, GlyphStyle)> {
    b.items
        .iter()
        .filter_map(|item| match item {
            Item::Glyphs(g) => Some((g.text.as_str(), g.x, g.y, g.size, g.style)),
            _ => None,
        })
        .collect()
}

fn glyph<'a>(b: &'a MathBox, text: &str) -> (&'a str, f32, f32, f32, GlyphStyle) {
    *glyphs(b)
        .iter()
        .find(|g| g.0 == text)
        .unwrap_or_else(|| panic!("no glyph {text:?} in {:?}", glyphs(b)))
}

fn rules(b: &MathBox) -> Vec<(f32, f32, f32, f32)> {
    b.items
        .iter()
        .filter_map(|item| match item {
            Item::Rule(r) => Some((r.x, r.y, r.width, r.height)),
            _ => None,
        })
        .collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn a_letter_is_italic_and_a_number_and_an_operator_are_upright() {
    let b = draw("<math><mi>x</mi><mo>+</mo><mn>1</mn><mi>sin</mi></math>");
    assert!(glyph(&b, "x").4.italic);
    assert!(!glyph(&b, "1").4.italic);
    assert!(!glyph(&b, "+").4.italic);
    assert!(!glyph(&b, "sin").4.italic);
}

#[test]
fn a_binary_operator_has_a_medium_space_and_a_relation_a_thick_space() {
    let b = draw("<math><mi>x</mi><mo>+</mo><mn>1</mn></math>");
    let x = glyph(&b, "x");
    let plus = glyph(&b, "+");
    let one = glyph(&b, "1");
    let em = SIZE;
    // x is 0.5 em wide, with the italic room of 0.04 em after it.
    let gap = plus.1 - (x.1 + 0.5 * em);
    assert!(near(gap, (4.0 / 18.0 + 0.04) * em), "{gap}");
    assert!(near(one.1 - (plus.1 + 0.5 * em), 4.0 / 18.0 * em));
    let b = draw("<math><mi>y</mi><mo>=</mo><mn>1</mn></math>");
    let gap = glyph(&b, "1").1 - (glyph(&b, "=").1 + 0.5 * em);
    assert!(near(gap, 5.0 / 18.0 * em), "{gap}");
}

#[test]
fn a_minus_sign_before_its_operand_has_no_space_and_draws_as_a_minus() {
    let b = draw("<math><mo>-</mo><mi>b</mi></math>");
    let minus = glyph(&b, "\u{2212}");
    assert!(near(minus.1, 0.0));
    assert!(near(glyph(&b, "b").1, 0.5 * SIZE));
}

#[test]
fn an_inline_fraction_has_its_parts_at_80_percent_and_its_bar_on_the_axis() {
    let b =
        draw("<math><mfrac><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mn>2</mn></mfrac></math>");
    let part = SIZE * INLINE_FRACTION_SCALE;
    assert!(near(glyph(&b, "x").3, part));
    assert!(near(glyph(&b, "2").3, part));
    let bars = rules(&b);
    assert_eq!(bars.len(), 1, "{bars:?}");
    let (_, y, width, height) = bars[0];
    let rule = (RULE * SIZE).max(1.0);
    assert!(near(height, rule));
    // The middle of the bar is on the axis.
    assert!(near(y + height / 2.0, -AXIS * SIZE), "{y}");
    // The bar is 0.12 em wider than the numerator at each side.
    let numerator = glyph(&b, "1").1 + 0.5 * part - glyph(&b, "x").1;
    assert!(
        near(width, numerator + 2.0 * FRACTION_OVERHANG * SIZE),
        "{width}"
    );
    // The numerator is above the bar with a gap, and the denominator below it.
    let numerator_baseline = glyph(&b, "x").2;
    assert!(near(
        numerator_baseline + 0.2 * part,
        y - FRACTION_GAP * SIZE
    ));
    let denominator_baseline = glyph(&b, "2").2;
    assert!(near(
        denominator_baseline - 0.8 * part,
        y + height + FRACTION_GAP * SIZE
    ));
    // The box holds both parts.
    assert!(near(b.ascent, -(numerator_baseline - 0.8 * part)));
    assert!(near(b.descent, denominator_baseline + 0.2 * part));
}

#[test]
fn a_display_fraction_has_its_parts_at_the_size_of_the_text() {
    let b = draw("<math display=\"block\"><mfrac><mi>a</mi><mi>b</mi></mfrac></math>");
    assert!(near(glyph(&b, "a").3, SIZE));
    // A fraction in it is in the style of a line: 80 %.
    let b = draw(
        "<math display=\"block\"><mfrac><mfrac><mi>a</mi><mi>b</mi></mfrac><mi>c</mi></mfrac></math>",
    );
    assert!(near(glyph(&b, "a").3, SIZE * INLINE_FRACTION_SCALE));
    assert!(near(glyph(&b, "c").3, SIZE));
}

#[test]
fn a_superscript_is_raised_and_a_subscript_lowered_at_71_percent() {
    let b = draw("<math><msup><mi>x</mi><mn>2</mn></msup></math>");
    let two = glyph(&b, "2");
    assert!(near(two.3, SIZE * SCRIPT_SCALE));
    assert!(near(two.2, -SUPERSCRIPT_RAISE * SIZE), "{}", two.2);
    assert!(two.1 >= 0.5 * SIZE);
    let b = draw("<math><msub><mi>x</mi><mi>i</mi></msub></math>");
    let i = glyph(&b, "i");
    assert!(near(i.2, SUBSCRIPT_DROP * SIZE), "{}", i.2);
    let b = draw("<math><msubsup><mi>x</mi><mi>i</mi><mn>2</mn></msubsup></math>");
    assert!(glyph(&b, "i").1 == glyph(&b, "2").1);
    assert!(glyph(&b, "2").2 < 0.0 && glyph(&b, "i").2 > 0.0);
}

#[test]
fn a_square_root_has_a_sign_and_a_bar_over_its_content() {
    let b = draw("<math><msqrt><mi>x</mi><mo>+</mo><mn>1</mn></msqrt></math>");
    let paths: Vec<_> = b
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Path(path) => Some(path),
            _ => None,
        })
        .collect();
    assert_eq!(paths.len(), 1);
    assert!(paths[0].stroke.is_some());
    let bars = rules(&b);
    assert_eq!(bars.len(), 1);
    let (bar_x, bar_y, bar_width, _) = bars[0];
    let x = glyph(&b, "x");
    let one = glyph(&b, "1");
    // The bar covers the content, 0.1 em above it.
    assert!(bar_x <= x.1);
    assert!(bar_x + bar_width >= one.1 + 0.5 * SIZE);
    assert!(near(
        bar_y,
        -(0.8 * SIZE + 0.1 * SIZE + (RULE * SIZE).max(1.0))
    ));
    assert!(near(b.ascent, -bar_y));
    // The sign grows with its content: a fraction in it makes it taller.
    let tall = draw("<math><msqrt><mfrac><mi>a</mi><mi>b</mi></mfrac></msqrt></math>");
    assert!(tall.ascent + tall.descent > b.ascent + b.descent);
}

#[test]
fn a_cube_root_has_its_index_at_half_size_in_the_notch() {
    let b = draw("<math><mroot><mn>27</mn><mn>3</mn></mroot></math>");
    let three = glyph(&b, "3");
    assert!(near(three.3, SIZE * 0.5));
    let twenty_seven = glyph(&b, "27");
    assert!(
        three.1 + 0.25 * SIZE <= twenty_seven.1,
        "{three:?} {twenty_seven:?}"
    );
    assert!(three.2 < 0.0);
}

#[test]
fn a_matrix_has_centred_columns_and_fences_that_grow_to_its_height() {
    let b = draw(
        "<math><mrow><mo>(</mo><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mn>10</mn></mtd></mtr>\
         <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable><mo>)</mo></mrow></math>",
    );
    let a = glyph(&b, "a");
    let c = glyph(&b, "c");
    let ten = glyph(&b, "10");
    let d = glyph(&b, "d");
    // The columns: a over c, and d centred under 10, 1 em to the right of the first.
    assert!(near(a.1, c.1));
    assert!(near(d.1 + 0.27 * SIZE, ten.1 + 0.5 * SIZE));
    assert!(ten.1 >= a.1 + 0.5 * SIZE + SIZE - 0.01);
    // The rows: 0.2 em between them.
    assert!(near(c.2 - 0.8 * SIZE - (a.2 + 0.2 * SIZE), 0.2 * SIZE));
    // The table is centred on the axis.
    let middle = (a.2 - 0.8 * SIZE + c.2 + 0.2 * SIZE) / 2.0;
    assert!(near(middle, -AXIS * SIZE), "{middle}");
    // The fences are shapes as high as the table, not the glyphs.
    assert!(glyphs(&b).iter().all(|g| g.0 != "(" && g.0 != ")"));
    let fences: Vec<_> = b
        .items
        .iter()
        .filter(|item| matches!(item, Item::Path(_)))
        .collect();
    assert_eq!(fences.len(), 2);
    assert!(b.ascent + b.descent >= 2.2 * SIZE);
}

#[test]
fn a_fence_around_one_line_is_its_glyph() {
    let b = draw("<math><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></math>");
    assert!(glyphs(&b).iter().any(|g| g.0 == "("));
    assert!(!b.items.iter().any(|item| matches!(item, Item::Path(_))));
}

#[test]
fn a_sum_in_a_display_formula_is_twice_the_text_with_its_limits_below_and_above() {
    let b = draw(
        "<math display=\"block\"><munderover><mo>\u{2211}</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow>\
         <mi>n</mi></munderover><msup><mi>i</mi><mn>2</mn></msup></math>",
    );
    let sum = glyph(&b, "\u{2211}");
    assert!(near(sum.3, 2.0 * SIZE));
    let n = glyph(&b, "n");
    assert!(near(n.3, SIZE * SCRIPT_SCALE));
    assert!(n.2 < sum.2 - 2.0 * 0.8 * SIZE * 0.5, "{n:?} {sum:?}");
    // The limits are centred on the sign.
    let middle = sum.1 + SIZE * 0.5;
    assert!(near(n.1 + 0.27 * SIZE * SCRIPT_SCALE, middle));
    // In a line, the limits are scripts at the side.
    let b = draw("<math><munderover><mo>\u{2211}</mo><mi>i</mi><mi>n</mi></munderover></math>");
    let sum = glyph(&b, "\u{2211}");
    assert!(near(sum.3, SIZE));
    assert!(glyph(&b, "n").1 >= sum.1 + 0.5 * SIZE);
}

/// The ink of Literata above and below the baseline, in em.
fn literata(c: char) -> (f32, f32) {
    match c {
        '\u{2211}' | '\u{220F}' => (0.71, 0.15),
        'n' => (0.52, 0.0),
        'i' | 'k' => (0.75, 0.0),
        'p' => (0.52, 0.22),
        '1' => (0.72, 0.0),
        '=' => (0.42, -0.18),
        '\u{2212}' => (0.34, -0.27),
        _ => panic!("no ink of {c:?}"),
    }
}

/// A measure that knows the ink of each character, as Core Text does.
struct Inked;

impl MathMeasure for Inked {
    fn width(&self, text: &str, style: GlyphStyle, size: f32) -> f32 {
        Fake.width(text, style, size)
    }

    fn metrics(&self, _style: GlyphStyle, size: f32) -> (f32, f32) {
        (size * 1.18, size * 0.31)
    }

    fn ink(&self, text: &str, _style: GlyphStyle, size: f32) -> Option<(f32, f32)> {
        let (above, below) = literata(text.chars().next()?);
        Some((above * size, below * size))
    }
}

/// The metrics of Literata without its ink, as the text systems of Linux and Windows give.
struct NoInk;

impl MathMeasure for NoInk {
    fn width(&self, text: &str, style: GlyphStyle, size: f32) -> f32 {
        Fake.width(text, style, size)
    }

    fn metrics(&self, style: GlyphStyle, size: f32) -> (f32, f32) {
        Inked.metrics(style, size)
    }
}

/// The gap over a sum sign and the gap under it are equal, from ink to ink, whatever the
/// letters of the limits (`ReaderMaths.dc.html`).
#[test]
fn the_limits_of_a_sum_and_of_a_product_have_equal_gaps_of_ink() {
    for measure in [&Inked as &dyn MathMeasure, &NoInk] {
        for sign in ["\u{2211}", "\u{220F}"] {
            for (over, under) in [("n", "k"), ("p", "n"), ("1", "p")] {
                let source = format!(
                    "<math display=\"block\"><munderover><mo>{sign}</mo>\
                     <mrow><mi>{under}</mi><mo>=</mo><mn>1</mn></mrow>\
                     <mi>{over}</mi></munderover></math>"
                );
                let formula = ryn_math::parse(&source).expect("a formula");
                let b = layout(&formula, SIZE, measure);
                // The top and the foot of the ink of a token, y down.
                let ink = |g: &(&str, f32, f32, f32, GlyphStyle)| {
                    let (above, below) = literata(g.0.chars().next().unwrap());
                    (g.2 - above * g.3, g.2 + below * g.3)
                };
                // The sign comes first, then its limit above, then its limit below.
                let glyphs = glyphs(&b);
                let (sign, over_ink) = (ink(&glyphs[0]), ink(&glyphs[1]));
                let under_top = glyphs[2..]
                    .iter()
                    .map(|g| ink(g).0)
                    .fold(f32::MAX, f32::min);
                let (gap_over, gap_under) = (sign.0 - over_ink.1, under_top - sign.1);
                let gap = SUM_LIMIT_GAP * SIZE;
                assert!(
                    near(gap_over, gap) && near(gap_under, gap),
                    "{over} over {under}: {gap_over} over the sign, {gap_under} under it"
                );
            }
        }
    }
}

/// `lim` keeps the height of its letters: its script stands under the box of the word.
#[test]
fn the_script_under_lim_stands_under_the_box_of_the_word() {
    let b = draw("<math display=\"block\"><munder><mi>lim</mi><mi>n</mi></munder></math>");
    let (lim, n) = (glyph(&b, "lim"), glyph(&b, "n"));
    let ascent = 0.8 * SIZE * SCRIPT_SCALE;
    assert!(
        near(n.2 - lim.2, (0.2 + LIMIT_GAP) * SIZE + ascent),
        "{n:?}"
    );
}

#[test]
fn an_integral_in_a_display_formula_is_2_3_times_the_text_with_its_limits_at_the_side() {
    let b = draw(
        "<math display=\"block\"><msubsup><mo>\u{222B}</mo><mn>0</mn><mn>1</mn></msubsup><mi>x</mi></math>",
    );
    let integral = glyph(&b, "\u{222B}");
    assert!(near(integral.3, 2.3 * SIZE));
    let zero = glyph(&b, "0");
    let one = glyph(&b, "1");
    assert!(zero.1 > integral.1 && one.1 > integral.1);
    assert!(one.2 < zero.2);
}

#[test]
fn a_box_scales_to_a_width() {
    let b = draw("<math><mi>x</mi><mo>+</mo><mn>1</mn></math>");
    let half = b.scaled(0.5);
    assert!(near(half.width, b.width * 0.5));
    assert!(near(half.ascent, b.ascent * 0.5));
    assert!(near(glyph(&half, "x").3, glyph(&b, "x").3 * 0.5));
    assert!(near(glyph(&half, "1").1, glyph(&b, "1").1 * 0.5));
}

#[test]
fn hidden_parts_draw_nothing_and_a_phantom_keeps_its_room() {
    let b = draw(
        "<math><semantics><mi>x</mi><annotation encoding=\"text/plain\">x</annotation></semantics></math>",
    );
    assert_eq!(glyphs(&b).len(), 1);
    let b = draw("<math><mphantom><mi>x</mi></mphantom></math>");
    assert!(b.items.is_empty());
    assert!(b.width > 0.0);
}

/// The measure of a font whose minus sign is low: its axis is at 0.2 em.
struct LowAxis;

impl MathMeasure for LowAxis {
    fn width(&self, text: &str, style: GlyphStyle, size: f32) -> f32 {
        Fake.width(text, style, size)
    }

    fn metrics(&self, style: GlyphStyle, size: f32) -> (f32, f32) {
        Fake.metrics(style, size)
    }

    fn ink(&self, text: &str, _style: GlyphStyle, size: f32) -> Option<(f32, f32)> {
        (text == "\u{2212}").then_some((0.25 * size, -0.15 * size))
    }
}

#[test]
fn a_fence_around_one_line_is_its_glyph_whatever_the_axis() {
    let formula = ryn_math::parse(
        "<math><mi>n</mi><mo>(</mo><mi>n</mi><mo>+</mo><mn>1</mn><mo>)</mo></math>",
    )
    .expect("a formula");
    let b = layout(&formula, SIZE, &LowAxis);
    assert!(glyphs(&b).iter().any(|g| g.0 == "("), "{:?}", b.items);
    assert!(!b.items.iter().any(|item| matches!(item, Item::Path(_))));
}
