use super::*;
use gpui::Action;

#[test]
fn the_manual_is_the_help_of_the_website() {
    assert_eq!(MANUAL, "https://readwyn.com/help/");
}

#[test]
fn the_help_menu_opens_the_manual_first_on_every_system() {
    let menus = crate::menus::menus();
    let help = menus
        .iter()
        .find(|menu| menu.name.as_ref() == "Help")
        .unwrap_or_else(|| panic!("no Help menu"));
    match help.items.first() {
        Some(gpui::MenuItem::Action { name, action, .. }) => {
            assert_eq!(name.as_ref(), "Readwyn Help");
            assert_eq!(action.name(), OpenHelp.name());
        }
        _ => panic!("the first item of Help is not an action"),
    }
}

/// Linux and Windows have no menu bar: the foot of Settings › Appearance has the button
/// (`LinuxSettings.dc.html`, `WindowsSettings.dc.html`).
#[test]
fn the_button_of_settings_is_the_text_of_the_boards() {
    let boards = [
        include_str!("../../../design/quire/LinuxSettings.dc.html"),
        include_str!("../../../design/quire/LinuxSettingsLarger.dc.html"),
        include_str!("../../../design/quire/WindowsSettings.dc.html"),
    ];
    let button = ryn_text::text!("settings-appearance-help");
    assert_eq!(button, "Readwyn help");
    for board in boards {
        assert!(board.contains(&format!("href=\"https://readwyn.com/help/\">{button}</a>")));
    }
}

/// F1 opens the window "Keyboard shortcuts" on Linux and Windows: its head has the button
/// too (`LinuxKeyboardShortcuts.dc.html`).
#[test]
fn the_button_of_the_keyboard_shortcuts_is_the_text_of_the_boards() {
    let boards = [
        include_str!("../../../design/quire/LinuxKeyboardShortcuts.dc.html"),
        include_str!("../../../design/quire/WindowsKeyboardShortcuts.dc.html"),
    ];
    let button = ryn_text::text!("shortcuts-help");
    assert_eq!(button, ryn_text::text!("settings-appearance-help"));
    for board in boards {
        assert!(board.contains(&format!(
            "<span class=\"grow\"></span><a class=\"btn btn-sm\" href=\"https://readwyn.com/help/\">{button}</a>"
        )));
    }
}
