use serde_json::Value;

use crate::incus::Result;
use crate::shell;

/// Below 1.15 megapixels and 1568 px, so a model sees the screenshot at its own size, and a point
/// of the image is a point of the screen.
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
    /// A hover waits for a tooltip.
    pub fn settle_ms(&self) -> u64 {
        match self {
            Action::Look | Action::Wait { .. } => 0,
            Action::Move { .. } => 1500,
            _ => 700,
        }
    }
}

const MODIFIERS: [&str; 4] = ["ctrl", "shift", "alt", "super"];

type WindowsKey = (bool, &'static str);

/// The names in lower case, the name of X11, and the key of `do` with its Shift. xdotool ignores a
/// name of X11 in another case and still ends with success.
const KEYS: [(&[&str], &str, Option<WindowsKey>); 36] = [
    (
        &["ctrl", "control", "control_l", "control_r"],
        "ctrl",
        Some((false, "ctrl")),
    ),
    (
        &["shift", "shift_l", "shift_r"],
        "shift",
        Some((false, "shift")),
    ),
    (&["alt", "alt_l", "alt_r"], "alt", Some((false, "alt"))),
    (
        &["super", "super_l", "super_r"],
        "super",
        Some((false, "win")),
    ),
    (&["return", "enter"], "Return", Some((false, "enter"))),
    (&["kp_enter"], "KP_Enter", Some((false, "enter"))),
    (&["escape", "esc"], "Escape", Some((false, "esc"))),
    (&["tab"], "Tab", Some((false, "tab"))),
    (&["iso_left_tab"], "ISO_Left_Tab", Some((false, "tab"))),
    (&["space"], "space", Some((false, "space"))),
    (&["backspace"], "BackSpace", Some((false, "backspace"))),
    (&["delete", "del"], "Delete", Some((false, "delete"))),
    (&["insert", "ins"], "Insert", Some((false, "insert"))),
    (&["home"], "Home", Some((false, "home"))),
    (&["end"], "End", Some((false, "end"))),
    (
        &["page_up", "pageup", "prior"],
        "Page_Up",
        Some((false, "pageup")),
    ),
    (
        &["page_down", "pagedown", "next"],
        "Page_Down",
        Some((false, "pagedown")),
    ),
    (&["up"], "Up", Some((false, "up"))),
    (&["down"], "Down", Some((false, "down"))),
    (&["left"], "Left", Some((false, "left"))),
    (&["right"], "Right", Some((false, "right"))),
    (&["menu"], "Menu", None),
    (&[",", "comma"], "comma", Some((false, ","))),
    (&[".", "period"], "period", Some((false, "."))),
    (&["/", "slash"], "slash", Some((false, "/"))),
    (&[";", "semicolon"], "semicolon", Some((false, ";"))),
    (&["'", "apostrophe"], "apostrophe", Some((false, "'"))),
    (&["[", "bracketleft"], "bracketleft", Some((false, "["))),
    (&["]", "bracketright"], "bracketright", Some((false, "]"))),
    (&["-", "minus"], "minus", Some((false, "-"))),
    (&["=", "equal"], "equal", Some((false, "="))),
    (&["`", "grave"], "grave", Some((false, "`"))),
    (&["\\", "backslash"], "backslash", Some((false, "\\"))),
    (&["+", "plus"], "plus", Some((true, "="))),
    (&["?", "question"], "question", Some((true, "/"))),
    (&["!", "exclam"], "exclam", Some((true, "1"))),
];

fn named_key(name: &str) -> Option<(&'static str, Option<WindowsKey>)> {
    let lower = name.to_ascii_lowercase();
    KEYS.iter()
        .find(|(names, ..)| names.contains(&lower.as_str()))
        .map(|&(_, x11, windows)| (x11, windows))
}

fn function_key(name: &str) -> Option<u8> {
    name.strip_prefix(['f', 'F'])
        .and_then(|n| n.parse().ok())
        .filter(|n| (1..=24).contains(n))
}

fn x11_key(name: &str) -> Option<String> {
    if name.len() == 1 && name.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Some(name.to_owned());
    }
    if let Some(n) = function_key(name) {
        return Some(format!("F{n}"));
    }
    named_key(name).map(|(x11, _)| x11.to_owned())
}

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

fn key_name(combo: &str) -> Result<String> {
    if combo == "+" {
        return Ok("plus".into());
    }
    let mut parts = Vec::new();
    let (body, plus) = match combo.strip_suffix("++") {
        Some(body) => (body, true),
        None => (combo, false),
    };
    for part in body.split('+').filter(|p| !p.is_empty()) {
        parts.push(x11_key(part).ok_or_else(|| format!("`{combo}` is not a key"))?);
    }
    if plus {
        parts.push("plus".into());
    }
    if parts.is_empty() {
        return Err(format!("`{combo}` is not a key"));
    }
    Ok(parts.join("+"))
}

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

const HOLD: &str = "0.1";

const PAUSE: &str = "0.3";

/// `xdotool type` takes every later word as text, so each line is a command of its own.
fn typing(text: &str) -> String {
    let mut commands = Vec::new();
    for (n, line) in text.split('\n').enumerate() {
        if n > 0 {
            commands.push("xdotool key Return".to_owned());
        }
        if !line.is_empty() {
            commands.push(format!("xdotool type --delay 40 -- {}", shell::quote(line)));
        }
    }
    commands.join("; ")
}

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
            let presses: Vec<String> = keys.iter().map(|k| format!("key {k} sleep 0.08")).collect();
            format!("xdotool {}", presses.join(" "))
        }
        Action::Type { text } => typing(text),
        Action::Wait { seconds } => format!("sleep {seconds}"),
    }
}

fn windows_modifier(name: &str) -> Option<&'static str> {
    let (_, key) = named_key(name)?.1?;
    ["ctrl", "shift", "alt", "win"]
        .contains(&key)
        .then_some(key)
}

fn windows_base(name: &str) -> Option<(bool, String)> {
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next())
        && c.is_ascii_alphanumeric()
    {
        return Some((c.is_ascii_uppercase(), c.to_ascii_lowercase().to_string()));
    }
    if let Some(n) = function_key(name) {
        return Some((false, format!("f{n}")));
    }
    let (shift, key) = named_key(name)?.1?;
    Some((shift, key.to_owned()))
}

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

/// `cmd.exe` changes `%` (a variable of a batch file) and `"`, and a `\` before a closing quote
/// escapes the quote.
fn plain_for_windows(text: &str) -> bool {
    text.chars()
        .all(|c| (c.is_ascii_graphic() || c == ' ') && !matches!(c, '%' | '"' | '\\'))
}

/// The pause at the end adds 0.5 s, the shortest wait of a Linux seat.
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
            // `do` has no tilt wheel, and Shift with the wheel scrolls sideways. Its wheel turns up
            // for a positive number.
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

pub fn session_script(input: &str, settle_ms: u64) -> String {
    format!(
        r#"set -u
export DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority
shots=$(mktemp -d) || exit 1
trap 'rm -rf "$shots"' EXIT
{input} >/dev/null 2>&1
sleep {settle}
shot() {{ import -silent -window root "png:$1" 2>/dev/null; }}
shot "$shots/a.png" || exit 1
before=$(md5sum <"$shots/a.png")
for _ in 1 2 3 4 5 6; do
    sleep 0.5
    shot "$shots/b.png" || exit 1
    now=$(md5sum <"$shots/b.png")
    cp "$shots/b.png" "$shots/a.png"
    [ "$now" = "$before" ] && break
    before=$now
done
cat "$shots/a.png""#,
        settle = settle_ms as f64 / 1000.0
    )
}

#[cfg(test)]
#[path = "input_tests.rs"]
mod tests;
