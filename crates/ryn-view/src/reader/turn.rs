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

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Swipe {
    distance: f32,
    used: bool,
}

impl Swipe {
    /// `ended` is also true for a scroll of a wheel by lines.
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
