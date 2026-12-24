use std::time::{Duration, Instant};

use crate::tree::{Node, Rect, is_document, mac_role};

const MAX_DEPTH: usize = 64;

/// `kAXErrorInvalidUIElement`.
const GONE: i32 = -25202;

/// `kAXErrorFailure`. The open panel of the system always gives it for `AXValue` of an element.
const FAILED: i32 = -25200;

const CONTROLS: [&str; 12] = [
    "AXButton",
    "AXCheckBox",
    "AXRadioButton",
    "AXTextField",
    "AXTextArea",
    "AXLink",
    "AXMenuItem",
    "AXMenuButton",
    "AXPopUpButton",
    "AXSlider",
    "AXImage",
    "AXTab",
];

const WINDOW_BUTTONS: [&str; 4] = [
    "AXCloseButton",
    "AXMinimizeButton",
    "AXZoomButton",
    "AXFullScreenButton",
];

/// `AXValue` of another control is its state: "true", "false", or a number.
const TEXT_IS_THE_VALUE: [&str; 3] = ["AXTextField", "AXTextArea", "AXPopUpButton"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Failure {
    pub attribute: &'static str,
    pub status: i32,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} failed ({})", self.attribute, self.status)
    }
}

/// An attribute that the element does not have gives an empty text, `None`, or no element. Each
/// other failure is an error.
pub trait Source: Clone {
    fn text(&self, attribute: &'static str) -> Result<String, Failure>;
    fn flag(&self, attribute: &'static str) -> Result<Option<bool>, Failure>;
    fn bounds(&self) -> Result<Option<Rect>, Failure>;
    fn elements(&self, attribute: &'static str) -> Result<Vec<Self>, Failure>;
    fn actions(&self) -> Result<Vec<String>, Failure>;
}

pub fn name_of<E>(text: impl Fn(&'static str) -> Result<String, E>) -> Result<String, E> {
    let title = text("AXTitle")?;
    if !title.is_empty() {
        return Ok(title);
    }
    let description = text("AXDescription")?;
    if !description.is_empty() {
        return Ok(description);
    }
    if text("AXRole")? == "AXStaticText" {
        return text("AXValue");
    }
    Ok(String::new())
}

fn silent(failure: Failure) -> String {
    format!("the app does not answer: {failure}")
}

pub fn read_app<S: Source>(app: &S, elements: &mut Vec<S>) -> Result<Node, String> {
    let mut root = node_of(app, elements).map_err(silent)?;
    root.active = app.flag("AXFrontmost").map_err(silent)? == Some(true);
    for window in app.elements("AXWindows").map_err(silent)? {
        if let Some(node) = read_node(&window, 1, elements)? {
            root.children.push(node);
        }
    }
    Ok(root)
}

fn answered<T: Default>(read: Result<T, Failure>) -> Result<T, Failure> {
    match read {
        Err(failure) if failure.status == FAILED => Ok(T::default()),
        read => read,
    }
}

pub struct Control<S> {
    pub element: S,
    pub role: String,
}

pub struct Check<S> {
    pub checked: usize,
    pub faults: Vec<S>,
}

pub fn unnamed<S: Source>(app: &S, limit: Duration) -> Result<Check<S>, String> {
    check(app, "AXChildren", limit, |control| {
        without_a_name(control).map(Some)
    })
}

/// Voice Control and Switch Control need `AXPress`, or `AXIncrement` for a slider. They use a text
/// field by its focus.
pub fn actionless<S: Source>(app: &S, limit: Duration) -> Result<Check<S>, String> {
    check(app, "AXWindows", limit, |control| {
        let bounds = answered(control.element.bounds())?;
        if control.role == "AXImage" || bounds.is_none_or(|b| b.width < 1.0 || b.height < 1.0) {
            return Ok(None);
        }
        let needed = match control.role.as_str() {
            "AXTextField" | "AXTextArea" => return Ok(Some(false)),
            "AXSlider" => "AXIncrement",
            _ => "AXPress",
        };
        let actions = control.element.actions()?;
        Ok(Some(!actions.iter().any(|action| action == needed)))
    })
}

fn check<S: Source>(
    app: &S,
    part: &'static str,
    limit: Duration,
    faulty: impl Fn(&Control<S>) -> Result<Option<bool>, Failure>,
) -> Result<Check<S>, String> {
    let mut found = Check {
        checked: 0,
        faults: Vec::new(),
    };
    for control in controls(app, part, limit)? {
        if let Some(Some(fault)) = unless_gone(faulty(&control)).map_err(silent)? {
            found.checked += 1;
            if fault {
                found.faults.push(control.element);
            }
        }
    }
    // Each element of an app that ended is gone too.
    app.text("AXRole").map_err(silent)?;
    if found.checked == 0 {
        return Err("the check read no control".to_owned());
    }
    Ok(found)
}

/// The first question to a window gets an empty tree: the window sends its tree with its next
/// frame.
pub fn controls<S: Source>(
    app: &S,
    part: &'static str,
    limit: Duration,
) -> Result<Vec<Control<S>>, String> {
    let start = Instant::now();
    loop {
        let mut controls = Vec::new();
        let mut windows = Vec::new();
        for top in app.elements(part).map_err(silent)? {
            let before = controls.len();
            let role = unless_gone(collect(&top, 1, &mut controls)).map_err(silent)?;
            if role.as_deref() == Some("AXWindow") {
                windows.push(controls.len() > before);
            }
        }
        let late = start.elapsed() >= limit;
        if windows.contains(&true) && (late || !windows.contains(&false)) {
            return Ok(controls);
        }
        if late {
            return Err(if windows.is_empty() {
                "the app has no window".to_owned()
            } else {
                "the windows of the app gave no control".to_owned()
            });
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn unless_gone<T>(read: Result<T, Failure>) -> Result<Option<T>, Failure> {
    match read {
        Err(failure) if failure.status == GONE => Ok(None),
        read => read.map(Some),
    }
}

fn collect<S: Source>(
    element: &S,
    depth: usize,
    controls: &mut Vec<Control<S>>,
) -> Result<String, Failure> {
    let role = element.text("AXRole")?;
    if CONTROLS.contains(&role.as_str())
        && !WINDOW_BUTTONS.contains(&answered(element.text("AXSubrole"))?.as_str())
    {
        controls.push(Control {
            element: element.clone(),
            role: role.clone(),
        });
    }
    if depth < MAX_DEPTH {
        for child in element.elements("AXChildren")? {
            unless_gone(collect(&child, depth + 1, controls))?;
        }
    }
    Ok(role)
}

fn without_a_name<S: Source>(control: &Control<S>) -> Result<bool, Failure> {
    let role = control.role.as_str();
    let text = |attribute| answered(control.element.text(attribute));
    // A separator of a menu is a disabled item without a title.
    if role == "AXMenuItem" && answered(control.element.flag("AXEnabled"))? == Some(false) {
        return Ok(false);
    }
    let shows_text = TEXT_IS_THE_VALUE.contains(&role) && !text("AXValue")?.is_empty();
    Ok(name_of(text)?.is_empty() && !shows_text && text("AXPlaceholderValue")?.is_empty())
}

fn node_of<S: Source>(element: &S, elements: &mut Vec<S>) -> Result<Node, Failure> {
    let id = elements.len();
    elements.push(element.clone());
    let native_role = element.text("AXRole")?;
    let subrole = answered(element.text("AXSubrole"))?;
    Ok(Node {
        id,
        role: mac_role(&native_role, &subrole),
        native_role,
        name: name_of(|attribute| answered(element.text(attribute)))?,
        value: answered(element.text("AXValue"))?,
        description: answered(element.text("AXDescription"))?,
        focused: answered(element.flag("AXFocused"))? == Some(true),
        enabled: answered(element.flag("AXEnabled"))? != Some(false),
        active: answered(element.flag("AXMain"))? == Some(true),
        bounds: answered(element.bounds())?,
        children: Vec::new(),
    })
}

fn read_node<S: Source>(
    element: &S,
    depth: usize,
    elements: &mut Vec<S>,
) -> Result<Option<Node>, String> {
    let mut node = match node_of(element, elements) {
        Err(failure) if failure.status == GONE => return Ok(None),
        Err(failure) => return Err(failure.to_string()),
        Ok(node) => node,
    };
    if is_document(&node.role) || depth >= MAX_DEPTH {
        return Ok(Some(node));
    }
    let children = match element.elements("AXChildren") {
        Err(failure) if failure.status == GONE => return Ok(None),
        Err(failure) => return Err(format!("{}: {failure}", node.role)),
        Ok(children) => children,
    };
    for child in children {
        if let Some(child) = read_node(&child, depth + 1, elements)? {
            node.children.push(child);
        }
    }
    Ok(Some(node))
}

#[cfg(test)]
#[path = "mac_tree_tests.rs"]
mod tests;
