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

/// The text of a highlight from a device comes under the clean text rule, and the text of a book
/// does not: a compare of the two leaves these characters out of both.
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
        .filter(|&(i, &c)| !joiner(c) || shapes_a_word(&kept, i))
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
        .all(|(i, &c)| !removed(c) && (!joiner(c) || shapes_a_word(&chars, i)))
}

fn virama(c: char) -> bool {
    matches!(
        c,
        '\u{94D}'
            | '\u{9CD}'
            | '\u{A4D}'
            | '\u{ACD}'
            | '\u{B4D}'
            | '\u{BCD}'
            | '\u{C4D}'
            | '\u{CCD}'
            | '\u{D4D}'
            | '\u{DCA}'
    )
}

/// The scripts of India and Sinhala also have a joiner after a virama, at the end of a word too, and
/// Bengali has one before a virama. A virama is not alphabetic.
fn shapes_a_word(chars: &[char], i: usize) -> bool {
    let Some(&before) = i.checked_sub(1).and_then(|j| chars.get(j)) else {
        return false;
    };
    let after = chars.get(i + 1);
    virama(before)
        || before.is_alphabetic() && after.is_some_and(|&c| c.is_alphabetic() || virama(c))
}

#[cfg(test)]
#[path = "clean_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "clean_lines_tests.rs"]
mod clean_lines_tests;
