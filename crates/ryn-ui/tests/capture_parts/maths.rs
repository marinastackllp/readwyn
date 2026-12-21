//! The chapter of the screen `reader-maths`: the text and the formulas of
//! `design/quire/ReaderMaths.dc.html` (`docs/engine/maths.md`, "The drawing").

use ryn_api::math::{Kind, Node};
use ryn_api::{
    Formula, Inline, RenderBlock, RenderChapter, RunStyle, StyledRun, TextAlignment, TextBlock,
};

/// A piece of a paragraph of the board.
enum Piece {
    Text(&'static str),
    /// Text in italics: a letter of the text (`<i>x</i>`).
    Italic(&'static str),
    /// A formula in the line, as the content of its `math` element.
    Inline(String),
    /// A formula of its own (`display="block"`).
    Display(String),
}

use Piece::{Display, Inline as Math, Italic, Text};

const APPLY: &str = "<mo>\u{2061}</mo>";
const MINUS: &str = "<mo>\u{2212}</mo>";
const THETA: &str = "<mi>\u{3b8}</mi>";

fn function(name: &str) -> String {
    format!("<mi>{name}</mi>{APPLY}{THETA}")
}

/// The paragraphs of the board: the first two go on after their display formulas, as the
/// paragraphs `carry` of the board.
fn paragraphs() -> Vec<(bool, Vec<Piece>)> {
    vec![
        (
            false,
            vec![
                Text("The curve "),
                Math(format!(
                    "<mi>y</mi><mo>=</mo><msup><mi>x</mi><mn>3</mn></msup>{MINUS}<mi>x</mi>"
                )),
                Text(" crosses the axis three times. Halfway between "),
                Italic("x"),
                Text(" and 1 lies "),
                Math("<mfrac><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mn>2</mn></mfrac>".into()),
                Text(", and a small angle has "),
                Math(format!(
                    "<mi>sin</mi>{APPLY}<mi>x</mi><mo>\u{2248}</mo><mi>x</mi>"
                )),
                Text(". Each root of a quadratic is"),
                Display(format!(
                    "<mi>x</mi><mo>=</mo><mfrac><mrow>{MINUS}<mi>b</mi><mo>\u{b1}</mo><msqrt>\
                     <msup><mi>b</mi><mn>2</mn></msup>{MINUS}<mn>4</mn><mi>a</mi><mi>c</mi>\
                     </msqrt></mrow><mrow><mn>2</mn><mi>a</mi></mrow></mfrac>"
                )),
                Text("The square root "),
                Math("<msqrt><mn>2</mn></msqrt>".into()),
                Text(" is near 1.414, and the cube root "),
                Math("<mroot><mn>27</mn><mn>3</mn></mroot>".into()),
                Text(" is 3. In a sequence "),
                Math(
                    "<msub><mi>x</mi><mn>1</mn></msub><mo>,</mo><msub><mi>x</mi><mn>2</mn></msub>\
                     <mo>,</mo><mo>\u{2026}</mo>"
                        .into(),
                ),
                Text(" each term "),
                Math("<msub><mi>x</mi><mrow><mi>i</mi><mo>+</mo><mn>1</mn></mrow></msub>".into()),
                Text(" adds "),
                Math("<mfrac><mn>1</mn><mn>2</mn></mfrac>".into()),
                Text(" of the gap to "),
                Math("<msub><mi>x</mi><mi>i</mi></msub>".into()),
                Text(". The squares add up to"),
                Display(
                    "<munderover><mo>\u{2211}</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow>\
                     <mi>n</mi></munderover><msup><mi>i</mi><mn>2</mn></msup><mo>=</mo><mfrac>\
                     <mrow><mi>n</mi><mo>(</mo><mi>n</mi><mo>+</mo><mn>1</mn><mo>)</mo><mo>(</mo>\
                     <mn>2</mn><mi>n</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow><mn>6</mn></mfrac>"
                        .into(),
                ),
                Text("For "),
                Math("<mi>n</mi><mo>=</mo><mn>10</mn>".into()),
                Text(" the sum is 385, and the formula gives "),
                Math(
                    "<mfrac><mrow><mn>10</mn><mo>\u{b7}</mo><mn>11</mn><mo>\u{b7}</mo><mn>21</mn>\
                     </mrow><mn>6</mn></mfrac>"
                        .into(),
                ),
                Text(", the same number."),
            ],
        ),
        (
            false,
            vec![
                Text("A turn of the plane through an angle "),
                Italic("\u{3b8}"),
                Text(" moves each point by the matrix"),
                Display(format!(
                    "<mi>R</mi><mo>=</mo><mrow><mo>(</mo><mtable><mtr><mtd>{cos}</mtd><mtd>\
                     {MINUS}{sin}</mtd></mtr><mtr><mtd>{sin}</mtd><mtd>{cos}</mtd></mtr></mtable>\
                     <mo>)</mo></mrow>",
                    cos = function("cos"),
                    sin = function("sin"),
                )),
                Text("Its determinant is "),
                Math(format!(
                    "<msup><mi>cos</mi><mn>2</mn></msup>{APPLY}{THETA}<mo>+</mo><msup><mi>sin</mi>\
                     <mn>2</mn></msup>{APPLY}{THETA}<mo>=</mo><mn>1</mn>"
                )),
                Text(", so a turn keeps every area. The bell curve has a famous area under it:"),
                Display(format!(
                    "<msubsup><mo>\u{222b}</mo><mrow>{MINUS}<mi>\u{221e}</mi></mrow>\
                     <mi>\u{221e}</mi></msubsup><msup><mi>e</mi><mrow>{MINUS}<msup><mi>x</mi>\
                     <mn>2</mn></msup></mrow></msup><mspace width=\"thinmathspace\"/><mi>d</mi>\
                     <mi>x</mi><mo>=</mo><msqrt><mi>\u{3c0}</mi></msqrt>"
                )),
                Text("In the same way, the area under "),
                Math("<mi>y</mi><mo>=</mo><msup><mi>x</mi><mi>n</mi></msup>".into()),
                Text(" from 0 to 1 is "),
                Math("<mfrac><mn>1</mn><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></mfrac>".into()),
                Text(", and the area under "),
                Math("<mi>y</mi><mo>=</mo><msqrt><mi>x</mi><mo>+</mo><mn>1</mn></msqrt>".into()),
                Text(" takes one more step."),
            ],
        ),
        (
            true,
            vec![Text(
                "With these four tools, a fraction, a root, a sum, and an integral, we can \
                 measure the area under each curve of the next chapter, one thin strip at a time.",
            )],
        ),
    ]
}

/// The text of the token elements of a formula: its canonical text.
fn token_text(node: &Node, out: &mut String) {
    match node.kind {
        Kind::Annotation | Kind::AnnotationXml => {}
        kind if kind.is_token() => out.push_str(&node.text),
        _ => node.children.iter().for_each(|c| token_text(c, out)),
    }
}

fn run(text: &str, start: u32, italic: bool, formula: Option<u32>) -> Inline {
    Inline::Text(StyledRun {
        text: text.into(),
        start,
        style: RunStyle {
            italic,
            scale: 1.0,
            ..RunStyle::default()
        },
        formula,
        ..Default::default()
    })
}

/// The chapter of the board: three paragraphs with nineteen formulas.
pub fn chapter() -> RenderChapter {
    let mut blocks = Vec::new();
    let mut formulas = Vec::new();
    let mut offset = 0u32;
    let paragraph = |inlines: Vec<Inline>, indent: bool| {
        RenderBlock::Text(TextBlock {
            align: TextAlignment::Justify,
            text_indent: if indent { 1.5 } else { 0.0 },
            scale: 1.0,
            inlines,
            ..TextBlock::default()
        })
    };
    for (indent, pieces) in paragraphs() {
        let mut inlines = Vec::new();
        let mut first = indent;
        for piece in pieces {
            let (text, italic, math, block) = match piece {
                Text(text) => (text.to_owned(), false, None, false),
                Italic(text) => (text.to_owned(), true, None, false),
                Math(body) => (String::new(), false, Some(body), false),
                Display(body) => (String::new(), false, Some(body), true),
            };
            let Some(body) = math else {
                inlines.push(run(&text, offset, italic, None));
                offset += text.chars().count() as u32;
                continue;
            };
            let display = if block { " display=\"block\"" } else { "" };
            let mathml = format!("<math{display}>{body}</math>");
            let parsed = ryn_api::math::parse(&mathml).expect("a formula of the board");
            let mut text = String::new();
            token_text(parsed.root(), &mut text);
            let index = formulas.len() as u32;
            let length = text.chars().count() as u32;
            formulas.push(Formula {
                start: offset,
                end: offset + length,
                mathml,
                description: None,
                block,
            });
            if block {
                if !inlines.is_empty() {
                    blocks.push(paragraph(std::mem::take(&mut inlines), first));
                }
                first = false;
                blocks.push(paragraph(
                    vec![run(&text, offset, false, Some(index))],
                    false,
                ));
            } else {
                inlines.push(run(&text, offset, false, Some(index)));
            }
            offset += length;
        }
        if !inlines.is_empty() {
            blocks.push(paragraph(inlines, first));
        }
        offset += 1;
    }
    RenderChapter {
        index: 0,
        path: "text/chapter3.xhtml".into(),
        blocks,
        length: offset,
        formulas,
        ..Default::default()
    }
}
