//! The actions of `ryn-win-session do`, in the words of `ryn-vnc do` (docs/platforms/vm-macos.md):
//!
//! | Action | What it does |
//! |---|---|
//! | `move X Y` | Moves the pointer to screen pixel (X, Y). |
//! | `click N` | Presses and releases button N (1 left, 2 middle, 3 right). |
//! | `doubleclick N` | Two clicks of button N. |
//! | `mousedown N` / `mouseup N` | Presses or releases button N. |
//! | `key NAME` | Presses and releases a key with its modifiers: `enter`, `ctrl-o`, `alt-left`. |
//! | `keydown NAME` / `keyup NAME` | Presses or releases a key without its modifiers. |
//! | `type TEXT` | Types each character of TEXT as a Unicode character. |
//! | `typehex HEX` | Types the text whose UTF-8 bytes HEX gives in hex: a text that a line of `cmd.exe` would change. |
//! | `scroll N` | Turns the wheel N notches (up is positive). |
//! | `pause S` | Waits S seconds (a decimal number). |
//! | `shot PATH` | Writes the screen to a PNG file. |
//!
//! The words are parsed before the first action runs: an unknown action or key name
//! fails at once and sends nothing.

use std::path::PathBuf;
use std::time::Duration;

/// A key with the modifiers to hold while it goes down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stroke {
    /// The virtual-key codes of the modifiers, in the order they go down.
    pub modifiers: Vec<u16>,
    /// The virtual-key code of the key.
    pub key: u16,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Move(i32, i32),
    /// A relative move of the mouse, as a mouse sends it (raw input).
    Nudge(i32, i32),
    Click(u8),
    DoubleClick(u8),
    MouseDown(u8),
    MouseUp(u8),
    Key(Stroke),
    KeyDown(u16),
    KeyUp(u16),
    Type(String),
    Scroll(i32),
    Pause(Duration),
    Shot(PathBuf),
    /// The resolution of the screen: width and height in pixels.
    Display(u32, u32),
}

pub const VK_SHIFT: u16 = 0x10;
pub const VK_CONTROL: u16 = 0x11;
pub const VK_MENU: u16 = 0x12;
pub const VK_LWIN: u16 = 0x5B;

/// True if the key `vk` is an extended key: the arrow keys, Insert, Delete, Home, End, Page
/// Up, Page Down, and the Windows keys. Without `KEYEVENTF_EXTENDEDKEY`, Windows reports
/// these as keys of the numeric keypad (NVDA heard NVDA+numpad2 for NVDA+Down).
pub fn is_extended(vk: u16) -> bool {
    matches!(vk, 0x21..=0x28 | 0x2D | 0x2E | 0x5B | 0x5C)
}

/// The virtual-key code of a key name. Names of `ryn-vnc` work too (`cmd` is Ctrl, the
/// convention of Readwyn on Windows).
pub fn key_code(name: &str) -> Option<u16> {
    let lower = name.to_ascii_lowercase();
    let code = match lower.as_str() {
        "enter" | "return" | "entr" => 0x0D,
        "esc" | "escape" => 0x1B,
        "tab" => 0x09,
        "space" => 0x20,
        "backspace" | "bksp" => 0x08,
        "delete" | "del" => 0x2E,
        "insert" => 0x2D,
        "left" => 0x25,
        "up" => 0x26,
        "right" => 0x27,
        "down" => 0x28,
        "home" => 0x24,
        "end" => 0x23,
        "pageup" => 0x21,
        "pagedown" => 0x22,
        "shift" => VK_SHIFT,
        "ctrl" | "control" | "cmd" => VK_CONTROL,
        "alt" | "option" => VK_MENU,
        "win" | "super" => VK_LWIN,
        "," => 0xBC,
        "-" => 0xBD,
        "." => 0xBE,
        "=" | "+" => 0xBB,
        "/" => 0xBF,
        ";" => 0xBA,
        "'" => 0xDE,
        "[" => 0xDB,
        "]" => 0xDD,
        "\\" => 0xDC,
        "`" => 0xC0,
        _ => {
            if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<u16>().ok())
                && (1..=24).contains(&n)
            {
                return Some(0x6F + n);
            }
            let mut chars = lower.chars();
            match (chars.next(), chars.next()) {
                (Some(c @ 'a'..='z'), None) => c.to_ascii_uppercase() as u16,
                (Some(c @ '0'..='9'), None) => c as u16,
                _ => return None,
            }
        }
    };
    Some(code)
}

/// A key name with its modifiers before it: `ctrl-shift-o`. The last part is the key;
/// a key named `-` is written `ctrl--`.
pub fn stroke(text: &str) -> Result<Stroke, String> {
    let (mods, key) = match text.strip_suffix("--") {
        Some(rest) => (rest, "-"),
        None => match text.rsplit_once('-') {
            Some((mods, key)) if !key.is_empty() => (mods, key),
            _ => ("", text),
        },
    };
    let key = key_code(key).ok_or_else(|| format!("not a key: {text}"))?;
    let mut modifiers = Vec::new();
    for part in mods.split('-').filter(|p| !p.is_empty()) {
        let code = match part {
            "ctrl" | "control" | "cmd" => VK_CONTROL,
            "shift" => VK_SHIFT,
            "alt" | "option" => VK_MENU,
            "win" | "super" => VK_LWIN,
            _ => return Err(format!("not a modifier: {part} in {text}")),
        };
        modifiers.push(code);
    }
    Ok(Stroke { modifiers, key })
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
        let number = |text: &str| -> Result<i32, String> {
            text.parse()
                .map_err(|_| format!("{action}: not a number: {text}"))
        };
        let button = |text: &str| -> Result<u8, String> {
            match text.parse::<u8>() {
                Ok(n @ 1..=3) => Ok(n),
                _ => Err(format!("{action}: not a mouse button (1 to 3): {text}")),
            }
        };
        actions.push(match action {
            "move" | "mousemove" => {
                let x = number(argument()?)?;
                let y = number(argument()?)?;
                Action::Move(x, y)
            }
            "nudge" => {
                let dx = number(argument()?)?;
                let dy = number(argument()?)?;
                Action::Nudge(dx, dy)
            }
            "click" => Action::Click(button(argument()?)?),
            "doubleclick" => Action::DoubleClick(button(argument()?)?),
            "mousedown" => Action::MouseDown(button(argument()?)?),
            "mouseup" => Action::MouseUp(button(argument()?)?),
            "key" => Action::Key(stroke(argument()?)?),
            "keydown" => Action::KeyDown(stroke(argument()?)?.key),
            "keyup" => Action::KeyUp(stroke(argument()?)?.key),
            "type" => Action::Type(argument()?.to_owned()),
            "typehex" => {
                let text = argument()?;
                let bytes = hex::decode(text).map_err(|_| format!("typehex: not hex: {text}"))?;
                Action::Type(
                    String::from_utf8(bytes)
                        .map_err(|_| format!("typehex: not a text of UTF-8: {text}"))?,
                )
            }
            "scroll" => Action::Scroll(number(argument()?)?),
            "pause" => {
                let text = argument()?;
                let seconds: f64 = text
                    .parse()
                    .ok()
                    .filter(|s: &f64| s.is_finite() && *s >= 0.0)
                    .ok_or_else(|| format!("pause: not a number of seconds: {text}"))?;
                Action::Pause(Duration::from_secs_f64(seconds))
            }
            "shot" | "capture" => Action::Shot(PathBuf::from(argument()?)),
            "display" => {
                let mut size = || -> Result<u32, String> {
                    let text = argument()?;
                    text.parse::<u32>()
                        .ok()
                        .filter(|n| *n > 0)
                        .ok_or_else(|| format!("display: not a size in pixels: {text}"))
                };
                let width = size()?;
                let height = size()?;
                Action::Display(width, height)
            }
            _ => return Err(format!("not an action: {action}")),
        });
    }
    Ok(actions)
}

/// The bounds of the last line `CONTENT x y width height` of the output of a capture.
pub fn content_bounds(output: &str) -> Option<(i32, i32, i32, i32)> {
    output.lines().rev().find_map(|line| {
        let rest = line.trim().strip_prefix("CONTENT ")?;
        let n: Vec<i32> = rest
            .split_whitespace()
            .map(|w| w.parse::<f64>().ok().map(|v| v.round() as i32))
            .collect::<Option<_>>()?;
        match n.as_slice() {
            [x, y, w, h] if *w > 0 && *h > 0 => Some((*x, *y, *w, *h)),
            _ => None,
        }
    })
}

#[cfg(test)]
#[path = "actions_tests.rs"]
mod tests;
