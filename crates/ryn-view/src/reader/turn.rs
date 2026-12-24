use std::time::{Duration, Instant};

use ryn_api::{PageTurn, ReadingDirection};

/// Also the pixels of one line of a wheel.
pub const SWIPE_DISTANCE: f32 = 60.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Backward,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    pub x: f32,
    pub opacity: f32,
}

impl Layer {
    fn at(x: f32) -> Layer {
        Layer { x, opacity: 1.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TurnFrame {
    pub from: Layer,
    pub to: Layer,
    pub from_on_top: bool,
    pub edge: Option<f32>,
}

pub fn less_motion_fades(less_motion: bool, turn: PageTurn) -> bool {
    less_motion && turn != PageTurn::None
}

pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

pub fn swing(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    0.5 - 0.5 * (std::f32::consts::PI * t).cos()
}

pub fn frame(kind: PageTurn, direction: Direction, t: f32, width: f32) -> TurnFrame {
    let t = t.clamp(0.0, 1.0);
    let forward = direction == Direction::Forward;
    let still = TurnFrame {
        from: Layer::at(0.0),
        to: Layer::at(0.0),
        from_on_top: false,
        edge: None,
    };
    match kind {
        PageTurn::None => TurnFrame {
            from: Layer {
                opacity: 0.0,
                ..Layer::at(0.0)
            },
            ..still
        },
        PageTurn::Slide => {
            let sign = if forward { -1.0 } else { 1.0 };
            TurnFrame {
                from: Layer::at(sign * t * width),
                to: Layer::at(-sign * (1.0 - t) * width),
                ..still
            }
        }
        PageTurn::Cover => {
            if forward {
                let x = (1.0 - t) * width;
                TurnFrame {
                    to: Layer::at(x),
                    edge: Some(x),
                    ..still
                }
            } else {
                let x = t * width;
                TurnFrame {
                    from: Layer::at(x),
                    from_on_top: true,
                    edge: Some(x),
                    ..still
                }
            }
        }
        PageTurn::Fade => TurnFrame {
            from: Layer {
                opacity: 1.0 - t,
                ..Layer::at(0.0)
            },
            to: Layer {
                opacity: t,
                ..Layer::at(0.0)
            },
            ..still
        },
        PageTurn::Curl | PageTurn::Flip => still,
    }
}

pub fn side_click(x: f32, width: f32) -> Option<Direction> {
    if x < width * 0.35 {
        Some(Direction::Backward)
    } else if x > width * 0.65 {
        Some(Direction::Forward)
    } else {
        None
    }
}

pub fn swipe_forward(dx: f32, dy: f32, direction: ReadingDirection) -> f32 {
    if dx.abs() > dy.abs() {
        match direction {
            ReadingDirection::LeftToRight => -dx,
            ReadingDirection::RightToLeft => dx,
        }
    } else {
        -dy
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScrollBy {
    Pixels(f32, f32),
    Lines(f32, f32),
    /// Lines that only a wheel can send: each event is a gesture of its own.
    Notches(f32, f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollPhase {
    Started,
    Moved,
    Ended,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scroll {
    pub by: ScrollBy,
    pub phase: ScrollPhase,
    pub at: Instant,
}

impl ScrollBy {
    /// X11 computes the lines of a notch: 3 can arrive as 2.9999998.
    fn is_whole_lines(self) -> bool {
        let ScrollBy::Lines(x, y) = self else {
            return false;
        };
        let lines = x.abs().max(y.abs());
        lines.round() >= 1.0 && (lines - lines.round()).abs() < 0.01
    }
}

impl Scroll {
    pub fn pixels(&self) -> (f32, f32) {
        match self.by {
            ScrollBy::Pixels(x, y) => (x, y),
            ScrollBy::Lines(x, y) | ScrollBy::Notches(x, y) => {
                (x * SWIPE_DISTANCE, y * SWIPE_DISTANCE)
            }
        }
    }
}

/// GPUI gives no end of a swipe on Wayland, Windows, and X11: only a pause ends it.
const SWIPE_PAUSE: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Swipe {
    distance: f32,
    used: bool,
    fingers_down: bool,
    smooth: bool,
    last: Option<Instant>,
}

impl Swipe {
    pub fn add(&mut self, scroll: Scroll, direction: ReadingDirection) -> Option<isize> {
        let paused = self
            .last
            .is_none_or(|last| scroll.at.saturating_duration_since(last) >= SWIPE_PAUSE);
        let by_lines = !matches!(scroll.by, ScrollBy::Pixels(..));
        // A touchpad on Windows can move by a whole line in the middle of a swipe.
        let notch = matches!(scroll.by, ScrollBy::Notches(..))
            || scroll.by.is_whole_lines() && (paused || !self.smooth);
        let starts = scroll.phase == ScrollPhase::Started;
        // Fingers that rest on a trackpad of macOS pause the events, but not the swipe.
        let over = if self.fingers_down { by_lines } else { paused };
        if starts || notch || over {
            *self = Swipe::default();
        }
        self.last = Some(scroll.at);
        self.smooth |= by_lines && !notch;
        // macOS sends the momentum after `Ended`: it belongs to the same swipe.
        self.fingers_down = (self.fingers_down || starts) && scroll.phase != ScrollPhase::Ended;
        let (dx, dy) = scroll.pixels();
        self.distance += swipe_forward(dx, dy, direction);
        let far = self.distance.abs() >= SWIPE_DISTANCE || notch && self.distance != 0.0;
        if self.used || !far {
            return None;
        }
        self.used = true;
        Some(if self.distance > 0.0 { 1 } else { -1 })
    }
}

#[cfg(test)]
#[path = "turn_tests.rs"]
mod tests;
