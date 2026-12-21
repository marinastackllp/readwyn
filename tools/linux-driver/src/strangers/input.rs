//! The actions of a stranger on the screen of its VM (docs/platforms/vm-linux.md, "The strangers"),
//! and the `xdotool` commands that send them in the X11 session of the VM.

use serde_json::Value;

use crate::incus::Result;
use crate::shell;

/// The screen of a stranger VM. Below 1.15 megapixels and 1568 px, so a model sees the
/// screenshot at its own size, and a point of the image is a point of the screen.
pub const WIDTH: i64 = 1280;
pub const HEIGHT: i64 = 800;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Left,
    Middle,
    Right,
}

impl Button {
    fn number(self) -> u8 {
        match self {
            Button::Left => 1,
            Button::Middle => 2,
            Button::Right => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Look,
    Click {
        x: i64,
        y: i64,
        button: Button,
        count: u8,
        modifiers: Vec<String>,
    },
    Move {
        x: i64,
        y: i64,
    },
    Drag {
        from: (i64, i64),
        to: (i64, i64),
    },
    Scroll {
        x: i64,
        y: i64,
        direction: Direction,
        amount: u8,
    },
    Key {
        keys: Vec<String>,
    },
    Type {
        text: String,
    },
    Wait {
        seconds: u8,
    },
}

impl Action {
    /// The time that the screen gets before the screenshot, in milliseconds. A hover
    /// waits for a tooltip.
    pub fn settle_ms(&self) -> u64 {
        match self {
            Action::Look | Action::Wait { .. } => 0,
            Action::Move { .. } => 1500,
            _ => 700,
        }
    }
}

/// The names of the modifiers that a click and a key take.
const MODIFIERS: [&str; 4] = ["ctrl", "shift", "alt", "super"];

/// The key names of the symbols that a stranger can write as they are.
const SYMBOLS: [(&str, &str); 14] = [
    (",", "comma"),
    (".", "period"),
    ("/", "slash"),
    (";", "semicolon"),
    ("'", "apostrophe"),
    ("[", "bracketleft"),
    ("]", "bracketright"),
    ("-", "minus"),
    ("=", "equal"),
    ("+", "plus"),
    ("`", "grave"),
    ("\\", "backslash"),
    ("?", "question"),
    ("!", "exclam"),
];

fn int(args: &Value, name: &str) -> Result<i64> {
    args[name]
        .as_i64()
        .ok_or_else(|| format!("`{name}` must be a whole number"))
}

fn point(args: &Value, x: &str, y: &str) -> Result<(i64, i64)> {
    let (px, py) = (int(args, x)?, int(args, y)?);
    if !(0..WIDTH).contains(&px) || !(0..HEIGHT).contains(&py) {
        return Err(format!(
            "({px}, {py}) is outside the screen of {WIDTH} × {HEIGHT} pixels"
        ));
    }
    Ok((px, py))
}

fn modifiers(args: &Value) -> Result<Vec<String>> {
    let Some(list) = args.get("modifiers") else {
        return Ok(Vec::new());
    };
    let list = list
        .as_array()
        .ok_or("`modifiers` must be a list of ctrl, shift, alt, or super")?;
    list.iter()
        .map(|m| match m.as_str() {
            Some(name) if MODIFIERS.contains(&name) => Ok(name.to_owned()),
            _ => Err(format!("`{m}` is not ctrl, shift, alt, or super")),
        })
        .collect()
}

/// One key or combination ("ctrl+shift+Tab", "Return", "ctrl+,") as `xdotool` names it.
fn key_name(combo: &str) -> Result<String> {
    if combo == "+" {
        return Ok("plus".into());
    }
    let mut parts = Vec::new();
    // A trailing "+" is the plus key itself ("ctrl++").
    let (body, plus) = match combo.strip_suffix("++") {
        Some(body) => (body, true),
        None => (combo, false),
    };
    for part in body.split('+').filter(|p| !p.is_empty()) {
        if let Some((_, name)) = SYMBOLS.iter().find(|(s, _)| *s == part) {
            parts.push((*name).to_owned());
        } else if part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            parts.push(part.to_owned());
        } else {
            return Err(format!("`{combo}` is not a key"));
        }
    }
    if plus {
        parts.push("plus".into());
    }
    if parts.is_empty() {
        return Err(format!("`{combo}` is not a key"));
    }
    Ok(parts.join("+"))
}

/// The action of a call of the tool `tool` with its arguments.
pub fn parse(tool: &str, args: &Value) -> Result<Action> {
    match tool {
        "look" => Ok(Action::Look),
        "click" => {
            let (x, y) = point(args, "x", "y")?;
            let button = match args.get("button").and_then(Value::as_str) {
                None | Some("left") => Button::Left,
                Some("right") => Button::Right,
                Some("middle") => Button::Middle,
                Some(other) => return Err(format!("`{other}` is not left, right, or middle")),
            };
            let count = match args.get("count") {
                None => 1,
                Some(n) => match n.as_u64() {
                    Some(n @ 1..=3) => n as u8,
                    _ => return Err("`count` must be 1, 2, or 3".into()),
                },
            };
            Ok(Action::Click {
                x,
                y,
                button,
                count,
                modifiers: modifiers(args)?,
            })
        }
        "move" => {
            let (x, y) = point(args, "x", "y")?;
            Ok(Action::Move { x, y })
        }
        "drag" => Ok(Action::Drag {
            from: point(args, "from_x", "from_y")?,
            to: point(args, "to_x", "to_y")?,
        }),
        "scroll" => {
            let (x, y) = point(args, "x", "y")?;
            let direction = match args["direction"].as_str() {
                Some("up") => Direction::Up,
                Some("down") => Direction::Down,
                Some("left") => Direction::Left,
                Some("right") => Direction::Right,
                _ => return Err("`direction` must be up, down, left, or right".into()),
            };
            let amount = match args.get("amount") {
                None => 3,
                Some(n) => match n.as_u64() {
                    Some(n @ 1..=20) => n as u8,
                    _ => return Err("`amount` must be from 1 to 20".into()),
                },
            };
            Ok(Action::Scroll {
                x,
                y,
                direction,
                amount,
            })
        }
        "key" => {
            let text = args["keys"].as_str().ok_or("`keys` must be a text")?;
            let keys = text
                .split_whitespace()
                .map(key_name)
                .collect::<Result<Vec<_>>>()?;
            if keys.is_empty() || keys.len() > 20 {
                return Err("`keys` must name 1 to 20 keys".into());
            }
            Ok(Action::Key { keys })
        }
        "type" => {
            let text = args["text"].as_str().ok_or("`text` must be a text")?;
            if text.is_empty() || text.chars().count() > 500 {
                return Err("`text` must have 1 to 500 characters".into());
            }
            Ok(Action::Type {
                text: text.to_owned(),
            })
        }
        "wait" => match args["seconds"].as_u64() {
            Some(s @ 1..=30) => Ok(Action::Wait { seconds: s as u8 }),
            _ => Err("`seconds` must be from 1 to 30".into()),
        },
        other => Err(format!("`{other}` is not an action")),
    }
}

/// How long a modifier stays down around its key, in seconds. Readwyn on X11 loses a
/// Shift that goes down and up within the same moment, as `xdotool key shift+x` sends
/// it: "x", not "X" ([`PAUSE`]). A person holds it longer.
const HOLD: &str = "0.1";

/// The pause before a modifier goes down and after it goes up, in seconds. Readwyn on X11
/// applies a change of the modifiers late, probably at the next frame, and a frame of
/// lavapipe is slow: without the pause, the key before a Shift or the key after it came out
/// as a capital.
const PAUSE: &str = "0.3";

/// The `xdotool` words of one key or combination ("ctrl+comma"): the modifiers go down,
/// the key, and the modifiers go up, each [`HOLD`] apart.
fn press(combo: &str) -> String {
    let parts: Vec<&str> = combo.split('+').collect();
    let (base, mods) = parts.split_last().unwrap_or((&combo, &[]));
    if mods.is_empty() || !mods.iter().all(|m| MODIFIERS.contains(m)) {
        return format!("key {combo}");
    }
    let mods = mods.join("+");
    format!(
        "sleep {PAUSE} keydown {mods} sleep {HOLD} key {base} sleep {HOLD} keyup {mods} sleep {PAUSE}"
    )
}

/// The base key of a character that needs Shift on a US keyboard, or `None`.
fn shifted(c: char) -> Option<String> {
    const SYMBOLS: [(char, &str); 21] = [
        ('!', "1"),
        ('@', "2"),
        ('#', "3"),
        ('$', "4"),
        ('%', "5"),
        ('^', "6"),
        ('&', "7"),
        ('*', "8"),
        ('(', "9"),
        (')', "0"),
        ('_', "minus"),
        ('+', "equal"),
        ('{', "bracketleft"),
        ('}', "bracketright"),
        ('|', "backslash"),
        (':', "semicolon"),
        ('"', "apostrophe"),
        ('<', "comma"),
        ('>', "period"),
        ('?', "slash"),
        ('~', "grave"),
    ];
    if c.is_ascii_uppercase() {
        return Some(c.to_ascii_lowercase().to_string());
    }
    SYMBOLS
        .iter()
        .find(|(s, _)| *s == c)
        .map(|(_, k)| (*k).to_owned())
}

/// The commands that type `text`: `xdotool type` for each run of characters without
/// Shift, and a held Shift around the base key of each other character. `xdotool type`
/// takes every later word as text, so each run is a command of its own.
fn typing(text: &str) -> String {
    let mut commands = Vec::new();
    let mut run = String::new();
    for c in text.chars() {
        if c == '\n' {
            if !run.is_empty() {
                commands.push(format!("xdotool type --delay 40 -- {}", shell::quote(&run)));
                run.clear();
            }
            commands.push("xdotool key Return".to_owned());
            continue;
        }
        match shifted(c) {
            Some(base) => {
                if !run.is_empty() {
                    commands.push(format!("xdotool type --delay 40 -- {}", shell::quote(&run)));
                    run.clear();
                }
                commands.push(format!(
                    "xdotool sleep {PAUSE} keydown shift sleep {HOLD} key {base} sleep {HOLD} keyup shift sleep {PAUSE}"
                ));
            }
            None => run.push(c),
        }
    }
    if !run.is_empty() {
        commands.push(format!("xdotool type --delay 40 -- {}", shell::quote(&run)));
    }
    commands.join("; ")
}

/// The shell command that sends the action in the X11 session.
pub fn script(action: &Action) -> String {
    match action {
        Action::Look => "true".into(),
        Action::Click {
            x,
            y,
            button,
            count,
            modifiers,
        } => {
            let click = format!(
                "mousemove {x} {y} click --repeat {count} {}",
                button.number()
            );
            if modifiers.is_empty() {
                format!("xdotool {click}")
            } else {
                let mods = modifiers.join("+");
                format!(
                    "xdotool mousemove {x} {y} sleep {PAUSE} keydown {mods} sleep {HOLD} click --repeat {count} {} sleep {HOLD} keyup {mods} sleep {PAUSE}",
                    button.number()
                )
            }
        }
        Action::Move { x, y } => format!("xdotool mousemove {x} {y}"),
        Action::Drag { from, to } => {
            let mut words = vec![format!(
                "xdotool mousemove {} {} mousedown 1",
                from.0, from.1
            )];
            for step in 1..10 {
                let x = from.0 + (to.0 - from.0) * step / 10;
                let y = from.1 + (to.1 - from.1) * step / 10;
                words.push(format!("sleep 0.05 mousemove {x} {y}"));
            }
            words.push(format!("mousemove {} {} sleep 0.2 mouseup 1", to.0, to.1));
            words.join(" ")
        }
        Action::Scroll {
            x,
            y,
            direction,
            amount,
        } => {
            let button = match direction {
                Direction::Up => 4,
                Direction::Down => 5,
                Direction::Left => 6,
                Direction::Right => 7,
            };
            format!("xdotool mousemove {x} {y} click --repeat {amount} --delay 60 {button}")
        }
        Action::Key { keys } => {
            let presses: Vec<String> = keys
                .iter()
                .map(|k| format!("{} sleep 0.08", press(k)))
                .collect();
            format!("xdotool {}", presses.join(" "))
        }
        Action::Type { text } => typing(text),
        Action::Wait { seconds } => format!("sleep {seconds}"),
    }
}

/// The name of a modifier in the words of `ryn-win-session do`, or `None`.
fn windows_modifier(name: &str) -> Option<&'static str> {
    match name.to_ascii_lowercase().as_str() {
        "ctrl" | "control" | "control_l" | "control_r" => Some("ctrl"),
        "shift" | "shift_l" | "shift_r" => Some("shift"),
        "alt" | "alt_l" | "alt_r" => Some("alt"),
        "super" | "super_l" | "super_r" => Some("win"),
        _ => None,
    }
}

/// The key of `ryn-win-session do` for a key name of [`key_name`], and whether the key
/// needs Shift on a US keyboard, as `xdotool` adds it for a capital or a shifted symbol.
fn windows_base(name: &str) -> Option<(bool, String)> {
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            return Some((false, c.to_string()));
        }
        if c.is_ascii_uppercase() {
            return Some((true, c.to_ascii_lowercase().to_string()));
        }
    }
    if let Some(modifier) = windows_modifier(name) {
        return Some((false, modifier.to_owned()));
    }
    let lower = name.to_ascii_lowercase();
    if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<u8>().ok())
        && (1..=24).contains(&n)
    {
        return Some((false, lower));
    }
    let (shift, key) = match lower.as_str() {
        "return" | "enter" | "kp_enter" => (false, "enter"),
        "escape" => (false, "esc"),
        "tab" | "iso_left_tab" => (false, "tab"),
        "space" => (false, "space"),
        "backspace" => (false, "backspace"),
        "delete" => (false, "delete"),
        "insert" => (false, "insert"),
        "home" => (false, "home"),
        "end" => (false, "end"),
        "page_up" | "prior" => (false, "pageup"),
        "page_down" | "next" => (false, "pagedown"),
        "up" => (false, "up"),
        "down" => (false, "down"),
        "left" => (false, "left"),
        "right" => (false, "right"),
        "comma" => (false, ","),
        "period" => (false, "."),
        "slash" => (false, "/"),
        "semicolon" => (false, ";"),
        "apostrophe" => (false, "'"),
        "bracketleft" => (false, "["),
        "bracketright" => (false, "]"),
        "minus" => (false, "-"),
        "equal" => (false, "="),
        "grave" => (false, "`"),
        "backslash" => (false, "\\"),
        "plus" => (true, "="),
        "question" => (true, "/"),
        "exclam" => (true, "1"),
        _ => return None,
    };
    Some((shift, key.to_owned()))
}

/// One key or combination of [`key_name`] ("ctrl+comma") as `ryn-win-session do` names it
/// ("ctrl-,"): the modifiers and the key, joined with dashes.
fn windows_key(combo: &str) -> Result<String> {
    let refused = || format!("`{combo}` is not a key");
    let parts: Vec<&str> = combo.split('+').collect();
    let (base, mods) = parts.split_last().ok_or_else(refused)?;
    let mut names: Vec<String> = Vec::new();
    for part in mods {
        let name = windows_modifier(part).ok_or_else(refused)?;
        if !names.iter().any(|n| n == name) {
            names.push(name.to_owned());
        }
    }
    let (shift, key) = windows_base(base).ok_or_else(refused)?;
    if shift && !names.iter().any(|n| n == "shift") {
        names.push("shift".into());
    }
    names.push(key);
    Ok(names.join("-"))
}

/// True if `text` goes as it is through a line of `cmd.exe` and the ASCII file of a run in
/// the session of a Windows VM (docs/platforms/vm-windows.md, "The desktop session"): printable ASCII
/// without `%` (a variable of a batch file), `"`, and `\` (before a closing quote, it
/// escapes the quote).
fn plain_for_windows(text: &str) -> bool {
    text.chars()
        .all(|c| (c.is_ascii_graphic() || c == ' ') && !matches!(c, '%' | '"' | '\\'))
}

/// The words of `ryn-win-session do` that send the action in the desktop session of a
/// Windows seat (docs/platforms/vm-linux.md, "A Windows seat"), and the pause before the screenshot:
/// the settle time of the action and 0.5 s, the shortest wait of a Linux seat. A `look`
/// has no words. The modifiers of a click are held as on Linux (`HOLD` and `PAUSE`). A key
/// name of X11 that `do` does not have (for example `Menu`) is an error before any input,
/// which costs no action (`mcp`). A scroll left or right is `scroll N` with Shift held: `do`
/// has no tilt wheel, and GPUI scrolls sideways for Shift with the wheel. A text of
/// `plain_for_windows` goes as `type TEXT`, another text as `typehex HEX`, its UTF-8 bytes in
/// hex. The words do not wait for a still screen: each more capture is one more run in the
/// session.
pub fn windows_words(action: &Action) -> Result<Vec<String>> {
    let mut words: Vec<String> = Vec::new();
    let mut push = |list: &[&str]| words.extend(list.iter().map(|w| (*w).to_owned()));
    match action {
        Action::Look => return Ok(Vec::new()),
        Action::Click {
            x,
            y,
            button,
            count,
            modifiers,
        } => {
            push(&["move", &x.to_string(), &y.to_string()]);
            let mods: Vec<&str> = modifiers
                .iter()
                .map(|m| windows_modifier(m).ok_or_else(|| format!("`{m}` is not a modifier")))
                .collect::<Result<_>>()?;
            if !mods.is_empty() {
                push(&["pause", PAUSE]);
                for &m in &mods {
                    push(&["keydown", m]);
                }
                push(&["pause", HOLD]);
            }
            let n = button.number().to_string();
            match count {
                1 => push(&["click", &n]),
                2 => push(&["doubleclick", &n]),
                _ => push(&["doubleclick", &n, "click", &n]),
            }
            if !mods.is_empty() {
                push(&["pause", HOLD]);
                for &m in mods.iter().rev() {
                    push(&["keyup", m]);
                }
                push(&["pause", PAUSE]);
            }
        }
        Action::Move { x, y } => push(&["move", &x.to_string(), &y.to_string()]),
        Action::Drag { from, to } => {
            push(&[
                "move",
                &from.0.to_string(),
                &from.1.to_string(),
                "mousedown",
                "1",
            ]);
            for step in 1..10 {
                let x = from.0 + (to.0 - from.0) * step / 10;
                let y = from.1 + (to.1 - from.1) * step / 10;
                push(&["pause", "0.05", "move", &x.to_string(), &y.to_string()]);
            }
            push(&[
                "move",
                &to.0.to_string(),
                &to.1.to_string(),
                "pause",
                "0.2",
                "mouseup",
                "1",
            ]);
        }
        Action::Scroll {
            x,
            y,
            direction,
            amount,
        } => {
            push(&["move", &x.to_string(), &y.to_string()]);
            // The wheel of `do` turns up for a positive number. Shift with the wheel
            // scrolls sideways, as on a mouse without a tilt wheel.
            let amount = i64::from(*amount);
            match direction {
                Direction::Up => push(&["scroll", &amount.to_string()]),
                Direction::Down => push(&["scroll", &(-amount).to_string()]),
                Direction::Left => push(&[
                    "keydown",
                    "shift",
                    "scroll",
                    &amount.to_string(),
                    "keyup",
                    "shift",
                ]),
                Direction::Right => push(&[
                    "keydown",
                    "shift",
                    "scroll",
                    &(-amount).to_string(),
                    "keyup",
                    "shift",
                ]),
            }
        }
        Action::Key { keys } => {
            for key in keys {
                push(&["key", &windows_key(key)?, "pause", "0.08"]);
            }
        }
        Action::Type { text } => {
            for (n, line) in text.split('\n').enumerate() {
                if n > 0 {
                    push(&["key", "enter"]);
                }
                if line.is_empty() {
                    continue;
                }
                if plain_for_windows(line) {
                    push(&["type", line]);
                } else {
                    push(&["typehex", &hex::encode(line)]);
                }
            }
        }
        Action::Wait { seconds } => push(&["pause", &seconds.to_string()]),
    }
    let settle = (action.settle_ms() + 500) as f64 / 1000.0;
    push(&["pause", &settle.to_string()]);
    Ok(words)
}

/// The script that the VM runs for an action: the input in the session of the user, the
/// wait until the screen stays the same (at most 3 s more), and the PNG of the screen on
/// the standard output.
pub fn session_script(input: &str, settle_ms: u64) -> String {
    format!(
        r#"set -u
export DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority
{input} >/dev/null 2>&1
sleep {settle}
shot() {{ import -silent -window root "png:$1" 2>/dev/null; }}
shot /tmp/stranger-a.png
before=$(md5sum </tmp/stranger-a.png)
for _ in 1 2 3 4 5 6; do
    sleep 0.5
    shot /tmp/stranger-b.png
    now=$(md5sum </tmp/stranger-b.png)
    cp /tmp/stranger-b.png /tmp/stranger-a.png
    [ "$now" = "$before" ] && break
    before=$now
done
cat /tmp/stranger-a.png"#,
        settle = settle_ms as f64 / 1000.0
    )
}

#[cfg(test)]
#[path = "input_tests.rs"]
mod tests;
