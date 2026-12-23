use gpui::{Action, KeyBinding};

pub fn binding<A: Action>(mac: &str, action: A, context: Option<&str>) -> Option<KeyBinding> {
    keystroke(mac).map(|keystroke| KeyBinding::new(&keystroke, action, context))
}

pub fn keystroke(mac: &str) -> Option<String> {
    if !cfg!(target_os = "macos") {
        linux_keystroke(mac)
    } else {
        Some(mac.to_owned())
    }
}

pub fn label(mac: &str) -> String {
    if !cfg!(target_os = "macos") {
        linux_label(mac)
    } else {
        mac.to_owned()
    }
}

/// GPUI breaks a line before "+".
pub fn label_in_text(mac: &str) -> String {
    ryn_api::text_units::unbroken(&label(mac))
}

pub fn label_form(modifiers: &gpui::Modifiers, key: &str) -> String {
    let gpui::Modifiers {
        control,
        alt,
        shift,
        platform,
        ..
    } = *modifiers;
    let mut form = String::new();
    for (on, symbol) in [(control, '⌃'), (alt, '⌥'), (shift, '⇧'), (platform, '⌘')] {
        if on {
            form.push(symbol);
        }
    }
    let named = match key {
        "left" => Some("←"),
        "right" => Some("→"),
        "up" => Some("↑"),
        "down" => Some("↓"),
        "-" => Some("−"),
        "space" => Some(ryn_text::text!("ui-key-space")),
        "escape" => Some(ryn_text::text!("ui-key-escape")),
        "enter" => Some(ryn_text::text!("ui-key-enter")),
        "tab" => Some(ryn_text::text!("ui-key-tab")),
        "home" => Some(ryn_text::text!("ui-key-home")),
        "end" => Some(ryn_text::text!("ui-key-end")),
        "pageup" => Some(ryn_text::text!("ui-key-page-up")),
        "pagedown" => Some(ryn_text::text!("ui-key-page-down")),
        "backspace" => Some(ryn_text::text!("ui-key-backspace")),
        "delete" => Some(ryn_text::text!("ui-key-delete")),
        _ => None,
    };
    match named {
        Some(named) => form.push_str(named),
        None => form.push_str(&key.to_uppercase()),
    }
    form
}

const LINUX_KEYS: [(&str, Option<&str>); 19] = [
    ("alt-left", Some("ctrl-left")),
    ("alt-right", Some("ctrl-right")),
    ("alt-shift-left", Some("ctrl-shift-left")),
    ("alt-shift-right", Some("ctrl-shift-right")),
    ("alt-backspace", Some("ctrl-backspace")),
    ("alt-delete", Some("ctrl-delete")),
    ("cmd-left", None),
    ("cmd-right", None),
    ("cmd-shift-left", Some("shift-home")),
    ("cmd-shift-right", Some("shift-end")),
    ("cmd-up", Some("ctrl-home")),
    ("cmd-down", Some("ctrl-end")),
    ("cmd-shift-up", Some("ctrl-shift-home")),
    ("cmd-shift-down", Some("ctrl-shift-end")),
    ("cmd-backspace", Some("ctrl-shift-backspace")),
    ("cmd-delete", Some("ctrl-shift-delete")),
    // On Linux, Ctrl+A selects all, and Ctrl+E and Ctrl+K are the app shortcuts of ⌘E and ⌘K.
    ("ctrl-a", None),
    ("ctrl-e", None),
    ("ctrl-k", None),
];

const MAC_BACK: &str = "cmd-[";
const LINUX_BACK: &str = "alt-left";

pub fn linux_keystroke(mac: &str) -> Option<String> {
    if mac == MAC_BACK {
        return Some(LINUX_BACK.to_owned());
    }
    if let Some((_, linux)) = LINUX_KEYS.iter().find(|(m, _)| *m == mac) {
        return linux.map(str::to_owned);
    }
    let (modifiers, key) = match mac.strip_suffix("--") {
        Some(rest) => (rest, "-"),
        None => mac.rsplit_once('-').unwrap_or(("", mac)),
    };
    let modifiers: Vec<&str> = modifiers.split('-').filter(|m| !m.is_empty()).collect();
    if !modifiers.contains(&"cmd") {
        return Some(mac.to_owned());
    }
    let mut out: Vec<&str> = vec!["ctrl"];
    for modifier in ["alt", "shift"] {
        if modifiers.contains(&modifier) {
            out.push(modifier);
        }
    }
    out.push(key);
    Some(out.join("-"))
}

pub fn linux_label(mac: &str) -> String {
    ryn_text::keys::linux_key_label(ryn_text::texts(), mac)
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
