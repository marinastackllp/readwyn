//! Character references: `&amp;`, `&#8217;`, and `&#x2019;`.
//!
//! The readers of text from outside keep different rules, and each rule has its function:
//!
//! | Input | [`decode`] | [`decode_math`] | [`decode_description`] | [`decode_comment`], [`decode_sheet`] |
//! |---|---|---|---|---|
//! | Names | the common HTML names ([`named`]) | those of [`decode`] and the names of maths ([`named_math`]) | 6 names | 5 or 4 names |
//! | Numbers | every number | every number | every number | `&#39;` only |
//! | `&#0;` | U+FFFD | U+FFFD | U+0000 | stays |
//! | `&#xD800;`, `&#x110000;`, `&#xZZ;`, `&#x;` | U+FFFD | U+FFFD | stays | stays |
//! | `&#;`, an unknown name, `&` without `;` | stays | stays | stays | stays |
//! | The longest reference | 32 characters after `&` | 32 characters after `&` | 10 bytes before `;` | its name |

const REPLACEMENT: char = '\u{FFFD}';

/// Copies `text`, one character at a time, to `push`, with the byte offset of each
/// character in `text`. At each `&`, `reference` gets the text after it. A reference
/// gives its character and its length after the `&`; the character gets the offset of
/// the `&`.
fn walk(
    text: &str,
    reference: impl Fn(&str) -> Option<(char, usize)>,
    mut push: impl FnMut(char, usize),
) {
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        if let Some(after) = rest.strip_prefix('&')
            && let Some((c, length)) = reference(after)
        {
            push(c, at);
            at += length + 1;
            continue;
        }
        let c = rest
            .chars()
            .next()
            .expect("`at < text.len()` holds in this loop, so `rest` has a character");
        push(c, at);
        at += c.len_utf8();
    }
}

fn decoded(text: &str, reference: impl Fn(&str) -> Option<(char, usize)>) -> String {
    let mut out = String::with_capacity(text.len());
    walk(text, reference, |c, _| out.push(c));
    out
}

fn number_value(digits: &str) -> Option<u32> {
    match digits.strip_prefix(['x', 'X']) {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => digits.parse().ok(),
    }
}

fn book_reference(after: &str) -> Option<(char, usize)> {
    reference_with(after, named)
}

fn math_reference(after: &str) -> Option<(char, usize)> {
    reference_with(after, named_math)
}

fn reference_with(after: &str, names: fn(&str) -> Option<char>) -> Option<(char, usize)> {
    let name = after
        .char_indices()
        .take(32)
        .find(|&(_, c)| c == ';')
        .map(|(i, _)| &after[..i])?;
    let c = match name.strip_prefix('#') {
        Some("") => return None,
        Some(digits) => number_value(digits)
            .filter(|&value| value != 0)
            .and_then(char::from_u32)
            .unwrap_or(REPLACEMENT),
        None => names(name)?,
    };
    Some((c, name.len() + 1))
}

/// Decodes character references and the common named HTML entities, as a book has them.
/// An unknown or unterminated reference stays unchanged. A number that is no character
/// is U+FFFD.
pub fn decode(text: &str) -> String {
    if !text.contains('&') {
        return text.to_owned();
    }
    decoded(text, book_reference)
}

/// Like [`decode`], and also decodes the names of maths ([`named_math`]): the text of a
/// MathML formula.
pub fn decode_math(text: &str) -> String {
    if !text.contains('&') {
        return text.to_owned();
    }
    decoded(text, math_reference)
}

/// Like [`decode`], and also gives the byte offset in `text` of each `char` of the
/// result. A character from a reference gets the offset of its `&`.
pub fn decode_with_offsets(text: &str) -> (String, Vec<usize>) {
    let mut out = String::with_capacity(text.len());
    let mut offsets = Vec::with_capacity(text.len());
    walk(text, book_reference, |c, at| {
        out.push(c);
        offsets.push(at);
    });
    (out, offsets)
}

fn description_reference(after: &str) -> Option<(char, usize)> {
    // Only these bytes, not the rest of the text: text with many `&` and no `;` would cost
    // the square of its length.
    let end = after.bytes().take(11).position(|b| b == b';')?;
    let name = &after[..end];
    let c = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        _ => char::from_u32(number_value(name.strip_prefix('#')?)?)?,
    };
    Some((c, end + 1))
}

/// Decodes the references of a book description that the app shows: `&amp;`, `&lt;`,
/// `&gt;`, `&quot;`, `&apos;`, `&nbsp;` (a plain space), `&#8217;`, and `&#x2019;`. Any
/// other reference stays, also a number that is no character.
pub fn decode_description(text: &str) -> String {
    decoded(text, description_reference)
}

const SHEET_REFERENCES: [(&str, char); 5] = [
    ("lt;", '<'),
    ("gt;", '>'),
    ("quot;", '"'),
    ("#39;", '\''),
    ("amp;", '&'),
];

fn listed_reference(after: &str, references: &[(&str, char)]) -> Option<(char, usize)> {
    references
        .iter()
        .find(|(name, _)| after.starts_with(name))
        .map(|&(name, c)| (c, name.len()))
}

/// Decodes the references that an escaped style sheet has: `&lt;`, `&gt;`, `&quot;`,
/// `&#39;`, and `&amp;`. Any other reference stays. Each reference decodes once:
/// `&amp;lt;` gives `&lt;`.
pub fn decode_sheet(text: &str) -> String {
    decoded(text, |after| listed_reference(after, &SHEET_REFERENCES))
}

/// Decodes the references of a comment of calibre: those of [`decode_sheet`], and
/// `&nbsp;` as a plain space.
pub fn decode_comment(text: &str) -> String {
    decoded(text, |after| {
        listed_reference(after, &[("nbsp;", ' ')])
            .or_else(|| listed_reference(after, &SHEET_REFERENCES))
    })
}

/// The HTML entity names of the code points U+00A0 to U+00FF, in order.
const LATIN1_ENTITIES: [&str; 96] = [
    "nbsp", "iexcl", "cent", "pound", "curren", "yen", "brvbar", "sect", "uml", "copy", "ordf",
    "laquo", "not", "shy", "reg", "macr", "deg", "plusmn", "sup2", "sup3", "acute", "micro",
    "para", "middot", "cedil", "sup1", "ordm", "raquo", "frac14", "frac12", "frac34", "iquest",
    "Agrave", "Aacute", "Acirc", "Atilde", "Auml", "Aring", "AElig", "Ccedil", "Egrave", "Eacute",
    "Ecirc", "Euml", "Igrave", "Iacute", "Icirc", "Iuml", "ETH", "Ntilde", "Ograve", "Oacute",
    "Ocirc", "Otilde", "Ouml", "times", "Oslash", "Ugrave", "Uacute", "Ucirc", "Uuml", "Yacute",
    "THORN", "szlig", "agrave", "aacute", "acirc", "atilde", "auml", "aring", "aelig", "ccedil",
    "egrave", "eacute", "ecirc", "euml", "igrave", "iacute", "icirc", "iuml", "eth", "ntilde",
    "ograve", "oacute", "ocirc", "otilde", "ouml", "divide", "oslash", "ugrave", "uacute", "ucirc",
    "uuml", "yacute", "thorn", "yuml",
];

/// The character of an HTML entity name, without `&` and `;`.
pub fn named(name: &str) -> Option<char> {
    if let Some(index) = LATIN1_ENTITIES.iter().position(|&n| n == name) {
        return char::from_u32(0xA0 + index as u32);
    }
    let c = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "OElig" => '\u{152}',
        "oelig" => '\u{153}',
        "Scaron" => '\u{160}',
        "scaron" => '\u{161}',
        "Yuml" => '\u{178}',
        "fnof" => '\u{192}',
        "circ" => '\u{2C6}',
        "tilde" => '\u{2DC}',
        "ensp" => '\u{2002}',
        "emsp" => '\u{2003}',
        "thinsp" => '\u{2009}',
        "zwnj" => '\u{200C}',
        "zwj" => '\u{200D}',
        "lrm" => '\u{200E}',
        "rlm" => '\u{200F}',
        "ndash" => '\u{2013}',
        "mdash" => '\u{2014}',
        "lsquo" => '\u{2018}',
        "rsquo" => '\u{2019}',
        "sbquo" => '\u{201A}',
        "ldquo" => '\u{201C}',
        "rdquo" => '\u{201D}',
        "bdquo" => '\u{201E}',
        "dagger" => '\u{2020}',
        "Dagger" => '\u{2021}',
        "bull" => '\u{2022}',
        "hellip" => '\u{2026}',
        "permil" => '\u{2030}',
        "prime" => '\u{2032}',
        "Prime" => '\u{2033}',
        "lsaquo" => '\u{2039}',
        "rsaquo" => '\u{203A}',
        "euro" => '\u{20AC}',
        "trade" => '\u{2122}',
        "larr" => '\u{2190}',
        "uarr" => '\u{2191}',
        "rarr" => '\u{2192}',
        "darr" => '\u{2193}',
        "harr" => '\u{2194}',
        "minus" => '\u{2212}',
        _ => return None,
    };
    Some(c)
}

/// The names of maths, in pairs of a name and its code point: the Greek letters, the
/// operators, the arrows, the fences, and the invisible operators of MathML, as the HTML
/// list of names gives them. [`named_math`] reads it after [`named`].
const MATH_ENTITIES: &[(&str, u32)] = &[
    // The Greek letters.
    ("alpha", 0x3B1),
    ("beta", 0x3B2),
    ("gamma", 0x3B3),
    ("delta", 0x3B4),
    ("epsilon", 0x3B5),
    ("epsi", 0x3B5),
    ("zeta", 0x3B6),
    ("eta", 0x3B7),
    ("theta", 0x3B8),
    ("iota", 0x3B9),
    ("kappa", 0x3BA),
    ("lambda", 0x3BB),
    ("mu", 0x3BC),
    ("nu", 0x3BD),
    ("xi", 0x3BE),
    ("omicron", 0x3BF),
    ("pi", 0x3C0),
    ("rho", 0x3C1),
    ("sigmaf", 0x3C2),
    ("sigmav", 0x3C2),
    ("varsigma", 0x3C2),
    ("sigma", 0x3C3),
    ("tau", 0x3C4),
    ("upsilon", 0x3C5),
    ("upsi", 0x3C5),
    ("phi", 0x3C6),
    ("chi", 0x3C7),
    ("psi", 0x3C8),
    ("omega", 0x3C9),
    ("thetasym", 0x3D1),
    ("thetav", 0x3D1),
    ("vartheta", 0x3D1),
    ("upsih", 0x3D2),
    ("Upsi", 0x3D2),
    ("phiv", 0x3D5),
    ("varphi", 0x3D5),
    ("straightphi", 0x3D5),
    ("piv", 0x3D6),
    ("varpi", 0x3D6),
    ("kappav", 0x3F0),
    ("varkappa", 0x3F0),
    ("rhov", 0x3F1),
    ("varrho", 0x3F1),
    ("epsiv", 0x3F5),
    ("varepsilon", 0x3F5),
    ("straightepsilon", 0x3F5),
    ("Alpha", 0x391),
    ("Beta", 0x392),
    ("Gamma", 0x393),
    ("Delta", 0x394),
    ("Epsilon", 0x395),
    ("Zeta", 0x396),
    ("Eta", 0x397),
    ("Theta", 0x398),
    ("Iota", 0x399),
    ("Kappa", 0x39A),
    ("Lambda", 0x39B),
    ("Mu", 0x39C),
    ("Nu", 0x39D),
    ("Xi", 0x39E),
    ("Omicron", 0x39F),
    ("Pi", 0x3A0),
    ("Rho", 0x3A1),
    ("Sigma", 0x3A3),
    ("Tau", 0x3A4),
    ("Upsilon", 0x3A5),
    ("Phi", 0x3A6),
    ("Chi", 0x3A7),
    ("Psi", 0x3A8),
    ("Omega", 0x3A9),
    ("ohm", 0x3A9),
    // The letters and the sets.
    ("Copf", 0x2102),
    ("complexes", 0x2102),
    ("planck", 0x210F),
    ("hbar", 0x210F),
    ("image", 0x2111),
    ("Im", 0x2111),
    ("ell", 0x2113),
    ("Nopf", 0x2115),
    ("naturals", 0x2115),
    ("weierp", 0x2118),
    ("Qopf", 0x211A),
    ("rationals", 0x211A),
    ("real", 0x211C),
    ("Re", 0x211C),
    ("Ropf", 0x211D),
    ("reals", 0x211D),
    ("Zopf", 0x2124),
    ("integers", 0x2124),
    ("alefsym", 0x2135),
    ("aleph", 0x2135),
    ("empty", 0x2205),
    ("emptyset", 0x2205),
    ("emptyv", 0x2205),
    ("infin", 0x221E),
    // The operators and the relations.
    ("pm", 0xB1),
    ("PlusMinus", 0xB1),
    ("centerdot", 0xB7),
    ("CenterDot", 0xB7),
    ("mp", 0x2213),
    ("mnplus", 0x2213),
    ("MinusPlus", 0x2213),
    ("forall", 0x2200),
    ("ForAll", 0x2200),
    ("part", 0x2202),
    ("PartialD", 0x2202),
    ("exist", 0x2203),
    ("Exists", 0x2203),
    ("nabla", 0x2207),
    ("Del", 0x2207),
    ("isin", 0x2208),
    ("in", 0x2208),
    ("Element", 0x2208),
    ("notin", 0x2209),
    ("ni", 0x220B),
    ("prod", 0x220F),
    ("Product", 0x220F),
    ("coprod", 0x2210),
    ("sum", 0x2211),
    ("Sum", 0x2211),
    ("lowast", 0x2217),
    ("compfn", 0x2218),
    ("SmallCircle", 0x2218),
    ("radic", 0x221A),
    ("Sqrt", 0x221A),
    ("prop", 0x221D),
    ("propto", 0x221D),
    ("ang", 0x2220),
    ("angle", 0x2220),
    ("mid", 0x2223),
    ("par", 0x2225),
    ("parallel", 0x2225),
    ("and", 0x2227),
    ("wedge", 0x2227),
    ("or", 0x2228),
    ("vee", 0x2228),
    ("cap", 0x2229),
    ("cup", 0x222A),
    ("int", 0x222B),
    ("Integral", 0x222B),
    ("Int", 0x222C),
    ("iint", 0x222C),
    ("tint", 0x222D),
    ("iiint", 0x222D),
    ("conint", 0x222E),
    ("oint", 0x222E),
    ("ContourIntegral", 0x222E),
    ("there4", 0x2234),
    ("therefore", 0x2234),
    ("Therefore", 0x2234),
    ("becaus", 0x2235),
    ("because", 0x2235),
    ("Because", 0x2235),
    ("sim", 0x223C),
    ("Tilde", 0x223C),
    ("sime", 0x2243),
    ("simeq", 0x2243),
    ("cong", 0x2245),
    ("asymp", 0x2248),
    ("approx", 0x2248),
    ("ap", 0x2248),
    ("ne", 0x2260),
    ("NotEqual", 0x2260),
    ("equiv", 0x2261),
    ("Congruent", 0x2261),
    ("le", 0x2264),
    ("leq", 0x2264),
    ("ge", 0x2265),
    ("geq", 0x2265),
    ("GreaterEqual", 0x2265),
    ("ll", 0x226A),
    ("gg", 0x226B),
    ("sub", 0x2282),
    ("subset", 0x2282),
    ("sup", 0x2283),
    ("supset", 0x2283),
    ("nsub", 0x2284),
    ("sube", 0x2286),
    ("subseteq", 0x2286),
    ("supe", 0x2287),
    ("supseteq", 0x2287),
    ("oplus", 0x2295),
    ("otimes", 0x2297),
    ("perp", 0x22A5),
    ("bottom", 0x22A5),
    ("sdot", 0x22C5),
    ("setminus", 0x2216),
    ("Union", 0x22C3),
    ("Intersection", 0x22C2),
    ("Star", 0x22C6),
    ("neg", 0xAC),
    ("lnot", 0xAC),
    ("tprime", 0x2034),
    ("hellip", 0x2026),
    ("mldr", 0x2026),
    ("ctdot", 0x22EF),
    ("cdots", 0x22EF),
    ("vellip", 0x22EE),
    ("dtdot", 0x22F1),
    // The arrows.
    ("rightarrow", 0x2192),
    ("RightArrow", 0x2192),
    ("srarr", 0x2192),
    ("to", 0x2192),
    ("leftarrow", 0x2190),
    ("LeftArrow", 0x2190),
    ("mapsto", 0x21A6),
    ("map", 0x21A6),
    ("lArr", 0x21D0),
    ("Leftarrow", 0x21D0),
    ("rArr", 0x21D2),
    ("Rightarrow", 0x21D2),
    ("Implies", 0x21D2),
    ("hArr", 0x21D4),
    ("iff", 0x21D4),
    ("Leftrightarrow", 0x21D4),
    // The fences and the accents.
    ("lpar", 0x28),
    ("rpar", 0x29),
    ("lsqb", 0x5B),
    ("lbrack", 0x5B),
    ("rsqb", 0x5D),
    ("rbrack", 0x5D),
    ("lcub", 0x7B),
    ("lbrace", 0x7B),
    ("rcub", 0x7D),
    ("rbrace", 0x7D),
    ("verbar", 0x7C),
    ("vert", 0x7C),
    ("VerticalLine", 0x7C),
    ("Verbar", 0x2016),
    ("Vert", 0x2016),
    ("lceil", 0x2308),
    ("rceil", 0x2309),
    ("lfloor", 0x230A),
    ("rfloor", 0x230B),
    ("lang", 0x27E8),
    ("langle", 0x27E8),
    ("LeftAngleBracket", 0x27E8),
    ("rang", 0x27E9),
    ("rangle", 0x27E9),
    ("RightAngleBracket", 0x27E9),
    ("Hat", 0x5E),
    ("OverBar", 0x203E),
    ("oline", 0x203E),
    ("UnderBar", 0x5F),
    ("lowbar", 0x5F),
    ("caron", 0x2C7),
    ("Hacek", 0x2C7),
    ("breve", 0x2D8),
    ("dot", 0x2D9),
    ("DiacriticalDot", 0x2D9),
    ("die", 0xA8),
    ("Dot", 0xA8),
    ("DoubleDot", 0xA8),
    ("plus", 0x2B),
    ("equals", 0x3D),
    ("ast", 0x2A),
    ("midast", 0x2A),
    ("sol", 0x2F),
    ("frasl", 0x2044),
    // The invisible operators and the spaces.
    ("ApplyFunction", 0x2061),
    ("af", 0x2061),
    ("InvisibleTimes", 0x2062),
    ("it", 0x2062),
    ("InvisibleComma", 0x2063),
    ("ic", 0x2063),
    ("InvisiblePlus", 0x2064),
    ("NoBreak", 0x2060),
    ("ZeroWidthSpace", 0x200B),
    ("VeryThinSpace", 0x200A),
    ("ThinSpace", 0x2009),
    ("MediumSpace", 0x205F),
];

/// The character of a name of maths, without `&` and `;`: a name of [`named`], or else a
/// name of the Greek letters, the operators, the arrows, the fences, or the invisible
/// operators of MathML (for example `alpha`, `sum`, `le`, and `InvisibleTimes`).
pub fn named_math(name: &str) -> Option<char> {
    named(name).or_else(|| {
        MATH_ENTITIES
            .iter()
            .find(|&&(n, _)| n == name)
            .and_then(|&(_, code)| char::from_u32(code))
    })
}

#[cfg(test)]
#[path = "entities_tests.rs"]
mod tests;
