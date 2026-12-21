//! Classes of characters that the readers of the text of a book share.

/// U+2060 WORD JOINER: an invisible character that forbids a line break before and after
/// it. The text of the UI puts it beside a character where GPUI would break a line
/// (`ryn_api::text_units`).
pub const WORD_JOINER: char = '\u{2060}';

/// True for an invisible character that a book can put inside a word, and that no one
/// types: U+00AD SOFT HYPHEN (`&shy;`, a place where a line may break with a hyphen),
/// U+2060 WORD JOINER, and U+FEFF ZERO WIDTH NO-BREAK SPACE (the older word joiner). The
/// page shows the word without it, so a search and a lookup of the word leave it out.
///
/// U+200B ZERO WIDTH SPACE is not one of them: it separates the words of a script
/// without spaces (Thai, Khmer).
pub fn is_invisible_in_word(c: char) -> bool {
    matches!(c, '\u{AD}' | '\u{2060}' | '\u{FEFF}')
}

#[cfg(test)]
#[path = "chars_tests.rs"]
mod tests;
