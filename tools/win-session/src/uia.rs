//! The words of `ryn-win-session uia [TITLE]`: the dump of the UI Automation tree of a
//! window, as a screen reader sees it (docs/ui/accessibility.md). It takes the place of
//! `tools/ax-probe tree` on Windows.
//!
//! Each element of the control view is one line: two spaces of indent for each level, the
//! control type, the name in quotes, and then these parts if they apply:
//!
//! | Part | When |
//! |---|---|
//! | `value="…"` | The element has the Value pattern. |
//! | `level=N` | The element is a heading of level N. |
//! | `live=polite` or `live=assertive` | The element is a live region. |
//! | `focused` | The element has the keyboard focus. |
//! | `focusable` | The element can take the keyboard focus. |
//!
//! Example: `    Button "Add books" focusable`.

/// The title that `uia` looks for when it gets none.
pub const DEFAULT_TITLE: &str = "Readwyn";

/// The title of the window to dump: the one word after `uia`, else [`DEFAULT_TITLE`].
pub fn parse(words: &[String]) -> Result<String, String> {
    match words {
        [] => Ok(DEFAULT_TITLE.to_string()),
        [title] if !title.is_empty() => Ok(title.clone()),
        _ => Err("usage: ryn-win-session uia [TITLE]".into()),
    }
}

/// True if the window title `title` contains `wanted`, without regard to case.
pub fn title_matches(title: &str, wanted: &str) -> bool {
    title.to_lowercase().contains(&wanted.to_lowercase())
}

/// What the dump shows of one element.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Element {
    /// The `UIA_CONTROLTYPE_ID` of the element.
    pub control_type: i32,
    pub name: String,
    /// The value of the Value pattern, if the element has the pattern.
    pub value: Option<String>,
    /// The `UIA_HEADINGLEVEL_ID` of the element, if UI Automation gives one.
    pub heading_level: Option<i32>,
    /// The `LiveSetting` of the element: 0 off, 1 polite, 2 assertive.
    pub live: i32,
    pub focused: bool,
    pub focusable: bool,
}

/// The name of a `UIA_CONTROLTYPE_ID`, without `UIA_` and `ControlTypeId`.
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
    // The ids of the control types go from 50000 (Button) to 50040 (AppBar).
    id.checked_sub(50000)
        .and_then(|i| usize::try_from(i).ok())
        .and_then(|i| NAMES.get(i))
        .map_or_else(|| format!("ControlType({id})"), |name| (*name).to_string())
}

/// The level of a heading from its `UIA_HEADINGLEVEL_ID`: `HeadingLevel1` (80051) to
/// `HeadingLevel9` (80059). `HeadingLevel_None` (80050) and every other id give `None`.
pub fn heading_level(id: i32) -> Option<i32> {
    let level = id - 80050;
    (1..=9).contains(&level).then_some(level)
}

/// A text in quotes, with its quotes, backslashes, and line breaks escaped: one element
/// stays on one line.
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

/// The line of `element` at the level `depth` of the tree (0 is the window).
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

#[cfg(test)]
#[path = "uia_tests.rs"]
mod tests;
