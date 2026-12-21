use super::*;

#[cfg(target_os = "linux")]
#[test]
fn a_black_screen_with_only_the_pointer_draws_nothing() {
    // The black of a session that draws nothing was (0, 0, 1), with the pointer in it.
    let mut rgb = [0u8, 0, 1].repeat(100 * 100);
    rgb[..3].copy_from_slice(&[255, 255, 255]);
    let error = screen_draws(100, 100, rgb).unwrap_err();
    // `tools/land` reads these words as a reason of the machine.
    assert!(
        error.starts_with(ryn_land::journey::BLACK_SCREEN),
        "{error}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_desktop_draws() {
    let rgb = [96u8, 24, 72].repeat(100 * 100);
    assert_eq!(screen_draws(100, 100, rgb), Ok(()));
}

#[cfg(target_os = "linux")]
#[test]
fn bytes_that_are_not_the_size_of_the_screen_are_an_error() {
    assert!(screen_draws(100, 100, vec![0; 7]).is_err());
}

fn dialog(focused: Option<&str>) -> Node {
    let node = |role: &str| Node {
        role: role.to_owned(),
        focused: focused == Some(role),
        ..Node::default()
    };
    Node {
        role: "dialog".to_owned(),
        children: vec![node("list"), node("textfield")],
        ..Node::default()
    }
}

fn node(role: &str, native_role: &str, children: Vec<Node>) -> Node {
    Node {
        role: role.to_owned(),
        native_role: native_role.to_owned(),
        children,
        ..Node::default()
    }
}

#[test]
fn an_open_dialog_without_a_focused_control_takes_no_keys_yet() {
    assert!(!dialog_takes_keys(&dialog(None)));
    assert!(dialog_takes_keys(&dialog(Some("list"))));
}

#[test]
fn the_path_waits_until_the_location_field_has_the_focus() {
    // GTK 4 dropped the path that came after Ctrl+L while the list still had the focus.
    assert!(!location_has_focus(&dialog(None)));
    assert!(!location_has_focus(&dialog(Some("list"))));
    assert!(location_has_focus(&dialog(Some("textfield"))));
}

#[test]
fn the_file_panels_are_a_dialog_or_a_window_with_a_split_group() {
    let gpui_window = || {
        node(
            "window",
            "AXWindow",
            vec![node(
                "group",
                "AXGroup",
                vec![node("button", "AXButton", vec![])],
            )],
        )
    };
    let app = |children| node("application", "AXApplication", children);
    // The library window and Settings: two windows of GPUI, no panel.
    assert_eq!(mac_file_panels(&app(vec![gpui_window(), gpui_window()])), 0);
    // macOS 2026-12-18: the panels of the sandboxed app were windows "Open" and "Save"
    // with no subrole AXDialog, before the main window.
    let panel = || {
        node(
            "window",
            "AXWindow",
            vec![node(
                "group",
                "AXSplitGroup",
                vec![node("textfield", "AXTextField", vec![])],
            )],
        )
    };
    assert_eq!(mac_file_panels(&app(vec![panel(), gpui_window()])), 1);
    assert_eq!(
        mac_file_panels(&app(vec![panel(), gpui_window(), gpui_window()])),
        1
    );
    // A panel as a dialog, and as a sheet of the window of the app.
    assert_eq!(mac_file_panels(&app(vec![dialog(None), gpui_window()])), 1);
    let sheet = node("dialog", "AXSheet", vec![]);
    assert_eq!(
        mac_file_panels(&app(vec![node("window", "AXWindow", vec![sheet])])),
        1
    );
}

#[test]
fn the_field_of_go_to_the_folder_is_found_by_the_path_that_it_holds() {
    // macOS 2026-12-18: after the path, the column view showed each file of the folder as
    // a text field, so a count of the text fields grew though the field Go to the folder
    // went.
    let field = |value: &str| Node {
        role: "textfield".to_owned(),
        value: value.to_owned(),
        ..Node::default()
    };
    let path = "/Users/admin/Downloads/the-orchard-wall.epub";
    let mut panel = node(
        "application",
        "AXApplication",
        vec![node("window", "AXWindow", vec![])],
    );
    panel.children[0].children.push(field(path));
    assert!(field_holds(&panel, path));
    panel.children[0].children = vec![field("the-orchard-wall.epub"), field("damaged.epub")];
    assert!(!field_holds(&panel, path));
    // A text that is not a field holds nothing.
    let label = Node {
        role: "text".to_owned(),
        value: path.to_owned(),
        ..Node::default()
    };
    assert!(!field_holds(&node("dialog", "AXSheet", vec![label]), path));
}

#[test]
fn only_the_window_of_the_portal_with_the_focus_is_the_dialog() {
    // Linux 2026-12-18: the portal kept the window of the dialog of an earlier run, and
    // GTK 4 gave no window the state active.
    let old = node("window", "frame", vec![dialog(None)]);
    assert!(!shown_dialog(&node(
        "application",
        "application",
        vec![old.clone()]
    )));
    let shown = dialog(Some("textfield"));
    assert!(shown_dialog(&node(
        "application",
        "application",
        vec![old, shown]
    )));
}
