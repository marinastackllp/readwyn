//! A recorded run of the app (`docs/library/3d.md`, "Recorded runs"): input that the 3D
//! library of the app plays while it measures every frame.
//!
//! A run is a text file in the form of a trace ([`super::trace`]), with the actions of
//! the app besides the keys and the mouse:
//!
//! ```text
//! # The grand hall, ground floor.
//! start entrance              # or `start view NAME`: a fixed view of the layout
//! 0.00 down W
//! 1.00 sweep 900 0 0.5        # a mouse movement of 900 points, spread over 0.5 s
//! 2.00 glide 0.95             # a glide to the book at 95 % of the shelf order
//! 2.00 back                   # puts the book back
//! 3.00 take                   # takes out the book under the crosshair
//! 3.50 back
//! 4.00 place 0.5              # a glide to the room or the run at 50 % of the places
//! 4.50 search le guin         # the search: the text, then Return on the first match
//! 4.80 aim sign 0.5           # stands in front of the sign at 50 % of the signs
//! 4.80 click                  # a click with the crosshair: a book, a sign, or a line
//! 5.20 aim line 0.3           # stands in front of the line of a directory at 30 %
//! 5.20 click
//! 5.50 snapshot top           # the 3D frame as a PNG, beside the result file
//! 6.00 end
//! ```
//!
//! The clock of a run stops while a glide, a take-out, or a put-back goes on: the times
//! of the file count only the time in which the user has the control. A glide to a book
//! ends with the book out of its shelf. The clock does not stop while a read or the return
//! from the reader goes on: the pictures of `crates/ryn-library3d/tests/runs/read.run` thus
//! show the moments of a read and of the return. `snapshot` writes its PNG file beside the
//! result file, because the guest of the VM cannot capture its screen.

use super::trace::Key;

#[derive(Debug, Clone, PartialEq)]
pub enum Start {
    Entrance,
    /// A fixed view of the layout (`Library3d::view`).
    View(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Down(Vec<Key>),
    Up(Vec<Key>),
    /// A mouse movement in points, at once.
    Look(f64, f64),
    /// A mouse movement in points, spread evenly over the seconds.
    Sweep {
        dx: f64,
        dy: f64,
        seconds: f64,
    },
    /// A glide to the book at this share of the shelf order (0 to 1). The book comes out
    /// at its end.
    Glide(f64),
    /// A glide to the place (a room or a run) at this share of the places.
    Place(f64),
    /// Takes out the book under the crosshair.
    Take,
    Back,
    /// "Read" on the panel of the book in the hand: the walk to a table, the book laid down
    /// and opened. In a run the reader does not open: the user comes back at once.
    Read,
    /// A click on the scene with the pointer locked: it takes out the book under the
    /// crosshair, or glides to the place of a sign or of a line of a directory.
    Click,
    /// Types the text into the search and takes the first match (Return).
    Search(String),
    /// Puts the camera in front of a sign or a line of a directory, looking at it, so
    /// that a click falls on it.
    Aim(Aim),
    /// Saves the 3D frame (without the overlays) as `NAME.png` beside the result file.
    Snapshot(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Aim {
    /// The sign at this share of the signs.
    Sign(f64),
    /// The line at this share of the lines of the directories that lead to a place.
    Line(f64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub start: Start,
    /// The actions in time order, with their times in seconds.
    pub actions: Vec<(f64, Action)>,
    pub end: f64,
}

pub fn index_at(share: f64, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    ((share.clamp(0.0, 1.0) * (count - 1) as f64).round() as usize).min(count - 1)
}

impl Run {
    pub fn parse(text: &str) -> Result<Run, String> {
        let mut start = None;
        let mut actions = Vec::new();
        let mut end = None;
        let mut last = 0.0;
        for (n, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            // Not UI text: an error of a run file for developers.
            let err = |what: &str| format!("line {}: {what}: `{}`", n + 1, raw.trim());
            let words: Vec<&str> = line.split_whitespace().collect();
            // Not UI text: an error of a run file for developers.
            let num = |s: &str| s.parse::<f64>().map_err(|_| err("not a number"));
            if words[0] == "start" {
                start = Some(match words[1..] {
                    ["entrance"] => Start::Entrance,
                    ["view", name] => Start::View(name.to_owned()),
                    // Not UI text: an error of a run file for developers.
                    _ => return Err(err("unknown start")),
                });
                continue;
            }
            let t = num(words[0])?;
            if t < last {
                // Not UI text: an error of a run file for developers.
                return Err(err("the time goes back"));
            }
            last = t;
            let keys = |names: &[&str]| -> Result<Vec<Key>, String> {
                if names.is_empty() {
                    // Not UI text: an error of a run file for developers.
                    return Err(err("no key"));
                }
                names
                    .iter()
                    // Not UI text: an error of a run file for developers.
                    .map(|k| Key::from_name(k).ok_or_else(|| err("unknown key")))
                    .collect()
            };
            let action = match words[1..] {
                ["down", ref k @ ..] => Action::Down(keys(k)?),
                ["up", ref k @ ..] => Action::Up(keys(k)?),
                ["look", dx, dy] => Action::Look(num(dx)?, num(dy)?),
                ["sweep", dx, dy, s] => Action::Sweep {
                    dx: num(dx)?,
                    dy: num(dy)?,
                    seconds: num(s)?.max(1e-6),
                },
                ["glide", share] => Action::Glide(num(share)?),
                ["place", share] => Action::Place(num(share)?),
                ["take"] => Action::Take,
                ["back"] => Action::Back,
                ["read"] => Action::Read,
                ["click"] => Action::Click,
                ["search", ref text @ ..] if !text.is_empty() => Action::Search(text.join(" ")),
                ["aim", "sign", share] => Action::Aim(Aim::Sign(num(share)?)),
                ["aim", "line", share] => Action::Aim(Aim::Line(num(share)?)),
                ["snapshot", name] => Action::Snapshot(name.to_owned()),
                ["end"] => {
                    end = Some(t);
                    continue;
                }
                // Not UI text: an error of a run file for developers.
                _ => return Err(err("unknown entry")),
            };
            actions.push((t, action));
        }
        Ok(Run {
            // Not UI text: an error of a run file for developers.
            start: start.ok_or("no start line")?,
            // Not UI text: an error of a run file for developers.
            end: end.ok_or("no end line")?,
            actions,
        })
    }
}

/// What a frame of a run does: the actions that are due, and the mouse movement of the
/// sweeps in this frame.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tick {
    pub actions: Vec<Action>,
    pub look: (f64, f64),
    pub done: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Clock {
    time: f64,
    next: usize,
    /// The sweeps that go on: their end, and their rate in points per second.
    sweeps: Vec<(f64, f64, f64)>,
}

impl Clock {
    /// The time of the run, without the time of the glides and the take-outs.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Moves the clock on by `dt`, unless `held` (a glide, a take-out, or a put-back goes
    /// on). The actions whose time is reached come out in their order.
    pub fn tick(&mut self, run: &Run, dt: f64, held: bool) -> Tick {
        let mut tick = Tick::default();
        if held {
            return tick;
        }
        let from = self.time;
        let to = from + dt;
        // A sweep moves the mouse for the part of the frame that it covers.
        for &(end, rx, ry) in &self.sweeps {
            let part = (to.min(end) - from).max(0.0);
            tick.look.0 += rx * part;
            tick.look.1 += ry * part;
        }
        self.sweeps.retain(|s| s.0 > to);
        while let Some((t, action)) = run.actions.get(self.next) {
            if *t > to + 1e-9 {
                break;
            }
            self.next += 1;
            match action {
                Action::Sweep { dx, dy, seconds } => {
                    let (rx, ry) = (dx / seconds, dy / seconds);
                    let part = (to - t).min(*seconds).max(0.0);
                    tick.look.0 += rx * part;
                    tick.look.1 += ry * part;
                    if t + seconds > to {
                        self.sweeps.push((t + seconds, rx, ry));
                    }
                }
                other => tick.actions.push(other.clone()),
            }
        }
        self.time = to;
        tick.done = self.time >= run.end - 1e-9 && self.next >= run.actions.len();
        tick
    }
}

/// The frame times of a run, and whether each frame met the display refresh.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Summary {
    pub frames: usize,
    /// The frames whose interval was longer than 1.5 refresh periods: the display showed
    /// the frame before them twice.
    pub missed: usize,
    /// The frames whose GPU time was longer than one refresh period.
    pub gpu_over: usize,
    pub fps: f64,
    /// The intervals between frames in milliseconds: p50, p95, p99, and the longest.
    pub interval: [f64; 4],
    /// The GPU time of a frame in milliseconds: p50, p95, p99, and the longest.
    pub gpu: [f64; 4],
}

impl Summary {
    /// A run passes if no frame missed the refresh.
    pub fn passes(&self) -> bool {
        self.frames > 0 && self.missed == 0 && self.gpu_over == 0
    }
}

fn percentiles(values: &[f64]) -> [f64; 4] {
    if values.is_empty() {
        return [0.0; 4];
    }
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let at = |q: f64| v[index_at(q, v.len())];
    [at(0.5), at(0.95), at(0.99), v[v.len() - 1]]
}

/// The summary of the frames of a run on a display of `hz`: the intervals between the
/// frames and the GPU times, in milliseconds.
pub fn summary(intervals: &[f64], gpu: &[f64], hz: f64) -> Summary {
    let period = 1000.0 / hz;
    let total: f64 = intervals.iter().sum();
    Summary {
        frames: intervals.len(),
        missed: intervals.iter().filter(|&&i| i > period * 1.5).count(),
        gpu_over: gpu.iter().filter(|&&g| g > period).count(),
        fps: if total > 0.0 {
            intervals.len() as f64 * 1000.0 / total
        } else {
            0.0
        },
        interval: percentiles(intervals),
        gpu: percentiles(gpu),
    }
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
