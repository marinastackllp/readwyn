use crate::Texts;

pub fn key_label(texts: &Texts, mac: &str) -> String {
    if cfg!(target_os = "macos") {
        mac.to_owned()
    } else {
        linux_key_label(texts, mac)
    }
}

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
