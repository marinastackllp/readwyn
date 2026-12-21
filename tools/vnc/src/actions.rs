//! The actions of `ryn-vnc do` and `ryn-vnc send`:
//!
//! | Action | What it does |
//! |---|---|
//! | `move X Y` | Moves the pointer. |
//! | `click N` | Presses and releases button N (1 left, 2 middle, 3 right). |
//! | `mousedown N` / `mouseup N` | Presses or releases button N. |
//! | `key NAME` | Presses and releases a key (`keys::parse`), for example `enter` or `cmd-,`. |
//! | `keydown NAME` / `keyup NAME` | Presses or releases a key without its modifiers. |
//! | `type TEXT` | Types each character of TEXT, with Shift where the character needs it. |
//! | `pause S` | Waits S seconds (a decimal number). |
//! | `capture PATH` | Asks for a full update and writes the screen to a PNG file. |
//!
//! The words are parsed before the first action runs: an unknown action or key name
//! fails at once and sends nothing.

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::keys::{self, Stroke};
use crate::rfb::Client;

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Move(u16, u16),
    Click(u8),
    MouseDown(u8),
    MouseUp(u8),
    Key(Stroke),
    KeyDown(u32),
    KeyUp(u32),
    Type(Vec<Stroke>),
    Pause(Duration),
    Capture(PathBuf),
}

pub fn parse<S: AsRef<str>>(words: &[S]) -> Result<Vec<Action>, String> {
    let mut actions = Vec::new();
    let mut words = words.iter().map(AsRef::as_ref);
    while let Some(action) = words.next() {
        let mut argument = || {
            words
                .next()
                .ok_or_else(|| format!("{action} needs an argument"))
        };
        let number = |text: &str| -> Result<u16, String> {
            text.parse()
                .map_err(|_| format!("{action}: not a number: {text}"))
        };
        let button = |text: &str| -> Result<u8, String> {
            match text.parse::<u8>() {
                Ok(n @ 1..=8) => Ok(n),
                _ => Err(format!("{action}: not a mouse button (1 to 8): {text}")),
            }
        };
        actions.push(match action {
            "move" | "mousemove" => {
                let x = number(argument()?)?;
                let y = number(argument()?)?;
                Action::Move(x, y)
            }
            "click" => Action::Click(button(argument()?)?),
            "mousedown" => Action::MouseDown(button(argument()?)?),
            "mouseup" => Action::MouseUp(button(argument()?)?),
            "key" => Action::Key(keys::parse(argument()?)?),
            "keydown" => Action::KeyDown(keys::parse(argument()?)?.keysym),
            "keyup" => Action::KeyUp(keys::parse(argument()?)?.keysym),
            "type" => Action::Type(argument()?.chars().map(keys::character).collect()),
            "pause" => {
                let text = argument()?;
                let seconds: f64 = text
                    .parse()
                    .ok()
                    .filter(|s: &f64| s.is_finite() && *s >= 0.0)
                    .ok_or_else(|| format!("pause: not a number of seconds: {text}"))?;
                Action::Pause(Duration::from_secs_f64(seconds))
            }
            "capture" => Action::Capture(PathBuf::from(argument()?)),
            other => return Err(format!("unknown action: {other}")),
        });
    }
    Ok(actions)
}

#[derive(Debug)]
pub enum Failure {
    /// The VNC connection failed: the client cannot go on.
    Connection(io::Error),
    /// A capture could not be written. The connection is in order.
    File(io::Error),
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::Connection(error) => write!(f, "the VNC connection failed: {error}"),
            Failure::File(error) => write!(f, "{error}"),
        }
    }
}

pub fn run(client: &mut Client, actions: &[Action]) -> Result<(), Failure> {
    use Failure::Connection;

    for action in actions {
        match action {
            Action::Move(x, y) => client.move_to(*x, *y).map_err(Connection)?,
            Action::Click(button) => client.click(*button).map_err(Connection)?,
            Action::MouseDown(button) => client.button_down(*button).map_err(Connection)?,
            Action::MouseUp(button) => client.button_up(*button).map_err(Connection)?,
            Action::Key(stroke) => client.stroke(stroke).map_err(Connection)?,
            Action::KeyDown(keysym) => client.key_event(*keysym, true).map_err(Connection)?,
            Action::KeyUp(keysym) => client.key_event(*keysym, false).map_err(Connection)?,
            Action::Type(strokes) => {
                for stroke in strokes {
                    client.stroke(stroke).map_err(Connection)?;
                }
            }
            Action::Pause(duration) => std::thread::sleep(*duration),
            Action::Capture(path) => client
                .refresh()
                .map_err(Connection)?
                .save_png(path)
                .map_err(Failure::File)?,
        }
    }
    Ok(())
}

/// The words with the path of each `capture` made absolute against `base`: a held
/// connection (`ryn-vnc serve`) runs in another folder than its senders.
pub fn absolute_paths<S: AsRef<str>>(words: &[S], base: &Path) -> Result<Vec<String>, String> {
    parse(words)?;
    let mut out = Vec::new();
    let mut words = words.iter().map(AsRef::as_ref);
    while let Some(action) = words.next() {
        out.push(action.to_string());
        let count = if matches!(action, "move" | "mousemove") {
            2
        } else {
            1
        };
        for _ in 0..count {
            let argument = words.next().expect("parse checked the arguments");
            if action == "capture" {
                out.push(base.join(argument).display().to_string());
            } else {
                out.push(argument.to_string());
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "actions_tests.rs"]
mod tests;
