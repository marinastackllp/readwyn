/// Code 0x20 and the next codes of the font Symbol (ISO 32000-1, Annex D.5).
const SYMBOL_LOW: [char; 95] = [
    ' ', '!', '∀', '#', '∃', '%', '&', '∋', '(', ')', '∗', '+', ',', '−', '.', '/', '0', '1', '2',
    '3', '4', '5', '6', '7', '8', '9', ':', ';', '<', '=', '>', '?', '≅', 'Α', 'Β', 'Χ', 'Δ', 'Ε',
    'Φ', 'Γ', 'Η', 'Ι', 'ϑ', 'Κ', 'Λ', 'Μ', 'Ν', 'Ο', 'Π', 'Θ', 'Ρ', 'Σ', 'Τ', 'Υ', 'ς', 'Ω', 'Ξ',
    'Ψ', 'Ζ', '[', '∴', ']', '⊥', '_', '‾', 'α', 'β', 'χ', 'δ', 'ε', 'φ', 'γ', 'η', 'ι', 'ϕ', 'κ',
    'λ', 'μ', 'ν', 'ο', 'π', 'θ', 'ρ', 'σ', 'τ', 'υ', 'ϖ', 'ω', 'ξ', 'ψ', 'ζ', '{', '|', '}', '∼',
];

/// Code 0xA0 and the next codes. `'\0'` is a code without a glyph.
const SYMBOL_HIGH: [char; 95] = [
    '€', 'ϒ', '′', '≤', '⁄', '∞', 'ƒ', '♣', '♦', '♥', '♠', '↔', '←', '↑', '→', '↓', '°', '±', '″',
    '≥', '×', '∝', '∂', '•', '÷', '≠', '≡', '≈', '…', '⏐', '⎯', '↵', 'ℵ', 'ℑ', 'ℜ', '℘', '⊗', '⊕',
    '∅', '∩', '∪', '⊃', '⊇', '⊄', '⊂', '⊆', '∈', '∉', '∠', '∇', '®', '©', '™', '∏', '√', '⋅', '¬',
    '∧', '∨', '⇔', '⇐', '⇑', '⇒', '⇓', '◊', '⟨', '®', '©', '™', '∑', '⎛', '⎜', '⎝', '⎡', '⎢', '⎣',
    '⎧', '⎨', '⎩', '⎪', '\0', '⟩', '∫', '⌠', '⎮', '⌡', '⎞', '⎟', '⎠', '⎤', '⎥', '⎦', '⎫', '⎬', '⎭',
];

fn symbol_char(code: u8) -> char {
    let (table, first) = if code < 0xA0 {
        (&SYMBOL_LOW, 0x20)
    } else {
        (&SYMBOL_HIGH, 0xA0)
    };
    code.checked_sub(first)
        .and_then(|i| table.get(usize::from(i)))
        .copied()
        .unwrap_or('\0')
}

/// Unicode has the signs of this font from U+2701 in the order of their codes. The match gives the
/// signs that Unicode had already at another place.
fn zapf_dingbats_char(code: u8) -> char {
    let offset =
        |base: u32, first: u8| char::from_u32(base + u32::from(code - first)).unwrap_or('\0');
    match code {
        0x20 => ' ',
        0x25 => '\u{260E}',
        0x2A => '\u{261B}',
        0x2B => '\u{261E}',
        0x48 => '\u{2605}',
        0x6C => '\u{25CF}',
        0x6E => '\u{25A0}',
        0x73 => '\u{25B2}',
        0x74 => '\u{25BC}',
        0x75 => '\u{25C6}',
        0x77 => '\u{25D7}',
        0x21..=0x7E => offset(0x2701, 0x21),
        0x80..=0x8D => offset(0x2768, 0x80),
        0xA8 => '\u{2663}',
        0xA9 => '\u{2666}',
        0xAA => '\u{2665}',
        0xAB => '\u{2660}',
        0xAC..=0xB5 => offset(0x2460, 0xAC),
        0xD5 => '\u{2192}',
        0xD6 => '\u{2194}',
        0xD7 => '\u{2195}',
        0xA1..=0xEF | 0xF1..=0xFE => offset(0x2761, 0xA1),
        _ => '\0',
    }
}

pub fn own_encoding(base_font: &str) -> Option<fn(u8) -> char> {
    let family = base_font.split([',', '-']).next().unwrap_or(base_font);
    match family {
        // Not UI text: the names of PDF fonts, data of the file format.
        "Symbol" | "SymbolMT" => Some(symbol_char),
        "ZapfDingbats" => Some(zapf_dingbats_char),
        _ => None,
    }
}
