//! `GetRole` works for the nodes of AccessKit. `GetRoleName` gives nothing.

use std::cell::RefCell;

use futures::StreamExt;
use zbus::Connection;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

use std::time::{Duration, Instant};

use crate::keys;
use crate::tree::{Node, Rect, atspi_role, is_document};
use crate::x11::Display;

const REGISTRY: &str = "org.a11y.atspi.Registry";
const ROOT: &str = "/org/a11y/atspi/accessible/root";
const ACCESSIBLE: &str = "org.a11y.atspi.Accessible";
const COMPONENT: &str = "org.a11y.atspi.Component";
const ACTION: &str = "org.a11y.atspi.Action";
const TEXT: &str = "org.a11y.atspi.Text";
const VALUE: &str = "org.a11y.atspi.Value";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const CONTROLLER_PATH: &str = "/org/a11y/atspi/registry/deviceeventcontroller";
const CONTROLLER: &str = "org.a11y.atspi.DeviceEventController";

const STATE_ACTIVE: u32 = 1;
const STATE_ENABLED: u32 = 8;
const STATE_FOCUSED: u32 = 12;

const KEY_PRESS: u32 = 0;
const KEY_RELEASE: u32 = 1;
const KEY_PRESSRELEASE: u32 = 2;
const KEY_STRING: u32 = 4;

const MAX_DEPTH: usize = 64;

/// For each parent, not for the snapshot: the subtrees of the children multiply it.
const CHILDREN_AT_ONCE: usize = 8;

const ACTIVATE_LIMIT: Duration = Duration::from_secs(3);

/// zbus waits for ever by default.
pub const CALL_LIMIT: Duration = Duration::from_secs(5);

const UNKNOWN_OBJECT: &str = "org.freedesktop.DBus.Error.UnknownObject";

const LACKS: [&str; 5] = [
    "org.freedesktop.DBus.Error.UnknownInterface",
    "org.freedesktop.DBus.Error.UnknownProperty",
    "org.freedesktop.DBus.Error.UnknownMethod",
    "org.freedesktop.DBus.Error.NotSupported",
    "org.freedesktop.DBus.Error.InvalidArgs",
];

type Result<T> = std::result::Result<T, String>;

type Handle = (String, OwnedObjectPath);

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// AccessKit serves the tree of an app only while this property is true.
pub fn enable() -> Result<()> {
    zbus::block_on(async {
        let session = session_bus().await?;
        session
            .call_method(
                Some("org.a11y.Bus"),
                "/org/a11y/bus",
                Some(PROPERTIES),
                "Set",
                &(
                    "org.a11y.Status",
                    "IsEnabled",
                    zbus::zvariant::Value::from(true),
                ),
            )
            .await
            .map_err(error)?;
        Ok(())
    })
}

async fn session_bus() -> Result<Connection> {
    zbus::connection::Builder::session()
        .map_err(error)?
        .method_timeout(CALL_LIMIT)
        .build()
        .await
        .map_err(error)
}

async fn accessibility_bus() -> Result<Connection> {
    let session = session_bus().await?;
    let reply = session
        .call_method(
            Some("org.a11y.Bus"),
            "/org/a11y/bus",
            Some("org.a11y.Bus"),
            "GetAddress",
            &(),
        )
        .await
        .map_err(error)?;
    let address: String = reply.body().deserialize().map_err(error)?;
    zbus::connection::Builder::address(address.as_str())
        .map_err(error)?
        .method_timeout(CALL_LIMIT)
        .build()
        .await
        .map_err(error)
}

pub struct App {
    pid: u32,
    bus: Connection,
    root: Handle,
    handles: RefCell<Vec<Handle>>,
}

impl App {
    pub fn connect(pid: u32) -> Result<App> {
        zbus::block_on(async {
            let bus = accessibility_bus().await?;
            let apps: Vec<(String, OwnedObjectPath)> =
                call(&bus, REGISTRY, ROOT, ACCESSIBLE, "GetChildren", &()).await?;
            for (name, path) in apps {
                let owner: Result<u32> = call(
                    &bus,
                    "org.freedesktop.DBus",
                    "/org/freedesktop/DBus",
                    "org.freedesktop.DBus",
                    "GetConnectionUnixProcessID",
                    &(name.as_str(),),
                )
                .await
                .map_err(String::from);
                if owner == Ok(pid) {
                    return Ok(App {
                        pid,
                        bus,
                        root: (name, path),
                        handles: RefCell::new(Vec::new()),
                    });
                }
            }
            Err(format!(
                "the process {pid} has no tree on the accessibility bus"
            ))
        })
    }

    /// A name or value that gets no answer makes the snapshot an error, never an empty text: with
    /// one, a wait until a control is gone would pass too early.
    pub fn snapshot(&self) -> Result<Node> {
        let mut handles = Vec::new();
        let node = zbus::block_on(read_tree(&self.bus, self.root.clone(), 0, &mut handles))
            .map_err(|e| e.text)?;
        *self.handles.borrow_mut() = handles;
        Ok(node)
    }

    fn handle(&self, id: usize) -> Result<Handle> {
        self.handles
            .borrow()
            .get(id)
            .cloned()
            .ok_or_else(|| format!("no node {id} in the last snapshot"))
    }

    pub fn press(&self, id: usize) -> Result<()> {
        let (name, path) = self.handle(id)?;
        zbus::block_on(async {
            let done: bool = call(
                &self.bus,
                &name,
                path.as_str(),
                ACTION,
                "DoAction",
                &(0i32,),
            )
            .await?;
            if done {
                Ok(())
            } else {
                Err("the node refused its action".to_owned())
            }
        })
    }

    pub fn focus(&self, id: usize) -> Result<()> {
        let (name, path) = self.handle(id)?;
        zbus::block_on(async {
            let done: bool =
                call(&self.bus, &name, path.as_str(), COMPONENT, "GrabFocus", &()).await?;
            if done {
                Ok(())
            } else {
                Err("the node took no focus".to_owned())
            }
        })
    }

    pub fn click(&self, id: usize) -> Result<()> {
        let (name, path) = self.handle(id)?;
        self.activate()?;
        zbus::block_on(async {
            let (x, y, w, h): (i32, i32, i32, i32) = call(
                &self.bus,
                &name,
                path.as_str(),
                COMPONENT,
                "GetExtents",
                &(0u32,),
            )
            .await?;
            if w <= 0 || h <= 0 {
                return Err("the node has no bounds".to_owned());
            }
            self.bus
                .call_method(
                    Some(REGISTRY),
                    CONTROLLER_PATH,
                    Some(CONTROLLER),
                    "GenerateMouseEvent",
                    &(x + w / 2, y + h / 2, "b1c"),
                )
                .await
                .map_err(error)?;
            Ok(())
        })
    }

    pub fn selected_text(&self, id: usize) -> Result<String> {
        let (name, path) = self.handle(id)?;
        zbus::block_on(async {
            let count: i32 =
                call(&self.bus, &name, path.as_str(), TEXT, "GetNSelections", &()).await?;
            if count < 1 {
                return Ok(String::new());
            }
            let (start, end): (i32, i32) = call(
                &self.bus,
                &name,
                path.as_str(),
                TEXT,
                "GetSelection",
                &(0i32,),
            )
            .await?;
            let text: String = call(
                &self.bus,
                &name,
                path.as_str(),
                TEXT,
                "GetText",
                &(start, end),
            )
            .await?;
            Ok(text)
        })
    }

    /// A desktop does not give the focus to the window of an app that a service started.
    pub fn activate(&self) -> Result<()> {
        let display = Display::open()?;
        let windows = display.windows_of(self.pid)?;
        let Some(&window) = windows.first() else {
            return Err(format!("the process {} has no window", self.pid));
        };
        if windows.contains(&display.active_window()?) {
            return Ok(());
        }
        display.activate(window)?;
        let start = Instant::now();
        while start.elapsed() < ACTIVATE_LIMIT {
            if windows.contains(&display.active_window()?) {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Err(format!(
            "the window manager did not activate the window of the process {} in {} s",
            self.pid,
            ACTIVATE_LIMIT.as_secs()
        ))
    }

    pub fn key(&self, spec: &str) -> Result<()> {
        let (modifiers, key) = parse_key(spec)?;
        self.activate()?;
        zbus::block_on(async {
            for code in &modifiers {
                self.generate(*code, "", KEY_PRESS).await?;
            }
            let sent = self.generate(key, "", KEY_PRESSRELEASE).await;
            for code in modifiers.iter().rev() {
                self.generate(*code, "", KEY_RELEASE).await?;
            }
            sent
        })
    }

    pub fn type_text(&self, text: &str) -> Result<()> {
        self.activate()?;
        zbus::block_on(self.generate(0, text, KEY_STRING))
    }

    async fn generate(&self, code: i32, text: &str, kind: u32) -> Result<()> {
        self.bus
            .call_method(
                Some(REGISTRY),
                CONTROLLER_PATH,
                Some(CONTROLLER),
                "GenerateKeyboardEvent",
                &(code, text, kind),
            )
            .await
            .map_err(error)?;
        Ok(())
    }
}

#[derive(Debug)]
struct CallError {
    text: String,
    gone: bool,
    /// The node has no such interface or property.
    lacks: bool,
}

impl From<CallError> for String {
    fn from(e: CallError) -> String {
        e.text
    }
}

async fn call<B, R>(
    bus: &Connection,
    destination: &str,
    path: &str,
    interface: &str,
    method: &str,
    body: &B,
) -> std::result::Result<R, CallError>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
    R: for<'d> serde::Deserialize<'d> + zbus::zvariant::Type,
{
    let reply = bus
        .call_method(Some(destination), path, Some(interface), method, body)
        .await
        .map_err(|e| {
            let name = match &e {
                zbus::Error::MethodError(name, _, _) => name.as_str(),
                _ => "",
            };
            CallError {
                text: format!("{interface}.{method} of {path}: {e}"),
                gone: name == UNKNOWN_OBJECT,
                lacks: LACKS.contains(&name),
            }
        })?;
    reply.body().deserialize().map_err(|e| CallError {
        text: format!("{interface}.{method} of {path}: {e}"),
        gone: false,
        lacks: false,
    })
}

async fn property(
    bus: &Connection,
    handle: &Handle,
    interface: &str,
    name: &str,
) -> std::result::Result<Option<OwnedValue>, CallError> {
    let read = call(
        bus,
        &handle.0,
        handle.1.as_str(),
        PROPERTIES,
        "Get",
        &(interface, name),
    )
    .await;
    match read {
        Err(e) if e.lacks => Ok(None),
        read => read.map(Some),
    }
}

async fn string_property(
    bus: &Connection,
    handle: &Handle,
    name: &str,
) -> std::result::Result<String, CallError> {
    let value = property(bus, handle, ACCESSIBLE, name).await?;
    Ok(value
        .and_then(|v| String::try_from(v).ok())
        .unwrap_or_default())
}

async fn value(
    bus: &Connection,
    handle: &Handle,
    role: &str,
) -> std::result::Result<String, CallError> {
    let read = match role {
        "textfield" => {
            call::<_, String>(
                bus,
                &handle.0,
                handle.1.as_str(),
                TEXT,
                "GetText",
                &(0i32, -1i32),
            )
            .await
        }
        "slider" | "progress" => property(bus, handle, VALUE, "CurrentValue").await.map(|v| {
            v.and_then(|v| f64::try_from(v).ok())
                .map(|n| n.to_string())
                .unwrap_or_default()
        }),
        _ => Ok(String::new()),
    };
    match read {
        // AccessKit answers UnknownObject for the text of an empty field that is still there.
        Err(e) if e.lacks || e.gone => Ok(String::new()),
        read => read,
    }
}

/// The index is the number of the role (`AtspiRole` of `atspi-constants.h`).
const ROLE_NAMES: &[&str] = &[
    "invalid",
    "accelerator label",
    "alert",
    "animation",
    "arrow",
    "calendar",
    "canvas",
    "check box",
    "check menu item",
    "color chooser",
    "column header",
    "combo box",
    "date editor",
    "desktop icon",
    "desktop frame",
    "dial",
    "dialog",
    "directory pane",
    "drawing area",
    "file chooser",
    "filler",
    "focus traversable",
    "font chooser",
    "frame",
    "glass pane",
    "html container",
    "icon",
    "image",
    "internal frame",
    "label",
    "layered pane",
    "list",
    "list item",
    "menu",
    "menu bar",
    "menu item",
    "option pane",
    "page tab",
    "page tab list",
    "panel",
    "password text",
    "popup menu",
    "progress bar",
    "push button",
    "radio button",
    "radio menu item",
    "root pane",
    "row header",
    "scroll bar",
    "scroll pane",
    "separator",
    "slider",
    "spin button",
    "split pane",
    "status bar",
    "table",
    "table cell",
    "table column header",
    "table row header",
    "tearoff menu item",
    "terminal",
    "text",
    "toggle button",
    "tool bar",
    "tool tip",
    "tree",
    "tree table",
    "unknown",
    "viewport",
    "window",
    "extended",
    "header",
    "footer",
    "paragraph",
    "ruler",
    "application",
    "autocomplete",
    "editbar",
    "embedded",
    "entry",
    "chart",
    "caption",
    "document frame",
    "heading",
    "page",
    "section",
    "redundant object",
    "form",
    "link",
    "input method window",
    "table row",
    "tree item",
    "document spreadsheet",
    "document presentation",
    "document text",
    "document web",
    "document email",
    "comment",
    "list box",
    "grouping",
    "image map",
    "notification",
    "info bar",
    "level bar",
    "title bar",
    "block quote",
    "audio",
    "video",
    "definition",
    "article",
    "landmark",
    "log",
    "marquee",
    "math",
    "rating",
    "timer",
    "static",
    "math fraction",
    "math root",
    "subscript",
    "superscript",
    "description list",
    "description term",
    "description value",
    "footnote",
    "content deletion",
    "content insertion",
    "mark",
    "suggestion",
    "push button menu",
    "switch",
];

pub fn role_name(number: u32) -> &'static str {
    usize::try_from(number)
        .ok()
        .and_then(|n| ROLE_NAMES.get(n))
        .copied()
        .unwrap_or("unknown")
}

/// Reads the subtree of `handle`. The indexes of `handles` are the ids of the nodes, from the parent
/// down and in the order of the children.
async fn read_tree(
    bus: &Connection,
    handle: Handle,
    depth: usize,
    handles: &mut Vec<Handle>,
) -> std::result::Result<Node, CallError> {
    Ok(number(read_node(bus, handle, depth).await?, handles))
}

struct Read {
    handle: Handle,
    node: Node,
    children: Vec<Read>,
}

fn number(read: Read, handles: &mut Vec<Handle>) -> Node {
    let mut node = read.node;
    node.id = handles.len();
    handles.push(read.handle);
    node.children = read
        .children
        .into_iter()
        .map(|child| number(child, handles))
        .collect();
    node
}

/// Asks for the facts of a node together, and for some children at a time: a wait for each answer
/// before the next question makes a snapshot many times slower on a busy computer.
fn read_node(
    bus: &Connection,
    handle: Handle,
    depth: usize,
) -> std::pin::Pin<Box<dyn Future<Output = std::result::Result<Read, CallError>> + '_>> {
    Box::pin(async move {
        let (number, state, bounds, name, description) = futures::join!(
            ask::<_, u32>(bus, &handle, ACCESSIBLE, "GetRole", &()),
            ask::<_, Vec<u32>>(bus, &handle, ACCESSIBLE, "GetState", &()),
            ask::<_, (i32, i32, i32, i32)>(bus, &handle, COMPONENT, "GetExtents", &(0u32,)),
            string_property(bus, &handle, "Name"),
            string_property(bus, &handle, "Description"),
        );
        let native_role = role_name(number?).to_owned();
        let role = atspi_role(&native_role);
        let state = state?;
        let bit = |n: u32| state.first().is_some_and(|w| w & (1 << n) != 0);
        let bounds = bounds.ok().map(|(x, y, w, h)| Rect {
            x: f64::from(x),
            y: f64::from(y),
            width: f64::from(w),
            height: f64::from(h),
        });
        let mut node = Node {
            id: 0,
            name: name?,
            description: description?,
            value: String::new(),
            focused: bit(STATE_FOCUSED),
            enabled: bit(STATE_ENABLED),
            active: bit(STATE_ACTIVE),
            bounds,
            role,
            native_role,
            children: Vec::new(),
        };
        let leaf = is_document(&node.role) || depth >= MAX_DEPTH;
        let (value, handles) = futures::join!(value(bus, &handle, &node.role), async {
            if leaf {
                return Ok(Vec::new());
            }
            ask::<_, Vec<Handle>>(bus, &handle, ACCESSIBLE, "GetChildren", &()).await
        });
        node.value = value?;
        let mut reads = futures::stream::iter(handles?)
            .map(|child| read_node(bus, child, depth + 1))
            .buffered(CHILDREN_AT_ONCE);
        let mut children = Vec::new();
        while let Some(read) = reads.next().await {
            match read {
                Ok(child) => children.push(child),
                Err(e) if e.gone => {}
                Err(e) => return Err(e),
            }
        }
        drop(reads);
        Ok(Read {
            handle,
            node,
            children,
        })
    })
}

async fn ask<B, R>(
    bus: &Connection,
    handle: &Handle,
    interface: &str,
    method: &str,
    body: &B,
) -> std::result::Result<R, CallError>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
    R: for<'d> serde::Deserialize<'d> + zbus::zvariant::Type,
{
    call(bus, &handle.0, handle.1.as_str(), interface, method, body).await
}

/// The X11 key codes of the US layout (evdev).
pub fn parse_key(spec: &str) -> Result<(Vec<i32>, i32)> {
    let (parts, key) = keys::split(spec);
    let mut modifiers = Vec::new();
    for modifier in parts {
        modifiers.push(match modifier {
            "ctrl" => 37,
            "shift" => 50,
            "alt" => 64,
            "super" => 133,
            other => return Err(format!("unknown modifier {other} in {spec}")),
        });
    }
    let code = key_code(key).ok_or_else(|| format!("unknown key {key} in {spec}"))?;
    Ok((modifiers, code))
}

fn key_code(key: &str) -> Option<i32> {
    const LETTERS: &str = "qwertyuiop";
    const HOME_ROW: &str = "asdfghjkl";
    const BOTTOM_ROW: &str = "zxcvbnm";
    let rows: [(&str, i32); 3] = [(LETTERS, 24), (HOME_ROW, 38), (BOTTOM_ROW, 52)];
    if key.chars().count() == 1 {
        let c = key.chars().next()?;
        for (row, first) in rows {
            if let Some(at) = row.find(c) {
                return Some(first + i32::try_from(at).ok()?);
            }
        }
        if let Some(digit) = c.to_digit(10) {
            return Some(if digit == 0 {
                19
            } else {
                9 + i32::try_from(digit).ok()?
            });
        }
    }
    Some(match key {
        "escape" => 9,
        "-" | "minus" => 20,
        "=" | "equal" => 21,
        "backspace" => 22,
        "tab" => 23,
        "[" => 34,
        "]" => 35,
        "return" | "enter" => 36,
        ";" => 47,
        "'" => 48,
        "`" => 49,
        "\\" => 51,
        "," | "comma" => 59,
        "." | "period" => 60,
        "/" | "slash" => 61,
        "space" => 65,
        "f1" => 67,
        "f2" => 68,
        "f3" => 69,
        "f4" => 70,
        "f5" => 71,
        "f6" => 72,
        "f7" => 73,
        "f8" => 74,
        "f9" => 75,
        "f10" => 76,
        "f11" => 95,
        "f12" => 96,
        "home" => 110,
        "up" => 111,
        "pageup" => 112,
        "left" => 113,
        "right" => 114,
        "end" => 115,
        "down" => 116,
        "pagedown" => 117,
        "insert" => 118,
        "delete" => 119,
        _ => return None,
    })
}

#[cfg(test)]
#[path = "linux_tests.rs"]
mod tests;
