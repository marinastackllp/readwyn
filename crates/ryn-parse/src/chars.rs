pub const WORD_JOINER: char = '\u{2060}';

/// Without U+200B ZERO WIDTH SPACE: it separates the words of a script without spaces (Thai,
/// Khmer).
pub fn is_invisible_in_word(c: char) -> bool {
    matches!(c, '\u{AD}' | '\u{2060}' | '\u{FEFF}')
}

#[cfg(test)]
#[path = "chars_tests.rs"]
mod tests;
