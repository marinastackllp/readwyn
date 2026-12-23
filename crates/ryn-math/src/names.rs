use crate::Word;
use crate::symbols::{Alphabet, Variant};
use crate::tree::Kind;

pub(crate) const MATH: &str = "math";
pub(crate) const DISPLAY: &str = "display";
pub(crate) const BLOCK: &str = "block";
pub(crate) const MODE: &str = "mode";
pub(crate) const ALTTEXT: &str = "alttext";
pub(crate) const ARIA_LABEL: &str = "aria-label";
pub(crate) const INTENT: &str = "intent";
pub(crate) const ARG: &str = "arg";
pub(crate) const ENCODING: &str = "encoding";
pub(crate) const TEXT_PLAIN: &str = "text/plain";
pub(crate) const OPEN: &str = "open";
pub(crate) const CLOSE: &str = "close";
pub(crate) const SEPARATORS: &str = "separators";
pub(crate) const MATHVARIANT: &str = "mathvariant";
pub(crate) const DOUBLE_STRUCK: &str = "double-struck";
pub(crate) const MACTION: &str = "maction";
pub(crate) const ACTIONTYPE: &str = "actiontype";
pub(crate) const TOGGLE: &str = "toggle";
pub(crate) const SELECTION: &str = "selection";
pub(crate) const NOTATION: &str = "notation";
pub(crate) const RADICAL: &str = "radical";
pub(crate) const STRIKES: [&str; 4] = [
    "updiagonalstrike",
    "downdiagonalstrike",
    "horizontalstrike",
    "verticalstrike",
];

pub(crate) const FORM: &str = "form";
pub(crate) const PREFIX: &str = "prefix";
pub(crate) const POSTFIX: &str = "postfix";
pub(crate) const FENCE: &str = "fence";
pub(crate) const STRETCHY: &str = "stretchy";
pub(crate) const ACCENT: &str = "accent";
pub(crate) const ACCENTUNDER: &str = "accentunder";
pub(crate) const LINETHICKNESS: &str = "linethickness";
pub(crate) const DISPLAYSTYLE: &str = "displaystyle";
pub(crate) const SCRIPTLEVEL: &str = "scriptlevel";
pub(crate) const WIDTH: &str = "width";
pub(crate) const TRUE: &str = "true";
pub(crate) const FALSE: &str = "false";
pub(crate) const BOX: &str = "box";
pub(crate) const ROUNDEDBOX: &str = "roundedbox";
pub(crate) const CIRCLE: &str = "circle";
pub(crate) const TOP: &str = "top";
pub(crate) const BOTTOM: &str = "bottom";
pub(crate) const LEFT: &str = "left";
pub(crate) const RIGHT: &str = "right";
pub(crate) const SIDE: &str = "side";
pub(crate) const LEFTOVERLAP: &str = "leftoverlap";
pub(crate) const UPDIAGONALSTRIKE: &str = "updiagonalstrike";
pub(crate) const DOWNDIAGONALSTRIKE: &str = "downdiagonalstrike";
pub(crate) const HORIZONTALSTRIKE: &str = "horizontalstrike";
pub(crate) const VERTICALSTRIKE: &str = "verticalstrike";

pub(crate) fn variant(name: &str) -> Option<Variant> {
    let (alphabet, bold, italic) = match name {
        "normal" => (Alphabet::Plain, false, false),
        "bold" => (Alphabet::Plain, true, false),
        "italic" => (Alphabet::Plain, false, true),
        "bold-italic" => (Alphabet::Plain, true, true),
        DOUBLE_STRUCK => (Alphabet::DoubleStruck, false, false),
        "script" => (Alphabet::Script, false, false),
        "bold-script" => (Alphabet::Script, true, false),
        "fraktur" => (Alphabet::Fraktur, false, false),
        "bold-fraktur" => (Alphabet::Fraktur, true, false),
        "sans-serif" => (Alphabet::SansSerif, false, false),
        "bold-sans-serif" => (Alphabet::SansSerif, true, false),
        "sans-serif-italic" => (Alphabet::SansSerif, false, true),
        "sans-serif-bold-italic" => (Alphabet::SansSerif, true, true),
        "monospace" => (Alphabet::Monospace, false, false),
        _ => return None,
    };
    Some(Variant {
        alphabet,
        bold,
        italic,
    })
}

pub(crate) fn named_space(name: &str) -> Option<f32> {
    let eighteenths = match name {
        "veryverythinmathspace" => 1.0,
        "verythinmathspace" => 2.0,
        "thinmathspace" => 3.0,
        "mediummathspace" => 4.0,
        "thickmathspace" => 5.0,
        "verythickmathspace" => 6.0,
        "veryverythickmathspace" => 7.0,
        _ => return None,
    };
    Some(eighteenths / 18.0)
}

/// In em. `px` and `pt` are for a text of 16 px.
pub(crate) fn length_unit(unit: &str) -> f32 {
    match unit.trim() {
        "em" | "" => 1.0,
        "ex" => 0.5,
        "px" => 1.0 / 16.0,
        "pt" => 1.0 / 12.0,
        "mu" => 1.0 / 18.0,
        _ => 0.0,
    }
}

pub(crate) fn kind(name: &str) -> Kind {
    match name {
        MATH => Kind::Math,
        "mrow" => Kind::Row,
        "mi" => Kind::Identifier,
        "mn" => Kind::Number,
        "mo" => Kind::Operator,
        "mtext" => Kind::Text,
        "mspace" => Kind::Space,
        "ms" => Kind::StringLiteral,
        "mfrac" => Kind::Fraction,
        "msqrt" => Kind::SquareRoot,
        "mroot" => Kind::Root,
        "msub" => Kind::Sub,
        "msup" => Kind::Sup,
        "msubsup" => Kind::SubSup,
        "munder" => Kind::Under,
        "mover" => Kind::Over,
        "munderover" => Kind::UnderOver,
        "mmultiscripts" => Kind::Multiscripts,
        "mprescripts" => Kind::PreScripts,
        "none" => Kind::NoScript,
        "mtable" => Kind::Table,
        "mtr" => Kind::TableRow,
        "mlabeledtr" => Kind::LabeledRow,
        "mtd" => Kind::TableCell,
        "mstyle" => Kind::Style,
        "mpadded" => Kind::Padded,
        "mphantom" => Kind::Phantom,
        "merror" => Kind::Error,
        "semantics" => Kind::Semantics,
        "annotation" => Kind::Annotation,
        "annotation-xml" => Kind::AnnotationXml,
        "menclose" => Kind::Enclose,
        "mfenced" => Kind::Fenced,
        _ => Kind::Other,
    }
}

pub(crate) fn function(name: &str) -> Option<Word> {
    Some(match name {
        "sin" => Word::Sine,
        "cos" => Word::Cosine,
        "tan" | "tg" => Word::Tangent,
        "cot" | "ctg" => Word::Cotangent,
        "sec" => Word::Secant,
        "csc" | "cosec" => Word::Cosecant,
        "arcsin" => Word::ArcSine,
        "arccos" => Word::ArcCosine,
        "arctan" => Word::ArcTangent,
        "sinh" => Word::HyperbolicSine,
        "cosh" => Word::HyperbolicCosine,
        "tanh" => Word::HyperbolicTangent,
        "log" | "lg" => Word::Log,
        "ln" => Word::NaturalLog,
        "exp" => Word::Exponential,
        "det" => Word::Determinant,
        "gcd" => Word::GreatestCommonDivisor,
        "lcm" => Word::LeastCommonMultiple,
        _ => return limit(name),
    })
}

pub(crate) fn limit(name: &str) -> Option<Word> {
    Some(match name {
        "lim" => Word::Limit,
        "max" => Word::Maximum,
        "min" => Word::Minimum,
        "sup" => Word::Supremum,
        "inf" => Word::Infimum,
        _ => return None,
    })
}

pub(crate) fn operator_name(name: &str) -> Option<Word> {
    match name {
        "mod" => Some(Word::Modulo),
        _ => None,
    }
}
