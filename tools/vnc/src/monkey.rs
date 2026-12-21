//! `ryn-vnc monkey`: random input to the guest over the held connection
//! (`ryn-vnc serve`), from a seed, so that a run can be repeated (docs/platforms/vm-macos.md, "Random
//! input").
//!
//! A run is a list of steps. Each step is one gesture: a pointer move, a click (left,
//! right, double), a drag, a turn of the wheel, typed text, a key, a shortcut with
//! Command, or a pause. A step is the words of the actions of `ryn_vnc::actions`, so
//! the held connection runs it as it runs the words of `ryn-vnc send`. Clicks and drags
//! stay inside AREA, the window of the app. The steps leave out the keys that leave the
//! app or end the run (`is_left_out`).
//!
//! The steps and the gaps between them come from the seed and the round alone, not from
//! the time: `--limit` and `--skip` replay a part of a round exactly.
//!
//! To find the shortest input of a panic, replay the round alone (`--round`) over a held
//! connection. Halve the range of steps before the panic until the panic no longer comes.
//! The state of the app also counts: start each attempt from a new test home.

use std::fmt::Write as _;
use std::io::{self, Write};
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::{guest, hold};

/// SplitMix64: a small generator with a 64-bit state. Each seed gives one sequence.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number from 0 to `n - 1`; 0 if `n` is 0. The bias of the modulo is below
    /// 2^-40 for the small `n` of this module.
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next_u64() % n }
    }

    /// A number from `low` to `high`, both included.
    pub fn between(&mut self, low: u64, high: u64) -> u64 {
        let (low, high) = if low <= high {
            (low, high)
        } else {
            (high, low)
        };
        low + self.below((high - low).saturating_add(1))
    }

    /// One item of a list that is not empty.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        let index = self.below(items.len() as u64) as usize;
        &items[index.min(items.len().saturating_sub(1))]
    }
}

/// The seed of one round: rounds of one seed do not share their steps, and a round can
/// be replayed alone.
pub fn round_seed(seed: u64, round: u64) -> u64 {
    Rng::new(seed ^ round.wrapping_mul(0xd1b5_4a32_d192_ed03)).next_u64()
}

/// The part of the screen where the pointer goes: the window of the app, in the pixels of
/// the VNC screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

impl Area {
    /// `X,Y,WIDTH,HEIGHT`, for example `100,80,1400,1000`.
    pub fn parse(text: &str) -> Result<Area, String> {
        let numbers: Vec<u16> = text
            .split(',')
            .map(|part| part.trim().parse::<u16>())
            .collect::<Result<_, _>>()
            .map_err(|_| format!("not X,Y,WIDTH,HEIGHT: {text}"))?;
        let [x, y, width, height] = numbers[..] else {
            return Err(format!("not X,Y,WIDTH,HEIGHT: {text}"));
        };
        if width == 0
            || height == 0
            || x.checked_add(width).is_none()
            || y.checked_add(height).is_none()
        {
            return Err(format!("an empty area or one outside the screen: {text}"));
        }
        Ok(Area {
            x,
            y,
            width,
            height,
        })
    }

    /// A point inside the area.
    pub fn point(&self, rng: &mut Rng) -> (u16, u16) {
        let x = self.x + rng.below(u64::from(self.width)) as u16;
        let y = self.y + rng.below(u64::from(self.height)) as u16;
        (x, y)
    }

    pub fn contains(&self, x: u16, y: u16) -> bool {
        x >= self.x && x - self.x < self.width && y >= self.y && y - self.y < self.height
    }
}

/// The kinds of step, each with its weight: the share of the steps that it gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Move,
    Click,
    DoubleClick,
    RightClick,
    Drag,
    Wheel,
    Text,
    Key,
    Shortcut,
    Pause,
}

pub const KINDS: [(Kind, u64); 10] = [
    (Kind::Move, 8),
    (Kind::Click, 16),
    (Kind::DoubleClick, 5),
    (Kind::RightClick, 4),
    (Kind::Drag, 6),
    (Kind::Wheel, 5),
    (Kind::Text, 8),
    (Kind::Key, 26),
    (Kind::Shortcut, 14),
    (Kind::Pause, 3),
];

/// The kind for a number from 0 to the sum of the weights minus 1.
pub fn kind_for(mut roll: u64) -> Kind {
    for (kind, weight) in KINDS {
        if roll < weight {
            return kind;
        }
        roll -= weight;
    }
    Kind::Pause
}

pub fn total_weight() -> u64 {
    KINDS.iter().map(|(_, weight)| weight).sum()
}

/// The keys of a `Key` step (`ryn_vnc::keys` names). The tart VNC server drops Home, End,
/// Page Up, and Page Down (docs/platforms/vm-macos.md, "Keys that never arrive"); the steps send them
/// anyway, so that a server that passes them gets them.
pub const KEYS: &[&str] = &[
    "up",
    "down",
    "left",
    "right",
    "up",
    "down",
    "left",
    "right",
    "enter",
    "esc",
    "esc",
    "tab",
    "shift-tab",
    "bsp",
    "del",
    "pgup",
    "pgdn",
    "home",
    "end",
    "space",
    "shift-space",
    "shift-up",
    "shift-down",
    "shift-left",
    "shift-right",
    "option-left",
    "option-right",
    "option-up",
    "option-down",
    "cmd-left",
    "cmd-right",
    "cmd-up",
    "cmd-down",
    "cmd-bsp",
    "option-bsp",
    "shift-enter",
    "cmd-enter",
    "slash",
    "period",
    "comma",
    "minus",
    "equal",
];

/// The shortcuts of a `Shortcut` step: the commands of the menus of Readwyn and the
/// shortcuts of text fields. `is_left_out` names the keys that are not here.
pub const SHORTCUTS: &[&str] = &[
    "cmd-f",
    "cmd-d",
    "cmd-b",
    "cmd-,",
    "cmd-1",
    "cmd-2",
    "cmd-3",
    "cmd-4",
    "cmd-5",
    "cmd-6",
    "cmd-7",
    "cmd-8",
    "cmd-9",
    "cmd-0",
    "cmd-z",
    "cmd-shift-z",
    "cmd-a",
    "cmd-c",
    "cmd-v",
    "cmd-v",
    "cmd-x",
    "cmd-e",
    "cmd-i",
    "cmd-k",
    "cmd-l",
    "cmd-shift-l",
    "cmd-n",
    "cmd-r",
    "cmd-s",
    "cmd-t",
    "cmd-g",
    "cmd-shift-g",
    "cmd-=",
    "cmd-shift-=",
    "cmd-minus",
    "cmd-[",
    "cmd-]",
    "cmd-backquote",
    "cmd-shift-slash",
    "cmd-shift-f",
    "cmd-shift-d",
    "cmd-option-i",
    "cmd-o",
    "cmd-delete",
    "ctrl-tab",
    "ctrl-shift-tab",
    "ctrl-a",
    "ctrl-e",
    "ctrl-k",
];

/// The shortcut that closes the window. A `Shortcut` step sends it rarely: the app ends
/// with its last window, and the round with it.
pub const CLOSE: &str = "cmd-w";

/// True for a key that leaves the app or ends the run: Cmd+Q, Cmd+Tab, Cmd+H, Cmd+M,
/// Cmd+Space, Cmd+Option+Esc, Ctrl with an arrow (Mission Control and the Spaces),
/// Command with Control (the lock of the screen, the full screen), Cmd+Shift with a digit
/// (screenshots) or Q (log out), and the function keys.
pub fn is_left_out(name: &str) -> bool {
    let parts: Vec<&str> = name.split('-').collect();
    let has = |modifier: &str| parts.iter().rev().skip(1).any(|part| *part == modifier);
    let key = parts.last().copied().unwrap_or_default();
    let cmd = has("cmd");
    let ctrl = has("ctrl");
    let function_key =
        key.len() > 1 && key.starts_with('f') && key[1..].chars().all(|c| c.is_ascii_digit());
    (cmd && matches!(key, "q" | "tab" | "h" | "m" | "space"))
        || (cmd && has("option") && matches!(key, "esc" | "escape"))
        || (ctrl && matches!(key, "up" | "down" | "left" | "right"))
        || (cmd && ctrl)
        || (cmd && has("shift") && (key.chars().all(|c| c.is_ascii_digit()) || key == "q"))
        || function_key
}

/// Text of 1 to `most` characters of one script: ASCII, accented Latin letters, CJK and
/// Hangul, emoji, or a mix of them. The tart VNC server types only the keys of the US
/// layout (docs/platforms/vm-macos.md, "Text outside the US layout"); the steps send the other characters
/// as their keysyms anyway, and `tools/readwyn-vm monkey` puts such text on the clipboard
/// for Cmd+V.
pub fn text(rng: &mut Rng, most: u64) -> String {
    let count = rng.between(1, most.max(1));
    let script = rng.below(5);
    let mut out = String::new();
    for _ in 0..count {
        let which = if script == 4 { rng.below(4) } else { script };
        let c = match which {
            // Printable ASCII, with more letters and spaces than signs.
            0 => match rng.below(4) {
                0 => char::from(rng.between(0x20, 0x7e) as u8),
                1 => ' ',
                _ => char::from(rng.between(u64::from(b'a'), u64::from(b'z')) as u8),
            },
            // The letters of Latin-1, without × and ÷.
            1 => {
                let code = rng.between(0xc0, 0xff) as u32;
                let code = if code == 0xd7 || code == 0xf7 {
                    code + 1
                } else {
                    code
                };
                char::from_u32(code).unwrap_or('é')
            }
            // CJK ideographs or Hangul syllables.
            2 => {
                let code = if rng.below(2) == 0 {
                    rng.between(0x4e00, 0x9fff)
                } else {
                    rng.between(0xac00, 0xd7a3)
                };
                char::from_u32(code as u32).unwrap_or('中')
            }
            // Pictographs and emoticons.
            _ => char::from_u32(rng.between(0x1f300, 0x1f64f) as u32).unwrap_or('📚'),
        };
        out.push(c);
    }
    out
}

/// The words of one step of `kind`.
pub fn step(kind: Kind, rng: &mut Rng, area: Area) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut push = |items: &[&str]| words.extend(items.iter().map(|w| (*w).to_string()));
    let point = |rng: &mut Rng| {
        let (x, y) = area.point(rng);
        (x.to_string(), y.to_string())
    };
    match kind {
        Kind::Move => {
            let (x, y) = point(rng);
            push(&["move", &x, &y]);
        }
        Kind::Click => {
            let (x, y) = point(rng);
            push(&["move", &x, &y, "click", "1"]);
        }
        Kind::DoubleClick => {
            let (x, y) = point(rng);
            push(&["move", &x, &y, "click", "1", "click", "1"]);
        }
        Kind::RightClick => {
            let (x, y) = point(rng);
            push(&["move", &x, &y, "click", "3"]);
        }
        Kind::Drag => {
            let (x, y) = point(rng);
            push(&["move", &x, &y, "mousedown", "1"]);
            for _ in 0..rng.between(1, 4) {
                let (x, y) = point(rng);
                push(&["pause", "0.05", "move", &x, &y]);
            }
            push(&["pause", "0.05", "mouseup", "1"]);
        }
        Kind::Wheel => {
            let (x, y) = point(rng);
            // 4 and 5 turn the wheel up and down, 6 and 7 left and right.
            let button = rng.pick(&["4", "5", "4", "5", "6", "7"]).to_string();
            push(&["move", &x, &y]);
            for _ in 0..rng.between(1, 6) {
                push(&["click", &button]);
            }
        }
        Kind::Text => {
            let text = text(rng, 24);
            push(&["type", &text]);
        }
        Kind::Key => {
            let key = *rng.pick(KEYS);
            push(&["key", key]);
        }
        Kind::Shortcut => {
            // Cmd+W closes the window, and the app with it: one shortcut in 100.
            let key = if rng.below(100) == 0 {
                CLOSE
            } else {
                *rng.pick(SHORTCUTS)
            };
            push(&["key", key]);
        }
        Kind::Pause => {
            let tenths = rng.between(5, 20);
            push(&["pause", &format!("{}.{}", tenths / 10, tenths % 10)]);
        }
    }
    words
}

/// The steps of one round, one after the other: the words of each step and the gap after
/// it.
pub struct Steps {
    rng: Rng,
    area: Area,
}

impl Steps {
    pub fn new(seed: u64, round: u64, area: Area) -> Steps {
        Steps {
            rng: Rng::new(round_seed(seed, round)),
            area,
        }
    }
}

impl Iterator for Steps {
    type Item = (Vec<String>, Duration);

    fn next(&mut self) -> Option<Self::Item> {
        let kind = kind_for(self.rng.below(total_weight()));
        let words = step(kind, &mut self.rng, self.area);
        let gap = Duration::from_millis(self.rng.between(40, 300));
        Some((words, gap))
    }
}

/// The words as one line of the log: a word with a space, a quote, or a character outside
/// printable ASCII is quoted as a Rust string.
pub fn log_line(words: &[String]) -> String {
    let mut line = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            line.push(' ');
        }
        let plain = !word.is_empty()
            && word
                .chars()
                .all(|c| c.is_ascii_graphic() && c != '"' && c != '\\');
        if plain {
            line.push_str(word);
        } else {
            let _ = write!(line, "{word:?}");
        }
    }
    line
}

pub struct Options {
    pub seed: u64,
    pub round: u64,
    pub area: Area,
    pub seconds: f64,
    /// Stop after this many steps.
    pub limit: Option<u64>,
    /// Make the first steps without sending them.
    pub skip: u64,
    /// The tart VM of the app: every `GUARD_EVERY`, the run asks the guest which app is in
    /// front, and ends the round if it is not Readwyn (a closed window, an ended app), so
    /// that no keys go to Finder.
    pub vm: Option<String>,
}

pub const GUARD_EVERY: Duration = Duration::from_secs(5);

/// The command that prints the app in front of the guest, as `"LSDisplayName"="NAME"`.
pub const FRONT_COMMAND: &str = r#"u=$(id -u admin); launchctl asuser $u lsappinfo info -only name "$(launchctl asuser $u lsappinfo front)""#;

/// The name of the app in front, from the output of `FRONT_COMMAND`; empty if no app is
/// in front.
pub fn front_name(output: &str) -> String {
    output
        .lines()
        .find_map(|line| line.trim().strip_prefix(r#""LSDisplayName"=""#))
        .map(|rest| rest.trim_end_matches('"').to_string())
        .unwrap_or_default()
}

/// Sends the steps of a round over the held connection at `socket` until the time ends,
/// and writes each step to `log` with its time. Returns the number of steps sent. Fails if
/// the held connection fails.
pub fn run(socket: &Path, log: &Path, options: &Options) -> io::Result<u64> {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)?;
    let area = options.area;
    writeln!(
        file,
        "# {} seed {} round {} area {},{},{},{} seconds {} skip {} limit {}",
        epoch_millis(),
        options.seed,
        options.round,
        area.x,
        area.y,
        area.width,
        area.height,
        options.seconds,
        options.skip,
        options.limit.map_or("none".to_string(), |n| n.to_string()),
    )?;
    let start = Instant::now();
    let deadline = Duration::from_secs_f64(options.seconds.max(0.0));
    let mut sent = 0u64;
    let mut guarded = Instant::now();
    for (index, (words, gap)) in Steps::new(options.seed, options.round, area).enumerate() {
        let index = index as u64;
        if options.limit.is_some_and(|limit| index >= limit) || start.elapsed() >= deadline {
            break;
        }
        if index < options.skip {
            continue;
        }
        if let Some(vm) = &options.vm
            && guarded.elapsed() >= GUARD_EVERY
        {
            guarded = Instant::now();
            let front = guest::exec(vm, FRONT_COMMAND, Duration::from_secs(30))
                .map(|output| front_name(&output.stdout))
                .unwrap_or_default();
            if front != "readwyn" {
                writeln!(
                    file,
                    "# {} left the app: {front:?} in front",
                    epoch_millis()
                )?;
                break;
            }
        }
        let line = log_line(&words);
        // The line goes out before the step: a step that ends the app is in the log.
        writeln!(
            file,
            "{}\t{:.3}\t{}\t{}\t{}",
            epoch_millis(),
            start.elapsed().as_secs_f64(),
            options.round,
            index,
            line
        )?;
        file.flush()?;
        let answer = hold::send(socket, &words)?;
        if answer != "ok" {
            writeln!(file, "# step {index}: {answer}")?;
            if answer.contains("the VNC connection failed") {
                return Err(io::Error::other(answer));
            }
        }
        sent += 1;
        std::thread::sleep(gap);
    }
    writeln!(file, "# {} end: {sent} steps", epoch_millis())?;
    Ok(sent)
}

fn epoch_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "monkey_tests.rs"]
mod tests;
