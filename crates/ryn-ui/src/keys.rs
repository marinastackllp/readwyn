//! The shortcuts of each system (`docs/platforms/linux.md`, "Shortcuts"). The bindings and the
//! labels of the UI are written for macOS: "cmd-o" and "⌘O". On Linux and Windows, Ctrl
//! replaces ⌘, the text fields move and delete as the text fields of these systems do, and
//! Back is Alt+←. Super (the Windows key) does not replace ⌘: the system keeps it for itself.
//!
//! Each ⌘ shortcut is the same shortcut with Ctrl: ⌘O is Ctrl+O, ⇧⌘L is Ctrl+Shift+L, and
//! ⌘, is Ctrl+,. `LINUX_KEYS` gives the text keys that change otherwise. Each `shortcut`
//! argument of a text goes through [`label`] (the test
//! `each_shortcut_of_a_text_goes_through_label`). A click or a scroll with ⌘ is the same
//! with Ctrl (Ctrl+click adds a book to the selection, Ctrl with the wheel zooms a comic
//! page): the UI reads `Modifiers::secondary()` of GPUI, which is ⌘ on macOS and Ctrl on
//! Linux and Windows. `Modifiers::platform` is the Super key on Linux:
//! `a_click_or_a_scroll_reads_the_command_key_with_secondary_not_platform`
//! (`crates/ryn-ui/tests/boundary.rs`) fails on each read of the field `platform` of the
//! modifiers in `ryn-ui`.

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

/// [`label`] in a sentence that wraps: a line breaks before or after the key, never inside
/// it ("Shift" / "+Enter"). The key is one unit (`ryn_api::text_units::unbroken`).
pub fn label_in_text(mac: &str) -> String {
    ryn_api::text_units::unbroken(&label(mac))
}

/// A bound keystroke in the form that [`label`] reads: the modifiers in the order of macOS
/// (⌃⌥⇧⌘), then the key: "⌥⌘=" for `alt-cmd-=`, "⌃⌥=" for `ctrl-alt-=`. A letter is a
/// capital, an arrow key is its arrow, "-" is the minus sign, and a named key has the word
/// of `ui.ftl` ("Space", "Esc"). The window "Keyboard shortcuts" shows each key of the menus
/// with it (`crate::shortcuts`).
pub fn label_form(modifiers: &gpui::Modifiers, key: &str) -> String {
    // A binding names ⌘ as the platform key: only macOS binds it (`binding`).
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
        // A letter, a digit, a sign, or a function key ("f1"): its capitals.
        None => form.push_str(&key.to_uppercase()),
    }
    form
}

/// The macOS text editing keys and Back, and what Linux has in their place. `None`: Linux
/// has no such key; Home and End, or an app shortcut, take its place.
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
    // The Emacs keys of the macOS text fields. On Linux, Ctrl+A selects all, and Ctrl+E
    // and Ctrl+K are the app shortcuts of ⌘E and ⌘K.
    ("ctrl-a", None),
    ("ctrl-e", None),
    ("ctrl-k", None),
];

/// Back: ⌘[ on macOS, Alt+← on Linux, the key of the Linux browsers and file managers.
const MAC_BACK: &str = "cmd-[";
const LINUX_BACK: &str = "alt-left";

pub fn linux_keystroke(mac: &str) -> Option<String> {
    if mac == MAC_BACK {
        return Some(LINUX_BACK.to_owned());
    }
    if let Some((_, linux)) = LINUX_KEYS.iter().find(|(m, _)| *m == mac) {
        return linux.map(str::to_owned);
    }
    // The modifiers come before the key; the key itself can be "-".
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

/// The label of the shortcut `mac` on Linux and Windows, in the language of the app
/// (`ryn_text::keys::linux_key_label`).
pub fn linux_label(mac: &str) -> String {
    ryn_text::keys::linux_key_label(ryn_text::texts(), mac)
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
