//! The MCP server of a stranger (docs/platforms/vm-linux.md, "The strangers"): JSON-RPC 2.0 over
//! standard input and output, one message on each line. Its tools are the only tools of
//! the agent type `stranger` (`tools/linux-driver/strangers/stranger.md`): the screen, the mouse, the
//! keyboard, and the writing of the chapter and the log of confusion. The texts of the
//! tools name nothing of the app.

use std::fs::OpenOptions;
use std::path::PathBuf;

use base64::Engine;
use serde_json::{Value, json};

use super::input::{self, Action, HEIGHT, WIDTH};
use super::record::{Confusion, Record};
use super::seat_file::{self, Kind, SeatFile};
use crate::incus::Result;

/// The versions of the protocol that this server speaks. It answers with the version of
/// the client if it is one of them, else with the first.
const VERSIONS: [&str; 4] = ["2025-06-18", "2025-03-26", "2024-11-05", "2025-11-25"];

/// Sends an action on the screen of a seat and returns a PNG of the screen after it. An
/// error costs the stranger no action.
pub trait Screen {
    fn act(&mut self, seat: &SeatFile, action: &Action) -> Result<Vec<u8>>;
}

/// The screen of a seat by the kind of its seat file: the X11 session of a Linux VM, or the
/// desktop session of a Windows VM (docs/platforms/vm-linux.md, "A Windows seat").
pub struct ByKind<L, W> {
    pub linux: L,
    pub windows: W,
}

impl<L: Screen, W: Screen> Screen for ByKind<L, W> {
    fn act(&mut self, seat: &SeatFile, action: &Action) -> Result<Vec<u8>> {
        match seat.kind {
            Kind::Linux => self.linux.act(seat, action),
            Kind::Windows => self.windows.act(seat, action),
        }
    }
}

/// What a stranger sees first: the system of the computer and the size of its screen.
fn welcome(kind: Kind, actions: u32) -> String {
    let system = match kind {
        Kind::Linux => "a Linux computer with the GNOME desktop",
        Kind::Windows => "a Windows 11 computer",
    };
    format!(
        "You sit at {system}. The screen is {WIDTH} × {HEIGHT} pixels: x goes from 0 at the left to {}, and y from 0 at the top to {}. Each tool of the mouse and the keyboard is one action and shows the screen after it. You have {actions} actions.",
        WIDTH - 1,
        HEIGHT - 1,
    )
}

struct Seat {
    place: SeatFile,
    record: Record,
}

pub struct Server<S: Screen> {
    pub(super) screen: S,
    seats: PathBuf,
    limit: u32,
    seat: Option<Seat>,
}

fn point_schema(x: &str, y: &str) -> Value {
    json!({
        x: {"type": "integer", "description": format!("From 0 (left) to {}.", WIDTH - 1)},
        y: {"type": "integer", "description": format!("From 0 (top) to {}.", HEIGHT - 1)},
    })
}

fn object(properties: Value, required: &[&str]) -> Value {
    json!({"type": "object", "properties": properties, "required": required})
}

fn merge(a: Value, b: Value) -> Value {
    let mut a = a;
    if let (Some(a), Some(b)) = (a.as_object_mut(), b.as_object()) {
        for (k, v) in b {
            a.insert(k.clone(), v.clone());
        }
    }
    a
}

/// The tools, in the order of `tools/list`.
fn tools() -> Value {
    let text = |description: &str| json!({"type": "string", "description": description});
    json!([
        {
            "name": "start",
            "description": "Sit down at the computer. Give the code of your task. Returns the screen.",
            "inputSchema": object(json!({"code": text("The code that your task gives.")}), &["code"]),
        },
        {
            "name": "look",
            "description": "Look at the screen again without touching anything. One action.",
            "inputSchema": object(json!({}), &[]),
        },
        {
            "name": "click",
            "description": "Move the mouse to a point and click. One action. Returns the screen after it.",
            "inputSchema": object(merge(point_schema("x", "y"), json!({
                "button": {"type": "string", "enum": ["left", "right", "middle"], "description": "Default left."},
                "count": {"type": "integer", "minimum": 1, "maximum": 3, "description": "2 for a double click. Default 1."},
                "modifiers": {"type": "array", "items": {"type": "string", "enum": ["ctrl", "shift", "alt", "super"]}, "description": "Keys to hold during the click."},
            })), &["x", "y"]),
        },
        {
            "name": "move",
            "description": "Move the mouse to a point without a click, for example to see a tooltip. One action.",
            "inputSchema": object(point_schema("x", "y"), &["x", "y"]),
        },
        {
            "name": "drag",
            "description": "Press the left button at one point, move to another point, and release. One action.",
            "inputSchema": object(merge(point_schema("from_x", "from_y"), point_schema("to_x", "to_y")), &["from_x", "from_y", "to_x", "to_y"]),
        },
        {
            "name": "scroll",
            "description": "Turn the mouse wheel over a point. One action.",
            "inputSchema": object(merge(point_schema("x", "y"), json!({
                "direction": {"type": "string", "enum": ["up", "down", "left", "right"]},
                "amount": {"type": "integer", "minimum": 1, "maximum": 20, "description": "Notches of the wheel. Default 3."},
            })), &["x", "y", "direction"]),
        },
        {
            "name": "key",
            "description": "Press keys, one after the other, separated by spaces. A combination joins keys with +. Examples: \"Return\", \"Escape\", \"Tab\", \"shift+Tab\", \"ctrl+f\", \"ctrl+shift+Tab\", \"Up Up Return\", \"Page_Down\", \"Home\", \"BackSpace\", \"Delete\", \"F1\", \"super\", \"alt+F4\", \"ctrl+,\". One action.",
            "inputSchema": object(json!({"keys": text("The keys.")}), &["keys"]),
        },
        {
            "name": "type",
            "description": "Type text with the keyboard, where the text cursor is. One action.",
            "inputSchema": object(json!({"text": text("At most 500 characters.")}), &["text"]),
        },
        {
            "name": "wait",
            "description": "Wait some seconds, for example while something loads. One action.",
            "inputSchema": object(json!({"seconds": {"type": "integer", "minimum": 1, "maximum": 30}}), &["seconds"]),
        },
        {
            "name": "note_confusion",
            "description": "Write an entry in your log of confusion: each time that you hesitated, guessed wrong, could not find something, or could not explain something simply. The entry gets the screen after your last action. Not an action.",
            "inputSchema": object(json!({
                "what_i_did": text("Your last action or actions, in your words."),
                "what_i_expected": text("What you expected to happen or to find."),
                "what_happened": text("What happened, or what you could not find or explain."),
                "thought": text("Optional: what you thought or guessed."),
            }), &["what_i_did", "what_i_expected", "what_happened"]),
        },
        {
            "name": "write_chapter",
            "description": "Write your chapter of the manual, in Markdown. A new call replaces the chapter. Not an action.",
            "inputSchema": object(json!({"markdown": text("The whole chapter.")}), &["markdown"]),
        },
        {
            "name": "finish",
            "description": "End your work. Call it once, after your chapter and your log are written. Not an action.",
            "inputSchema": object(json!({"summary": text("A short summary: what you explored, and what you could not find or explain.")}), &["summary"]),
        },
    ])
}

fn reply(id: &Value, result: Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "result": result}).to_string()
}

fn error(id: &Value, code: i64, message: &str) -> String {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}).to_string()
}

fn tool_error(message: &str) -> Value {
    json!({"content": [{"type": "text", "text": message}], "isError": true})
}

fn tool_text(message: &str) -> Value {
    json!({"content": [{"type": "text", "text": message}]})
}

fn tool_screen(message: &str, png: &[u8]) -> Value {
    json!({"content": [
        {"type": "text", "text": message},
        {"type": "image", "data": base64::engine::general_purpose::STANDARD.encode(png), "mimeType": "image/png"},
    ]})
}

fn field(args: &Value, name: &str) -> String {
    args[name].as_str().unwrap_or("").to_owned()
}

impl<S: Screen> Server<S> {
    /// A server whose seats are the files `<code>.json` of `seats`, with at most `limit`
    /// actions for its stranger.
    pub fn new(screen: S, seats: PathBuf, limit: u32) -> Self {
        Self {
            screen,
            seats,
            limit,
            seat: None,
        }
    }

    /// Answers one line of the client. A notification gets no answer.
    pub fn handle(&mut self, line: &str) -> Option<String> {
        let message: Value = match serde_json::from_str(line) {
            Ok(m) => m,
            Err(_) => return Some(error(&Value::Null, -32700, "parse error")),
        };
        let id = message.get("id")?.clone();
        let params = &message["params"];
        Some(match message["method"].as_str().unwrap_or("") {
            "initialize" => {
                let asked = params["protocolVersion"].as_str().unwrap_or("");
                let version = VERSIONS
                    .iter()
                    .find(|v| **v == asked)
                    .unwrap_or(&VERSIONS[0]);
                reply(
                    &id,
                    json!({
                        "protocolVersion": version,
                        "capabilities": {"tools": {}},
                        "serverInfo": {"name": "computer", "version": env!("CARGO_PKG_VERSION")},
                    }),
                )
            }
            "ping" => reply(&id, json!({})),
            "tools/list" => reply(&id, json!({"tools": tools()})),
            "tools/call" => {
                let name = params["name"].as_str().unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                let result = self.call(name, &args).unwrap_or_else(|e| tool_error(&e));
                reply(&id, result)
            }
            _ => error(&id, -32601, "method not found"),
        })
    }

    fn call(&mut self, name: &str, args: &Value) -> Result<Value> {
        if name == "start" {
            return self.start(&field(args, "code"));
        }
        let limit = self.limit;
        let Some(seat) = self.seat.as_mut() else {
            return Err("Call `start` with the code of your task first.".into());
        };
        if seat.record.finished() {
            return Err("You finished. The computer is off.".into());
        }
        match name {
            "note_confusion" => {
                seat.record.confusion(&Confusion {
                    did: field(args, "what_i_did"),
                    expected: field(args, "what_i_expected"),
                    happened: field(args, "what_happened"),
                    thought: field(args, "thought"),
                })?;
                Ok(tool_text("Written in your log."))
            }
            "write_chapter" => {
                let text = field(args, "markdown");
                if text.trim().is_empty() {
                    return Err("The chapter is empty.".into());
                }
                seat.record.chapter(&text)?;
                Ok(tool_text("Your chapter is saved."))
            }
            "finish" => {
                seat.record.finish(&field(args, "summary"))?;
                Ok(tool_text("Thank you. Your work is done."))
            }
            _ => {
                let action = input::parse(name, args)?;
                if seat.record.actions() >= limit {
                    return Err(format!(
                        "You used all {limit} actions. Write your chapter and your log, then call `finish`."
                    ));
                }
                let png = self.screen.act(&seat.place, &action)?;
                if png.is_empty() {
                    return Err("The screen did not answer. Try `look`.".into());
                }
                seat.record.action(name, args, &png)?;
                let used = seat.record.actions();
                let mut message = format!("Action {used} of {limit}.");
                if used + 50 >= limit && used < limit {
                    message.push_str(&format!(
                        " {} actions are left: plan your chapter.",
                        limit - used
                    ));
                }
                Ok(tool_screen(&message, &png))
            }
        }
    }

    /// Takes the seat of the code: its seat file (the kind, the VM, and the folder of its
    /// record). A seat goes to one server only (the file `<code>.claimed`), and a freed seat
    /// to none.
    fn start(&mut self, code: &str) -> Result<Value> {
        if self.seat.is_some() {
            return Err("You already started.".into());
        }
        let unknown = || format!("`{code}` is not a code of a task.");
        if code.is_empty() || !code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err(unknown());
        }
        let bytes =
            std::fs::read(self.seats.join(format!("{code}.json"))).map_err(|_| unknown())?;
        let place = seat_file::parse(&bytes).map_err(|_| unknown())?;
        if place.freed {
            return Err(unknown());
        }
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(self.seats.join(format!("{code}.claimed")))
            .map_err(|_| format!("The task `{code}` is taken."))?;
        let record = Record::open(&place.out)?;
        let png = self.screen.act(&place, &Action::Look)?;
        let message = welcome(place.kind, self.limit.saturating_sub(record.actions()));
        self.seat = Some(Seat { place, record });
        Ok(tool_screen(&message, &png))
    }
}

#[cfg(test)]
#[path = "mcp_tests.rs"]
mod tests;
