use ryn_math::layout::{GlyphStyle, Item, MathBox, MathMeasure, PathStep, layout};

/// An em of 20 px. A letter of `Fake` is 10 px wide, 16 px above and 4 px below its line.
const SIZE: f32 = 20.0;

struct Fake;

impl MathMeasure for Fake {
    fn width(&self, text: &str, _style: GlyphStyle, size: f32) -> f32 {
        text.chars().count() as f32 * size * 0.5
    }

    fn metrics(&self, _style: GlyphStyle, size: f32) -> (f32, f32) {
        (size * 0.8, size * 0.2)
    }
}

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

fn path_points(item: &Item) -> Vec<(f32, f32)> {
    let Item::Path(shape) = item else {
        return Vec::new();
    };
    shape
        .steps
        .iter()
        .map(|step| match *step {
            PathStep::MoveTo(x, y) | PathStep::LineTo(x, y) => (x, y),
            PathStep::CurveTo(.., x, y) => (x, y),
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
fn a_symbol_with_a_mathvariant_draws_as_the_character_of_its_alphabet() {
    let upright = GlyphStyle::default();
    for (element, variant, text, shown) in [
        ("mi", "script", "L", "\u{2112}"),
        ("mi", "script", "l", "\u{1D4C1}"),
        ("mi", "bold-script", "L", "\u{1D4DB}"),
        ("mi", "fraktur", "g", "\u{1D524}"),
        ("mi", "fraktur", "R", "\u{211C}"),
        ("mi", "bold-fraktur", "g", "\u{1D58C}"),
        ("mi", "double-struck", "R", "\u{211D}"),
        ("mi", "double-struck", "k", "\u{1D55C}"),
        ("mi", "sans-serif", "T", "\u{1D5B3}"),
        ("mi", "bold-sans-serif", "T", "\u{1D5E7}"),
        ("mi", "sans-serif-italic", "T", "\u{1D61B}"),
        ("mi", "sans-serif-bold-italic", "T", "\u{1D64F}"),
        ("mi", "monospace", "z", "\u{1D6A3}"),
        ("mn", "double-struck", "1", "\u{1D7D9}"),
        ("mn", "monospace", "0", "\u{1D7F6}"),
        ("mtext", "script", "L", "\u{2112}"),
        ("mo", "script", "L", "\u{2112}"),
    ] {
        let b = draw(&format!(
            "<math><{element} mathvariant=\"{variant}\">{text}</{element}><mi>L</mi></math>"
        ));
        let first = glyphs(&b)[0];
        assert_eq!((first.0, first.4), (shown, upright), "{variant} {text}");
    }
}

#[test]
fn a_symbol_takes_the_mathvariant_of_the_style_around_it() {
    let shown = |source: &str| {
        let b = draw(source);
        glyphs(&b)
            .iter()
            .map(|g| (g.0.to_owned(), g.4.italic, g.4.bold))
            .collect::<Vec<_>>()
    };
    let of = |text: &str, italic, bold| (text.to_owned(), italic, bold);
    assert_eq!(
        shown(
            "<math><mstyle mathvariant=\"script\"><mrow><mi>L</mi></mrow>\
             <mi mathvariant=\"fraktur\">g</mi></mstyle><mi>L</mi></math>"
        ),
        [
            of("\u{2112}", false, false),
            of("\u{1D524}", false, false),
            of("L", true, false)
        ]
    );
    assert_eq!(
        shown(
            "<math mathvariant=\"bold\"><mn>0</mn><mstyle mathvariant=\"normal\"><mn>0</mn></mstyle></math>"
        ),
        [of("0", false, true), of("0", false, false)]
    );
}

#[test]
fn a_symbol_of_a_mathvariant_without_an_alphabet_has_its_weight_and_its_slant() {
    let style = |source: &str| glyphs(&draw(&format!("<math>{source}</math>")))[0].4;
    let of = |italic, bold| GlyphStyle { italic, bold };
    assert_eq!(style("<mn mathvariant=\"bold\">0</mn>"), of(false, true));
    assert_eq!(style("<mn mathvariant=\"italic\">0</mn>"), of(true, false));
    assert_eq!(
        style("<mtext mathvariant=\"bold-italic\">if</mtext>"),
        of(true, true)
    );
    assert_eq!(
        style("<mo mathvariant=\"bold-italic\">+</mo>"),
        of(false, true)
    );
    let b = draw("<math><mtext mathvariant=\"sans-serif\">if</mtext></math>");
    assert_eq!(glyph(&b, "if").4, of(false, false));
    let alpha = |variant: &str| style(&format!("<mi mathvariant=\"{variant}\">\u{3B1}</mi>"));
    assert_eq!(alpha("bold"), of(false, true));
    assert_eq!(alpha("bold-italic"), of(true, true));
    assert_eq!(alpha("sans-serif"), of(false, false));
    assert_eq!(alpha("bold-sans-serif"), of(false, true));
    assert_eq!(alpha("unknown"), of(true, false));
}

#[test]
fn a_binary_operator_has_a_medium_space_and_a_relation_a_thick_space() {
    let b = draw("<math><mi>x</mi><mo>+</mo><mn>1</mn></math>");
    let x = glyph(&b, "x");
    let plus = glyph(&b, "+");
    let one = glyph(&b, "1");
    let em = SIZE;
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
    let (x, one, two) = (glyph(&b, "x"), glyph(&b, "1"), glyph(&b, "2"));
    assert!(near(x.3, 16.0) && near(two.3, 16.0), "{x:?} {two:?}");
    let [(left, top, width, height)] = rules(&b)[..] else {
        panic!("one bar: {:?}", rules(&b));
    };
    assert!(near(height, 1.1), "{height}");
    assert!(near(top + height / 2.0, -5.4), "{top}");
    let end = one.1 + 8.0;
    assert!(near(x.1 - left, 2.4), "{left} {x:?}");
    assert!(near(left + width - end, 2.4), "{left} {width} {one:?}");
    assert!(near(two.1 + 4.0, left + width / 2.0), "{two:?}");
    assert!(near(x.2 + 3.2, top - 2.0), "{x:?} {top}");
    assert!(near(two.2 - 12.8, top + height + 2.0), "{two:?} {top}");
    assert!(near(b.ascent, 12.8 - x.2), "{}", b.ascent);
    assert!(near(b.descent, two.2 + 3.2), "{}", b.descent);
}

#[test]
fn a_display_fraction_has_its_parts_at_the_size_of_the_text() {
    let b = draw("<math display=\"block\"><mfrac><mi>a</mi><mi>b</mi></mfrac></math>");
    assert!(near(glyph(&b, "a").3, SIZE));
    let b = draw(
        "<math display=\"block\"><mfrac><mfrac><mi>a</mi><mi>b</mi></mfrac><mi>c</mi></mfrac></math>",
    );
    assert!(near(glyph(&b, "a").3, 16.0));
    assert!(near(glyph(&b, "c").3, SIZE));
}

#[test]
fn a_superscript_is_raised_and_a_subscript_lowered_at_71_percent() {
    let b = draw("<math><msup><mi>x</mi><mn>2</mn></msup></math>");
    let two = glyph(&b, "2");
    assert!(near(two.3, 14.2));
    assert!(near(two.2, -7.2), "{}", two.2);
    assert!(two.1 >= 0.5 * SIZE);
    let b = draw("<math><msub><mi>x</mi><mi>i</mi></msub></math>");
    let i = glyph(&b, "i");
    assert!(near(i.2, 4.0), "{}", i.2);
    let b = draw("<math><msubsup><mi>x</mi><mi>i</mi><mn>2</mn></msubsup></math>");
    assert!(glyph(&b, "i").1 == glyph(&b, "2").1);
    assert!(glyph(&b, "2").2 < 0.0 && glyph(&b, "i").2 > 0.0);
    for script in ["msup", "msub"] {
        let b = draw(&format!(
            "<math><{script}><mi>x</mi><mn>2</mn></{script}><mi>y</mi></math>"
        ));
        let (two, y) = (glyph(&b, "2"), glyph(&b, "y"));
        assert!(two.1 + 7.1 < y.1, "{script}: {two:?} {y:?}");
    }
}

#[test]
fn a_square_root_has_a_sign_and_a_bar_over_its_content() {
    let b = draw("<math><msqrt><mi>x</mi><mo>+</mo><mn>1</mn></msqrt></math>");
    let signs: Vec<_> = b.items.iter().map(path_points).collect();
    let signs: Vec<_> = signs.iter().filter(|points| !points.is_empty()).collect();
    assert_eq!(signs.len(), 1);
    let bars = rules(&b);
    assert_eq!(bars.len(), 1);
    let (bar_x, bar_y, bar_width, _) = bars[0];
    let x = glyph(&b, "x");
    let one = glyph(&b, "1");
    assert!(bar_x <= x.1);
    assert!(bar_x + bar_width >= one.1 + 0.5 * SIZE);
    assert!(near(bar_y, -(16.0 + 2.0 + 1.1)), "{bar_y}");
    assert!(near(b.ascent, -bar_y));
    let foot = signs[0].iter().map(|p| p.1).fold(f32::MIN, f32::max);
    assert!((foot - 4.0).abs() < 1.0, "the foot of the sign: {foot}");
    let end = signs[0][signs[0].len() - 1];
    assert!((end.0 - bar_x).abs() < 1.0 && (end.1 - bar_y).abs() < 1.0);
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
    assert!(near(a.1, c.1));
    assert!(near(d.1 + 0.27 * SIZE, ten.1 + 0.5 * SIZE));
    assert!(ten.1 >= a.1 + 0.5 * SIZE + SIZE - 0.01);
    assert!(near(c.2 - 0.8 * SIZE - (a.2 + 0.2 * SIZE), 0.2 * SIZE));
    let middle = (a.2 - 0.8 * SIZE + c.2 + 0.2 * SIZE) / 2.0;
    assert!(near(middle, -5.4), "{middle}");
}

#[test]
fn a_fence_grows_to_the_height_of_a_matrix_and_stays_beside_it() {
    for (open, close) in [
        ("(", ")"),
        ("[", "]"),
        ("{", "}"),
        ("|", "|"),
        ("\u{2016}", "\u{2016}"),
        ("\u{27E8}", "\u{27E9}"),
        ("\u{230A}", "\u{230B}"),
        ("\u{2308}", "\u{2309}"),
    ] {
        let b = draw(&format!(
            "<math><mrow><mo>{open}</mo><mtable><mtr><mtd><mi>a</mi></mtd></mtr>\
             <mtr><mtd><mi>c</mi></mtd></mtr></mtable><mo>{close}</mo></mrow></math>"
        ));
        let (a, c) = (glyph(&b, "a"), glyph(&b, "c"));
        assert_eq!(glyphs(&b).len(), 2, "{open}: {:?}", b.items);
        let points = b.items.iter().flat_map(|item| match item {
            Item::Rule(r) => vec![(r.x, r.y), (r.x + r.width, r.y + r.height)],
            _ => path_points(item),
        });
        let (left, right): (Vec<_>, Vec<_>) = points.partition(|p| p.0 < a.1);
        for side in [left, right] {
            let edge = |of: fn(&(f32, f32)) -> f32| {
                side.iter()
                    .map(of)
                    .fold((f32::MAX, f32::MIN), |(low, high), v| {
                        (low.min(v), high.max(v))
                    })
            };
            let ((from, to), (top, foot)) = (edge(|p| p.0), edge(|p| p.1));
            assert!(from >= 0.0 && to <= b.width, "{open}: {from} to {to}");
            assert!(to <= a.1 || from >= a.1 + 10.0, "{open}: {from} to {to}");
            let (over, under) = (a.2 - 16.0 - top, foot - (c.2 + 4.0));
            assert!((-1.0..4.0).contains(&over), "{open}: {top} {a:?}");
            assert!((-1.0..4.0).contains(&under), "{open}: {foot} {c:?}");
            assert!(b.ascent >= -top && b.descent >= foot, "{open}");
        }
    }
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
    assert!(near(n.3, 14.2));
    assert!(n.2 < sum.2 - 2.0 * 0.8 * SIZE * 0.5, "{n:?} {sum:?}");
    let middle = sum.1 + SIZE * 0.5;
    assert!(near(n.1 + 0.27 * 14.2, middle));
    let b = draw("<math><munderover><mo>\u{2211}</mo><mi>i</mi><mi>n</mi></munderover></math>");
    let sum = glyph(&b, "\u{2211}");
    assert!(near(sum.3, SIZE));
    assert!(glyph(&b, "n").1 >= sum.1 + 0.5 * SIZE);
}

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

struct NoInk;

impl MathMeasure for NoInk {
    fn width(&self, text: &str, style: GlyphStyle, size: f32) -> f32 {
        Fake.width(text, style, size)
    }

    fn metrics(&self, style: GlyphStyle, size: f32) -> (f32, f32) {
        Inked.metrics(style, size)
    }
}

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
                let ink = |g: &(&str, f32, f32, f32, GlyphStyle)| {
                    let (above, below) = literata(g.0.chars().next().unwrap());
                    (g.2 - above * g.3, g.2 + below * g.3)
                };
                let glyphs = glyphs(&b);
                let (sign, over_ink) = (ink(&glyphs[0]), ink(&glyphs[1]));
                let under_top = glyphs[2..]
                    .iter()
                    .map(|g| ink(g).0)
                    .fold(f32::MAX, f32::min);
                let (gap_over, gap_under) = (sign.0 - over_ink.1, under_top - sign.1);
                let gap = 4.0;
                assert!(
                    near(gap_over, gap) && near(gap_under, gap),
                    "{over} over {under}: {gap_over} over the sign, {gap_under} under it"
                );
            }
        }
    }
}

#[test]
fn the_script_under_lim_stands_under_the_box_of_the_word() {
    let b = draw("<math display=\"block\"><munder><mi>lim</mi><mi>n</mi></munder></math>");
    let (lim, n) = (glyph(&b, "lim"), glyph(&b, "n"));
    let gap = (n.2 - 0.8 * 14.2) - (lim.2 + 4.0);
    assert!(near(gap, 2.0), "{gap}");
}

fn bar_over(source: &str, first: &str, last: &str) -> (f32, f32) {
    let b = draw(source);
    let bars = rules(&b);
    assert_eq!(bars.len(), 1, "{source}: {:?}", b.items);
    let (x, y, width, height) = bars[0];
    let (first, last) = (glyph(&b, first), glyph(&b, last));
    let end = last.1 + last.0.chars().count() as f32 * 0.5 * last.3;
    assert!(x <= first.1 + 0.01, "{source}: {x} {first:?}");
    assert!(x + width >= end - 0.01, "{source}: {width} {last:?}");
    assert!(x + width <= b.width + 0.01, "{source}");
    assert!(-y <= b.ascent + 0.01 && y + height <= b.descent + 0.01);
    (y, y + height)
}

#[test]
fn a_bar_over_or_under_a_base_covers_its_full_width() {
    let sum = "<mrow><mi>A</mi><mo>+</mo><mi>B</mi></mrow>";
    for bar in ["\u{AF}", "\u{203E}", "\u{305}"] {
        let digits = format!(
            "<math><mn>0.</mn><mover accent=\"true\"><mn>142857</mn><mo>{bar}</mo></mover></math>"
        );
        assert!(bar_over(&digits, "142857", "142857").1 < -0.72 * SIZE);
        let complement = format!("<math><mover>{sum}<mo accent=\"true\">{bar}</mo></mover></math>");
        assert!(bar_over(&complement, "A", "B").1 < -0.72 * SIZE);
    }
    for bar in ["_", "\u{332}"] {
        let line = format!("<math><munder>{sum}<mo>{bar}</mo></munder></math>");
        assert!(bar_over(&line, "A", "B").0 > 0.0);
    }
    for display in ["inline", "block"] {
        let limit = format!(
            "<math display=\"{display}\"><mover><mi>lim</mi><mo>\u{AF}</mo></mover></math>"
        );
        assert!(bar_over(&limit, "lim", "lim").1 < -0.72 * SIZE);
    }
}

#[test]
fn a_bar_is_clear_of_a_tall_or_deep_letter_whose_ink_is_unknown() {
    for letter in [
        "\u{3D5}",
        "\u{3D1}",
        "\u{2113}",
        "\u{210F}",
        "\u{1D55C}",
        "\u{1D524}",
    ] {
        let over = format!("<math><mover><mi>{letter}</mi><mo>\u{AF}</mo></mover></math>");
        assert!(bar_over(&over, letter, letter).1 < -0.78 * SIZE, "{letter}");
        let under = format!("<math><munder><mi>{letter}</mi><mo>_</mo></munder></math>");
        assert!(bar_over(&under, letter, letter).0 > 0.22 * SIZE, "{letter}");
    }
}

#[test]
fn a_bar_that_may_not_stretch_stays_a_glyph() {
    let b = draw("<math><mover><mi>x</mi><mo stretchy=\"false\">\u{AF}</mo></mover></math>");
    assert!(rules(&b).is_empty());
    assert!(near(glyph(&b, "\u{AF}").1, 0.02 * SIZE));
}

#[test]
fn an_accent_stands_over_the_middle_of_its_letter() {
    let accent = |base: &str| {
        let b = draw(&format!(
            "<math><mover accent=\"true\">{base}<mo>^</mo></mover></math>"
        ));
        let hat = glyph(&b, "^");
        assert!(b.ascent >= 0.8 * hat.3 - hat.2, "{hat:?}");
        (hat.1 + 0.25 * hat.3 - b.width / 2.0, hat.2, b.ascent)
    };
    let (off, y, _) = accent("<mi>x</mi>");
    assert!(off.abs() < 1.0, "{off}");
    assert!(y < 0.0 && y > -16.0, "{y}");
    let (_, over_fraction, _) = accent("<mfrac><mi>a</mi><mi>b</mi></mfrac>");
    assert!(over_fraction < y - 5.0, "{over_fraction}");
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
    let source = "<math display=\"block\"><mi>x</mi><mo>+</mo><mfrac><msqrt><mi>y</mi></msqrt><mn>2</mn></mfrac>\
                  <mo>(</mo><mtable><mtr><mtd><mi>a</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd></mtr>\
                  </mtable><mo>)</mo></math>";
    let formula = ryn_math::parse(source).expect("a formula");
    let numbers = |b: &MathBox| {
        let mut out = vec![b.width, b.ascent, b.descent];
        for item in &b.items {
            match item {
                Item::Glyphs(g) => out.extend([g.x, g.y, g.size]),
                Item::Rule(r) => out.extend([r.x, r.y, r.width, r.height]),
                Item::Path(shape) => {
                    out.extend(shape.stroke);
                    for step in &shape.steps {
                        match *step {
                            PathStep::MoveTo(x, y) | PathStep::LineTo(x, y) => out.extend([x, y]),
                            PathStep::CurveTo(a, b, c, d, x, y) => out.extend([a, b, c, d, x, y]),
                        }
                    }
                }
            }
        }
        out
    };
    let small = numbers(&layout(&formula, SIZE, &Fake));
    let large = layout(&formula, 2.0 * SIZE, &Fake);
    let scaled = numbers(&large.scaled(0.5));
    assert_eq!(scaled.len(), small.len());
    for (at, (scaled, small)) in scaled.iter().zip(&small).enumerate() {
        assert!(near(*scaled, *small), "number {at}: {scaled} {small}");
    }
    for (_, _, _, height) in rules(&large.scaled(0.1)) {
        assert!(near(height, 1.0), "a thin line still shows: {height}");
    }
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
    for measure in [&Fake as &dyn MathMeasure, &LowAxis] {
        let b = layout(&formula, SIZE, measure);
        assert!(glyphs(&b).iter().any(|g| g.0 == "("), "{:?}", b.items);
        assert!(!b.items.iter().any(|item| matches!(item, Item::Path(_))));
    }
}

#[test]
fn an_action_draws_only_the_child_that_shows() {
    let b = draw(
        "<math><maction actiontype=\"tooltip\"><mi>E</mi><mtext>energy</mtext></maction></math>",
    );
    assert_eq!(glyphs(&b).len(), 1, "{:?}", glyphs(&b));
    glyph(&b, "E");
    let b = draw(
        "<math><maction actiontype=\"toggle\" selection=\"2\"><mi>a</mi><mi>b</mi></maction></math>",
    );
    assert_eq!(glyphs(&b).len(), 1, "{:?}", glyphs(&b));
    glyph(&b, "b");
}

#[test]
fn the_number_of_an_equation_draws_at_the_side_of_its_row() {
    let table = |side: &str, label: &str| {
        let (open, close) = match label {
            "" => ("<mtr>", "</mtr>"),
            _ => ("<mlabeledtr>", "</mlabeledtr>"),
        };
        draw(&format!(
            "<math display=\"block\"><mtable{side}>\
             {open}{label}<mtd><mi>E</mi><mo>=</mo><mi>m</mi></mtd>{close}\
             <mtr><mtd><mi>p</mi><mo>=</mo><mi>q</mi></mtd></mtr></mtable></math>"
        ))
    };
    let number = "<mtd><mtext>(3.2)</mtext></mtd>";
    let plain = table("", "");
    let end = |g: (&str, f32, f32, f32, GlyphStyle)| g.1 + g.0.chars().count() as f32 * 0.5 * g.3;

    for side in ["", " side=\"right\"", " side=\"rightoverlap\""] {
        let b = table(side, number);
        let label = glyph(&b, "(3.2)");
        assert!(near(label.2, glyph(&b, "E").2), "{label:?}");
        assert!(label.1 > end(glyph(&b, "m")) + 0.5 * SIZE, "{label:?}");
        assert!(end(label) <= b.width + 0.01, "{label:?} {}", b.width);
        for text in ["E", "m", "p", "q"] {
            assert_eq!(glyph(&b, text), glyph(&plain, text), "{side}");
        }
    }
    for side in [" side=\"left\"", " side=\"leftoverlap\""] {
        let b = table(side, number);
        let label = glyph(&b, "(3.2)");
        assert!(near(label.2, glyph(&b, "E").2), "{label:?}");
        assert!(label.1 >= 0.0, "{label:?}");
        assert!(end(label) + 0.5 * SIZE < glyph(&b, "E").1, "{label:?}");
        assert!(end(glyph(&b, "m")) <= b.width, "{}", b.width);
        let moved = glyph(&b, "E").1 - glyph(&plain, "E").1;
        assert!(near(glyph(&b, "p").1 - glyph(&plain, "p").1, moved));
    }
}

#[test]
fn a_tall_number_of_an_equation_stays_clear_of_the_next_row() {
    let b = draw(
        "<math display=\"block\"><mtable><mlabeledtr>\
         <mtd><mfrac><mn>7</mn><mn>8</mn></mfrac></mtd><mtd><mi>a</mi></mtd></mlabeledtr>\
         <mlabeledtr><mtd><mn>9</mn></mtd><mtd><mi>b</mi></mtd></mlabeledtr></mtable></math>",
    );
    let (eight, nine) = (glyph(&b, "8"), glyph(&b, "9"));
    assert!(eight.2 + 0.2 * eight.3 <= nine.2 - 0.8 * nine.3, "{b:?}");
    assert!(near(nine.2, glyph(&b, "b").2));
}
