//! The characters of maths and their words: operators, relations, Greek letters, fences,
//! accents, and large operators.

use crate::Word;

/// What an operator character does in a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Operator {
    /// It says a word.
    Word(Word),
    /// It is a pause (a comma or a semicolon).
    Pause(Pause),
    /// It says nothing (invisible times, a function application).
    Silent,
}

/// A pause between words: a comma, a colon, or a semicolon in the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Pause {
    Comma,
    Colon,
    Semicolon,
}

/// U+2061 FUNCTION APPLICATION.
pub(crate) const APPLY_FUNCTION: char = '\u{2061}';
/// U+2062 INVISIBLE TIMES.
pub(crate) const INVISIBLE_TIMES: char = '\u{2062}';
/// U+2063 INVISIBLE SEPARATOR.
pub(crate) const INVISIBLE_SEPARATOR: char = '\u{2063}';
/// U+2064 INVISIBLE PLUS.
pub(crate) const INVISIBLE_PLUS: char = '\u{2064}';

/// What the operator `c` does in a row.
pub(crate) fn operator(c: char) -> Option<Operator> {
    let word = match c {
        APPLY_FUNCTION | INVISIBLE_TIMES => return Some(Operator::Silent),
        ',' | INVISIBLE_SEPARATOR => return Some(Operator::Pause(Pause::Comma)),
        ';' => return Some(Operator::Pause(Pause::Semicolon)),
        ':' => return Some(Operator::Pause(Pause::Colon)),
        INVISIBLE_PLUS => Word::And,
        '+' => Word::Plus,
        '-' | '\u{2212}' | '\u{2013}' => Word::Minus,
        '\u{D7}' | '\u{22C5}' | '\u{B7}' | '*' | '\u{2217}' => Word::Times,
        '\u{F7}' | '/' | '\u{2215}' | '\u{2044}' => Word::DividedBy,
        '\u{B1}' => Word::PlusOrMinus,
        '\u{2213}' => Word::MinusOrPlus,
        '!' => Word::Factorial,
        '%' => Word::Percent,
        '\u{2218}' => Word::ComposedWith,
        '\u{2227}' => Word::And,
        '\u{2228}' => Word::Or,
        '\u{AC}' => Word::Not,
        '\u{222A}' => Word::Union,
        '\u{2229}' => Word::Intersection,
        '\u{2216}' => Word::SetMinus,
        '\u{2295}' => Word::DirectSum,
        '\u{2297}' => Word::TensorProduct,
        '\u{2026}' | '\u{22EF}' | '\u{22EE}' | '\u{22F1}' => Word::Ellipsis,
        '=' => Word::Equals,
        '\u{2260}' => Word::NotEqual,
        '<' => Word::LessThan,
        '>' => Word::GreaterThan,
        '\u{2264}' | '\u{2A7D}' => Word::LessOrEqual,
        '\u{2265}' | '\u{2A7E}' => Word::GreaterOrEqual,
        '\u{226A}' => Word::MuchLess,
        '\u{226B}' => Word::MuchGreater,
        '\u{2248}' | '\u{2243}' => Word::Approximately,
        '\u{2261}' => Word::Equivalent,
        '\u{223C}' => Word::Similar,
        '\u{2245}' => Word::Congruent,
        '\u{221D}' => Word::Proportional,
        '\u{2254}' | '\u{225D}' => Word::DefinedAs,
        '\u{2208}' => Word::ElementOf,
        '\u{2209}' => Word::NotElementOf,
        '\u{220B}' => Word::Contains,
        '\u{2282}' => Word::SubsetOf,
        '\u{2286}' => Word::SubsetOrEqual,
        '\u{2283}' => Word::SupersetOf,
        '\u{2287}' => Word::SupersetOrEqual,
        '\u{2223}' => Word::Divides,
        '\u{22A5}' => Word::Perpendicular,
        '\u{2225}' => Word::Parallel,
        '\u{2192}' | '\u{27F6}' => Word::GoesTo,
        '\u{21A6}' | '\u{27FC}' => Word::MapsTo,
        '\u{2190}' | '\u{27F5}' => Word::LeftArrow,
        '\u{2191}' => Word::UpArrow,
        '\u{2193}' => Word::DownArrow,
        '\u{21D2}' | '\u{27F9}' => Word::Implies,
        '\u{21D0}' | '\u{27F8}' => Word::ImpliedBy,
        '\u{21D4}' | '\u{27FA}' | '\u{2194}' => Word::IfAndOnlyIf,
        '\u{2200}' => Word::ForAll,
        '\u{2203}' => Word::Exists,
        '\u{2234}' => Word::Therefore,
        '\u{2235}' => Word::Because,
        '\u{2032}' | '\'' => Word::Prime,
        '\u{2033}' => Word::DoublePrime,
        '\u{2034}' => Word::TriplePrime,
        '\u{B0}' => Word::Degrees,
        _ => return symbol(c).map(Operator::Word),
    };
    Some(Operator::Word(word))
}

/// The word of a symbol or a letter that is not an operator: `∞`, `∂`, the Greek letters.
pub(crate) fn symbol(c: char) -> Option<Word> {
    Some(match c {
        '\u{221E}' => Word::Infinity,
        '\u{2202}' => Word::Partial,
        '\u{2207}' => Word::Del,
        '\u{2205}' | '\u{2300}' => Word::EmptySet,
        '\u{2220}' => Word::Angle,
        '\u{2135}' => Word::Aleph,
        '\u{210F}' => Word::HBar,
        '\u{2113}' => Word::Ell,
        _ => return greek(c).map(|(word, _)| word),
    })
}

/// The word of a Greek letter, and whether it is a capital.
pub(crate) fn greek(c: char) -> Option<(Word, bool)> {
    const LETTERS: [Word; 25] = [
        Word::Alpha,
        Word::Beta,
        Word::Gamma,
        Word::Delta,
        Word::Epsilon,
        Word::Zeta,
        Word::Eta,
        Word::Theta,
        Word::Iota,
        Word::Kappa,
        Word::Lambda,
        Word::Mu,
        Word::Nu,
        Word::Xi,
        Word::Omicron,
        Word::Pi,
        Word::Rho,
        // U+03C2 FINAL SIGMA and U+03A2 (no letter) are at this place.
        Word::Sigma,
        Word::Sigma,
        Word::Tau,
        Word::Upsilon,
        Word::Phi,
        Word::Chi,
        Word::Psi,
        Word::Omega,
    ];
    let (offset, capital) = match c {
        '\u{3B1}'..='\u{3C9}' => (c as u32 - 0x3B1, false),
        '\u{391}'..='\u{3A9}' if c != '\u{3A2}' => (c as u32 - 0x391, true),
        '\u{3D1}' => (7, false),
        '\u{3D5}' => (21, false),
        '\u{3D6}' => (15, false),
        '\u{3F0}' => (9, false),
        '\u{3F1}' => (16, false),
        '\u{3F5}' => (4, false),
        '\u{3D2}' => (20, true),
        _ => return None,
    };
    let word = LETTERS.get(usize::try_from(offset).ok()?).copied()?;
    Some((word, capital))
}

/// The capital Latin letter of a double-struck letter, for example `ℝ`.
pub(crate) fn double_struck(c: char) -> Option<char> {
    Some(match c {
        '\u{2102}' => 'C',
        '\u{210D}' => 'H',
        '\u{2115}' => 'N',
        '\u{2119}' => 'P',
        '\u{211A}' => 'Q',
        '\u{211D}' => 'R',
        '\u{2124}' => 'Z',
        _ => return None,
    })
}

/// The kind of a fence character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fence {
    /// It opens a group: `(`, `[`, `{`, `⟨`, `⌊`, `⌈`.
    Open,
    /// It closes a group.
    Close,
    /// It opens or closes a group: `|` and `‖`.
    Both,
}

/// The kind of the fence `text`, if it is one fence character.
pub(crate) fn fence(text: &str) -> Option<Fence> {
    let mut chars = text.chars();
    let c = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    Some(match c {
        '(' | '[' | '{' | '\u{27E8}' | '\u{2329}' | '\u{230A}' | '\u{2308}' | '\u{27E6}' => {
            Fence::Open
        }
        ')' | ']' | '}' | '\u{27E9}' | '\u{232A}' | '\u{230B}' | '\u{2309}' | '\u{27E7}' => {
            Fence::Close
        }
        '|' | '\u{2016}' | '\u{2223}' | '\u{2225}' => Fence::Both,
        _ => return None,
    })
}

/// The words of a fence character alone, outside a pair.
pub(crate) fn fence_word(c: char) -> Option<Word> {
    Some(match c {
        '(' => Word::OpenParen,
        ')' => Word::CloseParen,
        '[' | '\u{27E6}' => Word::OpenBracket,
        ']' | '\u{27E7}' => Word::CloseBracket,
        '{' => Word::OpenBrace,
        '}' => Word::CloseBrace,
        '\u{27E8}' | '\u{2329}' => Word::OpenAngle,
        '\u{27E9}' | '\u{232A}' => Word::CloseAngle,
        '|' | '\u{2223}' => Word::VerticalBar,
        '\u{2016}' | '\u{2225}' => Word::DoubleVerticalBar,
        '\u{230A}' => Word::FloorOf,
        '\u{2308}' => Word::CeilingOf,
        '\u{230B}' => Word::EndFloor,
        '\u{2309}' => Word::EndCeiling,
        _ => return None,
    })
}

/// A pair of fences that names a function of its content: the absolute value, the norm,
/// the floor, and the ceiling. It gives the start word and the end word.
pub(crate) fn named_pair(open: char, close: char) -> Option<(Word, Word)> {
    Some(match (open, close) {
        ('|' | '\u{2223}', '|' | '\u{2223}') => (Word::AbsoluteValueOf, Word::EndAbsoluteValue),
        ('\u{2016}' | '\u{2225}', '\u{2016}' | '\u{2225}') => (Word::NormOf, Word::EndNorm),
        ('\u{230A}', '\u{230B}') => (Word::FloorOf, Word::EndFloor),
        ('\u{2308}', '\u{2309}') => (Word::CeilingOf, Word::EndCeiling),
        _ => return None,
    })
}

/// Whether `c` is a vertical bar: a pair of them around a table is a determinant.
pub(crate) fn is_bar(c: char) -> bool {
    matches!(c, '|' | '\u{2223}')
}

/// The word of an accent above a base, for example `^` gives "hat".
pub(crate) fn accent_above(c: char) -> Option<Word> {
    Some(match c {
        '^' | '\u{2C6}' | '\u{302}' => Word::Hat,
        '\u{AF}' | '\u{203E}' | '\u{305}' | '\u{304}' | '_' | '\u{2015}' | '\u{2014}' => Word::Bar,
        '\u{2192}' | '\u{20D7}' | '\u{27F6}' => Word::Vector,
        '~' | '\u{2DC}' | '\u{303}' | '\u{223C}' => Word::Tilde,
        '\u{2D9}' | '\u{307}' | '.' => Word::Dot,
        '\u{A8}' | '\u{308}' => Word::DoubleDot,
        '\u{2C7}' | '\u{30C}' => Word::Check,
        '\u{2D8}' | '\u{306}' => Word::Breve,
        _ => return None,
    })
}

/// The word of an accent below a base, for example `_` gives "underline".
pub(crate) fn accent_below(c: char) -> Option<Word> {
    Some(match c {
        '_' | '\u{AF}' | '\u{332}' | '\u{203E}' => Word::Underline,
        _ => return None,
    })
}

/// The word of a large operator, for example `∑` gives "sum".
pub(crate) fn large_operator(c: char) -> Option<Word> {
    Some(match c {
        '\u{2211}' => Word::Sum,
        '\u{220F}' => Word::Product,
        '\u{2210}' => Word::Coproduct,
        '\u{222B}' => Word::Integral,
        '\u{222C}' => Word::DoubleIntegral,
        '\u{222D}' => Word::TripleIntegral,
        '\u{222E}' => Word::ContourIntegral,
        '\u{22C3}' => Word::BigUnion,
        '\u{22C2}' => Word::BigIntersection,
        _ => return None,
    })
}

/// The word of a superscript that is no power: primes and the degree sign.
pub(crate) fn superscript_mark(text: &str) -> Option<Word> {
    Some(match text {
        "\u{2032}" | "'" => Word::Prime,
        "\u{2033}" | "''" | "\u{2032}\u{2032}" => Word::DoublePrime,
        "\u{2034}" | "'''" | "\u{2032}\u{2032}\u{2032}" => Word::TriplePrime,
        "\u{2218}" | "\u{B0}" => Word::Degrees,
        _ => return None,
    })
}

/// The single character of `text`, if it has exactly one.
pub(crate) fn single(text: &str) -> Option<char> {
    let mut chars = text.chars();
    let c = chars.next()?;
    chars.next().is_none().then_some(c)
}
