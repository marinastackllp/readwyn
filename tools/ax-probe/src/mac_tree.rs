use crate::tree::{Node, Rect, is_document, mac_role};

const MAX_DEPTH: usize = 64;

/// `kAXErrorInvalidUIElement`.
const GONE: i32 = -25202;

/// `kAXErrorFailure`. The open panel of the system always gives it for `AXValue` of an element.
const FAILED: i32 = -25200;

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

pub fn read_app<S: Source>(app: &S, elements: &mut Vec<S>) -> Result<Node, String> {
    let silent = |failure: Failure| format!("the app does not answer: {failure}");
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
