//! A message chooses its words by `$system`. Only tests and the fake answer of `connection` use
//! [`text`], [`words`], and [`words_of`]. The code uses only [`of_this_device`], for the messages
//! of a server.

use std::borrow::Cow;
use std::collections::BTreeMap;

use parking_lot::Mutex;

pub const MAC: bool = cfg!(target_os = "macos");

pub const NAME: &str = ryn_text::SYSTEM;

pub fn words(text: &str) -> Cow<'_, str> {
    if MAC {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(linux_words(text))
    }
}

pub fn text(text: &'static str) -> &'static str {
    // Not UI text: the rule of the computer words.
    if MAC || !text.contains("Mac") {
        return text;
    }
    static MADE: Mutex<BTreeMap<&'static str, &'static str>> = Mutex::new(BTreeMap::new());
    let mut made = MADE.lock();
    made.entry(text)
        .or_insert_with(|| Box::leak(linux_words(text).into_boxed_str()))
}

pub fn words_of(text: String) -> String {
    if MAC { text } else { linux_words(&text) }
}

/// The server does not know the system of the device that receives its message, so the device words
/// it. Another "Mac" stays: it can be part of a name ("Mac A").
pub fn of_this_device(text: String) -> String {
    if MAC { text } else { this_device_words(&text) }
}

pub fn this_device_words(text: &str) -> String {
    // Not UI text: the rule of the computer words (see `text`).
    text.replace("this Mac", "this computer")
        .replace("This Mac", "This computer") // Not UI text: the rule of the computer words.
}

pub fn linux_words(text: &str) -> String {
    let letter = |c: char| c.is_alphanumeric();
    let mut out = String::with_capacity(text.len() + 8);
    let mut rest = text;
    // Not UI text: the rule of the computer words (see `text`).
    while let Some(at) = rest.find("Mac") {
        out.push_str(&rest[..at]);
        let after_mac = &rest[at + 3..];
        let plural = after_mac.starts_with('s') && !after_mac[1..].starts_with(letter);
        let after = if plural { &after_mac[1..] } else { after_mac };
        let whole = !out.ends_with(letter) && !after.starts_with(letter);
        if whole {
            out.push_str(match (out.is_empty(), plural) {
                // Not UI text: the rule of the computer words (see `text`).
                (true, false) => "Computer",
                (true, true) => "Computers", // Not UI text: the same rule.
                (false, false) => "computer",
                (false, true) => "computers",
            });
            rest = after;
        } else {
            out.push_str("Mac"); // Not UI text: the same rule.
            rest = after_mac;
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
#[path = "system_tests.rs"]
mod tests;
