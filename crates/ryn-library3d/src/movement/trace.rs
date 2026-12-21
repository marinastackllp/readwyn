//! Recorded input: a play session that a test replays at any frame rate
//! (`docs/library/3d.md`, "Camera and movement").
//!
//! A trace is a small text file, one line for each entry. `#` starts a comment.
//!
//! ```text
//! # A walk through the doorway, with a turn.
//! world test-room
//! start 0 0 4 0          # the feet x y z, and the yaw in degrees
//! 0.00 down W
//! 1.20 down Right        # several keys can go down in one line
//! 1.50 up Right
//! 1.60 look 120 -8       # a mouse movement in points
//! 3.00 up W
//! 4.00 end
//! ```
//!
//! The keys are `W`, `A`, `S`, `D`, `Up`, `Down`, `Left`, `Right`, `Shift`, `Space`, `C`
//! (crouch), and `V` (tiptoe).

use std::fmt;

use super::player::{Input, Player, Pose};
use super::world::World;
use super::{Vec3, angle_delta};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    W,
    A,
    S,
    D,
    Up,
    Down,
    Left,
    Right,
    Shift,
    Space,
    C,
    V,
}

impl Key {
    pub const ALL: [Key; 12] = [
        Key::W,
        Key::A,
        Key::S,
        Key::D,
        Key::Up,
        Key::Down,
        Key::Left,
        Key::Right,
        Key::Shift,
        Key::Space,
        Key::C,
        Key::V,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Key::W => "W",
            Key::A => "A",
            Key::S => "S",
            Key::D => "D",
            Key::Up => "Up",       // Not UI text: a key in a trace file.
            Key::Down => "Down",   // Not UI text: a key in a trace file.
            Key::Left => "Left",   // Not UI text: a key in a trace file.
            Key::Right => "Right", // Not UI text: a key in a trace file.
            Key::Shift => "Shift", // Not UI text: a key in a trace file.
            Key::Space => "Space", // Not UI text: a key in a trace file.
            Key::C => "C",
            Key::V => "V",
        }
    }

    pub fn from_name(name: &str) -> Option<Key> {
        Key::ALL
            .into_iter()
            .find(|k| k.name().eq_ignore_ascii_case(name))
    }

    pub fn apply(self, input: &mut Input, down: bool) {
        match self {
            Key::W | Key::Up => input.forward = down,
            Key::S | Key::Down => input.back = down,
            Key::A => input.left = down,
            Key::D => input.right = down,
            Key::Left => input.turn_left = down,
            Key::Right => input.turn_right = down,
            Key::Shift => input.run = down,
            Key::Space => input.jump = down,
            Key::C => input.crouch = down,
            Key::V => input.tiptoe = down,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Down(Vec<Key>),
    Up(Vec<Key>),
    /// A mouse movement in points.
    Look(f64, f64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Trace {
    pub world: String,
    /// The feet at the start.
    pub start: Vec3,
    pub yaw_deg: f64,
    /// The entries in time order, with their times in seconds.
    pub events: Vec<(f64, Event)>,
    pub end: f64,
}

impl Trace {
    pub fn parse(text: &str) -> Result<Trace, String> {
        let mut world = None;
        let mut start = None;
        let mut events = Vec::new();
        let mut end = None;
        let mut last = 0.0;
        for (n, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            // Not UI text: the format of a trace file for developers.
            let err = |what: &str| format!("line {}: {what}: `{}`", n + 1, raw.trim());
            let words: Vec<&str> = line.split_whitespace().collect();
            // Not UI text: the format of a trace file for developers.
            let num = |s: &str| s.parse::<f64>().map_err(|_| err("not a number"));
            match words[0] {
                "world" if words.len() == 2 => world = Some(words[1].to_owned()),
                "start" if words.len() == 5 => {
                    start = Some((
                        Vec3::new(num(words[1])?, num(words[2])?, num(words[3])?),
                        num(words[4])?,
                    ));
                }
                first => {
                    let t = num(first)?;
                    if t < last {
                        // Not UI text: the format of a trace file for developers.
                        return Err(err("the time goes back"));
                    }
                    last = t;
                    let keys = |names: &[&str]| -> Result<Vec<Key>, String> {
                        if names.is_empty() {
                            // Not UI text: the format of a trace file for developers.
                            return Err(err("no key"));
                        }
                        names
                            .iter()
                            // Not UI text: the format of a trace file for developers.
                            .map(|k| Key::from_name(k).ok_or_else(|| err("unknown key")))
                            .collect()
                    };
                    match words.get(1).copied() {
                        Some("down") => events.push((t, Event::Down(keys(&words[2..])?))),
                        Some("up") => events.push((t, Event::Up(keys(&words[2..])?))),
                        Some("look") if words.len() == 4 => {
                            events.push((t, Event::Look(num(words[2])?, num(words[3])?)))
                        }
                        Some("end") if words.len() == 2 => end = Some(t),
                        // Not UI text: the format of a trace file for developers.
                        _ => return Err(err("unknown entry")),
                    }
                }
            }
        }
        // Not UI text: the format of a trace file for developers.
        let (start, yaw_deg) = start.ok_or("no start line")?;
        Ok(Trace {
            // Not UI text: the format of a trace file for developers.
            world: world.ok_or("no world line")?,
            start,
            yaw_deg,
            // Not UI text: the format of a trace file for developers.
            end: end.ok_or("no end line")?,
            events,
        })
    }

    /// Replays the trace at `hz` frames per second. `frame_time` can change the time of
    /// each frame (for uneven frames); it gets the number of the frame and the regular
    /// time. Returns one frame for each frame of the replay, and the frame at the start.
    pub fn replay(
        &self,
        world: &World,
        hz: f64,
        look_speed: f64,
        frame_time: impl Fn(usize, f64) -> f64,
    ) -> Vec<Frame> {
        let mut player = Player::new(world, self.start, self.yaw_deg.to_radians());
        let mut input = Input::default();
        let mut frames = vec![Frame::of(&player, 0.0, input, 0.0)];
        let mut next = 0;
        let mut t = 0.0;
        let mut n = 0;
        while t < self.end - 1e-9 {
            let dt = frame_time(n, 1.0 / hz).min(self.end - t);
            n += 1;
            // The entries of this frame reach the player before it moves, as the keys of
            // the frame do in the app.
            let mut look = 0.0;
            while next < self.events.len() && self.events[next].0 <= t + 1e-9 {
                match &self.events[next].1 {
                    Event::Down(keys) => keys.iter().for_each(|k| k.apply(&mut input, true)),
                    Event::Up(keys) => keys.iter().for_each(|k| k.apply(&mut input, false)),
                    Event::Look(dx, dy) => {
                        player.look(*dx, *dy, look_speed);
                        look += (dx.abs() + dy.abs()) * look_speed;
                    }
                }
                next += 1;
            }
            player.update(world, &input, dt);
            t += dt;
            frames.push(Frame::of(&player, t, input, look));
        }
        frames
    }
}

impl fmt::Display for Trace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Not UI text: the format of a trace file for developers.
        writeln!(f, "world {}", self.world)?;
        writeln!(
            f,
            // Not UI text: the format of a trace file for developers.
            "start {} {} {} {}",
            self.start.x, self.start.y, self.start.z, self.yaw_deg
        )?;
        let names = |keys: &[Key]| keys.iter().map(|k| k.name()).collect::<Vec<_>>().join(" ");
        for (t, e) in &self.events {
            match e {
                // Not UI text: the format of a trace file for developers.
                Event::Down(keys) => writeln!(f, "{t:.3} down {}", names(keys))?,
                // Not UI text: the format of a trace file for developers.
                Event::Up(keys) => writeln!(f, "{t:.3} up {}", names(keys))?,
                // Not UI text: the format of a trace file for developers.
                Event::Look(dx, dy) => writeln!(f, "{t:.3} look {dx} {dy}")?,
            }
        }
        // Not UI text: the format of a trace file for developers.
        writeln!(f, "{:.3} end", self.end)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// The time at the end of the frame.
    pub time: f64,
    pub pose: Pose,
    pub feet: Vec3,
    pub on_ground: bool,
    pub input: Input,
    /// The turn that the mouse gave in this frame, in radians.
    pub look: f64,
}

impl Frame {
    fn of(player: &Player, time: f64, input: Input, look: f64) -> Frame {
        Frame {
            time,
            pose: player.pose(),
            feet: player.feet(),
            on_ground: player.on_ground(),
            input,
            look,
        }
    }

    /// The turn of the view from `before` to this frame, in radians.
    pub fn turn_since(&self, before: &Frame) -> f64 {
        angle_delta(before.pose.yaw, self.pose.yaw).abs()
            + (self.pose.pitch - before.pose.pitch).abs()
    }
}

#[cfg(test)]
#[path = "trace_tests.rs"]
mod tests;
