//! The label of the keys of a shortcut on each system (`docs/platforms/linux.md`,
//! "Shortcuts"). The UI writes each shortcut as macOS shows it: "⌘F", "⇧⌘H". On Linux and
//! Windows, ⌘ and ⌃ are Ctrl, ⌥ is Alt, ⇧ is Shift, Return is Enter, and Back ("⌘[") is
//! Alt+←. The app (`ryn_ui::keys::label`) and the names of the journeys (`docs/journeys.md`,
//! "Names") take the label from here.

use crate::Texts;

/// The label of the shortcut `mac` on this system, in the language of `texts`: `mac` itself
/// on macOS, else [`linux_key_label`].
pub fn key_label(texts: &Texts, mac: &str) -> String {
    if cfg!(target_os = "macos") {
        mac.to_owned()
    } else {
        linux_key_label(texts, mac)
    }
}

/// The label of the shortcut `mac` on Linux and Windows, in the language of `texts`:
/// "Ctrl+F" for "⌘F", "Ctrl+Shift+H" for "⇧⌘H", "Alt+←" for "⌘[".
pub fn linux_key_label(texts: &Texts, mac: &str) -> String {
    if mac == "⌘[" {
        return "Alt+←".to_owned();
    }
    let language = texts.language();
    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;
    let mut rest = mac;
    while let Some(c) = rest.chars().next() {
        match c {
            '⌘' | '⌃' => ctrl = true,
            '⌥' => alt = true,
            '⇧' => shift = true,
            _ => break,
        }
        rest = &rest[c.len_utf8()..];
    }
    // Not UI text: the name of the key in a label of macOS.
    let key = if rest == "Return" {
        crate::text_in!(language, "ui-key-enter")
    } else {
        rest
    };
    let mut parts = Vec::new();
    if ctrl {
        parts.push(crate::text_in!(language, "ui-key-ctrl"));
    }
    if alt {
        parts.push(crate::text_in!(language, "ui-key-alt"));
    }
    if shift {
        parts.push(crate::text_in!(language, "ui-key-shift"));
    }
    parts.push(key);
    parts.join("+")
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
