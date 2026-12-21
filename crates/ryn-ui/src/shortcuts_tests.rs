use super::*;

fn find<'a>(groups: &'a [Group], menu: &str, command: &str) -> Option<&'a Shortcut> {
    groups
        .iter()
        .find(|g| g.menu == menu)?
        .shortcuts
        .iter()
        .find(|s| s.command == command)
}

fn app_groups(libraries: &[String]) -> Vec<Group> {
    groups(&crate::menus::menus_with(libraries), &crate::key_bindings())
}

/// The list holds each command of the menus that has a key, with the key of its binding
/// in the words of the system (`docs/platforms/linux.md`, "Shortcuts").
#[test]
fn the_list_has_each_command_of_the_menus_with_its_key() {
    let groups = app_groups(&["My library".to_owned()]);
    let larger = find(&groups, "View", "Larger Text › Larger").expect("Larger");
    assert_eq!(larger.label(), crate::keys::label("⌥⌘="));
    let smaller = find(&groups, "View", "Larger Text › Smaller").expect("Smaller");
    assert_eq!(smaller.label(), crate::keys::label("⌥⌘−"));
    let bigger = find(&groups, "View", "Bigger Text in Books").expect("Bigger Text");
    assert_eq!(bigger.label(), crate::keys::label("⌘="));
    let settings = find(&groups, "Readwyn", "Settings…").expect("Settings");
    assert_eq!(settings.label(), crate::keys::label("⌘,"));
    let back = find(&groups, "Go", "Back").expect("Back");
    assert_eq!(back.label(), crate::keys::label("⌘["));
    let library = find(&groups, "File", "Libraries › My library").expect("a library");
    assert_eq!(library.label(), crate::keys::label("⌘1"));
    let find_previous = find(&groups, "Edit", "Find Previous").expect("Find Previous");
    assert_eq!(find_previous.label(), crate::keys::label("⇧⌘G"));
}

/// A command without a key is not in the list, and a menu without such a command has no
/// group.
#[test]
fn a_command_without_a_key_is_not_in_the_list() {
    let groups = app_groups(&[]);
    assert!(find(&groups, "Readwyn", "About Readwyn").is_none());
    assert!(find(&groups, "Go", "Library").is_none());
    assert!(find(&groups, "View", "Larger Text › Off").is_none());
    assert!(groups.iter().all(|g| !g.shortcuts.is_empty()));
    let menus: Vec<&str> = groups.iter().map(|g| g.menu.as_str()).collect();
    assert_eq!(menus.first(), Some(&"Readwyn"));
}

/// A binding without a context wins over one that holds only in a part of a window, as in
/// the menu bar of macOS. Each binding of an action without one: the first.
#[test]
fn the_key_is_the_first_binding_without_a_context() {
    let menus = vec![gpui::Menu {
        name: "Go".into(),
        items: vec![gpui::MenuItem::action("Close", crate::menus::CloseWindow)],
    }];
    let bindings = [
        KeyBinding::new("escape", crate::menus::CloseWindow, Some("Reader")),
        KeyBinding::new("ctrl-w", crate::menus::CloseWindow, None),
        KeyBinding::new("ctrl-q", crate::menus::CloseWindow, None),
    ];
    let listed = groups(&menus, &bindings);
    assert_eq!(listed[0].shortcuts[0].key, "⌃W");
    let only_context = groups(&menus, &bindings[..1]);
    assert_eq!(
        only_context[0].shortcuts[0].label(),
        crate::keys::label(&crate::keys::label_form(&gpui::Modifiers::none(), "escape"))
    );
}

/// The keys that open the window: F1 and Ctrl+? where no menu bar lists the keys. On
/// macOS the menu bar lists them, and no key opens the window.
#[test]
fn f1_and_ctrl_question_mark_open_the_window_where_no_menu_bar_lists_the_keys() {
    let opens: Vec<String> = bindings()
        .iter()
        .filter(|b| b.action().as_any().is::<OpenShortcuts>())
        .filter_map(|b| b.keystrokes().first().map(|k| k.inner().unparse()))
        .collect();
    if ryn_api::system::MAC {
        assert!(opens.is_empty());
    } else {
        assert_eq!(opens, ["f1", "ctrl-?"]);
        let groups = app_groups(&[]);
        let help = find(&groups, "Help", "Keyboard Shortcuts").expect("Help");
        assert_eq!(help.label(), "F1");
    }
}

/// Hide and Hide Others do nothing on Linux, and Hide Others panics in GPUI on Windows:
/// only macOS binds their keys, so the list of Linux does not name them.
#[test]
fn hide_has_a_key_only_on_macos() {
    let groups = app_groups(&[]);
    let hide = find(&groups, "Readwyn", "Hide Readwyn");
    assert_eq!(hide.is_some(), ryn_api::system::MAC);
    assert_eq!(
        find(&groups, "Readwyn", "Hide Others").is_some(),
        ryn_api::system::MAC
    );
}

/// The lead names the keys that open the window, in the words of the system.
#[test]
fn the_lead_names_the_keys_that_open_the_window() {
    let lead = lead();
    assert!(lead.contains(&crate::keys::label("⌃?")), "{lead}");
    assert!(lead.contains("F1"), "{lead}");
}

/// A screen reader hears the command and its key.
#[test]
fn a_row_says_its_command_and_its_key() {
    let shortcut = Shortcut {
        command: "Larger Text › Larger".to_owned(),
        key: "⌃⌥=".to_owned(),
    };
    assert_eq!(
        shortcut.spoken(),
        format!("Larger Text › Larger, {}", crate::keys::label("⌃⌥="))
    );
}

/// The title and the lead are the text of the boards, and the board of the system lists
/// each shortcut with its words. The boards differ in the page keys: on Linux, → and ←
/// turn the page with their own actions (`reader::bindings`), so Next Page and Previous
/// Page show Space and Shift+Space.
#[test]
fn the_texts_are_the_text_of_the_boards() {
    let boards = [
        include_str!("../../../design/quire/LinuxKeyboardShortcuts.dc.html"),
        include_str!("../../../design/quire/WindowsKeyboardShortcuts.dc.html"),
    ];
    let lead = text!("shortcuts-lead", help = "F1", open = "Ctrl+?");
    for board in boards {
        assert!(board.contains(text!("shortcuts-title")));
        assert!(board.contains(&lead), "{lead}");
    }
    let settings = [
        include_str!("../../../design/quire/LinuxSettings.dc.html"),
        include_str!("../../../design/quire/WindowsSettings.dc.html"),
    ];
    for board in settings {
        assert!(board.contains(&format!(">{}</a>", text!("settings-appearance-shortcuts"))));
    }
    if ryn_api::system::MAC {
        return;
    }
    let board = if cfg!(windows) { boards[1] } else { boards[0] };
    let groups = app_groups(&["Home library".to_owned()]);
    for group in &groups {
        assert!(
            board.contains(&format!("aria-level=\"2\">{}</div>", group.menu)),
            "{}",
            group.menu
        );
        for shortcut in &group.shortcuts {
            let row = format!(
                "<span>{}</span><span class=\"kbd\">{}</span>",
                shortcut.command,
                shortcut.label()
            );
            assert!(board.contains(&row), "{row}");
        }
    }
}
