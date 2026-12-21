//! The tree of an app as one snapshot, the same on each system: the role of each node in
//! one vocabulary, its name, value, and description, its state, and its bounds.

/// A rectangle of the screen, in points (macOS) or pixels (Linux), from the top left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// One node of a snapshot of the tree.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Node {
    /// The number of the node in its snapshot. [`crate::App::press`] takes it.
    pub id: usize,
    /// The role in the vocabulary of [`mac_role`] and [`atspi_role`]: `button`, `text`,
    /// `document`, ... A role that the vocabulary does not know keeps its name of the system.
    pub role: String,
    /// The role as the system names it (`AXButton`, `push button`).
    pub native_role: String,
    /// The name that a screen reader speaks.
    pub name: String,
    pub value: String,
    pub description: String,
    pub focused: bool,
    /// False for a control that the user cannot use now.
    pub enabled: bool,
    /// True for a window that has the keyboard focus of the system, and for the app that it
    /// belongs to.
    pub active: bool,
    pub bounds: Option<Rect>,
    pub children: Vec<Node>,
}

impl Node {
    /// Each node of the tree, this node first, depth first: the order of a screen reader.
    pub fn each(&self) -> Vec<&Node> {
        let mut ordered = Vec::new();
        fn visit<'a>(node: &'a Node, ordered: &mut Vec<&'a Node>) {
            ordered.push(node);
            for child in &node.children {
                visit(child, ordered);
            }
        }
        visit(self, &mut ordered);
        ordered
    }

    /// The first node, depth first, for which `matches` is true.
    pub fn find(&self, matches: &dyn Fn(&Node) -> bool) -> Option<&Node> {
        if matches(self) {
            return Some(self);
        }
        self.children.iter().find_map(|c| c.find(matches))
    }

    /// The node that has the keyboard focus, if one has it.
    pub fn focused(&self) -> Option<&Node> {
        self.find(&|n| n.focused)
    }

    /// One line of the node: the role, the name, the value and the description if they
    /// differ from the name, the state, and the bounds.
    pub fn line(&self) -> String {
        let mut line = self.role.clone();
        if self.role != self.native_role && !self.native_role.is_empty() {
            line.push_str(&format!(" ({})", self.native_role));
        }
        if !self.name.is_empty() {
            line.push_str(&format!(" \"{}\"", self.name));
        }
        if !self.value.is_empty() && self.value != self.name {
            line.push_str(&format!(" value=\"{}\"", self.value));
        }
        if !self.description.is_empty() && self.description != self.name {
            line.push_str(&format!(" description=\"{}\"", self.description));
        }
        if self.focused {
            line.push_str(" [focused]");
        }
        if self.active {
            line.push_str(" [active]");
        }
        if !self.enabled {
            line.push_str(" [disabled]");
        }
        if let Some(r) = self.bounds {
            line.push_str(&format!(
                " @{:.0},{:.0} {:.0}x{:.0}",
                r.x, r.y, r.width, r.height
            ));
        }
        line
    }

    /// The tree as text: one line for each node, indented by its depth.
    pub fn render(&self) -> String {
        let mut out = String::new();
        fn visit(node: &Node, depth: usize, out: &mut String) {
            out.push_str(&"  ".repeat(depth));
            out.push_str(&node.line());
            out.push('\n');
            for child in &node.children {
                visit(child, depth + 1, out);
            }
        }
        visit(self, 0, &mut out);
        out
    }
}

/// The role of the vocabulary for a role and a subrole of the AX API of macOS. AccessKit
/// gives a dialog as a window with the subrole `AXDialog`, an alert (`Role::Alert`: an
/// error toast) and a live status as a group with the subroles `AXApplicationAlert` and
/// `AXApplicationStatus`, a toggle button (Listen) as a check box with the toggle subrole,
/// and a tab as a radio button with the subrole `AXTabButton`. AT-SPI gives
/// these two as `toggle button` and `page tab`: one role on both systems.
pub fn mac_role(role: &str, subrole: &str) -> String {
    let role = match role {
        "AXApplication" => "application",
        "AXWindow" if subrole == "AXDialog" => "dialog",
        "AXWindow" => "window",
        "AXSheet" | "AXDialog" => "dialog",
        "AXButton" | "AXMenuButton" | "AXPopUpButton" => "button",
        "AXStaticText" => "text",
        "AXTextField" | "AXTextArea" | "AXComboBox" => "textfield",
        "AXWebArea" => "document",
        "AXCheckBox" if subrole == "AXSwitch" => "switch",
        // A check box of the system has no subrole; AccessKit gives a toggle button its
        // toggle subrole (`NSAccessibilityToggleSubrole`).
        "AXCheckBox" if !subrole.is_empty() => "button",
        "AXCheckBox" => "checkbox",
        // AccessKit gives a tab (`Role::Tab`) as a radio button with the subrole
        // `AXTabButton`.
        "AXRadioButton" if subrole == "AXTabButton" => "tab",
        "AXRadioButton" => "radio",
        "AXRadioGroup" => "radiogroup",
        "AXLink" => "link",
        "AXImage" => "image",
        "AXHeading" => "heading",
        "AXGroup" if subrole == "AXApplicationAlert" => "alert",
        "AXGroup" if subrole == "AXApplicationStatus" => "status",
        "AXGroup" | "AXSplitGroup" | "AXScrollArea" | "AXLayoutArea" => "group",
        "AXList" | "AXOutline" | "AXTable" | "AXGrid" => "list",
        "AXRow" | "AXCell" => "listitem",
        "AXMenu" => "menu",
        "AXMenuItem" => "menuitem",
        "AXSlider" => "slider",
        "AXTabGroup" => "tablist",
        "AXTab" => "tab",
        "AXToolbar" => "toolbar",
        "AXProgressIndicator" => "progress",
        other => return other.to_owned(),
    };
    role.to_owned()
}

/// The role of the vocabulary for a role name of AT-SPI (`GetRoleName`). AccessKit gives an
/// alert (`Role::Alert`: an error toast) as `notification`, an alert dialog as `alert`, and
/// a live status as `status bar`.
pub fn atspi_role(role: &str) -> String {
    let role = match role {
        "application" => "application",
        "frame" | "window" => "window",
        "dialog" | "alert" => "dialog",
        "push button" | "button" | "toggle button" | "push button menu" => "button",
        "label" | "static" | "paragraph" | "caption" => "text",
        "entry" | "text" | "password text" | "spin button" | "editbar" => "textfield",
        "document frame" | "document web" | "document text" => "document",
        "switch" => "switch",
        "check box" => "checkbox",
        "radio button" => "radio",
        "link" => "link",
        "image" | "icon" => "image",
        "heading" => "heading",
        "panel" | "filler" | "section" | "grouping" | "scroll pane" | "group" => "group",
        "list" | "list box" | "table" | "tree" | "tree table" => "list",
        "list item" | "table row" | "table cell" | "tree item" => "listitem",
        "menu" | "popup menu" => "menu",
        "menu item" | "check menu item" | "radio menu item" => "menuitem",
        "slider" => "slider",
        "page tab list" => "tablist",
        "page tab" => "tab",
        "tool bar" => "toolbar",
        "progress bar" | "level bar" => "progress",
        "notification" => "alert",
        "status bar" => "status",
        other => return other.to_owned(),
    };
    role.to_owned()
}

/// True for a role whose children a snapshot does not read: the page of the reader holds
/// the text of a whole chapter, and a walk of it made Orca hang (`docs/ui/accessibility.md`,
/// "The robots").
pub fn is_document(role: &str) -> bool {
    role == "document"
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
