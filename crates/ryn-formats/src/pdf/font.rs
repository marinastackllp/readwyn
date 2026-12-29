use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::Mutex;

use super::cmap::{CMap, names_vertical};
use super::document::Document;
use super::encoding::{glyph_text, macroman_char, standard_text, winansi_char};
use super::object::{Dict, Lexer, Object, Stream, Token};
use super::symbol::own_encoding;

/// The largest CID that the PDF reference allows. The `W` and `W2` arrays give no width for a
/// larger one.
const MAX_CID: i64 = 65_535;

/// The CIDs that the `W` or `W2` array of one CIDFont can name, counted with repeats: 16 times the
/// 65,536 of a real font.
const MAX_CID_WIDTH_ASSIGNMENTS: usize = 16 * 65_536;

/// The most bytes of a `BaseFont` name: ISO 32000 allows 127. Each glyph compares the names of two
/// fonts.
const MAX_FONT_NAME: usize = 256;

/// The most entries of a `Differences` array: a real one has at most 256 names and some codes. Many
/// fonts can share one array, and each font reads it.
const MAX_DIFFERENCES: usize = 1024;

/// The large signs of a TeX maths font are almost 4 em high. Some bitmap fonts have a `FontMatrix`
/// of 1 and glyphs in pixels: a larger glyph shows such a font, and its size is about one em.
const MAX_GLYPH_EMS: f64 = 5.0;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FontFace {
    pub name: String,
    pub bold: bool,
    pub italic: bool,
    pub monospace: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CodeChar<'a> {
    pub text: std::borrow::Cow<'a, str>,
    /// In text space, for a font size of 1. In a vertical font: along y, so it is negative.
    pub width: f64,
    /// A one-byte code 32: word spacing (`Tw`) applies to it.
    pub word_space: bool,
}

enum Kind {
    Simple {
        text: Vec<String>,
        widths: Vec<f64>,
    },
    Composite {
        identity: bool,
        encoding: Option<Arc<CMap>>,
        widths: HashMap<u32, f64>,
        default_width: f64,
    },
}

pub struct Font {
    pub face: FontFace,
    pub vertical: bool,
    kind: Kind,
    to_unicode: Option<Arc<CMap>>,
    /// Glyph space to text space: 1/1000, or the `FontMatrix` of a Type3 font.
    width_scale: f64,
    pub size_scale: f64,
}

impl Default for Font {
    fn default() -> Font {
        Font {
            face: FontFace::default(),
            vertical: false,
            kind: Kind::Simple {
                text: (0..=255u8).map(|b| simple(winansi_char(b))).collect(),
                widths: vec![500.0; 256],
            },
            to_unicode: None,
            width_scale: 0.001,
            size_scale: 1.0,
        }
    }
}

fn simple(c: char) -> String {
    if c.is_control() {
        String::new()
    } else {
        c.to_string()
    }
}

fn strip_subset(name: &str) -> &str {
    match name.split_once('+') {
        Some((prefix, rest))
            if prefix.len() == 6 && prefix.bytes().all(|b| b.is_ascii_uppercase()) =>
        {
            rest
        }
        _ => name,
    }
}

pub(super) fn base_font(doc: &Document, dict: &Dict) -> String {
    doc.get(dict, b"BaseFont")
        .and_then(Object::as_name)
        .map(|n| {
            let n = &n[..n.len().min(MAX_FONT_NAME)];
            strip_subset(&String::from_utf8_lossy(n)).to_owned()
        })
        .unwrap_or_default()
}

pub(super) fn has_identity_encoding(doc: &Document, dict: &Dict) -> bool {
    matches!(
        doc.get(dict, b"Encoding").and_then(Object::as_name),
        Some(b"Identity-H" | b"Identity-V")
    )
}

/// The code of an identity encoding always has two bytes, but some `ToUnicode` CMaps write only the
/// low byte.
pub(super) fn composite_text<'a>(
    to_unicode: &'a CMap,
    code: &[u8],
    identity: bool,
) -> Option<std::borrow::Cow<'a, str>> {
    to_unicode.lookup_ref(code).or_else(|| match code {
        [0, low] if identity => to_unicode.lookup_ref(&[*low]),
        _ => None,
    })
}

pub(super) fn is_named_encoding(name: Option<&[u8]>) -> bool {
    matches!(
        name,
        Some(b"WinAnsiEncoding" | b"MacRomanEncoding" | b"StandardEncoding")
    )
}

fn style_from_name(name: &str) -> (bool, bool, bool) {
    let lower = name.to_ascii_lowercase();
    let tex = |prefixes: &[&str]| prefixes.iter().any(|p| lower.starts_with(p));
    let bold = [
        "bold", "black", "heavy", "semibold", "demi", "-medi", "-bd", ",bd",
    ]
    .iter()
    .any(|w| lower.contains(w))
        || tex(&[
            "cmbx",
            "cmb1",
            "cmb8",
            "cmb9",
            "cmssbx",
            "ecbx",
            "ecrb",
            "ecbi",
            "ecsx",
            "lmroman10-bold",
        ]);
    let suffix = lower
        .rsplit_once(['-', ','])
        .map(|(_, s)| s)
        .unwrap_or_default();
    let italic = ["italic", "oblique", "ital", "kursiv", "slant"]
        .iter()
        .any(|w| lower.contains(w))
        || suffix.ends_with("it")
        || tex(&[
            "cmti", "cmsl", "cmbxti", "cmbxsl", "cmitt", "cmssi", "ecti", "ecsl", "ecbi", "ecit",
        ]);
    let monospace = ["courier", "mono", "typewriter", "consol"]
        .iter()
        .any(|w| lower.contains(w))
        || tex(&["cmtt", "cmsltt", "cmitt", "ectt", "lmmono"]);
    (bold, italic, monospace)
}

/// Approximate, in thousandths of an em.
fn standard_width(name: &str, c: char) -> f64 {
    let lower = name.to_ascii_lowercase();
    if lower.contains("courier") || lower.contains("mono") {
        return 600.0;
    }
    let sans = lower.contains("helvetica") || lower.contains("arial") || lower.contains("sans");
    let index = |s: &str| s.find(c);
    const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
    const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const SERIF_LOWER: [f64; 26] = [
        444., 500., 444., 500., 444., 333., 500., 500., 278., 278., 500., 278., 778., 500., 500.,
        500., 500., 333., 389., 278., 500., 500., 722., 500., 500., 444.,
    ];
    const SERIF_UPPER: [f64; 26] = [
        722., 667., 667., 722., 611., 556., 722., 722., 333., 389., 722., 611., 889., 722., 722.,
        556., 722., 667., 556., 611., 722., 722., 944., 722., 722., 611.,
    ];
    const SANS_LOWER: [f64; 26] = [
        556., 556., 500., 556., 556., 278., 556., 556., 222., 222., 500., 222., 833., 556., 556.,
        556., 556., 333., 500., 278., 556., 500., 722., 500., 500., 500.,
    ];
    const SANS_UPPER: [f64; 26] = [
        667., 667., 722., 722., 667., 611., 778., 722., 278., 500., 667., 556., 833., 722., 778.,
        667., 778., 722., 667., 611., 722., 667., 944., 667., 667., 611.,
    ];
    if let Some(i) = index(LOWER) {
        return if sans { SANS_LOWER[i] } else { SERIF_LOWER[i] };
    }
    if let Some(i) = index(UPPER) {
        return if sans { SANS_UPPER[i] } else { SERIF_UPPER[i] };
    }
    match c {
        '0'..='9' => {
            if sans {
                556.0
            } else {
                500.0
            }
        }
        ' ' | '.' | ',' | ':' | ';' | '\'' | '\u{2019}' | '\u{2018}' => {
            if sans {
                278.0
            } else {
                250.0
            }
        }
        '-' | '(' | ')' | '!' => 333.0,
        _ => 500.0,
    }
}

fn type1_builtin_encoding(program: &[u8]) -> Option<Vec<Option<Vec<u8>>>> {
    let end = find(program, b"eexec").unwrap_or(program.len());
    let start = find(&program[..end], b"/Encoding")?;
    let mut lexer = Lexer::new(&program[..end], start + 9);
    let mut table: Vec<Option<Vec<u8>>> = vec![None; 256];
    let mut any = false;
    let mut recent: Vec<Token> = Vec::new();
    while let Some(Ok(token)) = lexer.next_token() {
        match token {
            Token::Keyword(b"StandardEncoding") if !any => return None,
            Token::Keyword(b"put") => {
                if let [
                    ..,
                    Token::Keyword(b"dup"),
                    Token::Int(code),
                    Token::Name(name),
                ] = recent.as_slice()
                    && (0..256).contains(code)
                {
                    table[*code as usize] = Some(name.clone());
                    any = true;
                }
                recent.clear();
            }
            Token::Keyword(b"def") | Token::Keyword(b"readonly") if any => break,
            token => {
                recent.push(token);
                if recent.len() > 8 {
                    recent.remove(0);
                }
            }
        }
    }
    any.then_some(table)
}

fn find(data: &[u8], needle: &[u8]) -> Option<usize> {
    data.windows(needle.len()).position(|w| w == needle)
}

fn numbers<const N: usize>(doc: &Document, dict: &Dict, key: &[u8]) -> Option<[f64; N]> {
    let items = doc.get(dict, key)?.as_array()?;
    let numbers: Vec<f64> = items
        .iter()
        .take(N + 1)
        .filter_map(|o| doc.resolve(o).as_f64())
        .collect();
    numbers.try_into().ok()
}

/// The bitmap fonts of TeX name a glyph by its code: `a65`.
fn names_code(name: &[u8], code: usize) -> bool {
    let letters = name.iter().take_while(|b| b.is_ascii_alphabetic()).count();
    letters > 0
        && std::str::from_utf8(&name[letters..])
            .ok()
            .and_then(|digits| digits.parse().ok())
            == Some(code)
}

/// `own`: the font has an encoding of its own. `glyph_text` does not know all of its glyph names,
/// such as `a71`, and they almost always stand at their own codes.
pub(super) fn apply_differences(
    doc: &Document,
    differences: &[Object],
    own: bool,
    text: &mut [String],
) {
    let mut code: Option<usize> = None;
    for item in differences.iter().take(MAX_DIFFERENCES) {
        match doc.resolve(item) {
            Object::Int(n) => code = usize::try_from(*n).ok(),
            Object::Name(name) => {
                if let Some(c) = code
                    && let Some(slot) = text.get_mut(c)
                {
                    match glyph_text(name) {
                        Some(text) => *slot = text,
                        None if names_code(name, c) || (own && name != b".notdef") => {}
                        None => slot.clear(),
                    }
                }
                code = code.map(|c| c + 1);
            }
            _ => {}
        }
    }
}

/// `values`: the numbers that the array gives for each CID. The first of them is the advance.
fn cid_widths(
    doc: &Document,
    cid_font: &Dict,
    key: &[u8],
    values: usize,
    mut budget: usize,
) -> HashMap<u32, f64> {
    let mut widths = HashMap::new();
    let items = doc
        .get(cid_font, key)
        .and_then(Object::as_array)
        .unwrap_or_default();
    let mut i = 0;
    while i < items.len() && budget > 0 {
        let Some(first) = doc.resolve(&items[i]).as_int() else {
            break;
        };
        match items.get(i + 1).map(|o| doc.resolve(o)) {
            Some(Object::Array(list)) => {
                for (k, w) in list.iter().step_by(values).enumerate() {
                    let Some(cid) = i64::try_from(k)
                        .ok()
                        .and_then(|k| first.checked_add(k))
                        .filter(|&cid| cid <= MAX_CID)
                    else {
                        break;
                    };
                    if budget == 0 {
                        break;
                    }
                    budget -= 1;
                    if cid >= 0
                        && let Some(w) = doc.resolve(w).as_f64()
                    {
                        widths.insert(cid as u32, w);
                    }
                }
                i += 2;
            }
            Some(last) => {
                let (Some(last), Some(w)) = (
                    last.as_int(),
                    items.get(i + 2).and_then(|o| doc.resolve(o).as_f64()),
                ) else {
                    break;
                };
                for cid in first.max(0)..=last.min(MAX_CID) {
                    if budget == 0 {
                        break;
                    }
                    budget -= 1;
                    widths.insert(cid as u32, w);
                }
                i += 2 + values;
            }
            None => break,
        }
    }
    widths
}

type BuiltinEncoding = Vec<Option<Vec<u8>>>;

type CodeTexts = Vec<Option<String>>;

/// By the address of the stream: one value serves one document, which does not change while the
/// value lives.
#[derive(Default)]
pub(super) struct FontStreams {
    cmaps: Mutex<HashMap<usize, Option<Arc<CMap>>>>,
    builtin: Mutex<HashMap<usize, Option<Arc<BuiltinEncoding>>>>,
    truetype: Mutex<HashMap<usize, Option<Arc<CodeTexts>>>>,
}

impl FontStreams {
    fn cached<T: Clone>(
        map: &Mutex<HashMap<usize, T>>,
        stream: &Stream,
        make: impl FnOnce() -> T,
    ) -> T {
        let key = std::ptr::from_ref(stream) as usize;
        if let Some(value) = map.lock().get(&key) {
            return value.clone();
        }
        let value = make();
        map.lock().entry(key).or_insert(value).clone()
    }

    fn cmap(&self, doc: &Document, stream: &Stream) -> Option<Arc<CMap>> {
        Self::cached(&self.cmaps, stream, || {
            doc.decode_stream(stream)
                .ok()
                .map(|data| Arc::new(CMap::parse(&data)))
        })
    }

    fn builtin_encoding(&self, doc: &Document, stream: &Stream) -> Option<Arc<BuiltinEncoding>> {
        Self::cached(&self.builtin, stream, || {
            doc.decode_stream(stream)
                .ok()
                .and_then(|program| type1_builtin_encoding(&program))
                .map(Arc::new)
        })
    }

    fn truetype_texts(&self, doc: &Document, stream: &Stream) -> Option<Arc<CodeTexts>> {
        Self::cached(&self.truetype, stream, || {
            let data = doc.decode_stream(stream).ok()?;
            let tt = super::truetype::TrueType::parse(&data)?;
            Some(Arc::new((0..=255u8).map(|code| tt.text(code)).collect()))
        })
    }
}

impl Font {
    pub fn load(doc: &Document, dict: &Dict) -> Font {
        Font::load_with(doc, dict, &FontStreams::default())
    }

    pub(super) fn load_with(doc: &Document, dict: &Dict, streams: &FontStreams) -> Font {
        let subtype = dict
            .get(b"Subtype")
            .and_then(Object::as_name)
            .unwrap_or_default();
        let base = base_font(doc, dict);
        let descendant = if subtype == b"Type0" {
            doc.get(dict, b"DescendantFonts")
                .and_then(Object::as_array)
                .and_then(|a| a.first())
                .and_then(|d| doc.resolve(d).as_dict())
        } else {
            None
        };
        let descriptor = doc
            .get(descendant.unwrap_or(dict), b"FontDescriptor")
            .and_then(Object::as_dict);
        let (mut bold, mut italic, mut monospace) = style_from_name(&base);
        if let Some(desc) = descriptor {
            let flags = doc
                .get(desc, b"Flags")
                .and_then(Object::as_int)
                .unwrap_or(0);
            monospace |= flags & 1 != 0;
            italic |= flags & 64 != 0;
            bold |= flags & (1 << 18) != 0;
            bold |= doc
                .get(desc, b"FontWeight")
                .and_then(Object::as_f64)
                .is_some_and(|w| w >= 600.0);
            italic |= doc
                .get(desc, b"ItalicAngle")
                .and_then(Object::as_f64)
                .is_some_and(|a| a.abs() >= 5.0);
        }
        let to_unicode = match doc.get(dict, b"ToUnicode") {
            Some(Object::Stream(stream)) => streams.cmap(doc, stream),
            _ => None,
        };
        let face = FontFace {
            name: base.clone(),
            bold,
            italic,
            monospace,
        };
        if let Some(cid_font) = descendant {
            let encoding = match doc.get(dict, b"Encoding") {
                Some(Object::Stream(stream)) => streams.cmap(doc, stream),
                _ => None,
            };
            let vertical = match doc.get(dict, b"Encoding") {
                Some(Object::Name(name)) => names_vertical(name),
                Some(Object::Stream(stream)) => {
                    let mode = doc.get(&stream.dict, b"WMode").and_then(Object::as_int);
                    mode.map_or_else(
                        || encoding.as_ref().is_some_and(|map| map.vertical),
                        |mode| mode == 1,
                    )
                }
                _ => false,
            };
            let (widths, default_width) = if vertical {
                let default = numbers::<2>(doc, cid_font, b"DW2").map_or(-1000.0, |[_, y]| y);
                (
                    cid_widths(doc, cid_font, b"W2", 3, MAX_CID_WIDTH_ASSIGNMENTS),
                    default,
                )
            } else {
                let default = doc.get(cid_font, b"DW").and_then(Object::as_f64);
                (
                    cid_widths(doc, cid_font, b"W", 1, MAX_CID_WIDTH_ASSIGNMENTS),
                    default.unwrap_or(1000.0),
                )
            };
            return Font {
                face,
                vertical,
                kind: Kind::Composite {
                    identity: has_identity_encoding(doc, dict),
                    encoding,
                    widths,
                    default_width,
                },
                to_unicode,
                width_scale: 0.001,
                size_scale: 1.0,
            };
        }

        let matrix = (subtype == b"Type3")
            .then(|| numbers::<6>(doc, dict, b"FontMatrix"))
            .flatten();
        let width_scale = matrix.map_or(0.001, |m| m[0]);
        let (encoding_name, differences) = match doc.get(dict, b"Encoding") {
            Some(Object::Name(name)) => (Some(name.as_slice()), None),
            Some(Object::Dict(encoding)) => (
                doc.get(encoding, b"BaseEncoding").and_then(Object::as_name),
                doc.get(encoding, b"Differences").and_then(Object::as_array),
            ),
            _ => (None, None),
        };
        // A named base encoding wins over the encoding of the font program, so the program is not
        // decoded: it can inflate to hundreds of megabytes.
        let named = is_named_encoding(encoding_name);
        let builtin = descriptor
            .filter(|_| !named)
            .and_then(|d| doc.get(d, b"FontFile"))
            .and_then(|f| match f {
                Object::Stream(s) => streams.builtin_encoding(doc, s),
                _ => None,
            });
        let own = own_encoding(&base).filter(|_| !named);
        let mut text: Vec<String> = match (encoding_name, &builtin, own) {
            (Some(b"WinAnsiEncoding"), ..) => {
                (0..=255u8).map(|b| simple(winansi_char(b))).collect()
            }
            (Some(b"MacRomanEncoding"), ..) => {
                (0..=255u8).map(|b| simple(macroman_char(b))).collect()
            }
            (Some(b"StandardEncoding"), ..) => (0..=255u8).map(standard_text).collect(),
            (_, Some(table), _) => table
                .iter()
                .map(|name| name.as_deref().and_then(glyph_text).unwrap_or_default())
                .collect(),
            (_, None, Some(own)) => (0..=255u8).map(|b| simple(own(b))).collect(),
            _ if subtype == b"TrueType" => (0..=255u8).map(|b| simple(winansi_char(b))).collect(),
            _ => (0..=255u8).map(standard_text).collect(),
        };
        // A symbolic TrueType font without an encoding maps its codes through its own `cmap`.
        let flags = descriptor
            .and_then(|d| doc.get(d, b"Flags"))
            .and_then(Object::as_int)
            .unwrap_or(0);
        if subtype == b"TrueType"
            && flags & 4 != 0
            && encoding_name.is_none()
            && differences.is_none()
            && let Some(Object::Stream(program)) = descriptor.and_then(|d| doc.get(d, b"FontFile2"))
            && let Some(texts) = streams.truetype_texts(doc, program)
        {
            for (slot, t) in text.iter_mut().zip(texts.iter()) {
                if let Some(t) = t {
                    slot.clone_from(t);
                }
            }
        }
        apply_differences(
            doc,
            differences.unwrap_or_default(),
            own.is_some(),
            &mut text,
        );
        let first = doc
            .get(dict, b"FirstChar")
            .and_then(Object::as_int)
            .unwrap_or(0);
        let missing = descriptor
            .and_then(|d| doc.get(d, b"MissingWidth"))
            .and_then(Object::as_f64);
        let mut widths = vec![missing.unwrap_or(0.0); 256];
        match doc.get(dict, b"Widths").and_then(Object::as_array) {
            Some(list) => {
                for (k, w) in list.iter().enumerate() {
                    let Some(code) = i64::try_from(k)
                        .ok()
                        .and_then(|k| first.checked_add(k))
                        .filter(|&code| code < 256)
                    else {
                        break;
                    };
                    if code >= 0
                        && let Some(w) = doc.resolve(w).as_f64()
                    {
                        widths[code as usize] = w;
                    }
                }
            }
            None if subtype != b"Type3" => {
                for (code, w) in widths.iter_mut().enumerate() {
                    let c = text[code].chars().next().unwrap_or(' ');
                    *w = standard_width(&base, c);
                }
            }
            None => {}
        }
        let size_scale = matrix.map_or(1.0, |m| {
            let bbox = numbers::<4>(doc, dict, b"FontBBox").unwrap_or_default();
            let height = ((bbox[3] - bbox[1]) * m[3]).abs();
            let widest = widths.iter().fold(0.0, |a: f64, w| a.max((w * m[0]).abs()));
            let em = height.max(widest);
            if em.is_finite() && em > MAX_GLYPH_EMS {
                em
            } else {
                1.0
            }
        });
        if let Some(map) = &to_unicode {
            for (code, t) in text.iter_mut().enumerate() {
                if let Some(mapped) = map.lookup(&[code as u8]) {
                    *t = mapped;
                }
            }
        }
        Font {
            face,
            vertical: false,
            kind: Kind::Simple { text, widths },
            to_unicode,
            width_scale,
            size_scale,
        }
    }

    #[cfg(test)]
    pub fn decode(&self, bytes: &[u8]) -> Vec<CodeChar<'_>> {
        let mut out = Vec::with_capacity(bytes.len());
        self.each_code(bytes, |c| out.push(c));
        out
    }

    pub fn each_code<'a>(&'a self, bytes: &[u8], mut f: impl FnMut(CodeChar<'a>)) {
        match &self.kind {
            Kind::Simple { text, widths } => {
                for &b in bytes {
                    f(CodeChar {
                        text: std::borrow::Cow::Borrowed(&text[usize::from(b)]),
                        width: widths[usize::from(b)] * self.width_scale,
                        word_space: b == 32,
                    });
                }
            }
            Kind::Composite {
                identity,
                encoding,
                widths,
                default_width,
            } => {
                let lengths = encoding.as_deref().or(self.to_unicode.as_deref());
                let mut i = 0;
                while i < bytes.len() {
                    let len = lengths
                        .filter(|_| !identity)
                        .and_then(|m| m.code_length(&bytes[i..]))
                        .unwrap_or(2)
                        .min(bytes.len() - i);
                    let code = &bytes[i..i + len];
                    let value = code.iter().fold(0u32, |acc, &b| acc << 8 | u32::from(b));
                    let cid = encoding
                        .as_deref()
                        .and_then(|e| e.cid(code))
                        .unwrap_or(value);
                    let text = self
                        .to_unicode
                        .as_ref()
                        .and_then(|m| composite_text(m, code, *identity))
                        .unwrap_or_default();
                    f(CodeChar {
                        text,
                        width: widths.get(&cid).copied().unwrap_or(*default_width)
                            * self.width_scale,
                        word_space: len == 1 && code[0] == 32,
                    });
                    i += len.max(1);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "font_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "font_cid_width_limits_tests.rs"]
mod font_cid_width_limits_tests;

#[cfg(test)]
#[path = "font_name_and_differences_limits_tests.rs"]
mod font_name_and_differences_limits_tests;
