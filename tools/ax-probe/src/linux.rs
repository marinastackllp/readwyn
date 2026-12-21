//! The Linux client: AT-SPI on the accessibility bus of D-Bus, through `zbus`. The app
//! (AccessKit, `accesskit_unix`) serves its tree on that bus while the property
//! `org.a11y.Status.IsEnabled` of the session bus is true ([`enable`]). Keys go through the
//! device event controller of the registry, which sends them with XTEST on X11: the keys of
//! a user's keyboard (`docs/ui/accessibility.md`, "Known traps").
//!
//! To read the tree with `gdbus`, without Orca and without this probe: turn on
//! `org.gnome.desktop.interface toolkit-accessibility`, find the connection of the `readwyn`
//! process on the bus of `org.a11y.Bus.GetAddress` (`GetConnectionUnixProcessID`), and call
//! `org.a11y.atspi.Accessible.GetChildren` from `/org/a11y/atspi/accessible/root`.
//! `Accessible.GetRole` works for the nodes of AccessKit, and the walk of this probe calls it;
//! `GetRoleName` gives nothing.
//! `gdbus` writes `objectpath` only before the first path of a list of children.
//! `Text.GetAttributeRun OFFSET false` of the document gives the language of a passage.

use std::cell::RefCell;

use zbus::Connection;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

use std::time::{Duration, Instant};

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

/// The bits of `GetState` (`AtspiStateType`): two words of 32 bits.
const STATE_ACTIVE: u32 = 1;
const STATE_ENABLED: u32 = 8;
const STATE_FOCUSED: u32 = 12;

/// The kinds of `GenerateKeyboardEvent` (`AtspiKeySynthType`).
const KEY_PRESS: u32 = 0;
const KEY_RELEASE: u32 = 1;
const KEY_PRESSRELEASE: u32 = 2;
const KEY_STRING: u32 = 4;

/// The deepest level of the tree that a snapshot reads. The library window of the app is
/// less than 30 levels deep.
const MAX_DEPTH: usize = 64;

/// The time that the window manager has to activate the window of the app before a key.
const ACTIVATE_LIMIT: Duration = Duration::from_secs(3);

/// The time that one call of D-Bus has for its answer. zbus waits for ever by default, and
/// an app that hangs would hang the snapshot with it.
pub const CALL_LIMIT: Duration = Duration::from_secs(5);

/// The D-Bus error of an object that went away, as AccessKit gives it for a node that the
/// app removed during a walk.
const UNKNOWN_OBJECT: &str = "org.freedesktop.DBus.Error.UnknownObject";

type Result<T> = std::result::Result<T, String>;

/// An object of the bus: the unique name of its connection and its path.
type Handle = (String, OwnedObjectPath);

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Turns on the accessibility of the session: AccessKit then serves the tree of each app
/// on the accessibility bus. An app that starts later serves it from its start.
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

/// The session bus, with [`CALL_LIMIT`] on each call.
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

/// The tree of one app on the accessibility bus.
pub struct App {
    pid: u32,
    bus: Connection,
    root: Handle,
    /// The objects of the last snapshot, by the id of their node.
    handles: RefCell<Vec<Handle>>,
}

impl App {
    /// The app of the process `pid`. An error while the app has not yet served its tree:
    /// the caller tries again.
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

    /// A snapshot of the tree: the application, its windows, and their nodes. The children
    /// of a document are not read ([`is_document`]). A call that fails or gets no answer in
    /// [`CALL_LIMIT`] makes the snapshot an error, never a smaller tree: only a node that
    /// went away during the walk is left out.
    pub fn snapshot(&self) -> Result<Node> {
        let mut handles = Vec::new();
        let node = zbus::block_on(read_node(&self.bus, &self.root, 0, &mut handles))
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

    /// Presses the node `id` of the last snapshot: its first action, as a screen reader
    /// presses a control.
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

    /// Gives the keyboard focus to the node `id` of the last snapshot.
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

    /// Clicks the middle of the node `id` of the last snapshot with the pointer of the
    /// system (XTEST), after its window comes to the front.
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

    /// The selected text of the node `id` of the last snapshot: empty if nothing is
    /// selected.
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

    /// Brings the window of the app to the front, as a click on its entry in the task bar
    /// does, and waits until the window manager made it active. A desktop does not give the
    /// focus to the window of an app that a service started.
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

    /// Presses a key with its modifiers, for example `ctrl-q`, `shift-tab`, or `right`, as
    /// the keyboard does. The key goes to the window that has the focus of the system, so
    /// the window of the app comes to the front first ([`App::activate`]).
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

    /// Types `text`, as an input method does: each character with the key of its symbol.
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

/// A failed call: its text, and whether the object went away.
#[derive(Debug)]
struct CallError {
    text: String,
    gone: bool,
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
            let gone =
                matches!(&e, zbus::Error::MethodError(name, _, _) if name.as_str() == UNKNOWN_OBJECT);
            CallError {
                text: format!("{interface}.{method} of {path}: {e}"),
                gone,
            }
        })?;
    reply.body().deserialize().map_err(|e| CallError {
        text: format!("{interface}.{method} of {path}: {e}"),
        gone: false,
    })
}

async fn property(
    bus: &Connection,
    handle: &Handle,
    interface: &str,
    name: &str,
) -> Option<OwnedValue> {
    call(
        bus,
        &handle.0,
        handle.1.as_str(),
        PROPERTIES,
        "Get",
        &(interface, name),
    )
    .await
    .ok()
}

async fn string_property(bus: &Connection, handle: &Handle, name: &str) -> String {
    property(bus, handle, ACCESSIBLE, name)
        .await
        .and_then(|v| String::try_from(v).ok())
        .unwrap_or_default()
}

/// The value of a node: the text of a text field, or the number of a slider.
async fn value(bus: &Connection, handle: &Handle, role: &str) -> String {
    match role {
        "textfield" => call::<_, String>(
            bus,
            &handle.0,
            handle.1.as_str(),
            TEXT,
            "GetText",
            &(0i32, -1i32),
        )
        .await
        .unwrap_or_default(),
        "slider" | "progress" => property(bus, handle, VALUE, "CurrentValue")
            .await
            .and_then(|v| f64::try_from(v).ok())
            .map(|n| n.to_string())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

/// The names of the AT-SPI roles, by their number (`AtspiRole` of `atspi-constants.h`).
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

/// The AT-SPI name of the role `number`, as `GetRoleName` gives it.
pub fn role_name(number: u32) -> &'static str {
    usize::try_from(number)
        .ok()
        .and_then(|n| ROLE_NAMES.get(n))
        .copied()
        .unwrap_or("unknown")
}

fn read_node<'a>(
    bus: &'a Connection,
    handle: &'a Handle,
    depth: usize,
    handles: &'a mut Vec<Handle>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = std::result::Result<Node, CallError>> + 'a>>
{
    Box::pin(async move {
        let id = handles.len();
        handles.push(handle.clone());
        let number: u32 = call(
            bus,
            &handle.0,
            handle.1.as_str(),
            ACCESSIBLE,
            "GetRole",
            &(),
        )
        .await?;
        let native_role = role_name(number).to_owned();
        let role = atspi_role(&native_role);
        let state: Vec<u32> = call(
            bus,
            &handle.0,
            handle.1.as_str(),
            ACCESSIBLE,
            "GetState",
            &(),
        )
        .await?;
        let bit = |n: u32| state.first().is_some_and(|w| w & (1 << n) != 0);
        let bounds: Option<Rect> = call::<_, (i32, i32, i32, i32)>(
            bus,
            &handle.0,
            handle.1.as_str(),
            COMPONENT,
            "GetExtents",
            &(0u32,),
        )
        .await
        .ok()
        .map(|(x, y, w, h)| Rect {
            x: f64::from(x),
            y: f64::from(y),
            width: f64::from(w),
            height: f64::from(h),
        });
        let mut node = Node {
            id,
            name: string_property(bus, handle, "Name").await,
            description: string_property(bus, handle, "Description").await,
            value: value(bus, handle, &role).await,
            focused: bit(STATE_FOCUSED),
            enabled: bit(STATE_ENABLED),
            active: bit(STATE_ACTIVE),
            bounds,
            role,
            native_role,
            children: Vec::new(),
        };
        if is_document(&node.role) || depth >= MAX_DEPTH {
            return Ok(node);
        }
        let children: Vec<(String, OwnedObjectPath)> = call(
            bus,
            &handle.0,
            handle.1.as_str(),
            ACCESSIBLE,
            "GetChildren",
            &(),
        )
        .await?;
        for child in children {
            match read_node(bus, &child, depth + 1, handles).await {
                Ok(child) => node.children.push(child),
                // A node that went away during the walk is left out.
                Err(e) if e.gone => {}
                Err(e) => return Err(e),
            }
        }
        Ok(node)
    })
}

/// The X11 key codes of the US layout (evdev): the modifiers, then the key.
pub fn parse_key(spec: &str) -> Result<(Vec<i32>, i32)> {
    let mut parts: Vec<&str> = spec.split('-').collect();
    // `ctrl--` is Ctrl with the minus key.
    if spec.ends_with("--") {
        parts.pop();
        parts.pop();
        parts.push("-");
    }
    let key = parts.pop().ok_or_else(|| format!("no key in {spec}"))?;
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
            // 1 to 9 are 10 to 18, and 0 is 19.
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
