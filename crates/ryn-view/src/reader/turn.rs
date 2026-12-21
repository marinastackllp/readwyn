//! The geometry of the page-turn animations.
//!
//! A turn moves from the old spread to the new spread. [`frame`] gives, for a point in
//! the turn, where each spread is, how opaque it is, and which one is on top. The curl and
//! the flip move a sheet of paper instead; [`super::curl`] gives their geometry.
//!
//! A side click ([`side_click`]) and a swipe ([`Swipe`]) start a turn.

use ryn_api::{PageTurn, ReadingDirection};

/// The distance of a swipe that turns the page, and the pixels of one line of a wheel.
pub const SWIPE_DISTANCE: f32 = 60.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Backward,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    /// The horizontal offset from the spread's place.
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
    /// The x of the edge that casts a shadow, for the cover animation.
    pub edge: Option<f32>,
}

pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Ease in and out like a swing: the motion of a sheet that is lifted and laid down.
pub fn swing(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    0.5 - 0.5 * (std::f32::consts::PI * t).cos()
}

/// The frame of a turn of `kind` at progress `t` (0 to 1, eased) for spreads that are
/// `width` pixels wide.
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
                // The new page slides in over the old one.
                let x = (1.0 - t) * width;
                TurnFrame {
                    to: Layer::at(x),
                    edge: Some(x),
                    ..still
                }
            } else {
                // The old page slides away and shows the new one beneath.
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
        // The curl and the flip draw a sheet over the spreads; the spreads stay in place.
        PageTurn::Curl | PageTurn::Flip => still,
    }
}

/// The turn of a click at `x` in a window `width` pixels wide: the left 35 % turns back,
/// the right 35 % turns forward, and the middle does not turn.
pub fn side_click(x: f32, width: f32) -> Option<Direction> {
    if x < width * 0.35 {
        Some(Direction::Backward)
    } else if x > width * 0.65 {
        Some(Direction::Forward)
    } else {
        None
    }
}

/// The share of a scroll of (`dx`, `dy`) that goes forward: a swipe to the left shows the
/// page at the right, and a swipe up the next page. A swipe to the side goes the other way
/// in a comic that reads from right to left.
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

/// A swipe that turns the page: the scrolls of one gesture add up, and the gesture turns
/// the page once, when it reaches [`SWIPE_DISTANCE`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Swipe {
    distance: f32,
    used: bool,
}

impl Swipe {
    /// Adds a scroll of (`dx`, `dy`) and returns the turn: 1 for the next page, -1 for the
    /// previous page. `started` is true for the first scroll of a gesture, and `ended` for
    /// its last scroll or for a scroll of a wheel by lines.
    pub fn add(
        &mut self,
        dx: f32,
        dy: f32,
        direction: ReadingDirection,
        started: bool,
        ended: bool,
    ) -> Option<isize> {
        if started {
            *self = Swipe::default();
        }
        self.distance += swipe_forward(dx, dy, direction);
        let mut turn = None;
        if !self.used && self.distance.abs() >= SWIPE_DISTANCE {
            self.used = true;
            turn = Some(if self.distance > 0.0 { 1 } else { -1 });
        }
        if ended {
            *self = Swipe::default();
        }
        turn
    }
}

#[cfg(test)]
#[path = "turn_tests.rs"]
mod tests;
