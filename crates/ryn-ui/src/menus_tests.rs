use super::*;

/// The keystrokes of each binding of `action`, as written in a binding.
fn keys_of(action: &dyn gpui::Action) -> Vec<String> {
    bindings()
        .iter()
        .filter(|b| b.action().partial_eq(action))
        .map(|b| {
            b.keystrokes()
                .iter()
                .map(|k| k.inner().unparse())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

/// The menu of the focused book opens with the context-menu key of the keyboard, as with
/// Shift+F10 and the shortcut (`docs/ui/accessibility.md`, "The robots").
#[test]
fn the_menu_key_opens_the_menu_of_the_book() {
    let keys = keys_of(&BookMenu);
    for key in ["menu", "shift-f10"] {
        assert!(keys.iter().any(|k| k == key), "{key} in {keys:?}");
    }
}
