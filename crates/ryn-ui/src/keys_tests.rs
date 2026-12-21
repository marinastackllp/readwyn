use super::*;

/// The shortcuts of `docs/platforms/linux.md`, "Shortcuts": each ⌘ shortcut with Ctrl, the
/// text fields as on Linux, and Back with Alt+←.
#[test]
fn linux_has_the_shortcuts_of_the_table() {
    for (mac, linux) in [
        ("cmd-o", Some("ctrl-o")),
        ("cmd-shift-l", Some("ctrl-shift-l")),
        ("cmd-,", Some("ctrl-,")),
        ("cmd-e", Some("ctrl-e")),
        ("cmd-k", Some("ctrl-k")),
        ("cmd-a", Some("ctrl-a")),
        ("alt-cmd-r", Some("ctrl-alt-r")),
        ("cmd--", Some("ctrl--")),
        ("cmd-=", Some("ctrl-=")),
        ("cmd-enter", Some("ctrl-enter")),
        ("alt-left", Some("ctrl-left")),
        ("alt-right", Some("ctrl-right")),
        ("alt-backspace", Some("ctrl-backspace")),
        ("cmd-left", None),
        ("cmd-right", None),
        ("cmd-up", Some("ctrl-home")),
        ("cmd-down", Some("ctrl-end")),
        ("cmd-[", Some("alt-left")),
        ("ctrl-a", None),
        ("ctrl-e", None),
        ("ctrl-k", None),
        ("escape", Some("escape")),
        ("shift-enter", Some("shift-enter")),
        ("home", Some("home")),
    ] {
        assert_eq!(linux_keystroke(mac).as_deref(), linux, "{mac}");
    }
}

#[test]
fn linux_labels_name_ctrl() {
    for (mac, linux) in [
        ("⌘O", "Ctrl+O"),
        ("⇧⌘L", "Ctrl+Shift+L"),
        ("⌘,", "Ctrl+,"),
        ("⇧⌘G", "Ctrl+Shift+G"),
        ("⌥⌘R", "Ctrl+Alt+R"),
        ("⌘[", "Alt+←"),
        ("⌘0", "Ctrl+0"),
        ("⇧Return", "Shift+Enter"),
    ] {
        assert_eq!(linux_label(mac), linux, "{mac}");
    }
}

#[test]
fn linux_text_keys_do_not_collide() {
    let mut seen = std::collections::HashSet::new();
    for (_, linux) in LINUX_KEYS {
        if let Some(linux) = linux {
            assert!(seen.insert(linux), "{linux}");
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
fn macos_keeps_its_shortcuts() {
    for mac in [
        "cmd-o",
        "cmd-[",
        "alt-left",
        "ctrl-a",
        "cmd-left",
        "alt-cmd-r",
    ] {
        assert_eq!(keystroke(mac).as_deref(), Some(mac));
    }
    assert_eq!(label("⇧⌘G"), "⇧⌘G");
}

/// Each shortcut that a text of the UI names goes through `label`, so that Linux shows
/// "Ctrl+Alt+G" (`docs/platforms/linux.md`, "Shortcuts"). On 2026-11-20 Orca read the tooltip of
/// the page number of the reader on Linux as "Go to page… ⌥⌘G".
#[test]
fn each_shortcut_of_a_text_goes_through_label() {
    fn files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                files(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    let mut paths = Vec::new();
    files(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut paths,
    );
    let mut bare = Vec::new();
    for path in paths {
        if path.to_string_lossy().ends_with("_tests.rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap_or_default();
        for (number, line) in source.lines().enumerate() {
            // `keys::label` or `keys::label_in_text`.
            if line.contains("shortcut = ") && !line.contains("keys::label") {
                bare.push(format!("{}:{}", path.display(), number + 1));
            }
        }
    }
    assert!(bare.is_empty(), "shortcuts without keys::label: {bare:?}");
}

/// A bound keystroke in the form that `label` reads: the modifiers in the order of macOS
/// (⌃⌥⇧⌘), then the key. The window "Keyboard shortcuts" shows each key of the menus
/// with it (`crates/ryn-ui/src/shortcuts.rs`).
#[test]
fn a_bound_keystroke_has_the_form_that_label_reads() {
    for (bound, form) in [
        ("alt-cmd-=", "⌥⌘="),
        ("cmd-shift-g", "⇧⌘G"),
        ("ctrl-alt-=", "⌃⌥="),
        ("ctrl-shift-l", "⌃⇧L"),
        ("cmd--", "⌘−"),
        ("alt-left", "⌥←"),
        ("shift-right", "⇧→"),
        ("up", "↑"),
        ("down", "↓"),
        ("ctrl-?", "⌃?"),
        ("f1", "F1"),
        ("shift-f10", "⇧F10"),
        ("cmd-,", "⌘,"),
    ] {
        let stroke = gpui::Keystroke::parse(bound).unwrap();
        assert_eq!(label_form(&stroke.modifiers, &stroke.key), form, "{bound}");
    }
    for (bound, id) in [
        ("space", "ui-key-space"),
        ("escape", "ui-key-escape"),
        ("enter", "ui-key-enter"),
        ("home", "ui-key-home"),
        ("end", "ui-key-end"),
        ("pageup", "ui-key-page-up"),
        ("pagedown", "ui-key-page-down"),
        ("tab", "ui-key-tab"),
        ("backspace", "ui-key-backspace"),
        ("delete", "ui-key-delete"),
    ] {
        let stroke = gpui::Keystroke::parse(bound).unwrap();
        let key = label_form(&stroke.modifiers, &stroke.key);
        assert!(!key.is_empty() && key != id, "{bound}: {key}");
    }
    assert_eq!(label_form(&gpui::Modifiers::control(), "enter"), {
        let mut form = "⌃".to_owned();
        form.push_str(ryn_text::text!("ui-key-enter"));
        form
    });
}

/// On Linux and Windows the form gives the words of `label`: "Ctrl+Alt+=", "Alt+←".
#[cfg(not(target_os = "macos"))]
#[test]
fn linux_labels_a_bound_keystroke_in_words() {
    for (bound, words) in [
        ("ctrl-alt-=", "Ctrl+Alt+="),
        ("ctrl-alt--", "Ctrl+Alt+−"),
        ("alt-left", "Alt+←"),
        ("ctrl-shift-g", "Ctrl+Shift+G"),
        ("ctrl-?", "Ctrl+?"),
        ("ctrl-enter", "Ctrl+Enter"),
        ("f1", "F1"),
        ("escape", "Esc"),
    ] {
        let stroke = gpui::Keystroke::parse(bound).unwrap();
        assert_eq!(
            label(&label_form(&stroke.modifiers, &stroke.key)),
            words,
            "{bound}"
        );
    }
}

/// A key in a sentence is one unit: GPUI breaks a line before "+", and the hint of a note
/// in Tamil broke as "புதிய வரிக்கு Shift" / "+Enter" (U10).
#[test]
fn a_key_in_a_sentence_has_no_break_inside_it() {
    assert_eq!(
        ryn_api::text_units::unbroken(&linux_label("⇧Return")),
        "Shift\u{2060}+\u{2060}Enter"
    );
    assert_eq!(
        label_in_text("⇧Return"),
        ryn_api::text_units::unbroken(&label("⇧Return"))
    );
}
