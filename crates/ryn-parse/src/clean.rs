//! The clean text rule (`docs/security.md`, "Clean text"): a text that the app shows of a
//! file, a device, or an answer (a title, an author, a series, a publisher, a tag, a genre,
//! a name of a chapter, a name of a file, a name of a shelf, a collection, or a device)
//! holds no character that hides letters, moves them, or breaks the line.
//!
//! [`clean_text`] removes these characters:
//!
//! | Kind | Characters |
//! |---|---|
//! | Control character | U+0000 to U+001F, U+007F to U+009F |
//! | Direction of the text | U+202A to U+202E, U+2066 to U+2069, U+200E, U+200F, U+061C |
//! | Invisible character | U+200B, U+2060, U+FEFF, U+E0000 to U+E007F, U+115F, U+1160, U+3164, U+FFA0 |
//! | Separator of lines or paragraphs | U+2028, U+2029 |
//! | Soft hyphen | U+00AD |
//! | Noncharacter | U+FDD0 to U+FDEF, each code point that ends in FFFE or FFFF |
//!
//! U+200C and U+200D stay between two letters, where they shape a word (Persian, the
//! scripts of India). Elsewhere they are invisible characters.
//!
//! A control character or a separator that breaks the text (a tab, a line feed, a
//! carriage return, U+0085, U+2028, U+2029) becomes a space, so the words on each side
//! stay apart. A run of breaks gives one space, and a break at the start or after a
//! space gives none. The other spaces of the text stay: a name of a file keeps its form.
//! [`clean_value`] also removes the white space at the start and the end of a value.
//!
//! The text of a book (a chapter, a description) does not get the rule: a book in a
//! language of the right to left needs its controls.

/// A character that sets the direction of the text.
fn directional(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'
    )
}

/// An invisible character, without U+200C and U+200D: the spaces of zero width, the tags,
/// and the Hangul fillers, which draw nothing.
fn invisible(c: char) -> bool {
    matches!(
        c,
        '\u{200B}' | '\u{2060}' | '\u{FEFF}' | '\u{E0000}'..='\u{E007F}'
    ) || matches!(c, '\u{115F}' | '\u{1160}' | '\u{3164}' | '\u{FFA0}')
}

/// A noncharacter: U+FDD0 to U+FDEF, and each code point that ends in FFFE or FFFF.
fn noncharacter(c: char) -> bool {
    matches!(c, '\u{FDD0}'..='\u{FDEF}') || u32::from(c) & 0xFFFE == 0xFFFE
}

/// A character that breaks the line or moves to the next tab stop: it becomes a space.
fn breaking(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{B}' | '\u{C}' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// True if the rule removes `c` wherever it is.
fn removed(c: char) -> bool {
    c.is_control()
        || directional(c)
        || invisible(c)
        || c == '\u{AD}'
        || c == '\u{2028}'
        || c == '\u{2029}'
        || noncharacter(c)
}

/// A joiner: U+200C (zero width non-joiner) or U+200D (zero width joiner).
fn joiner(c: char) -> bool {
    c == '\u{200C}' || c == '\u{200D}'
}

/// `text` under the clean text rule (see the module). The spaces of the text stay as they
/// are. A text of only such characters gives an empty text, or spaces.
pub fn clean_text(text: &str) -> String {
    if is_clean(text) {
        return text.to_owned();
    }
    // First the characters that go wherever they are, then the joiners, which need their
    // neighbours as the text shows them.
    let mut kept: Vec<char> = Vec::with_capacity(text.len());
    for c in text.chars() {
        if breaking(c) {
            // A break becomes a space, but not at the start or after a space.
            if kept.last().is_some_and(|&last| last != ' ') {
                kept.push(' ');
            }
        } else if !removed(c) {
            kept.push(c);
        }
    }
    kept.iter()
        .enumerate()
        .filter(|&(i, &c)| !joiner(c) || between_letters(&kept, i))
        .map(|(_, &c)| c)
        .collect()
}

/// [`clean_text`] of `text` without the white space at its start and its end, or `None` if
/// nothing is left: a value of only such characters is a missing value, and the caller
/// uses its fallback (for a title, the name of the file).
pub fn clean_value(text: &str) -> Option<String> {
    let clean = clean_text(text);
    let trimmed = clean.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// A text of several lines from a device (the text of a highlight, a note) under the
/// clean text rule, with its lines kept (`docs/security.md`, "A connected Kobo or
/// Kindle"). Each break of a line (a line feed, a carriage return with or without a line
/// feed, U+0085, U+2028, U+2029, a vertical tab, a form feed) becomes one line feed. Each
/// line then gets [`clean_text`]: a tab becomes a space, and a NUL, another control
/// character, or a character that hides or moves letters goes.
pub fn clean_lines(text: &str) -> String {
    let mut lines = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                lines.push('\n');
            }
            '\u{B}' | '\u{C}' | '\u{85}' | '\u{2028}' | '\u{2029}' => lines.push('\n'),
            c => lines.push(c),
        }
    }
    lines
        .split('\n')
        .map(clean_text)
        .collect::<Vec<_>>()
        .join("\n")
}

/// True if `text` holds no character that the clean text rule removes: [`clean_text`]
/// gives it unchanged.
pub fn is_clean(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    chars
        .iter()
        .enumerate()
        .all(|(i, &c)| !removed(c) && (!joiner(c) || between_letters(&chars, i)))
}

/// True if the character `i` of `chars` has a letter before it and a letter after it.
fn between_letters(chars: &[char], i: usize) -> bool {
    let before = i.checked_sub(1).and_then(|j| chars.get(j));
    let after = chars.get(i + 1);
    before.is_some_and(|c| c.is_alphabetic()) && after.is_some_and(|c| c.is_alphabetic())
}

#[cfg(test)]
#[path = "clean_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "clean_lines_tests.rs"]
mod clean_lines_tests;
