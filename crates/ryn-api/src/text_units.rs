//! Do not join a word of another script to a Latin word with a word joiner: on Linux, GPUI shapes
//! the letters of the other script in a run of their own. A no-break space between the two words
//! draws right.

use ryn_parse::chars::WORD_JOINER;

/// GPUI breaks a line before and after "/", so a word joiner joins each ASCII punctuation mark to
/// its neighbours.
pub fn unbroken(text: &str) -> String {
    let mut joined = String::with_capacity(text.len() * 2);
    let mut previous: Option<char> = None;
    for c in text.chars() {
        if let Some(before) = previous
            && (before.is_ascii_punctuation() || c.is_ascii_punctuation())
        {
            joined.push(WORD_JOINER);
        }
        joined.push(if c == ' ' { '\u{00A0}' } else { c });
        previous = Some(c);
    }
    joined
}

/// A line that starts with the dot reads as a list.
pub fn dots_after_words(text: &str) -> String {
    text.replace(" ·", &format!("\u{00A0}{WORD_JOINER}·"))
}

pub fn steps_after_words(text: &str) -> String {
    text.replace(" ›", &format!("\u{00A0}{WORD_JOINER}›"))
}

/// A line can break without a space in Chinese and Japanese: "8月" between the digit and "月".
/// The texts are messages, few and kept for the process, so each joined text is made once.
pub fn joined(text: &'static str) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    static JOINED: LazyLock<Mutex<HashMap<&'static str, &'static str>>> =
        LazyLock::new(Mutex::default);
    if ryn_text::line_break::break_points(text).is_empty() {
        return text;
    }
    let mut cache = JOINED.lock().unwrap_or_else(|e| e.into_inner());
    cache
        .entry(text)
        .or_insert_with(|| Box::leak(joined_text(text).into_boxed_str()))
}

pub fn joined_text(text: &str) -> String {
    let points = ryn_text::line_break::break_points(text);
    let mut out = String::with_capacity(text.len() + 3 * points.len());
    let mut start = 0;
    for at in points {
        if text[..at].ends_with(WORD_JOINER) || text[at..].starts_with(WORD_JOINER) {
            continue;
        }
        out.push_str(&text[start..at]);
        out.push(WORD_JOINER);
        start = at;
    }
    out.push_str(&text[start..]);
    out
}

/// The no-break spaces of a name hold only the characters beside them: "デバイス\u{a0}→\u{a0}Readwyn"
/// can break inside "デバイス".
pub fn joined_in(text: &str, unit: &str) -> String {
    if unit.is_empty() {
        return text.to_owned();
    }
    text.replace(unit, &joined_text(unit))
}

pub fn joined_in_message(text: &'static str, units: &[&str]) -> &'static str {
    use std::collections::HashSet;
    use std::sync::{LazyLock, Mutex};
    static MADE: LazyLock<Mutex<HashSet<&'static str>>> = LazyLock::new(Mutex::default);
    let joined = units
        .iter()
        .fold(text.to_owned(), |text, unit| joined_in(&text, unit));
    if joined == text {
        return text;
    }
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(found) = made.get(joined.as_str()) {
        return found;
    }
    let leaked: &'static str = Box::leak(joined.into_boxed_str());
    made.insert(leaked);
    leaked
}

#[cfg(test)]
#[path = "text_units_tests.rs"]
mod tests;
