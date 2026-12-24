pub const DEFAULT_TITLE: &str = "Readwyn";

pub fn parse(words: &[String]) -> Result<String, String> {
    match words {
        [] => Ok(DEFAULT_TITLE.to_string()),
        [title] if !title.is_empty() => Ok(title.clone()),
        _ => Err("usage: ryn-win-session uia [TITLE]".into()),
    }
}

pub fn title_matches(title: &str, wanted: &str) -> bool {
    title.to_lowercase().contains(&wanted.to_lowercase())
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Element {
    pub control_type: i32,
    pub name: String,
    pub value: Option<String>,
    pub heading_level: Option<i32>,
    pub live: i32,
    pub focused: bool,
    pub focusable: bool,
}

pub fn control_type_name(id: i32) -> String {
    const NAMES: [&str; 41] = [
        "Button",
        "Calendar",
        "CheckBox",
        "ComboBox",
        "Edit",
        "Hyperlink",
        "Image",
        "ListItem",
        "List",
        "Menu",
        "MenuBar",
        "MenuItem",
        "ProgressBar",
        "RadioButton",
        "ScrollBar",
        "Slider",
        "Spinner",
        "StatusBar",
        "Tab",
        "TabItem",
        "Text",
        "ToolBar",
        "ToolTip",
        "Tree",
        "TreeItem",
        "Custom",
        "Group",
        "Thumb",
        "DataGrid",
        "DataItem",
        "Document",
        "SplitButton",
        "Window",
        "Pane",
        "Header",
        "HeaderItem",
        "Table",
        "TitleBar",
        "Separator",
        "SemanticZoom",
        "AppBar",
    ];
    id.checked_sub(50000)
        .and_then(|i| usize::try_from(i).ok())
        .and_then(|i| NAMES.get(i))
        .map_or_else(|| format!("ControlType({id})"), |name| (*name).to_string())
}

pub fn heading_level(id: i32) -> Option<i32> {
    let level = id - 80050;
    (1..=9).contains(&level).then_some(level)
}

fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn line(depth: usize, element: &Element) -> String {
    let mut out = "  ".repeat(depth);
    out.push_str(&control_type_name(element.control_type));
    out.push(' ');
    out.push_str(&quoted(&element.name));
    if let Some(value) = &element.value {
        out.push_str(" value=");
        out.push_str(&quoted(value));
    }
    if let Some(level) = element.heading_level.and_then(heading_level) {
        out.push_str(&format!(" level={level}"));
    }
    match element.live {
        1 => out.push_str(" live=polite"),
        2 => out.push_str(" live=assertive"),
        _ => {}
    }
    if element.focused {
        out.push_str(" focused");
    }
    if element.focusable {
        out.push_str(" focusable");
    }
    out
}

/// A cycle in a broken tree ends here.
const MAX_DEPTH: usize = 64;
const MAX_ELEMENTS: usize = 20_000;

/// The error is an `HRESULT`: 0 says that there is no such element.
pub trait Tree {
    type Node;
    fn first_child(&self, node: &Self::Node) -> Result<Self::Node, i32>;
    fn next_sibling(&self, node: &Self::Node) -> Result<Self::Node, i32>;
    fn read(&self, node: &Self::Node) -> Element;
}

pub fn walk<T: Tree>(tree: &T, root: &T::Node, show: impl FnMut(String)) -> Result<(), String> {
    let mut walk = Walk {
        tree,
        show,
        count: 0,
        failures: Vec::new(),
    };
    walk.visit(root, 0);
    if walk.count >= MAX_ELEMENTS {
        eprintln!("ryn-win-session: the dump stopped after {MAX_ELEMENTS} elements");
    }
    match walk.failures.first() {
        None => Ok(()),
        Some(first) => Err(format!(
            "the tree is not complete: failed reads: {}, the first with {first:#X}",
            walk.failures.len()
        )),
    }
}

struct Walk<'a, T, F> {
    tree: &'a T,
    show: F,
    count: usize,
    failures: Vec<i32>,
}

impl<T: Tree, F: FnMut(String)> Walk<'_, T, F> {
    fn visit(&mut self, node: &T::Node, depth: usize) {
        if self.count >= MAX_ELEMENTS {
            return;
        }
        self.count += 1;
        (self.show)(line(depth, &self.tree.read(node)));
        if depth >= MAX_DEPTH {
            return;
        }
        let mut child = self.found(self.tree.first_child(node));
        while let Some(next) = child {
            self.visit(&next, depth + 1);
            if self.count >= MAX_ELEMENTS {
                return;
            }
            child = self.found(self.tree.next_sibling(&next));
        }
    }

    fn found(&mut self, answer: Result<T::Node, i32>) -> Option<T::Node> {
        if let Err(code) = &answer
            && *code != 0
        {
            self.failures.push(*code);
        }
        answer.ok()
    }
}

#[cfg(test)]
#[path = "uia_tests.rs"]
mod tests;
