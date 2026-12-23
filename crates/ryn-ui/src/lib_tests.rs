use super::*;
use crate::window::{CONTROLS_INSET, CONTROLS_SIZE, SIDEBAR_WIDTH, TOOLBAR_HEIGHT};
use gpui::Action;

fn size_token(name: &str) -> f32 {
    let tokens: serde_json::Value =
        serde_json::from_str(include_str!("../assets/design/tokens.json")).unwrap();
    tokens["size"][name]
        .as_f64()
        .unwrap_or_else(|| panic!("no size token `{name}`")) as f32
}

#[test]
fn the_window_has_no_title_bar() {
    let titlebar = titlebar();
    assert!(titlebar.appears_transparent);
    assert_eq!(
        titlebar.traffic_light_position,
        Some(gpui::point(px(CONTROLS_INSET.0), px(CONTROLS_INSET.1)))
    );
}

#[test]
fn the_sidebar_the_toolbar_and_the_window_controls_are_the_token_values() {
    assert_eq!(SIDEBAR_WIDTH, size_token("sidebar"));
    assert_eq!(TOOLBAR_HEIGHT, size_token("toolbar"));
    assert_eq!(CONTROLS_INSET.0, size_token("controls-inset-x"));
    assert_eq!(reader::TOOLBAR_HEIGHT, TOOLBAR_HEIGHT);
}

#[test]
fn a_double_click_in_the_title_bar_strip_zooms_the_window() {
    assert!(window::is_title_bar_double_click(10.0, 2));
    assert!(window::is_title_bar_double_click(31.0, 2));
    assert!(!window::is_title_bar_double_click(10.0, 1));
    assert!(!window::is_title_bar_double_click(10.0, 3));
    assert!(!window::is_title_bar_double_click(40.0, 2));
}

/// The controls start 8 px into the 12 px padding of the sidebar (`.lights`).
#[test]
fn the_window_controls_sit_in_the_sidebar_strip() {
    assert_eq!(CONTROLS_INSET.0, 12.0 + 8.0);
    assert_eq!(
        CONTROLS_INSET.1 + CONTROLS_SIZE.1 / 2.0,
        TOOLBAR_HEIGHT / 2.0
    );
}

/// The system draws the window controls at their size under the zoom of Larger text, so
/// their room at the start of a top bar is smaller in the units of the layout
/// (`ReaderLarger200.dc.html`).
#[test]
fn the_room_of_the_window_controls_does_not_grow_with_the_zoom() {
    let controls = CONTROLS_INSET.0 + CONTROLS_SIZE.0;
    // Only macOS draws the controls at the start of a bar: Windows and Linux leave 4 px.
    if !cfg!(target_os = "macos") {
        assert_eq!(window::bar_lead(2.0), window::bar_lead(1.0));
    } else {
        assert_eq!(window::bar_lead(1.0), controls);
        assert_eq!(window::bar_lead(2.0), controls / 2.0);
        assert_eq!(window::bar_lead(1.25), controls / 1.25);
    }
    let chrome = crate::chrome::Chrome::default();
    if cfg!(target_os = "macos") && !chrome.client {
        assert_eq!(library3d::bar_left(chrome, 1.0), library3d::BAR_LEFT);
        assert_eq!(
            library3d::bar_left(chrome, 2.0),
            library3d::BAR_LEFT - controls / 2.0
        );
    }
}

#[test]
fn the_3d_library_has_a_key_and_a_menu_only_where_the_system_has_it() {
    let has = library3d::AVAILABLE;
    let bindings = app_bindings();
    let enters = bindings
        .iter()
        .any(|b| b.action().as_any().is::<EnterLibrary3d>());
    assert_eq!(enters, has);
    // Quit, the search (⌘K and ⌘F), Settings, and the 3D library where it exists.
    assert_eq!(bindings.len(), if has { 5 } else { 4 });
    let menus = menus::menus();
    let names = menu_actions(&menus);
    assert_eq!(names.contains(&EnterLibrary3d.name().to_owned()), has);
    assert_eq!(menus[0].name.as_ref(), "Readwyn");
}

fn menu_actions(menus: &[gpui::Menu]) -> Vec<String> {
    fn walk(items: &[gpui::MenuItem], out: &mut Vec<String>) {
        for item in items {
            match item {
                gpui::MenuItem::Action { action, .. } => out.push(action.name().to_owned()),
                gpui::MenuItem::Submenu(menu) => walk(&menu.items, out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    for menu in menus {
        walk(&menu.items, &mut out);
    }
    out
}

#[test]
fn the_menu_bar_has_the_menus_of_the_plan() {
    let names: Vec<String> = menus::menus().iter().map(|m| m.name.to_string()).collect();
    assert_eq!(
        names,
        [
            "Readwyn", "File", "Edit", "View", "Book", "Go", "Window", "Help"
        ]
    );
}

/// Each command with a shortcut is in a menu (`docs/features.md`, "The menu bar"). The
/// text field keys are the system's own, and a few keys repeat a command of a menu in
/// one window or sheet.
#[test]
fn every_command_with_a_shortcut_is_in_a_menu() {
    let names: Vec<String> = (1..=9).map(|i| format!("Library {i}")).collect();
    let in_menus = menu_actions(&menus::menus_with(&names));
    let mut bindings = Vec::new();
    bindings.extend(app_bindings());
    bindings.extend(menus::bindings());
    bindings.extend(window::bindings());
    bindings.extend(reader::bindings());
    bindings.extend(comic::bindings());
    bindings.extend(settings::bindings());
    bindings.extend(about::bindings());
    bindings.extend(shortcuts::bindings());
    bindings.extend(library3d::bindings());
    bindings.extend(ui::menu_bindings());
    // Escape closes what is open; Close (⌘W) of a window of its own; the cover keys of
    // the edit sheet; Return and the arrow keys of the comic pages and of the colour dots
    // of a highlight; the word keys and the line selection keys of the caret of a screen reader, the keys of the ends of a
    // document (the menu items are the ends of the book), Escape on a bar and in the note editor
    // of the reader,
    // Escape in full screen, and the turns with → and ← of Linux, which keep the caret.
    let local = [
        "readwyn_ui::CloseMenu",
        "readwyn_ui::FirstMenuItem",
        "readwyn_ui::LastMenuItem",
        "readwyn_dialog::CloseDialog",
        "readwyn_intro::CloseIntro",
        "readwyn_settings::CloseSettings",
        "readwyn_settings::Dismiss",
        "readwyn_about::CloseAbout",
        "readwyn_shortcuts::CloseShortcuts",
        "readwyn_edit::ChooseCover",
        "readwyn_edit::PasteCover",
        "readwyn_many::ClearSelection",
        "readwyn_reader::BackToReading",
        "readwyn_reader::NextColour",
        "readwyn_reader::PreviousColour",
        "readwyn_reader::CaretNextWord",
        "readwyn_reader::CaretPreviousWord",
        "readwyn_reader::SelectLineStart",
        "readwyn_reader::SelectLineEnd",
        "readwyn_reader::StartOfText",
        "readwyn_reader::EndOfText",
        "readwyn_reader::LeaveBar",
        "readwyn_reader::LeaveNote",
        "readwyn_reader::NextPageByArrow",
        "readwyn_reader::PreviousPageByArrow",
        "readwyn_reader::LeaveFullScreen",
        "readwyn_comic::NextPage",
        "readwyn_comic::PreviousPage",
        "readwyn_comic::TurnLeft",
        "readwyn_comic::TurnRight",
        "readwyn_comic::ScrollUp",
        "readwyn_comic::ScrollDown",
        "readwyn_comic::CloseComic",
        "readwyn_comic::ZoomIn",
        "readwyn_comic::ZoomOut",
        "readwyn_comic::ZoomToFit",
        "readwyn_comic::LeaveFullScreen",
        // On macOS, the system item View › Enter Full Screen has the key ⌃⌘F.
        "readwyn_menu::ToggleFullScreen",
        "library3d::Leave",
    ];
    let missing: Vec<String> = bindings
        .iter()
        .map(|b| b.action().name().to_owned())
        .filter(|name| !in_menus.contains(name) && !local.contains(&name.as_str()))
        .collect();
    assert!(missing.is_empty(), "not in a menu: {missing:?}");
}

/// ⌘F (Ctrl+F on Linux) goes to the search of the library, as ⌘K does: screen reader users
/// press it first (`docs/ui/accessibility.md`, "The robots"). In the reader, ⌘F of the reader
/// finds in the book: its context is deeper.
#[test]
fn command_f_goes_to_the_search() {
    let keys: Vec<String> = app_bindings()
        .iter()
        .filter(|b| b.action().partial_eq(&FocusSearch))
        .map(|b| b.keystrokes().iter().map(|k| k.inner().unparse()).collect())
        .collect();
    let (find, search) = if cfg!(target_os = "macos") {
        ("cmd-f", "cmd-k")
    } else {
        ("ctrl-f", "ctrl-k")
    };
    assert!(keys.iter().any(|k| k == find), "{keys:?}");
    assert!(keys.iter().any(|k| k == search), "{keys:?}");
}
