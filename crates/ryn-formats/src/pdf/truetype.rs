//! Reads what text extraction needs from an embedded TrueType font program
//! (`FontFile2`): the glyph of each character code (the `cmap` table) and the name or
//! the Unicode value of each glyph (the `post` table, or a Unicode `cmap` subtable).
//!
//! A symbolic TrueType font without a `ToUnicode` CMap maps its codes only through its
//! own `cmap`; the glyph names then give the text.

use std::collections::HashMap;

use ryn_parse::bytes::{be_u16, be_u32};

/// The glyph names of the standard Macintosh order (TrueType `post` table, formats 1.0
/// and 2.0).
// Not UI text: the names of glyphs of PDF fonts, data of the file format.
const MAC_NAMES: [&str; 258] = [
    ".notdef",
    ".null",
    "nonmarkingreturn",
    "space",
    "exclam",
    "quotedbl",
    "numbersign",
    "dollar",
    "percent",
    "ampersand",
    "quotesingle",
    "parenleft",
    "parenright",
    "asterisk",
    "plus",
    "comma",
    "hyphen",
    "period",
    "slash",
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "colon",
    "semicolon",
    "less",
    "equal",
    "greater",
    "question",
    "at",
    "A",
    "B",
    "C",
    "D",
    "E",
    "F",
    "G",
    "H",
    "I",
    "J",
    "K",
    "L",
    "M",
    "N",
    "O",
    "P",
    "Q",
    "R",
    "S",
    "T",
    "U",
    "V",
    "W",
    "X",
    "Y",
    "Z",
    "bracketleft",
    "backslash",
    "bracketright",
    "asciicircum",
    "underscore",
    "grave",
    "a",
    "b",
    "c",
    "d",
    "e",
    "f",
    "g",
    "h",
    "i",
    "j",
    "k",
    "l",
    "m",
    "n",
    "o",
    "p",
    "q",
    "r",
    "s",
    "t",
    "u",
    "v",
    "w",
    "x",
    "y",
    "z",
    "braceleft",
    "bar",
    "braceright",
    "asciitilde",
    "Adieresis",
    "Aring",
    "Ccedilla",
    "Eacute",
    "Ntilde",
    "Odieresis",
    "Udieresis",
    "aacute",
    "agrave",
    "acircumflex",
    "adieresis",
    "atilde",
    "aring",
    "ccedilla",
    "eacute",
    "egrave",
    "ecircumflex",
    "edieresis",
    "iacute",
    "igrave",
    "icircumflex",
    "idieresis",
    "ntilde",
    "oacute",
    "ograve",
    "ocircumflex",
    "odieresis",
    "otilde",
    "uacute",
    "ugrave",
    "ucircumflex",
    "udieresis",
    "dagger",
    "degree",
    "cent",
    "sterling",
    "section",
    "bullet",
    "paragraph",
    "germandbls",
    "registered",
    "copyright",
    "trademark",
    "acute",
    "dieresis",
    "notequal",
    "AE",
    "Oslash",
    "infinity",
    "plusminus",
    "lessequal",
    "greaterequal",
    "yen",
    "mu",
    "partialdiff",
    "summation",
    "product",
    "pi",
    "integral",
    "ordfeminine",
    "ordmasculine",
    "Omega",
    "ae",
    "oslash",
    "questiondown",
    "exclamdown",
    "logicalnot",
    "radical",
    "florin",
    "approxequal",
    "Delta",
    "guillemotleft",
    "guillemotright",
    "ellipsis",
    "nonbreakingspace",
    "Agrave",
    "Atilde",
    "Otilde",
    "OE",
    "oe",
    "endash",
    "emdash",
    "quotedblleft",
    "quotedblright",
    "quoteleft",
    "quoteright",
    "divide",
    "lozenge",
    "ydieresis",
    "Ydieresis",
    "fraction",
    "currency",
    "guilsinglleft",
    "guilsinglright",
    "fi",
    "fl",
    "daggerdbl",
    "periodcentered",
    "quotesinglbase",
    "quotedblbase",
    "perthousand",
    "Acircumflex",
    "Ecircumflex",
    "Aacute",
    "Edieresis",
    "Egrave",
    "Iacute",
    "Icircumflex",
    "Idieresis",
    "Igrave",
    "Oacute",
    "Ocircumflex",
    "apple",
    "Ograve",
    "Uacute",
    "Ucircumflex",
    "Ugrave",
    "dotlessi",
    "circumflex",
    "tilde",
    "macron",
    "breve",
    "dotaccent",
    "ring",
    "cedilla",
    "hungarumlaut",
    "ogonek",
    "caron",
    "Lslash",
    "lslash",
    "Scaron",
    "scaron",
    "Zcaron",
    "zcaron",
    "brokenbar",
    "Eth",
    "eth",
    "Yacute",
    "yacute",
    "Thorn",
    "thorn",
    "minus",
    "multiply",
    "onesuperior",
    "twosuperior",
    "threesuperior",
    "onehalf",
    "onequarter",
    "threequarters",
    "franc",
    "Gbreve",
    "gbreve",
    "Idotaccent",
    "Scedilla",
    "scedilla",
    "Cacute",
    "cacute",
    "Ccaron",
    "ccaron",
    "dcroat",
];

fn tables(data: &[u8]) -> HashMap<[u8; 4], &[u8]> {
    let mut out = HashMap::new();
    let count = be_u16(data, 4).unwrap_or(0) as usize;
    for i in 0..count.min(64) {
        let at = 12 + 16 * i;
        let (Some(tag), Some(offset), Some(length)) = (
            data.get(at..at + 4),
            be_u32(data, at + 8),
            be_u32(data, at + 12),
        ) else {
            break;
        };
        let (offset, length) = (offset as usize, length as usize);
        if let Some(table) = data.get(offset..offset.saturating_add(length)) {
            out.insert([tag[0], tag[1], tag[2], tag[3]], table);
        }
    }
    out
}

/// The largest number of character codes that the `cmap` subtables of one font
/// program can map, in all its subtables together. A font maps each code once in each
/// subtable: a format 4 subtable maps at most 65,536 codes, and a format 12 subtable
/// maps at most the 0x110000 codes of Unicode. A real font maps far fewer. Without a
/// limit, overlapping segments or groups make a small table map billions of codes
/// (docs/security.md).
const MAX_CMAP_CODES: usize = 0x20_0000;

/// The last Unicode code point. A code above it gives no text.
const LAST_UNICODE: u32 = 0x10_FFFF;

/// A `cmap` subtable as a map from character codes to glyphs. Each code that the
/// subtable maps takes one from `budget`; when the budget runs out, the subtable maps
/// no more codes.
fn subtable(table: &[u8], at: usize, budget: &mut usize) -> HashMap<u32, u16> {
    let mut out = HashMap::new();
    let Some(format) = be_u16(table, at) else {
        return out;
    };
    match format {
        0 => {
            for code in 0..256u32 {
                if let Some(&g) = table.get(at + 6 + code as usize) {
                    out.insert(code, u16::from(g));
                }
            }
        }
        4 => {
            let segments = be_u16(table, at + 6).unwrap_or(0) as usize / 2;
            let ends = at + 14;
            let starts = ends + 2 * segments + 2;
            let deltas = starts + 2 * segments;
            let offsets = deltas + 2 * segments;
            for s in 0..segments {
                let (Some(end), Some(start), Some(delta), Some(range)) = (
                    be_u16(table, ends + 2 * s),
                    be_u16(table, starts + 2 * s),
                    be_u16(table, deltas + 2 * s),
                    be_u16(table, offsets + 2 * s),
                ) else {
                    break;
                };
                if start > end || end == 0xFFFF && start == 0xFFFF {
                    continue;
                }
                for code in start..=end {
                    if *budget == 0 {
                        return out;
                    }
                    *budget -= 1;
                    let glyph = if range == 0 {
                        code.wrapping_add(delta)
                    } else {
                        let at = offsets + 2 * s + range as usize + 2 * (code - start) as usize;
                        match be_u16(table, at) {
                            Some(0) | None => 0,
                            Some(g) => g.wrapping_add(delta),
                        }
                    };
                    if glyph != 0 {
                        out.insert(u32::from(code), glyph);
                    }
                }
            }
        }
        6 => {
            let first = be_u16(table, at + 6).unwrap_or(0) as u32;
            let count = be_u16(table, at + 8).unwrap_or(0) as u32;
            for i in 0..count {
                if *budget == 0 {
                    return out;
                }
                *budget -= 1;
                if let Some(g) = be_u16(table, at + 10 + 2 * i as usize) {
                    out.insert(first + i, g);
                }
            }
        }
        12 => {
            let groups = be_u32(table, at + 12).unwrap_or(0) as usize;
            for i in 0..groups.min(65536) {
                let g = at + 16 + 12 * i;
                let (Some(start), Some(end), Some(glyph)) =
                    (be_u32(table, g), be_u32(table, g + 4), be_u32(table, g + 8))
                else {
                    break;
                };
                if end < start || end - start > 0x10000 || start > LAST_UNICODE {
                    continue;
                }
                for code in start..=end.min(LAST_UNICODE) {
                    if *budget == 0 {
                        return out;
                    }
                    *budget -= 1;
                    // A glyph index has 16 bits. A code whose glyph is past them has no glyph.
                    if let Some(index) = glyph
                        .checked_add(code - start)
                        .and_then(|sum| u16::try_from(sum).ok())
                    {
                        out.insert(code, index);
                    }
                }
            }
        }
        _ => {}
    }
    out
}

/// What a TrueType font program says about the text of its one-byte codes.
pub struct TrueType {
    /// The glyph of each code (0 to 255), from the symbolic or the Macintosh `cmap`.
    pub glyphs: HashMap<u8, u16>,
    /// The glyph names of the `post` table, by glyph.
    pub names: Vec<String>,
    /// The Unicode value of each glyph, from a Unicode `cmap` subtable.
    pub unicode: HashMap<u16, char>,
}

impl TrueType {
    pub fn parse(data: &[u8]) -> Option<TrueType> {
        let tables = tables(data);
        let cmap = tables.get(b"cmap")?;
        // The last symbolic and the last Macintosh record decide. The Unicode records
        // add their glyphs in order, and a record that repeats the subtable of an
        // earlier one adds nothing, so each subtable is read once.
        let mut symbol_at = None;
        let mut mac_at = None;
        let mut unicode_at: Vec<u32> = Vec::new();
        let count = be_u16(cmap, 2)? as usize;
        for i in 0..count.min(64) {
            let at = 4 + 8 * i;
            let (Some(platform), Some(encoding), Some(offset)) =
                (be_u16(cmap, at), be_u16(cmap, at + 2), be_u32(cmap, at + 4))
            else {
                break;
            };
            match (platform, encoding) {
                (3, 0) => symbol_at = Some(offset),
                (1, 0) => mac_at = Some(offset),
                (3, 1) | (3, 10) | (0, _) if !unicode_at.contains(&offset) => {
                    unicode_at.push(offset);
                }
                _ => {}
            }
        }
        let mut budget = MAX_CMAP_CODES;
        let symbol = symbol_at.map(|offset| subtable(cmap, offset as usize, &mut budget));
        let mac = mac_at.map(|offset| subtable(cmap, offset as usize, &mut budget));
        let mut unicode = HashMap::new();
        for offset in unicode_at {
            for (code, glyph) in subtable(cmap, offset as usize, &mut budget) {
                if let Some(c) = char::from_u32(code) {
                    unicode.entry(glyph).or_insert(c);
                }
            }
        }
        let mut glyphs = HashMap::new();
        for code in 0..=255u8 {
            let glyph = symbol
                .as_ref()
                .and_then(|m| {
                    m.get(&(0xF000 + u32::from(code)))
                        .or_else(|| m.get(&u32::from(code)))
                })
                .or_else(|| mac.as_ref().and_then(|m| m.get(&u32::from(code))));
            if let Some(&g) = glyph {
                glyphs.insert(code, g);
            }
        }
        let names = tables
            .get(b"post")
            .map(|post| post_names(post))
            .unwrap_or_default();
        Some(TrueType {
            glyphs,
            names,
            unicode,
        })
    }

    /// The text of a code: the Unicode value of its glyph, else its glyph name.
    pub fn text(&self, code: u8) -> Option<String> {
        let glyph = *self.glyphs.get(&code)?;
        if let Some(c) = self.unicode.get(&glyph) {
            return Some(c.to_string());
        }
        let name = self.names.get(glyph as usize)?;
        super::encoding::glyph_text(name.as_bytes())
    }
}

/// The glyph names of a `post` table of format 1.0 or 2.0.
fn post_names(post: &[u8]) -> Vec<String> {
    match be_u32(post, 0) {
        Some(0x0001_0000) => MAC_NAMES.iter().map(|s| (*s).to_owned()).collect(),
        Some(0x0002_0000) => {
            let count = be_u16(post, 32).unwrap_or(0) as usize;
            let indexes: Vec<u16> = (0..count)
                .filter_map(|i| be_u16(post, 34 + 2 * i))
                .collect();
            let mut strings = Vec::new();
            let mut at = 34 + 2 * count;
            while let Some(&len) = post.get(at) {
                let Some(bytes) = post.get(at + 1..at + 1 + len as usize) else {
                    break;
                };
                strings.push(String::from_utf8_lossy(bytes).into_owned());
                at += 1 + len as usize;
            }
            indexes
                .iter()
                .map(|&i| {
                    let i = i as usize;
                    if i < 258 {
                        MAC_NAMES[i].to_owned()
                    } else {
                        strings.get(i - 258).cloned().unwrap_or_default()
                    }
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
#[path = "truetype_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "truetype_format_12_limits_tests.rs"]
mod truetype_format_12_limits_tests;

#[cfg(test)]
#[path = "truetype_format_4_time_tests.rs"]
mod truetype_format_4_time_tests;

#[cfg(test)]
#[path = "truetype_format_12_glyph_range_tests.rs"]
mod truetype_format_12_glyph_range_tests;
