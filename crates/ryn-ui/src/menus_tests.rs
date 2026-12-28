use super::*;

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

#[test]
fn the_menu_key_opens_the_menu_of_the_book() {
    let keys = keys_of(&BookMenu);
    for key in ["menu", "shift-f10"] {
        assert!(keys.iter().any(|k| k == key), "{key} in {keys:?}");
    }
}

#[test]
fn macos_knows_the_menus_window_and_help_without_their_names() {
    let menus = menus();
    let with = |role: MenuRole| -> Vec<&str> {
        menus
            .iter()
            .filter(|menu| menu.role == Some(role))
            .map(|menu| menu.name.as_ref())
            .collect()
    };
    assert_eq!(with(MenuRole::Window), [text!("menus-menu-window")]);
    assert_eq!(with(MenuRole::Help), [text!("menus-menu-help")]);
}
