//! The text of a book (a chapter, a description) does not get this rule: a book in a right-to-left
//! language needs its controls.

fn directional(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'
    )
}

fn invisible(c: char) -> bool {
    matches!(
        c,
        '\u{200B}' | '\u{2060}' | '\u{FEFF}' | '\u{E0000}'..='\u{E007F}'
    ) || matches!(c, '\u{115F}' | '\u{1160}' | '\u{3164}' | '\u{FFA0}')
}

fn noncharacter(c: char) -> bool {
    matches!(c, '\u{FDD0}'..='\u{FDEF}') || u32::from(c) & 0xFFFE == 0xFFFE
}

fn breaking(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{B}' | '\u{C}' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

fn removed(c: char) -> bool {
    c.is_control()
        || directional(c)
        || invisible(c)
        || c == '\u{AD}'
        || c == '\u{2028}'
        || c == '\u{2029}'
        || noncharacter(c)
}

fn joiner(c: char) -> bool {
    c == '\u{200C}' || c == '\u{200D}'
}

/// True if the clean text rule can remove `c` and leave no space for it. The text of a
/// highlight from a device comes under the rule, and the text of a book does not: a compare
/// of the two leaves these characters out of both.
pub fn is_unseen(c: char) -> bool {
    (removed(c) || joiner(c)) && !c.is_whitespace()
}

pub fn clean_text(text: &str) -> String {
    if is_clean(text) {
        return text.to_owned();
    }
    let mut kept: Vec<char> = Vec::with_capacity(text.len());
    for c in text.chars() {
        if breaking(c) {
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

pub fn clean_value(text: &str) -> Option<String> {
    let clean = clean_text(text);
    let trimmed = clean.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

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

pub fn is_clean(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    chars
        .iter()
        .enumerate()
        .all(|(i, &c)| !removed(c) && (!joiner(c) || between_letters(&chars, i)))
}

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
