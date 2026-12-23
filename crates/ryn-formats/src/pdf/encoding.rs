use crate::meta::decode_cp1252;
use ryn_parse::entities;
use skrifa::raw::ps::agl;

pub fn decode_text_string(bytes: &[u8]) -> String {
    let utf16 = |rest: &[u8], big_endian: bool| -> String {
        let units: Vec<u16> = rest
            .chunks_exact(2)
            .map(|p| {
                if big_endian {
                    u16::from_be_bytes([p[0], p[1]])
                } else {
                    u16::from_le_bytes([p[0], p[1]])
                }
            })
            .collect();
        char::decode_utf16(without_language_escapes(&units, 0x1B, 1))
            .map(|c| c.unwrap_or('\u{FFFD}'))
            .collect()
    };
    let text = if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        utf16(rest, true)
    } else if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        utf16(rest, false)
    } else if let Some(rest) = ryn_parse::bytes::after_utf8_bom(bytes) {
        let rest = without_language_escapes(rest, 0x1B, 2);
        String::from_utf8_lossy(&rest).into_owned()
    } else {
        bytes.iter().filter_map(|&b| pdfdoc_char(b)).collect()
    };
    text.replace('\0', "")
}

fn without_language_escapes<T: Copy + PartialEq>(units: &[T], escape: T, code: usize) -> Vec<T> {
    let mut out = Vec::with_capacity(units.len());
    let mut i = 0;
    while let Some(&unit) = units.get(i) {
        if unit == escape {
            let escape_len = [code, 2 * code].into_iter().find(|&len| {
                units
                    .get(i + 1..i + 1 + len)
                    .is_some_and(|inner| !inner.contains(&escape))
                    && units.get(i + 1 + len) == Some(&escape)
            });
            if let Some(len) = escape_len {
                i += len + 2;
                continue;
            }
        }
        out.push(unit);
        i += 1;
    }
    out
}

pub fn pdfdoc_char(b: u8) -> Option<char> {
    const LOW: [char; 8] = [
        '\u{2D8}', '\u{2C7}', '\u{2C6}', '\u{2D9}', '\u{2DD}', '\u{2DB}', '\u{2DA}', '\u{2DC}',
    ];
    const HIGH: [char; 31] = [
        '\u{2022}', '\u{2020}', '\u{2021}', '\u{2026}', '\u{2014}', '\u{2013}', '\u{192}',
        '\u{2044}', '\u{2039}', '\u{203A}', '\u{2212}', '\u{2030}', '\u{201E}', '\u{201C}',
        '\u{201D}', '\u{2018}', '\u{2019}', '\u{201A}', '\u{2122}', '\u{FB01}', '\u{FB02}',
        '\u{141}', '\u{152}', '\u{160}', '\u{178}', '\u{17D}', '\u{131}', '\u{142}', '\u{153}',
        '\u{161}', '\u{17E}',
    ];
    match b {
        0x18..=0x1F => Some(LOW[usize::from(b - 0x18)]),
        0x80..=0x9E => Some(HIGH[usize::from(b - 0x80)]),
        0x9F | 0xAD => None,
        0xA0 => Some('\u{20AC}'),
        _ => Some(char::from(b)),
    }
}

pub fn winansi_char(b: u8) -> char {
    decode_cp1252(&[b]).chars().next().unwrap_or('\u{FFFD}')
}

pub fn macroman_char(b: u8) -> char {
    const HIGH: &str = "ÄÅÇÉÑÖÜáàâäãåçéèêëíìîïñóòôöõúùûü†°¢£§•¶ß®©™´¨≠ÆØ∞±≤≥¥µ∂∑∏π∫ªºΩæø\
¿¡¬√ƒ≈∆«»…\u{A0}ÀÃÕŒœ–—“”‘’÷◊ÿŸ⁄€‹›ﬁﬂ‡·‚„‰ÂÊÁËÈÍÎÏÌÓÔ\u{F8FF}ÒÚÛÙıˆ˜¯˘˙˚¸˝˛ˇ";
    if b < 0x80 {
        char::from(b)
    } else {
        HIGH.chars()
            .nth(usize::from(b - 0x80))
            .unwrap_or('\u{FFFD}')
    }
}

// Not UI text: the names of glyphs of PDF fonts, data of the file format.
const STANDARD_HIGH: [&str; 95] = [
    "exclamdown",
    "cent",
    "sterling",
    "fraction",
    "yen",
    "florin",
    "section",
    "currency",
    "quotesingle",
    "quotedblleft",
    "guillemotleft",
    "guilsinglleft",
    "guilsinglright",
    "fi",
    "fl",
    "",
    "endash",
    "dagger",
    "daggerdbl",
    "periodcentered",
    "",
    "paragraph",
    "bullet",
    "quotesinglbase",
    "quotedblbase",
    "quotedblright",
    "guillemotright",
    "ellipsis",
    "perthousand",
    "",
    "questiondown",
    "",
    "grave",
    "acute",
    "circumflex",
    "tilde",
    "macron",
    "breve",
    "dotaccent",
    "dieresis",
    "",
    "ring",
    "cedilla",
    "",
    "hungarumlaut",
    "ogonek",
    "caron",
    "emdash",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "AE",
    "",
    "ordfeminine",
    "",
    "",
    "",
    "",
    "Lslash",
    "Oslash",
    "OE",
    "ordmasculine",
    "",
    "",
    "",
    "",
    "",
    "ae",
    "",
    "",
    "",
    "dotlessi",
    "",
    "",
    "lslash",
    "oslash",
    "oe",
    "germandbls",
    "",
    "",
    "",
    "",
];

pub fn standard_text(b: u8) -> String {
    match b {
        0x27 => "\u{2019}".to_owned(),
        0x60 => "\u{2018}".to_owned(),
        0x20..=0x7E => char::from(b).to_string(),
        0xA1..=0xFF => {
            glyph_text(STANDARD_HIGH[usize::from(b - 0xA1)].as_bytes()).unwrap_or_default()
        }
        _ => String::new(),
    }
}

fn glyph_name_text(name: &str) -> Option<&'static str> {
    Some(match name {
        "germandbls" => "ß",
        "exclamdown" => "¡",
        "questiondown" => "¿",
        "guillemotleft" | "guillemetleft" => "«",
        "guillemotright" | "guillemetright" => "»",
        "guilsinglleft" => "\u{2039}",
        "guilsinglright" => "\u{203A}",
        "sterling" => "£",
        "currency" => "¤",
        "periodcentered" | "middot" => "·",
        "daggerdbl" => "\u{2021}",
        "perthousand" => "\u{2030}",
        "florin" => "\u{192}",
        "fraction" => "\u{2044}",
        // Not UI text: the names of glyphs of PDF fonts, data of the file format.
        "Lslash" => "\u{141}",
        "lslash" => "\u{142}",
        "OE" => "\u{152}",
        "oe" => "\u{153}",
        "AE" => "Æ",
        "ae" => "æ",
        "dotaccent" => "\u{2D9}",
        "ring" => "\u{2DA}",
        "cedilla" => "¸",
        "ogonek" => "\u{2DB}",
        "caron" => "\u{2C7}",
        "breve" => "\u{2D8}",
        "macron" => "¯",
        "circumflex" => "\u{2C6}",
        "acute" => "´",
        "grave" => "`",
        "hungarumlaut" => "\u{2DD}",
        "ordfeminine" => "ª",
        "ordmasculine" => "º",
        "section" => "§",
        "paragraph" => "¶",
        "copyright" => "©",
        "registered" | "registersans" | "registerserif" => "®",
        "trademark" => "\u{2122}",
        "degree" => "°",
        "plusminus" => "±",
        "multiply" => "×",
        "divide" => "÷",
        "onehalf" => "½",
        "onequarter" => "¼",
        "threequarters" => "¾",
        "onesuperior" => "¹",
        "twosuperior" => "²",
        "threesuperior" => "³",
        "brokenbar" => "¦",
        "logicalnot" => "¬",
        "dotlessj" => "\u{237}",
        "ydieresis" => "ÿ",
        // Not UI text: the names of glyphs of PDF fonts, data of the file format.
        "Ydieresis" => "\u{178}",
        // Not UI text: the names of glyphs of PDF fonts, data of the file format.
        "Zcaron" => "\u{17D}",
        "zcaron" => "\u{17E}",
        // Not UI text: the names of glyphs of PDF fonts, data of the file format.
        "Scaron" => "\u{160}",
        "scaron" => "\u{161}",
        // Not UI text: the names of glyphs of PDF fonts, data of the file format.
        "Eth" => "Ð",
        "eth" => "ð",
        // Not UI text: the names of glyphs of PDF fonts, data of the file format.
        "Thorn" => "Þ",
        "thorn" => "þ",
        "mu" => "µ",
        "cent" => "¢",
        "yen" => "¥",
        "quotesingle" => "'",
        "visiblespace" => "\u{2423}",
        "nbspace" | "nonbreakingspace" | "space" => " ",
        "sfthyphen" | "softhyphen" => "\u{AD}",
        "hyphen" | "minus" => "-",
        "threequartersemdash" => "\u{2014}",
        _ => return None,
    })
}

// Not UI text: the names of glyphs of PDF fonts, data of the file format.
const ACCENTS: [(&str, char); 15] = [
    ("dieresis", '\u{308}'),
    ("acute", '\u{301}'),
    ("grave", '\u{300}'),
    ("circumflex", '\u{302}'),
    ("tilde", '\u{303}'),
    ("ring", '\u{30A}'),
    ("cedilla", '\u{327}'),
    ("caron", '\u{30C}'),
    ("breve", '\u{306}'),
    ("macron", '\u{304}'),
    ("ogonek", '\u{328}'),
    ("dotaccent", '\u{307}'),
    ("hungarumlaut", '\u{30B}'),
    ("commaaccent", '\u{326}'),
    ("dotbelow", '\u{323}'),
];

fn accented(name: &str) -> Option<String> {
    use unicode_normalization::UnicodeNormalization;
    let (accent, mark) = ACCENTS.iter().find(|(a, _)| name.ends_with(a))?;
    let base = &name[..name.len() - accent.len()];
    let letter = match base {
        b if b.len() == 1 && b.as_bytes()[0].is_ascii_alphabetic() => b.chars().next()?,
        "dotlessi" => 'ı',
        "AE" => 'Æ',
        "ae" => 'æ',
        // Not UI text: the names of glyphs of PDF fonts, data of the file format.
        "Oslash" => 'Ø',
        "oslash" => 'ø',
        _ => return None,
    };
    Some([letter, *mark].iter().collect::<String>().nfc().collect())
}

// Not UI text: the names of glyphs of PDF fonts, data of the file format.
const GREEK: [(&str, char); 49] = [
    ("Alpha", 'Α'),
    ("Beta", 'Β'),
    ("Gamma", 'Γ'),
    ("Delta", 'Δ'),
    ("Epsilon", 'Ε'),
    ("Zeta", 'Ζ'),
    ("Eta", 'Η'),
    ("Theta", 'Θ'),
    ("Iota", 'Ι'),
    ("Kappa", 'Κ'),
    ("Lambda", 'Λ'),
    ("Mu", 'Μ'),
    ("Nu", 'Ν'),
    ("Xi", 'Ξ'),
    ("Omicron", 'Ο'),
    ("Pi", 'Π'),
    ("Rho", 'Ρ'),
    ("Sigma", 'Σ'),
    ("Tau", 'Τ'),
    ("Upsilon", 'Υ'),
    ("Phi", 'Φ'),
    ("Chi", 'Χ'),
    ("Psi", 'Ψ'),
    ("Omega", 'Ω'),
    ("alpha", 'α'),
    ("beta", 'β'),
    ("gamma", 'γ'),
    ("delta", 'δ'),
    ("epsilon", 'ε'),
    ("zeta", 'ζ'),
    ("eta", 'η'),
    ("theta", 'θ'),
    ("iota", 'ι'),
    ("kappa", 'κ'),
    ("lambda", 'λ'),
    ("mu", 'μ'),
    ("nu", 'ν'),
    ("xi", 'ξ'),
    ("omicron", 'ο'),
    ("pi", 'π'),
    ("rho", 'ρ'),
    ("sigma", 'σ'),
    ("sigma1", 'ς'),
    ("tau", 'τ'),
    ("upsilon", 'υ'),
    ("phi", 'φ'),
    ("chi", 'χ'),
    ("psi", 'ψ'),
    ("omega", 'ω'),
];

// Not UI text: the names of glyphs of PDF fonts, data of the file format.
const STYLED_FORMS: [(&str, &str); 11] = [
    ("oldstyle", ""),
    ("small", ""),
    ("superior", ""),
    ("inferior", ""),
    ("fitted", ""),
    ("sans", ""),
    ("serif", ""),
    ("upperleftthai", "thai"),
    ("lowleftthai", "thai"),
    ("lowrightthai", "thai"),
    ("leftthai", "thai"),
];

fn listed_text(name: &str) -> Option<String> {
    // The list has the cedilla of old encodings here. Romanian text has a comma below.
    if name.eq_ignore_ascii_case("tcommaaccent") {
        return None;
    }
    // `skrifa` also gives the dingbats `a1` to `a206`, but many fonts number their letters so.
    if name
        .strip_prefix('a')
        .is_some_and(|number| number.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    let text: String = agl::name_to_chars(name).collect();
    if text.is_empty() || text.contains(char::is_control) {
        return None;
    }
    // The Adobe list gives a styled form a private character, which other fonts do not have.
    if name != "apple" && text.contains(|c| ('\u{E000}'..='\u{F8FF}').contains(&c)) {
        return STYLED_FORMS.iter().find_map(|(suffix, plain)| {
            let base = name.strip_suffix(suffix)?;
            glyph_text(format!("{base}{plain}").as_bytes())
        });
    }
    Some(text)
}

pub fn glyph_text(name: &[u8]) -> Option<String> {
    let name = std::str::from_utf8(name).ok()?;
    let mut parts = name.split('.').next().unwrap_or(name).split('_');
    let mut text = part_text(parts.next()?)?;
    text.extend(parts.filter_map(part_text));
    Some(text)
}

fn part_text(base: &str) -> Option<String> {
    if base.len() == 1 && base.as_bytes()[0].is_ascii_alphabetic() {
        return Some(base.to_owned());
    }
    if let Some(hex) = base.strip_prefix("uni")
        && hex.len() >= 4
        && hex.len() % 4 == 0
    {
        let units: Option<Vec<u16>> = hex
            .as_bytes()
            .chunks(4)
            .map(|c| u16::from_str_radix(std::str::from_utf8(c).ok()?, 16).ok())
            .collect();
        return char::decode_utf16(units?)
            .collect::<Result<String, _>>()
            .ok();
    }
    // Windows PostScript drivers name glyphs `G` and the hex Windows-1252 code: `G41` is "A".
    if let Some(hex) = base.strip_prefix('G')
        && hex.len() == 2
        && let Ok(code) = u8::from_str_radix(hex, 16)
        && code >= 0x20
    {
        return Some(winansi_char(code).to_string());
    }
    if let Some(hex) = base.strip_prefix('u')
        && (4..=6).contains(&hex.len())
        && let Ok(code) = u32::from_str_radix(hex, 16)
    {
        return char::from_u32(code).map(String::from);
    }
    let text = match base {
        "space" | "nbspace" => " ",
        "zero" => "0",
        "one" => "1",
        "two" => "2",
        "three" => "3",
        "four" => "4",
        "five" => "5",
        "six" => "6",
        "seven" => "7",
        "eight" => "8",
        "nine" => "9",
        "exclam" => "!",
        "quotedbl" => "\"",
        "numbersign" => "#",
        "dollar" => "$",
        "percent" => "%",
        "ampersand" => "&",
        "quotesingle" => "'",
        "quoteright" => "\u{2019}",
        "quoteleft" => "\u{2018}",
        "quotedblleft" => "\u{201C}",
        "quotedblright" => "\u{201D}",
        "quotesinglbase" => "\u{201A}",
        "quotedblbase" => "\u{201E}",
        "parenleft" => "(",
        "parenright" => ")",
        "asterisk" => "*",
        "plus" => "+",
        "comma" => ",",
        "hyphen" | "minus" => "-",
        "period" => ".",
        "slash" => "/",
        "colon" => ":",
        "semicolon" => ";",
        "less" => "<",
        "equal" => "=",
        "greater" => ">",
        "question" => "?",
        "at" => "@",
        "bracketleft" => "[",
        "backslash" => "\\",
        "bracketright" => "]",
        "asciicircum" => "^",
        "underscore" => "_",
        "grave" => "`",
        "braceleft" => "{",
        "bar" => "|",
        "braceright" => "}",
        "asciitilde" => "~",
        "endash" => "\u{2013}",
        "emdash" => "\u{2014}",
        "ellipsis" => "\u{2026}",
        "bullet" => "\u{2022}",
        "fi" => "fi",
        "fl" => "fl",
        "ff" => "ff",
        "ffi" => "ffi",
        "ffl" => "ffl",
        "dieresis" => "\u{A8}",
        // Not UI text: the names of glyphs of PDF fonts, data of the file format.
        "Euro" => "\u{20AC}",
        "dotlessi" => "\u{131}",
        _ => {
            if let Some(text) = glyph_name_text(base) {
                return Some(text.to_owned());
            }
            if let Some((_, c)) = GREEK.iter().find(|(n, _)| *n == base) {
                return Some(c.to_string());
            }
            for (suffix, marks) in [
                ("dieresistonos", "\u{308}\u{301}"),
                ("tonos", "\u{301}"),
                ("dieresis", "\u{308}"),
            ] {
                if let Some(letter) = base.strip_suffix(suffix)
                    && let Some((_, c)) = GREEK.iter().find(|(n, _)| *n == letter)
                {
                    use unicode_normalization::UnicodeNormalization;
                    return Some(format!("{c}{marks}").nfc().collect());
                }
            }
            if let Some(c) = entities::named(base) {
                return Some(c.to_string());
            }
            return listed_text(base).or_else(|| accented(base));
        }
    };
    Some(text.to_owned())
}

#[cfg(test)]
#[path = "encoding_tests.rs"]
mod tests;
