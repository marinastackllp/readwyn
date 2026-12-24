use super::trace::Key;

#[derive(Debug, Clone, PartialEq)]
pub enum Start {
    Entrance,
    View(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Down(Vec<Key>),
    Up(Vec<Key>),
    Look(f64, f64),
    Sweep { dx: f64, dy: f64, seconds: f64 },
    Glide(f64),
    Place(f64),
    Take,
    Back,
    Read,
    Click,
    Search(String),
    Aim(Aim),
    Snapshot(String),
}

impl Action {
    fn can_start_a_hold(&self) -> bool {
        match self {
            Action::Down(_)
            | Action::Glide(_)
            | Action::Place(_)
            | Action::Take
            | Action::Back
            | Action::Click
            | Action::Search(_) => true,
            Action::Up(_)
            | Action::Look(..)
            | Action::Sweep { .. }
            | Action::Read
            | Action::Aim(_)
            | Action::Snapshot(_) => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Aim {
    Sign(f64),
    Line(f64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub start: Start,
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
    sweeps: Vec<(f64, f64, f64)>,
}

impl Clock {
    pub fn time(&self) -> f64 {
        self.time
    }

    /// `held`: a glide, a take-out, or a put-back goes on, but not a read or the return from the
    /// reader.
    pub fn tick(&mut self, run: &Run, dt: f64, held: bool) -> Tick {
        let mut tick = Tick::default();
        if held {
            return tick;
        }
        let from = self.time;
        let to = from + dt;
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
            if action.can_start_a_hold() {
                break;
            }
        }
        self.time = to;
        tick.done = self.time >= run.end - 1e-9 && self.next >= run.actions.len();
        tick
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Summary {
    pub frames: usize,
    pub missed: usize,
    pub gpu_over: usize,
    pub fps: f64,
    /// In milliseconds: p50, p95, p99, and the longest.
    pub interval: [f64; 4],
    pub gpu: [f64; 4],
}

impl Summary {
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
