//! The system that the app runs on, and the words of its texts (`docs/platforms/linux.md`,
//! "Words"). The texts are written for macOS: "this Mac". On every system other than
//! macOS, the computer is "this computer", and a text that names a Mac names a computer:
//! Readwyn cannot know that another computer is a Mac.
//!
//! [`text`], [`words`], and [`words_of`] change "Mac" to "computer" in an English text on
//! every system other than macOS. A message chooses its words by `$system` instead
//! (`reader-lookup-no-entry`, `reader-text-applies`, `client-other-mac-unreachable`). Only
//! tests and the fake answer of `connection` (`crates/ryn-api/src/calls.rs`) still use
//! them. The code uses only [`of_this_device`], for the messages of a server.

use std::borrow::Cow;
use std::collections::BTreeMap;

use parking_lot::Mutex;

/// True on macOS.
pub const MAC: bool = cfg!(target_os = "macos");

/// The value of the argument `$system` of a message on this system: "mac", "windows", or
/// "linux" (`docs/ui/text.md`, "Arguments").
pub const NAME: &str = ryn_text::SYSTEM;

/// `text` in the words of this system: as written on macOS, with "computer" in place of
/// "Mac" on every system other than macOS ([`linux_words`]).
pub fn words(text: &str) -> Cow<'_, str> {
    if MAC {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(linux_words(text))
    }
}

/// [`words`] of a text of the code. On every system other than macOS, the text of each
/// `text` is made once and kept for the life of the process: the texts of the code are few.
pub fn text(text: &'static str) -> &'static str {
    // The rule of the computer words reads and writes English text, for example a message
    // of a server. A message of `locales/` chooses its words by `$system`.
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

/// A message of a server about the device that receives it, in the words of this system:
/// on every system other than macOS, "this Mac" is "this computer". The server does not
/// know the system of the device, so the device words the message. Unlike [`words`], other
/// words "Mac" stay: they can be part of a name ("Mac A"). A message of `ryn-server` to
/// another device names that device "this Mac", without `$system`, and the device calls this
/// (in `crates/ryn-client/src/conn.rs`). The text goes over the wire as before, so the
/// protocol does not change (`crates/ryn-server/tests/call_table.txt`). A message of the
/// server about the server itself, and a message that only the app of the server shows
/// (`server-libraries-held`), choose by `$system`.
pub fn of_this_device(text: String) -> String {
    if MAC { text } else { this_device_words(&text) }
}

/// [`of_this_device`] on every system other than macOS: "this Mac" is "this computer".
pub fn this_device_words(text: &str) -> String {
    // Not UI text: the rule of the computer words (see `text`).
    text.replace("this Mac", "this computer")
        .replace("This Mac", "This computer") // Not UI text: the rule of the computer words.
}

/// `text` in the computer words of every system other than macOS: each word "Mac" is
/// "computer", and "Macs" is "computers". A text that starts with the word starts with a
/// capital: "Computer". Other words stay, also "macOS" and "iMac".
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
