use super::*;

fn node(id: usize, role: &str, name: &str, children: Vec<Node>) -> Node {
    Node {
        id,
        role: role.to_owned(),
        native_role: role.to_owned(),
        name: name.to_owned(),
        enabled: true,
        children,
        ..Node::default()
    }
}

#[test]
fn each_goes_depth_first_in_the_order_of_a_screen_reader() {
    let tree = node(
        0,
        "window",
        "Readwyn",
        vec![
            node(1, "group", "", vec![node(2, "button", "Read", vec![])]),
            node(3, "text", "p. 1 of 30", vec![]),
        ],
    );
    let ids: Vec<usize> = tree.each().iter().map(|n| n.id).collect();
    assert_eq!(ids, [0, 1, 2, 3]);
}

#[test]
fn find_and_focused_give_the_first_match() {
    let mut read = node(2, "button", "Read", vec![]);
    read.focused = true;
    let tree = node(
        0,
        "window",
        "",
        vec![node(1, "button", "Back", vec![]), read],
    );
    assert_eq!(tree.find(&|n| n.role == "button").map(|n| n.id), Some(1));
    assert_eq!(tree.focused().map(|n| n.id), Some(2));
}

#[test]
fn a_line_names_the_state_and_leaves_out_a_value_equal_to_the_name() {
    let mut button = node(1, "button", "Read", vec![]);
    button.native_role = "AXButton".to_owned();
    button.value = "Read".to_owned();
    button.focused = true;
    button.enabled = false;
    button.bounds = Some(Rect {
        x: 10.0,
        y: 20.0,
        width: 80.0,
        height: 24.0,
    });
    assert_eq!(
        button.line(),
        "button (AXButton) \"Read\" [focused] [disabled] @10,20 80x24"
    );
}

#[test]
fn the_roles_of_both_systems_meet_in_one_vocabulary() {
    assert_eq!(mac_role("AXButton", ""), "button");
    assert_eq!(atspi_role("push button"), "button");
    assert_eq!(mac_role("AXStaticText", ""), "text");
    assert_eq!(atspi_role("label"), "text");
    assert_eq!(mac_role("AXWebArea", ""), "document");
    assert_eq!(atspi_role("document frame"), "document");
    assert_eq!(mac_role("AXCheckBox", "AXSwitch"), "switch");
    assert_eq!(mac_role("AXCheckBox", ""), "checkbox");
    assert_eq!(atspi_role("radio button"), mac_role("AXRadioButton", ""));
    // AccessKit: `Role::Tab` is a radio button with the subrole AXTabButton on macOS.
    assert_eq!(
        atspi_role("page tab"),
        mac_role("AXRadioButton", "AXTabButton")
    );
    // A role outside the vocabulary keeps its name.
    assert_eq!(atspi_role("ruler"), "ruler");
}

#[test]
fn an_error_toast_a_status_and_a_dialog_have_one_role_on_both_systems() {
    // AccessKit: `Role::Alert` (an error toast), `Role::Status`, and `Role::Dialog`.
    assert_eq!(mac_role("AXGroup", "AXApplicationAlert"), "alert");
    assert_eq!(atspi_role("notification"), "alert");
    assert_eq!(mac_role("AXGroup", "AXApplicationStatus"), "status");
    assert_eq!(atspi_role("status bar"), "status");
    assert_eq!(mac_role("AXWindow", "AXDialog"), "dialog");
    assert_eq!(atspi_role("dialog"), "dialog");
    assert_eq!(mac_role("AXWindow", "AXStandardWindow"), "window");
    assert_eq!(mac_role("AXGroup", ""), "group");
}

#[test]
fn a_toggle_button_and_a_tab_have_one_role_on_both_systems() {
    // AccessKit: `Role::Button` with a toggled state (Listen of the reader), and
    // `Role::Tab` (the tabs of Settings and of the Notebook).
    assert_eq!(mac_role("AXCheckBox", "AXToggle"), "button");
    assert_eq!(atspi_role("toggle button"), "button");
    assert_eq!(mac_role("AXRadioButton", "AXTabButton"), "tab");
    assert_eq!(atspi_role("page tab"), "tab");
    // A check box and a radio button keep their roles.
    assert_eq!(mac_role("AXCheckBox", ""), "checkbox");
    assert_eq!(mac_role("AXRadioButton", ""), "radio");
}
