use std::collections::HashMap;

use ryn_parse::bytes::{be_u16, be_u32};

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

/// The codes that all `cmap` subtables of one font program can map together. Overlapping segments
/// make a small table map billions of codes.
const MAX_CMAP_CODES: usize = 0x20_0000;

const LAST_UNICODE: u32 = 0x10_FFFF;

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

pub struct TrueType {
    pub glyphs: HashMap<u8, u16>,
    pub names: Vec<String>,
    pub unicode: HashMap<u16, char>,
}

impl TrueType {
    pub fn parse(data: &[u8]) -> Option<TrueType> {
        TrueType::parse_within(data, MAX_CMAP_CODES)
    }

    fn parse_within(data: &[u8], mut budget: usize) -> Option<TrueType> {
        let tables = tables(data);
        let cmap = tables.get(b"cmap")?;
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
        let symbol = symbol_at.map(|offset| subtable(cmap, offset as usize, &mut budget));
        let mac = mac_at.map(|offset| subtable(cmap, offset as usize, &mut budget));
        let mut unicode = HashMap::new();
        for offset in unicode_at {
            let mut codes: Vec<(u32, u16)> = subtable(cmap, offset as usize, &mut budget)
                .into_iter()
                .collect();
            // The converter removes U+00AD, which often has the glyph of the hyphen: the lower code wins.
            codes.sort_unstable();
            for (code, glyph) in codes {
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

    pub fn text(&self, code: u8) -> Option<String> {
        let glyph = *self.glyphs.get(&code)?;
        if let Some(c) = self.unicode.get(&glyph) {
            return Some(c.to_string());
        }
        let name = self.names.get(glyph as usize)?;
        super::encoding::glyph_text(name.as_bytes())
    }
}

fn post_names(post: &[u8]) -> Vec<String> {
    match be_u32(post, 0) {
        Some(0x0001_0000) => MAC_NAMES.iter().map(|s| (*s).to_owned()).collect(),
        Some(0x0002_0000) => {
            let count = be_u16(post, 32).unwrap_or(0) as usize;
            let indexes: Vec<u16> = (0..count)
                .filter_map(|i| be_u16(post, 34 + 2 * i))
                .collect();
            let named = indexes
                .iter()
                .max()
                .map_or(0, |&last| (last as usize + 1).saturating_sub(258));
            let mut strings = Vec::new();
            let mut at = 34 + 2 * count;
            while strings.len() < named
                && let Some(&len) = post.get(at)
            {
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

#[cfg(test)]
#[path = "truetype_shared_glyph_tests.rs"]
mod truetype_shared_glyph_tests;
