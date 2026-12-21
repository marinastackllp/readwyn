//! Fonts for layout: the text and the advance width of each character code, and the
//! style of the font (bold, italic, monospace).

use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::Mutex;

use super::cmap::CMap;
use super::document::Document;
use super::encoding::{glyph_text, macroman_char, standard_text, winansi_char};
use super::object::{Dict, Lexer, Object, Stream, Token};

/// The largest CID (the limit that the PDF reference gives for a CID, as for the codes
/// of a two-byte `Identity-H` encoding). The `W` array of a CIDFont gives no width for a
/// larger CID, so the width table of a font has at most 65,536 entries (`docs/security.md`).
const MAX_CID: i64 = 65_535;

/// The number of CIDs that the `W` array of one CIDFont can name, counted with repeats.
/// A real font names each of its CIDs once, at most 65,536; this is 16 times that. The
/// rest of a longer array is ignored, and its CIDs get the default width
/// (`docs/security.md`).
const MAX_CID_WIDTH_ASSIGNMENTS: usize = 16 * 65_536;

/// The most bytes of a `BaseFont` name that a font keeps: 256. ISO 32000 limits a name
/// to 127 bytes. The text of a page compares the faces of the fonts of two glyphs, so a
/// name of some megabytes made each glyph compare them (`docs/security.md`).
const MAX_FONT_NAME: usize = 256;

/// The most entries of a `Differences` array that a simple font reads: 1,024. A real
/// array has at most 256 names and some codes. Many fonts can share one encoding
/// dictionary, and each font reads its array: 20,000 fonts that shared an array of
/// 4,000,000 entries took 8 x 10^10 steps (`docs/security.md`).
pub(super) const MAX_DIFFERENCES: usize = 1024;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FontFace {
    /// The base font name without a subset prefix (`ABCDEF+`).
    pub name: String,
    pub bold: bool,
    pub italic: bool,
    pub monospace: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CodeChar<'a> {
    pub text: std::borrow::Cow<'a, str>,
    /// The advance width in text space, for a font size of 1.
    pub width: f64,
    /// A one-byte code 32: word spacing (`Tw`) applies to it.
    pub word_space: bool,
}

enum Kind {
    Simple {
        text: Vec<String>,
        /// The width of each code in glyph space.
        widths: Vec<f64>,
    },
    Composite {
        encoding: Option<Arc<CMap>>,
        /// Widths in glyph space by CID.
        widths: HashMap<u32, f64>,
        default_width: f64,
    },
}

pub struct Font {
    pub face: FontFace,
    kind: Kind,
    to_unicode: Option<Arc<CMap>>,
    /// Glyph space to text space, horizontally: 1/1000, or the `FontMatrix` of a Type3
    /// font.
    width_scale: f64,
    /// The height of the font's em in text space, for a font size of 1. It is 1, except
    /// for a Type3 font with an unusual `FontMatrix`.
    pub size_scale: f64,
}

impl Default for Font {
    fn default() -> Font {
        Font {
            face: FontFace::default(),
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

/// Removes a subset prefix: six capital letters and `+`.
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

/// The style of a font from its name. TeX font names (`cmbx10`, `cmti10`) have their
/// own conventions.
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
    // The style suffix after the last hyphen, for example `BoldIt` of `MinionPro-BoldIt`.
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

/// Approximate widths (in thousandths of an em) of the ASCII characters of the
/// standard fonts without embedded metrics: a serif font and a sans-serif font.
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

/// Reads the built-in encoding of an embedded Type1 font program (`FontFile`): the
/// `dup <code> /<name> put` entries of its clear-text part. Returns `None` if the program
/// uses StandardEncoding or has no encoding.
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

/// The built-in encoding of a Type1 font program: the glyph name of each code.
type BuiltinEncoding = Vec<Option<Vec<u8>>>;

/// The text of each one-byte code that the `cmap` of a TrueType program gives.
type CodeTexts = Vec<Option<String>>;

/// What the fonts of one document read from their streams, by the address of the stream
/// in the document: the CMaps (`ToUnicode` and the encoding of a composite font), the
/// built-in encoding of a Type1 program (`FontFile`), and the text of each code of a
/// symbolic TrueType program (`FontFile2`). Many font dictionaries can name one stream,
/// and a stream can decode to hundreds of megabytes, so each stream decodes and parses
/// once in the document, also when it fails (`docs/security.md`). One value serves one
/// document, and the document does not change while the value lives, so an address
/// names one stream.
#[derive(Default)]
pub(super) struct FontStreams {
    cmaps: Mutex<HashMap<usize, Option<Arc<CMap>>>>,
    builtin: Mutex<HashMap<usize, Option<Arc<BuiltinEncoding>>>>,
    truetype: Mutex<HashMap<usize, Option<Arc<CodeTexts>>>>,
}

impl FontStreams {
    /// The value of `stream` in `map`, made by `make` if the map has none. Another
    /// thread can make the same value at the same time: the first copy stays.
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

    /// The CMap of a `ToUnicode` or an `Encoding` stream.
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

    /// The text of each one-byte code of a TrueType program, through its `cmap`.
    fn truetype_texts(&self, doc: &Document, stream: &Stream) -> Option<Arc<CodeTexts>> {
        Self::cached(&self.truetype, stream, || {
            let data = doc.decode_stream(stream).ok()?;
            let tt = super::truetype::TrueType::parse(&data)?;
            Some(Arc::new((0..=255u8).map(|code| tt.text(code)).collect()))
        })
    }
}

impl Font {
    /// Loads a font. Each load reads the streams of the font again: the fonts of a
    /// document use `Font::load_with` with one `FontStreams`.
    pub fn load(doc: &Document, dict: &Dict) -> Font {
        Font::load_with(doc, dict, &FontStreams::default())
    }

    /// Loads a font, with the streams that the other fonts of the document read so far
    /// in `streams`.
    pub(super) fn load_with(doc: &Document, dict: &Dict, streams: &FontStreams) -> Font {
        let subtype = dict
            .get(b"Subtype")
            .and_then(Object::as_name)
            .unwrap_or_default();
        let base = doc
            .get(dict, b"BaseFont")
            .and_then(Object::as_name)
            .map(|n| {
                let n = &n[..n.len().min(MAX_FONT_NAME)];
                strip_subset(&String::from_utf8_lossy(n)).to_owned()
            })
            .unwrap_or_default();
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
            let default_width = doc
                .get(cid_font, b"DW")
                .and_then(Object::as_f64)
                .unwrap_or(1000.0);
            let mut widths = HashMap::new();
            let items = doc
                .get(cid_font, b"W")
                .and_then(Object::as_array)
                .unwrap_or_default();
            // Each CID that the `W` array names costs one unit of this budget, also a CID
            // that an earlier entry already named. A file can repeat one range, or one
            // reference to a long list, many times.
            let mut budget = MAX_CID_WIDTH_ASSIGNMENTS;
            let mut i = 0;
            while i < items.len() && budget > 0 {
                let Some(first) = doc.resolve(&items[i]).as_int() else {
                    break;
                };
                match items.get(i + 1).map(|o| doc.resolve(o)) {
                    Some(Object::Array(list)) => {
                        for (k, w) in list.iter().enumerate() {
                            // A CID past the largest CID ends the list: the later CIDs
                            // are larger still.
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
                        // Only the CIDs from 0 to `MAX_CID` of the range: at most 65,536.
                        for cid in first.max(0)..=last.min(MAX_CID) {
                            if budget == 0 {
                                break;
                            }
                            budget -= 1;
                            widths.insert(cid as u32, w);
                        }
                        i += 3;
                    }
                    None => break,
                }
            }
            return Font {
                face,
                kind: Kind::Composite {
                    encoding,
                    widths,
                    default_width,
                },
                to_unicode,
                width_scale: 0.001,
                size_scale: 1.0,
            };
        }

        let mut width_scale = 0.001;
        let mut size_scale = 1.0;
        if subtype == b"Type3"
            && let Some(matrix) = doc.get(dict, b"FontMatrix").and_then(Object::as_array)
        {
            let m: Vec<f64> = matrix
                .iter()
                .filter_map(|o| doc.resolve(o).as_f64())
                .collect();
            if m.len() == 6 {
                width_scale = m[0];
                size_scale = (m[3] * 1000.0).abs();
                if !(size_scale.is_finite() && size_scale > 0.0) {
                    size_scale = 1.0;
                }
            }
        }
        let (encoding_name, differences) = match doc.get(dict, b"Encoding") {
            Some(Object::Name(name)) => (Some(name.as_slice()), None),
            Some(Object::Dict(encoding)) => (
                doc.get(encoding, b"BaseEncoding").and_then(Object::as_name),
                doc.get(encoding, b"Differences").and_then(Object::as_array),
            ),
            _ => (None, None),
        };
        // A named base encoding wins over the built-in encoding of the font program, so
        // the program is decoded only when no such name is given. A program can inflate
        // to hundreds of megabytes.
        let named = matches!(
            encoding_name,
            Some(b"WinAnsiEncoding" | b"MacRomanEncoding" | b"StandardEncoding")
        );
        let builtin = descriptor
            .filter(|_| !named)
            .and_then(|d| doc.get(d, b"FontFile"))
            .and_then(|f| match f {
                Object::Stream(s) => streams.builtin_encoding(doc, s),
                _ => None,
            });
        let mut text: Vec<String> = match (encoding_name, &builtin) {
            (Some(b"WinAnsiEncoding"), _) => (0..=255u8).map(|b| simple(winansi_char(b))).collect(),
            (Some(b"MacRomanEncoding"), _) => {
                (0..=255u8).map(|b| simple(macroman_char(b))).collect()
            }
            (Some(b"StandardEncoding"), _) => (0..=255u8).map(standard_text).collect(),
            (_, Some(table)) => table
                .iter()
                .map(|name| name.as_deref().and_then(glyph_text).unwrap_or_default())
                .collect(),
            _ if subtype == b"TrueType" => (0..=255u8).map(|b| simple(winansi_char(b))).collect(),
            _ => (0..=255u8).map(standard_text).collect(),
        };
        // A symbolic TrueType font without an encoding maps its codes through its own
        // `cmap`: the glyph names (or a Unicode `cmap`) of the program give the text.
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
        let mut code: Option<usize> = None;
        for item in differences.unwrap_or_default().iter().take(MAX_DIFFERENCES) {
            match doc.resolve(item) {
                Object::Int(n) => code = usize::try_from(*n).ok(),
                Object::Name(name) => {
                    if let Some(c) = code.filter(|&c| c < 256) {
                        text[c] = glyph_text(name).unwrap_or_default();
                    }
                    code = code.map(|c| c + 1);
                }
                _ => {}
            }
        }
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
                    // A code past 255 ends the list: the later codes are larger still.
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
        // The text of each code, with the `ToUnicode` CMap applied once here.
        if let Some(map) = &to_unicode {
            for (code, t) in text.iter_mut().enumerate() {
                // `text` has one entry for each of the 256 one-byte codes.
                if let Some(mapped) = map.lookup(&[code as u8]) {
                    *t = mapped;
                }
            }
        }
        Font {
            face,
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
                encoding,
                widths,
                default_width,
            } => {
                let lengths = encoding.as_deref().or(self.to_unicode.as_deref());
                let mut i = 0;
                while i < bytes.len() {
                    let len = lengths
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
                        .and_then(|m| m.lookup_ref(code))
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
