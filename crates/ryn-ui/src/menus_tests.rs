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

#[test]
fn the_go_menu_has_the_source_of_books_after_sync_if_the_user_can_open_it() {
    let places = |source: Option<&str>| -> Vec<String> {
        let menus = menus_with(&MenuNames {
            source: source.map(str::to_owned),
            ..MenuNames::default()
        });
        let go = menus
            .iter()
            .find(|menu| menu.name.as_ref() == text!("menus-menu-go"))
            .expect("the menu Go");
        let mut groups = go
            .items
            .split(|item| matches!(item, MenuItem::Separator))
            .skip(1);
        let names = groups.next().expect("the places").iter();
        names
            .filter_map(|item| match item {
                MenuItem::Action { name, .. } => Some(name.to_string()),
                _ => None,
            })
            .collect()
    };
    let mut wanted = vec!["Library", "Notebook", "Stats", "Clean Up", "Sync"];
    assert_eq!(places(None), wanted);
    wanted.push("Readwyn Classics");
    assert_eq!(places(Some("Readwyn Classics")), wanted);
    assert!(keys_of(&GoBookSource).is_empty(), "no shortcut");
}
