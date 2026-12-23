/// In points (macOS) or pixels (Linux), from the top left of the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Node {
    pub id: usize,
    pub role: String,
    pub native_role: String,
    pub name: String,
    pub value: String,
    pub description: String,
    pub focused: bool,
    pub enabled: bool,
    pub active: bool,
    pub bounds: Option<Rect>,
    pub children: Vec<Node>,
}

impl Node {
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

    pub fn find(&self, matches: &dyn Fn(&Node) -> bool) -> Option<&Node> {
        if matches(self) {
            return Some(self);
        }
        self.children.iter().find_map(|c| c.find(matches))
    }

    pub fn focused(&self) -> Option<&Node> {
        self.find(&|n| n.focused)
    }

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
        // A check box of the system has no subrole. AccessKit gives a toggle button its toggle
        // subrole.
        "AXCheckBox" if !subrole.is_empty() => "button",
        "AXCheckBox" => "checkbox",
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

/// AccessKit gives an alert (an error toast) as `notification`, an alert dialog as `alert`, and a
/// live status as `status bar`.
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

/// The page of the reader holds the text of a whole chapter, and a walk of it made Orca hang.
pub fn is_document(role: &str) -> bool {
    role == "document"
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
