//! No reader font has an OpenType MATH table, so each measure is a constant of the board
//! `design/quire/ReaderMaths.dc.html`.
//! Positions are in pixels: x from the left edge of the box, y down from the baseline of the
//! formula.

use crate::symbols::{self, Fence, Operator, Variant};
use crate::{Display, Formula, Kind, Node, Word, names};

pub const SCRIPT_SCALE: f32 = 0.71;
pub const INLINE_FRACTION_SCALE: f32 = 0.8;
pub const INDEX_SCALE: f32 = 0.5;
pub const SMALLEST_SCALE: f32 = 0.5;
pub const RULE: f32 = 0.055;
pub const AXIS: f32 = 0.27;
pub const FRACTION_GAP: f32 = 0.1;
pub const FRACTION_OVERHANG: f32 = 0.12;
pub const FRACTION_SIDE: f32 = 0.08;
pub const SUPERSCRIPT_RAISE: f32 = 0.36;
pub const SUBSCRIPT_DROP: f32 = 0.2;
pub const SCRIPT_SPACE: f32 = 0.05;
pub const MEDIUM_SPACE: f32 = 4.0 / 18.0;
pub const THICK_SPACE: f32 = 5.0 / 18.0;
pub const THIN_SPACE: f32 = 3.0 / 18.0;
pub const ITALIC_ROOM: f32 = 0.04;
pub const LARGE_OPERATOR_SCALE: f32 = 2.0;
pub const INTEGRAL_SCALE: f32 = 2.3;
pub const LIMIT_GAP: f32 = 0.1;
pub const SUM_LIMIT_GAP: f32 = 0.2;
pub const RADICAL_GAP: f32 = 0.1;
pub const RADICAL_WIDTH: f32 = 0.62;
pub const PAREN_WIDTH: f32 = 0.42;
pub const COLUMN_GAP: f32 = 1.0;
pub const ROW_GAP: f32 = 0.2;
pub const TABLE_SIDE: f32 = 0.22;
pub const TABLE_END: f32 = 0.12;
pub const TOKEN_HEIGHT: f32 = 1.05;
pub const INTEGRAL_INK: (f32, f32) = (0.675, 0.225);
pub const SUM_INK: (f32, f32) = (0.71, 0.15);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GlyphStyle {
    pub italic: bool,
    pub bold: bool,
}

pub trait MathMeasure {
    fn width(&self, text: &str, style: GlyphStyle, size: f32) -> f32;
    fn metrics(&self, style: GlyphStyle, size: f32) -> (f32, f32);
    /// The ink above and below the baseline. The second is negative if the ink ends above the
    /// baseline.
    fn ink(&self, _text: &str, _style: GlyphStyle, _size: f32) -> Option<(f32, f32)> {
        None
    }
}

/// `y` is the baseline of the text.
#[derive(Debug, Clone, PartialEq)]
pub struct Glyphs {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub style: GlyphStyle,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rule {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathStep {
    MoveTo(f32, f32),
    LineTo(f32, f32),
    /// The two control points, then the end.
    CurveTo(f32, f32, f32, f32, f32, f32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub steps: Vec<PathStep>,
    /// `None` fills the closed shape.
    pub stroke: Option<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Glyphs(Glyphs),
    Rule(Rule),
    Path(Shape),
}

impl Item {
    fn moved(mut self, dx: f32, dy: f32) -> Item {
        match &mut self {
            Item::Glyphs(g) => {
                g.x += dx;
                g.y += dy;
            }
            Item::Rule(r) => {
                r.x += dx;
                r.y += dy;
            }
            Item::Path(shape) => {
                for step in &mut shape.steps {
                    *step = match *step {
                        PathStep::MoveTo(x, y) => PathStep::MoveTo(x + dx, y + dy),
                        PathStep::LineTo(x, y) => PathStep::LineTo(x + dx, y + dy),
                        PathStep::CurveTo(a, b, c, d, x, y) => {
                            PathStep::CurveTo(a + dx, b + dy, c + dx, d + dy, x + dx, y + dy)
                        }
                    };
                }
            }
        }
        self
    }

    fn scaled(mut self, k: f32) -> Item {
        match &mut self {
            Item::Glyphs(g) => {
                g.x *= k;
                g.y *= k;
                g.size *= k;
            }
            Item::Rule(r) => {
                r.x *= k;
                r.y *= k;
                r.width *= k;
                r.height = (r.height * k).max(1.0);
            }
            Item::Path(shape) => {
                for step in &mut shape.steps {
                    *step = match *step {
                        PathStep::MoveTo(x, y) => PathStep::MoveTo(x * k, y * k),
                        PathStep::LineTo(x, y) => PathStep::LineTo(x * k, y * k),
                        PathStep::CurveTo(a, b, c, d, x, y) => {
                            PathStep::CurveTo(a * k, b * k, c * k, d * k, x * k, y * k)
                        }
                    };
                }
                if let Some(stroke) = &mut shape.stroke {
                    *stroke = (*stroke * k).max(1.0);
                }
            }
        }
        self
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MathBox {
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
    pub items: Vec<Item>,
}

impl MathBox {
    pub fn scaled(&self, k: f32) -> MathBox {
        MathBox {
            width: self.width * k,
            ascent: self.ascent * k,
            descent: self.descent * k,
            items: self.items.iter().cloned().map(|i| i.scaled(k)).collect(),
        }
    }

    fn put(&mut self, other: MathBox, dx: f32, dy: f32) {
        self.ascent = self.ascent.max(other.ascent - dy);
        self.descent = self.descent.max(other.descent + dy);
        self.items
            .extend(other.items.into_iter().map(|i| i.moved(dx, dy)));
    }
}

pub fn layout(formula: &Formula, size: f32, measure: &dyn MathMeasure) -> MathBox {
    let ctx = Ctx {
        size,
        smallest: size * SMALLEST_SCALE,
        display: formula.display() == Display::Block,
        level: 0,
        variant: variant(formula.root()),
    };
    Layout { measure }.row(&formula.root().children, ctx)
}

#[derive(Debug, Clone, Copy)]
struct Ctx {
    size: f32,
    smallest: f32,
    display: bool,
    level: u8,
    variant: Option<Variant>,
}

impl Ctx {
    fn scaled(self, k: f32, level: u8) -> Ctx {
        Ctx {
            size: (self.size * k).max(self.smallest.min(self.size)),
            display: false,
            level: self.level.saturating_add(level),
            ..self
        }
    }

    fn script(self) -> Ctx {
        self.scaled(SCRIPT_SCALE, 1)
    }

    fn rule(self) -> f32 {
        (RULE * self.size).max(1.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Class {
    Ordinary,
    Binary,
    Relation,
    Punctuation,
    Open,
    Close,
    Bar,
    LargeOperator,
    Function,
    Invisible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Large {
    Sum,
    Integral,
}

fn large(text: &str) -> Option<Large> {
    let c = symbols::single(text)?;
    symbols::large_operator(c)?;
    Some(match c {
        '\u{222B}'..='\u{2233}' => Large::Integral,
        _ => Large::Sum,
    })
}

fn takes_limits(node: &Node) -> bool {
    let node = core(node);
    match node.kind {
        Kind::Operator => {
            large(&node.text).is_some_and(|l| l == Large::Sum) || names::limit(&node.text).is_some()
        }
        Kind::Identifier => names::limit(&node.text).is_some(),
        _ => false,
    }
}

fn is_wide_bar(script: &Node, accent: fn(char) -> Option<Word>, bar: Word) -> bool {
    let script = core(script);
    script.kind == Kind::Operator
        && script.attr(names::STRETCHY) != Some(names::FALSE)
        && symbols::single(&script.text).and_then(accent) == Some(bar)
}

fn core(node: &Node) -> &Node {
    match node.kind {
        Kind::Row | Kind::Style | Kind::Padded if node.children.len() == 1 => {
            core(&node.children[0])
        }
        Kind::Semantics => node.children.first().map_or(node, core),
        _ => node,
    }
}

pub(crate) fn has_bar(fraction: &Node) -> bool {
    !fraction.attr(names::LINETHICKNESS).is_some_and(|t| {
        let t = t.trim();
        let end = t
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(t.len());
        t[..end].parse::<f32>().is_ok_and(|n| n == 0.0)
    })
}

pub(crate) fn class(node: &Node) -> Class {
    let node = core(node);
    match node.kind {
        Kind::Operator => operator_class(&node.text),
        Kind::Identifier if names::function(&node.text).is_some() => Class::Function,
        Kind::Sub | Kind::Sup | Kind::SubSup | Kind::Under | Kind::Over | Kind::UnderOver => {
            match node.children.first().map(class) {
                Some(c @ (Class::Function | Class::LargeOperator)) => c,
                _ => Class::Ordinary,
            }
        }
        _ => Class::Ordinary,
    }
}

fn operator_class(text: &str) -> Class {
    if large(text).is_some() {
        return Class::LargeOperator;
    }
    if names::function(text).is_some() {
        return Class::Function;
    }
    if names::operator_name(text).is_some() {
        return Class::Binary;
    }
    if let Some(fence) = symbols::fence(text) {
        return match fence {
            Fence::Open => Class::Open,
            Fence::Close => Class::Close,
            Fence::Both => Class::Bar,
        };
    }
    let Some(c) = text.chars().next() else {
        return Class::Ordinary;
    };
    match symbols::operator(c) {
        Some(Operator::Silent) => Class::Invisible,
        Some(Operator::Pause(symbols::Pause::Colon)) => Class::Relation,
        Some(Operator::Pause(_)) if c == symbols::INVISIBLE_SEPARATOR => Class::Invisible,
        Some(Operator::Pause(_)) => Class::Punctuation,
        Some(Operator::Word(Word::And)) if c == symbols::INVISIBLE_PLUS => Class::Invisible,
        Some(Operator::Word(word)) => word_class(word),
        None => Class::Ordinary,
    }
}

fn word_class(word: Word) -> Class {
    use Word as W;
    match word {
        W::Plus
        | W::Minus
        | W::Times
        | W::PlusOrMinus
        | W::MinusOrPlus
        | W::ComposedWith
        | W::And
        | W::Or
        | W::Union
        | W::Intersection
        | W::SetMinus
        | W::DirectSum
        | W::TensorProduct => Class::Binary,
        W::Equals
        | W::NotEqual
        | W::LessThan
        | W::GreaterThan
        | W::LessOrEqual
        | W::GreaterOrEqual
        | W::MuchLess
        | W::MuchGreater
        | W::Approximately
        | W::Equivalent
        | W::Similar
        | W::Congruent
        | W::Proportional
        | W::DefinedAs
        | W::ElementOf
        | W::NotElementOf
        | W::Contains
        | W::SubsetOf
        | W::SubsetOrEqual
        | W::SupersetOf
        | W::SupersetOrEqual
        | W::Divides
        | W::Perpendicular
        | W::Parallel
        | W::GoesTo
        | W::MapsTo
        | W::LeftArrow
        | W::UpArrow
        | W::DownArrow
        | W::Implies
        | W::ImpliedBy
        | W::IfAndOnlyIf => Class::Relation,
        _ => Class::Ordinary,
    }
}

fn shown_operator(text: &str) -> String {
    match text {
        "-" => "\u{2212}".to_owned(),
        "'" => "\u{2032}".to_owned(),
        _ => text.to_owned(),
    }
}

fn variant(node: &Node) -> Option<Variant> {
    node.attr(names::MATHVARIANT).and_then(names::variant)
}

fn in_variant(node: &Node, text: String, plain: GlyphStyle, ctx: Ctx) -> (String, GlyphStyle) {
    let Some(variant) = variant(node).or(ctx.variant) else {
        return (text, plain);
    };
    // A system without a font for the alphabet must not make the words of a text unreadable.
    let words = matches!(node.kind, Kind::Text | Kind::StringLiteral) && text.chars().count() > 1;
    if !words {
        let shown = symbols::in_alphabet(&text, variant);
        if shown != text {
            return (shown, GlyphStyle::default());
        }
    }
    let style = GlyphStyle {
        italic: variant.italic && text.chars().any(char::is_alphanumeric),
        bold: variant.bold,
    };
    (text, style)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FenceShape {
    Paren,
    Bracket,
    Brace,
    Angle,
    Floor,
    Ceiling,
    Bar,
    DoubleBar,
}

fn fence_shape(c: char) -> Option<(FenceShape, bool)> {
    Some(match c {
        '(' => (FenceShape::Paren, false),
        ')' => (FenceShape::Paren, true),
        '[' | '\u{27E6}' => (FenceShape::Bracket, false),
        ']' | '\u{27E7}' => (FenceShape::Bracket, true),
        '{' => (FenceShape::Brace, false),
        '}' => (FenceShape::Brace, true),
        '\u{27E8}' | '\u{2329}' => (FenceShape::Angle, false),
        '\u{27E9}' | '\u{232A}' => (FenceShape::Angle, true),
        '\u{230A}' => (FenceShape::Floor, false),
        '\u{230B}' => (FenceShape::Floor, true),
        '\u{2308}' => (FenceShape::Ceiling, false),
        '\u{2309}' => (FenceShape::Ceiling, true),
        '|' | '\u{2223}' => (FenceShape::Bar, false),
        '\u{2016}' | '\u{2225}' => (FenceShape::DoubleBar, false),
        _ => return None,
    })
}

fn usual_ink(c: char) -> (f32, f32) {
    match c {
        'g' | 'p' | 'q' | 'y' | '\u{3B3}' | '\u{3B7}' | '\u{3BC}' | '\u{3C1}' | '\u{3C7}' => {
            (0.52, 0.22)
        }
        'j' | '\u{3B2}' | '\u{3B6}' | '\u{3BE}' | '\u{3C6}' | '\u{3C8}' => (0.75, 0.22),
        'b' | 'd' | 'f' | 'h' | 'i' | 'k' | 'l' | 't' | '\u{3B4}' | '\u{3B8}' | '\u{3BB}' => {
            (0.75, 0.0)
        }
        '(' | ')' | '[' | ']' | '{' | '}' | '|' | '/' => (0.75, 0.2),
        '=' | '\u{2212}' | '\u{221E}' | '\u{2192}' => (0.42, -0.11),
        ',' | ';' => (0.52, 0.15),
        'a'..='z' | '\u{3B1}'..='\u{3C9}' => (0.52, 0.0),
        'J' | 'Q' => (0.72, 0.22),
        'A'..='Z' | '\u{391}'..='\u{3A9}' => (0.72, 0.0),
        // The letters of other alphabets are of many heights: a line must not go through a tall one.
        c if c.is_alphabetic() => (0.78, 0.22),
        _ => (0.72, 0.0),
    }
}

struct Layout<'a> {
    measure: &'a dyn MathMeasure,
}

impl Layout<'_> {
    fn metrics(&self, style: GlyphStyle, size: f32) -> (f32, f32) {
        let (ascent, descent) = self.measure.metrics(style, size);
        let over = (ascent + descent - TOKEN_HEIGHT * size).max(0.0) / 2.0;
        (ascent - over, descent - over)
    }

    fn axis(&self, size: f32) -> f32 {
        self.measure
            .ink("\u{2212}", GlyphStyle::default(), size)
            .map(|(above, below)| (above - below) / 2.0)
            .filter(|axis| *axis > 0.0 && *axis < size)
            .unwrap_or(AXIS * size)
    }

    fn text(&self, text: String, style: GlyphStyle, size: f32) -> MathBox {
        let (ascent, descent) = self.metrics(style, size);
        let mut width = self.measure.width(&text, style, size);
        if style.italic {
            width += ITALIC_ROOM * size;
        }
        MathBox {
            width,
            ascent,
            descent,
            items: vec![Item::Glyphs(Glyphs {
                text,
                x: 0.0,
                y: 0.0,
                size,
                style,
            })],
        }
    }

    fn token(&self, node: &Node, text: String, plain: GlyphStyle, ctx: Ctx) -> MathBox {
        let (text, style) = in_variant(node, text, plain, ctx);
        self.text(text, style, ctx.size)
    }

    fn node(&self, node: &Node, ctx: Ctx) -> MathBox {
        match node.kind {
            Kind::Math | Kind::Row | Kind::Padded | Kind::Error | Kind::Other => {
                self.row(&node.children, ctx)
            }
            Kind::Style => self.row(&node.children, style_ctx(node, ctx)),
            Kind::Semantics => node
                .children
                .first()
                .map_or_else(MathBox::default, |first| self.node(first, ctx)),
            Kind::Annotation | Kind::AnnotationXml | Kind::PreScripts | Kind::NoScript => {
                MathBox::default()
            }
            Kind::Identifier => {
                let plain = GlyphStyle {
                    italic: symbols::single(&node.text).is_some_and(char::is_alphabetic),
                    bold: false,
                };
                self.token(node, node.text.clone(), plain, ctx)
            }
            Kind::Number | Kind::Text => {
                self.token(node, node.text.clone(), GlyphStyle::default(), ctx)
            }
            Kind::StringLiteral => self.token(
                node,
                format!("\"{}\"", node.text),
                GlyphStyle::default(),
                ctx,
            ),
            Kind::Operator => self.operator(node, ctx),
            Kind::Space => MathBox {
                width: space_width(node, ctx.size),
                ..MathBox::default()
            },
            Kind::Phantom => {
                let mut b = self.row(&node.children, ctx);
                b.items.clear();
                b
            }
            Kind::Fraction => self.fraction(node, ctx),
            Kind::SquareRoot => {
                let content = self.row(&node.children, ctx);
                self.radical(content, None, ctx)
            }
            Kind::Root => {
                let content = node
                    .child(0)
                    .map_or_else(MathBox::default, |c| self.node(c, ctx));
                let index = node
                    .child(1)
                    .map(|i| self.node(i, ctx.scaled(INDEX_SCALE, 2)));
                self.radical(content, index, ctx)
            }
            Kind::Sub => self.scripted(node, node.child(1), None, ctx),
            Kind::Sup => self.scripted(node, None, node.child(1), ctx),
            Kind::SubSup => self.scripted(node, node.child(1), node.child(2), ctx),
            Kind::Under => self.under_over(node, node.child(1), None, ctx),
            Kind::Over => self.under_over(node, None, node.child(1), ctx),
            Kind::UnderOver => self.under_over(node, node.child(1), node.child(2), ctx),
            Kind::Multiscripts => self.multiscripts(node, ctx),
            Kind::Table => self.table(node, ctx),
            Kind::TableRow | Kind::LabeledRow | Kind::TableCell => self.row(&node.children, ctx),
            Kind::Enclose => self.enclose(node, ctx),
            Kind::Fenced => self.row(&node.children, ctx),
        }
    }

    fn operator(&self, node: &Node, ctx: Ctx) -> MathBox {
        if operator_class(&node.text) == Class::Invisible {
            return MathBox::default();
        }
        let (text, style) =
            in_variant(node, shown_operator(&node.text), GlyphStyle::default(), ctx);
        let large = large(&node.text).filter(|_| ctx.display);
        let Some(large) = large else {
            return self.text(text, style, ctx.size);
        };
        let (scale, usual_ink) = match large {
            Large::Sum => (LARGE_OPERATOR_SCALE, SUM_INK),
            Large::Integral => (INTEGRAL_SCALE, INTEGRAL_INK),
        };
        let size = ctx.size * scale;
        let width = self.measure.width(&text, style, size);
        let (above, below) = self
            .measure
            .ink(&text, style, size)
            .unwrap_or((usual_ink.0 * size, usual_ink.1 * size));
        let axis = self.axis(ctx.size);
        let y = (above - below) / 2.0 - axis;
        MathBox {
            width,
            ascent: above - y,
            descent: below + y,
            items: vec![Item::Glyphs(Glyphs {
                text,
                x: 0.0,
                y,
                size,
                style,
            })],
        }
    }

    fn row(&self, nodes: &[Node], ctx: Ctx) -> MathBox {
        let visible: Vec<&Node> = nodes
            .iter()
            .filter(|n| !matches!(n.kind, Kind::Annotation | Kind::AnnotationXml))
            .collect();
        let classes: Vec<Class> = visible.iter().map(|n| class(n)).collect();
        let grows = |node: &Node| {
            node.kind == Kind::Operator
                && node.attr(names::STRETCHY) != Some(names::FALSE)
                && symbols::single(&node.text).and_then(fence_shape).is_some()
        };
        let mut boxes: Vec<Option<MathBox>> = visible
            .iter()
            .map(|n| (!grows(n)).then(|| self.node(n, ctx)))
            .collect();
        let (mut ascent, mut descent) = (0.0f32, 0.0f32);
        for b in boxes.iter().flatten() {
            ascent = ascent.max(b.ascent);
            descent = descent.max(b.descent);
        }
        for (b, node) in boxes.iter_mut().zip(&visible) {
            if b.is_none() {
                *b = Some(self.fence(node, ascent, descent, ctx));
            }
        }
        let mut shown: Vec<(MathBox, Class)> = Vec::new();
        for (b, c) in boxes.into_iter().zip(classes) {
            let b = b.unwrap_or_default();
            let c = match c {
                Class::Binary => match shown.last().map(|(_, c)| *c) {
                    None
                    | Some(
                        Class::Binary
                        | Class::Relation
                        | Class::Punctuation
                        | Class::Open
                        | Class::LargeOperator,
                    ) => Class::Ordinary,
                    _ => Class::Binary,
                },
                c => c,
            };
            if c == Class::Invisible && b.items.is_empty() {
                continue;
            }
            shown.push((b, c));
        }
        if let Some(last) = shown.last_mut()
            && last.1 == Class::Binary
        {
            last.1 = Class::Ordinary;
        }
        let em = ctx.size;
        let spaced = ctx.level == 0;
        let mut out = MathBox::default();
        let mut x = 0.0;
        let count = shown.len();
        for (i, (b, c)) in shown.into_iter().enumerate() {
            let next = |k: usize| k < count;
            let (before, after) = match c {
                Class::Binary if spaced => (MEDIUM_SPACE * em, MEDIUM_SPACE * em),
                Class::Relation if spaced => (THICK_SPACE * em, THICK_SPACE * em),
                Class::Punctuation if next(i + 1) => (0.0, THIN_SPACE * em),
                Class::LargeOperator | Class::Function if next(i + 1) => (0.0, THIN_SPACE * em),
                _ => (0.0, 0.0),
            };
            x += if i == 0 { 0.0 } else { before };
            let width = b.width;
            out.put(b, x, 0.0);
            x += width + after;
        }
        out.width = x;
        out
    }

    fn fence(&self, node: &Node, ascent: f32, descent: f32, ctx: Ctx) -> MathBox {
        let glyph = self.text(shown_operator(&node.text), GlyphStyle::default(), ctx.size);
        let Some((shape, close)) = symbols::single(&node.text).and_then(fence_shape) else {
            return glyph;
        };
        let em = ctx.size;
        let axis = self.axis(em);
        let slack = 0.1 * em;
        if ascent <= glyph.ascent + slack && descent <= glyph.descent + slack {
            return glyph;
        }
        let half = (ascent - axis).max(descent + axis);
        let height = 2.0 * half;
        let top = -axis - half;
        let width = match shape {
            FenceShape::Paren => PAREN_WIDTH * em,
            _ => (0.3 * em + 0.05 * height).min(0.7 * em),
        };
        let stem = (0.07 * em).max(1.0);
        let shape_box = fence_path(shape, close, width, top, height, stem);
        let side = 0.06 * em;
        let mut out = MathBox {
            width: width + 2.0 * side,
            ascent: axis + half,
            descent: half - axis,
            items: Vec::new(),
        };
        out.items
            .extend(shape_box.into_iter().map(|item| item.moved(side, 0.0)));
        out
    }

    fn fraction(&self, node: &Node, ctx: Ctx) -> MathBox {
        let parts = if ctx.display {
            ctx.scaled(1.0, 0)
        } else {
            ctx.scaled(INLINE_FRACTION_SCALE, 0)
        };
        let numerator = node
            .child(0)
            .map_or_else(MathBox::default, |n| self.node(n, parts));
        let denominator = node
            .child(1)
            .map_or_else(MathBox::default, |n| self.node(n, parts));
        let em = ctx.size;
        let thickness = if has_bar(node) { ctx.rule() } else { 0.0 };
        let axis = self.axis(em);
        let side = FRACTION_SIDE * em;
        let bar_width = numerator.width.max(denominator.width) + 2.0 * FRACTION_OVERHANG * em;
        let bar_top = -axis - thickness / 2.0;
        let gap = FRACTION_GAP * em;
        let numerator_y = bar_top - gap - numerator.descent;
        let denominator_y = bar_top + thickness + gap + denominator.ascent;
        let mut out = MathBox {
            width: bar_width + 2.0 * side,
            ..MathBox::default()
        };
        let numerator_x = side + (bar_width - numerator.width) / 2.0;
        let denominator_x = side + (bar_width - denominator.width) / 2.0;
        out.put(numerator, numerator_x, numerator_y);
        out.put(denominator, denominator_x, denominator_y);
        if thickness > 0.0 {
            out.items.push(Item::Rule(Rule {
                x: side,
                y: bar_top,
                width: bar_width,
                height: thickness,
            }));
        }
        out
    }

    fn radical(&self, content: MathBox, index: Option<MathBox>, ctx: Ctx) -> MathBox {
        let em = ctx.size;
        let rule = ctx.rule();
        let gap = RADICAL_GAP * em;
        let bar_top = -(content.ascent + gap + rule);
        let height = content.descent - bar_top;
        let sign = RADICAL_WIDTH * em;
        let index_room = 0.5 * sign;
        let shift = index
            .as_ref()
            .map_or(0.0, |i| (i.width - index_room).max(0.0));
        let at = |x: f32, y: f32| (shift + x / 10.0 * sign, bar_top + y / 24.0 * height);
        let points = [at(0.5, 13.5), at(2.8, 12.0), at(5.6, 23.2), at(9.8, 0.4)];
        let mut steps = vec![PathStep::MoveTo(points[0].0, points[0].1)];
        steps.extend(points[1..].iter().map(|&(x, y)| PathStep::LineTo(x, y)));
        let left_pad = 0.06 * em;
        let right_pad = 0.08 * em;
        let bar_x = shift + 0.96 * sign;
        let content_x = bar_x + left_pad;
        let width = content_x + content.width + right_pad;
        let mut out = MathBox {
            width,
            ascent: -bar_top,
            descent: content.descent,
            items: vec![
                Item::Path(Shape {
                    steps,
                    stroke: Some(rule),
                }),
                Item::Rule(Rule {
                    x: bar_x,
                    y: bar_top,
                    width: width - bar_x,
                    height: rule,
                }),
            ],
        };
        out.put(content, content_x, 0.0);
        if let Some(index) = index {
            let notch = bar_top + 12.0 / 24.0 * height;
            let y = notch - 0.08 * em - index.descent;
            let x = shift + index_room - index.width;
            out.put(index, x.max(0.0), y);
        }
        out
    }

    fn scripted(&self, node: &Node, sub: Option<&Node>, sup: Option<&Node>, ctx: Ctx) -> MathBox {
        let base = node.child(0);
        let integral = ctx.display
            && base.is_some_and(|b| {
                let b = core(b);
                b.kind == Kind::Operator && large(&b.text) == Some(Large::Integral)
            });
        if ctx.display && !integral && base.is_some_and(takes_limits) {
            return self.limits(base, sub, sup, ctx);
        }
        let base = base.map_or_else(MathBox::default, |b| self.node(b, ctx));
        let sub = sub.map(|s| self.node(s, ctx.script()));
        let sup = sup.map(|s| self.node(s, ctx.script()));
        self.attach(base, sub, sup, ctx, integral)
    }

    fn attach(
        &self,
        base: MathBox,
        sub: Option<MathBox>,
        sup: Option<MathBox>,
        ctx: Ctx,
        integral: bool,
    ) -> MathBox {
        let em = ctx.size;
        let text = self.metrics(GlyphStyle::default(), em);
        let tall = (base.ascent - text.0).max(0.0);
        let deep = (base.descent - text.1).max(0.0);
        let mut raise = SUPERSCRIPT_RAISE * em + tall;
        let mut drop = SUBSCRIPT_DROP * em + deep;
        if integral {
            raise = base.ascent - 0.45 * em;
            drop = base.descent - 0.1 * em;
        } else if sub.is_some() && sup.is_some() {
            drop += 0.06 * em;
        }
        let base_width = base.width;
        let mut out = MathBox::default();
        out.put(base, 0.0, 0.0);
        let mut width = 0.0f32;
        if let Some(sup) = sup {
            width = width.max(sup.width);
            let x = base_width + if integral { 0.1 * em } else { 0.0 };
            out.put(sup, x, -raise);
        }
        if let Some(sub) = sub {
            width = width.max(sub.width);
            let x = base_width - if integral { 0.15 * em } else { 0.0 };
            out.put(sub, x, drop);
        }
        out.width = base_width + width + SCRIPT_SPACE * em;
        out
    }

    fn ink_of(&self, b: &MathBox) -> (f32, f32) {
        let mut ink: Option<(f32, f32)> = None;
        let mut add = |above: f32, below: f32| {
            let (a, d) = ink.unwrap_or((above, below));
            ink = Some((a.max(above), d.max(below)));
        };
        for item in &b.items {
            match item {
                Item::Glyphs(g) => {
                    for c in g.text.chars() {
                        let (above, below) = self
                            .measure
                            .ink(c.encode_utf8(&mut [0; 4]), g.style, g.size)
                            .unwrap_or_else(|| {
                                let (above, below) = usual_ink(c);
                                (above * g.size, below * g.size)
                            });
                        add(above - g.y, below + g.y);
                    }
                }
                Item::Rule(r) => add(-r.y, r.y + r.height),
                Item::Path(shape) => {
                    for step in &shape.steps {
                        let (PathStep::MoveTo(_, y)
                        | PathStep::LineTo(_, y)
                        | PathStep::CurveTo(_, _, _, _, _, y)) = *step;
                        add(-y, y);
                    }
                }
            }
        }
        ink.unwrap_or((b.ascent, b.descent))
    }

    fn limits(
        &self,
        base: Option<&Node>,
        under: Option<&Node>,
        over: Option<&Node>,
        ctx: Ctx,
    ) -> MathBox {
        let em = ctx.size;
        let sign = base.is_some_and(|b| large(&core(b).text).is_some());
        let base = base.map_or_else(MathBox::default, |b| self.node(b, ctx));
        let under = under.map(|u| self.node(u, ctx.script()));
        let over = over.map(|o| self.node(o, ctx.script()));
        let width = [Some(&base), under.as_ref(), over.as_ref()]
            .into_iter()
            .flatten()
            .map(|b| b.width)
            .fold(0.0, f32::max);
        let gap = if sign { SUM_LIMIT_GAP } else { LIMIT_GAP } * em;
        let base_ascent = base.ascent;
        let base_descent = base.descent;
        let mut out = MathBox {
            width,
            ..MathBox::default()
        };
        out.put(base.clone(), (width - base.width) / 2.0, 0.0);
        if let Some(over) = over {
            let descent = if sign {
                self.ink_of(&over).1
            } else {
                over.descent
            };
            let y = -base_ascent - gap - descent;
            out.put(over.clone(), (width - over.width) / 2.0, y);
        }
        if let Some(under) = under {
            let ascent = if sign {
                self.ink_of(&under).0
            } else {
                under.ascent
            };
            let y = base_descent + gap + ascent;
            out.put(under.clone(), (width - under.width) / 2.0, y);
        }
        out
    }

    fn under_over(
        &self,
        node: &Node,
        under: Option<&Node>,
        over: Option<&Node>,
        ctx: Ctx,
    ) -> MathBox {
        let base = node.child(0);
        let over_bar = over.is_some_and(|o| is_wide_bar(o, symbols::accent_above, Word::Bar));
        let under_bar =
            under.is_some_and(|u| is_wide_bar(u, symbols::accent_below, Word::Underline));
        if !over_bar && !under_bar && base.is_some_and(takes_limits) {
            if ctx.display {
                return self.limits(base, under, over, ctx);
            }
            return self.scripted(node, under, over, ctx);
        }
        let em = ctx.size;
        let accent = |n: Option<&Node>, attr: &str| {
            node.attr(attr) == Some(names::TRUE)
                || n.is_some_and(|n| {
                    let n = core(n);
                    n.kind == Kind::Operator && n.attr(names::ACCENT) == Some(names::TRUE)
                })
        };
        let over_accent = accent(over, names::ACCENT)
            || over.is_some_and(|o| {
                let o = core(o);
                o.kind == Kind::Operator
                    && symbols::single(&o.text)
                        .and_then(symbols::accent_above)
                        .is_some()
            });
        let under_accent = accent(under, names::ACCENTUNDER);
        let base = base.map_or_else(MathBox::default, |b| self.node(b, ctx));
        let rule = ctx.rule();
        let bar = MathBox {
            width: base.width,
            ascent: rule,
            descent: 0.0,
            items: vec![Item::Rule(Rule {
                x: 0.0,
                y: -rule,
                width: base.width,
                height: rule,
            })],
        };
        let script = |n: &Node, accent: bool| {
            let c = if accent {
                ctx.scaled(1.0, 0)
            } else {
                ctx.script()
            };
            self.node(n, c)
        };
        let under = under.map(|u| match under_bar {
            true => bar.clone(),
            false => script(u, under_accent),
        });
        let over = over.map(|o| match over_bar {
            true => bar.clone(),
            false => script(o, over_accent),
        });
        let width = [Some(&base), under.as_ref(), over.as_ref()]
            .into_iter()
            .flatten()
            .map(|b| b.width)
            .fold(0.0, f32::max);
        let base_ascent = base.ascent;
        let base_width = base.width;
        let bar_y = over_bar.then(|| -self.ink_of(&base).0 - LIMIT_GAP * em);
        let foot = if under_bar {
            self.ink_of(&base).1
        } else {
            base.descent
        };
        let mut out = MathBox {
            width,
            ..MathBox::default()
        };
        out.put(base, (width - base_width) / 2.0, 0.0);
        if let Some(over) = over {
            let y = if let Some(y) = bar_y {
                y
            } else if over_accent {
                let text = self.metrics(GlyphStyle::default(), em);
                -(base_ascent - text.0).max(0.0) - 0.25 * em
            } else {
                -base_ascent - LIMIT_GAP * em - over.descent
            };
            out.put(over.clone(), (width - over.width) / 2.0, y);
        }
        if let Some(under) = under {
            let y = foot + LIMIT_GAP * em + under.ascent;
            out.put(under.clone(), (width - under.width) / 2.0, y);
        }
        out
    }

    fn multiscripts(&self, node: &Node, ctx: Ctx) -> MathBox {
        let mut post: Vec<(Option<&Node>, Option<&Node>)> = Vec::new();
        let mut pre: Vec<(Option<&Node>, Option<&Node>)> = Vec::new();
        let mut rest = node.children.iter().skip(1).peekable();
        let mut before = false;
        while let Some(child) = rest.next() {
            if child.kind == Kind::PreScripts {
                before = true;
                continue;
            }
            let sup = rest.next_if(|n| n.kind != Kind::PreScripts);
            fn script(n: &Node) -> Option<&Node> {
                (n.kind != Kind::NoScript).then_some(n)
            }
            let pair = (script(child), sup.and_then(script));
            if before {
                pre.push(pair);
            } else {
                post.push(pair);
            }
        }
        let stack = |pairs: &[(Option<&Node>, Option<&Node>)]| {
            let mut out = MathBox::default();
            for (sub, sup) in pairs {
                let sub = sub.map(|n| self.node(n, ctx.script()));
                let sup = sup.map(|n| self.node(n, ctx.script()));
                let empty = MathBox::default();
                let b = self.attach(empty, sub, sup, ctx, false);
                let w = b.width;
                let x = out.width;
                out.put(b, x, 0.0);
                out.width = x + w;
            }
            out
        };
        let left = stack(&pre);
        let base = node
            .child(0)
            .map_or_else(MathBox::default, |b| self.node(b, ctx));
        let right = stack(&post);
        let mut out = MathBox::default();
        let left_width = left.width;
        let base_width = base.width;
        let right_width = right.width;
        out.put(left, 0.0, 0.0);
        out.put(base, left_width, 0.0);
        out.put(right, left_width + base_width, 0.0);
        out.width = left_width + base_width + right_width;
        out
    }

    fn table(&self, node: &Node, ctx: Ctx) -> MathBox {
        let cell_ctx = ctx.scaled(1.0, 0);
        let cell = |cell: &Node| match cell.kind {
            Kind::TableCell => self.row(&cell.children, cell_ctx),
            _ => self.node(cell, cell_ctx),
        };
        let rows: Vec<(Option<MathBox>, Vec<MathBox>)> = node
            .children
            .iter()
            .filter(|r| matches!(r.kind, Kind::TableRow | Kind::LabeledRow))
            .map(|r| {
                let mut cells = r.children.iter().map(cell);
                let label = match r.kind {
                    Kind::LabeledRow => cells.next(),
                    _ => None,
                };
                (label, cells.collect())
            })
            .collect();
        let columns = rows.iter().map(|(_, row)| row.len()).max().unwrap_or(0);
        let mut widths = vec![0.0f32; columns];
        for (_, row) in &rows {
            for (c, cell) in row.iter().enumerate() {
                widths[c] = widths[c].max(cell.width);
            }
        }
        let em = ctx.size;
        let side = TABLE_SIDE * em;
        let end = TABLE_END * em;
        let widest_label = rows
            .iter()
            .filter_map(|(label, _)| label.as_ref())
            .map(|label| label.width)
            .fold(0.0, f32::max);
        let label_room = match widest_label > 0.0 {
            true => widest_label + COLUMN_GAP * em,
            false => 0.0,
        };
        let labels_left = matches!(
            node.attr(names::SIDE),
            Some(names::LEFT | names::LEFTOVERLAP)
        );
        let mut lefts = Vec::with_capacity(columns);
        let mut x = if labels_left { label_room } else { 0.0 } + side;
        for (c, width) in widths.iter().enumerate() {
            if c > 0 {
                x += COLUMN_GAP * em;
            }
            lefts.push(x);
            x += width;
        }
        let width = x + side + if labels_left { 0.0 } else { label_room };
        let mut inner = MathBox::default();
        let mut y = end;
        for (r, (label, row)) in rows.into_iter().enumerate() {
            let boxes = || label.iter().chain(&row);
            let ascent = boxes().map(|c| c.ascent).fold(0.0, f32::max);
            let descent = boxes().map(|c| c.descent).fold(0.0, f32::max);
            if r > 0 {
                y += ROW_GAP * em;
            }
            let baseline = y + ascent;
            if let Some(label) = label {
                let x = if labels_left {
                    0.0
                } else {
                    width - label.width
                };
                inner.put(label, x, baseline);
            }
            for (c, cell) in row.into_iter().enumerate() {
                let x = lefts[c] + (widths[c] - cell.width) / 2.0;
                inner.put(cell, x, baseline);
            }
            y = baseline + descent;
        }
        let height = y + end;
        let axis = self.axis(em);
        let top = -axis - height / 2.0;
        let mut out = MathBox {
            width,
            ascent: -top,
            descent: top + height,
            items: Vec::new(),
        };
        out.items
            .extend(inner.items.into_iter().map(|i| i.moved(0.0, top)));
        out
    }

    fn enclose(&self, node: &Node, ctx: Ctx) -> MathBox {
        let content = self.row(&node.children, ctx);
        let notation = node.attr(names::NOTATION).unwrap_or_default();
        let has = |name: &str| notation.split_whitespace().any(|n| n == name);
        if has(names::RADICAL) {
            return self.radical(content, None, ctx);
        }
        let em = ctx.size;
        let rule = ctx.rule();
        let boxed = has(names::BOX) || has(names::ROUNDEDBOX) || has(names::CIRCLE);
        let pad = if boxed { 0.2 * em } else { 0.0 };
        let mut out = MathBox {
            width: content.width + 2.0 * pad,
            ..MathBox::default()
        };
        let (ascent, descent, width) = (content.ascent, content.descent, content.width);
        out.put(content, pad, 0.0);
        let top = -ascent - pad;
        let bottom = descent + pad;
        let full = width + 2.0 * pad;
        let mut lines = Vec::new();
        if boxed || has(names::TOP) {
            lines.push((0.0, top, full, rule));
        }
        if boxed || has(names::BOTTOM) {
            lines.push((0.0, bottom - rule, full, rule));
        }
        if boxed || has(names::LEFT) {
            lines.push((0.0, top, rule, bottom - top));
        }
        if boxed || has(names::RIGHT) {
            lines.push((full - rule, top, rule, bottom - top));
        }
        if has(names::HORIZONTALSTRIKE) {
            let axis = self.axis(em);
            lines.push((0.0, -axis - rule / 2.0, full, rule));
        }
        if has(names::VERTICALSTRIKE) {
            lines.push((full / 2.0 - rule / 2.0, top, rule, bottom - top));
        }
        for (x, y, width, height) in lines {
            out.items.push(Item::Rule(Rule {
                x,
                y,
                width,
                height,
            }));
        }
        let diagonal = |from: (f32, f32), to: (f32, f32)| {
            Item::Path(Shape {
                steps: vec![
                    PathStep::MoveTo(from.0, from.1),
                    PathStep::LineTo(to.0, to.1),
                ],
                stroke: Some(rule),
            })
        };
        if has(names::UPDIAGONALSTRIKE) {
            out.items.push(diagonal((0.0, bottom), (full, top)));
        }
        if has(names::DOWNDIAGONALSTRIKE) {
            out.items.push(diagonal((0.0, top), (full, bottom)));
        }
        out.ascent = out.ascent.max(-top);
        out.descent = out.descent.max(bottom);
        out
    }
}

fn style_ctx(node: &Node, ctx: Ctx) -> Ctx {
    let mut out = ctx;
    out.variant = variant(node).or(ctx.variant);
    match node.attr(names::DISPLAYSTYLE) {
        Some(names::TRUE) => out.display = true,
        Some(names::FALSE) => out.display = false,
        _ => {}
    }
    if let Some(level) = node.attr(names::SCRIPTLEVEL) {
        let level = level.trim();
        let steps: i32 = if let Some(more) = level.strip_prefix('+') {
            more.parse().unwrap_or(0)
        } else if let Some(less) = level.strip_prefix('-') {
            -less.parse::<i32>().unwrap_or(0)
        } else {
            level.parse::<i32>().unwrap_or(0) - i32::from(ctx.level)
        };
        let steps = steps.clamp(-4, 4);
        let display = out.display;
        out = out.scaled(SCRIPT_SCALE.powi(steps), 0);
        out.display = display;
        out.level = (i32::from(ctx.level) + steps).clamp(0, 8) as u8;
    }
    out
}

fn space_width(node: &Node, size: f32) -> f32 {
    let Some(width) = node.attr(names::WIDTH) else {
        return 0.0;
    };
    let width = width.trim();
    if let Some(em) = names::named_space(width) {
        return em * size;
    }
    let number_end = width
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(width.len());
    let Ok(number) = width[..number_end].parse::<f32>() else {
        return 0.0;
    };
    let unit = names::length_unit(&width[number_end..]);
    (number * unit * size).clamp(0.0, 20.0 * size)
}

fn fence_path(
    shape: FenceShape,
    close: bool,
    width: f32,
    top: f32,
    height: f32,
    stem: f32,
) -> Vec<Item> {
    let bottom = top + height;
    let middle = top + height / 2.0;
    let fx = |x: f32| if close { width - x } else { x };
    let fill = |points: &[(f32, f32)]| {
        let mut steps = Vec::with_capacity(points.len());
        for (i, &(x, y)) in points.iter().enumerate() {
            steps.push(if i == 0 {
                PathStep::MoveTo(fx(x), y)
            } else {
                PathStep::LineTo(fx(x), y)
            });
        }
        Item::Path(Shape {
            steps,
            stroke: None,
        })
    };
    let rule = |x: f32, y: f32, w: f32, h: f32| {
        let x = if close { width - x - w } else { x };
        Item::Rule(Rule {
            x,
            y,
            width: w,
            height: h,
        })
    };
    match shape {
        FenceShape::Paren => {
            let at = |x: f32, y: f32| (fx(x / 10.0 * width), top + y / 64.0 * height);
            let (mx, my) = at(9.6, 0.6);
            let (ax, ay) = at(2.2, 14.0);
            let (bx, by) = at(2.2, 50.0);
            let (cx, cy) = at(9.6, 63.4);
            let (dx, dy) = at(8.6, 63.9);
            let (ex, ey) = at(-0.6, 50.0);
            let (gx, gy) = at(-0.6, 14.0);
            let (hx, hy) = at(8.6, 0.1);
            let steps = vec![
                PathStep::MoveTo(mx, my),
                PathStep::CurveTo(ax, ay, bx, by, cx, cy),
                PathStep::LineTo(dx, dy),
                PathStep::CurveTo(ex, ey, gx, gy, hx, hy),
            ];
            vec![Item::Path(Shape {
                steps,
                stroke: None,
            })]
        }
        FenceShape::Bracket | FenceShape::Floor | FenceShape::Ceiling => {
            let x = 0.25 * width;
            let arm = 0.65 * width;
            let mut out = vec![rule(x, top, stem, height)];
            if shape != FenceShape::Floor {
                out.push(rule(x, top, arm, stem));
            }
            if shape != FenceShape::Ceiling {
                out.push(rule(x, bottom - stem, arm, stem));
            }
            out
        }
        FenceShape::Bar => vec![rule(width / 2.0 - stem / 2.0, top, stem, height)],
        FenceShape::DoubleBar => vec![
            rule(width / 2.0 - 2.0 * stem, top, stem, height),
            rule(width / 2.0 + stem, top, stem, height),
        ],
        FenceShape::Angle => vec![fill(&[
            (0.85 * width, top),
            (0.85 * width + stem, top),
            (0.15 * width + stem, middle),
            (0.85 * width + stem, bottom),
            (0.85 * width, bottom),
            (0.15 * width, middle),
        ])],
        FenceShape::Brace => {
            let x = 0.5 * width;
            let tip = 0.1 * width;
            let end = 0.9 * width;
            let k = 0.06 * height;
            let steps = vec![
                PathStep::MoveTo(fx(end), top),
                PathStep::CurveTo(fx(x), top, fx(x), top, fx(x), top + k),
                PathStep::LineTo(fx(x), middle - k),
                PathStep::CurveTo(fx(x), middle, fx(x), middle, fx(tip), middle),
                PathStep::CurveTo(fx(x), middle, fx(x), middle, fx(x), middle + k),
                PathStep::LineTo(fx(x), bottom - k),
                PathStep::CurveTo(fx(x), bottom, fx(x), bottom, fx(end), bottom),
            ];
            vec![Item::Path(Shape {
                steps,
                stroke: Some(stem),
            })]
        }
    }
}
