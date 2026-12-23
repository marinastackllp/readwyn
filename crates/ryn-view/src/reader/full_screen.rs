use std::time::{Duration, Instant};

pub const GROUND_TOP: f32 = 24.0;
/// With `super::geometry::SHEET_GAP`, 24 px in all.
pub const GROUND_BOTTOM: f32 = 20.0;
pub const EDGE: f32 = 8.0;
pub const HIDE_AFTER: Duration = Duration::from_millis(700);
pub const POINTER_REST: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Reveal {
    shown: bool,
    held: bool,
    left: Option<Instant>,
}

impl Reveal {
    pub fn shown(&self) -> bool {
        self.shown
    }

    fn pointer(&mut self, edge: bool, over: bool, now: Instant) -> bool {
        if edge {
            let changed = !self.shown;
            self.shown = true;
            self.left = None;
            return changed;
        }
        if self.shown {
            if over {
                self.left = None;
            } else if self.left.is_none() {
                self.left = Some(now);
            }
        }
        false
    }

    fn hold(&mut self, held: bool, over: bool, now: Instant) -> bool {
        let changed = held && !self.shown;
        if held {
            self.shown = true;
            self.left = None;
        } else if self.held && self.shown && !over {
            self.left = Some(now);
        }
        self.held = held;
        changed
    }

    fn deadline(&self) -> Option<Instant> {
        self.left
            .filter(|_| self.shown && !self.held)
            .map(|left| left + HIDE_AFTER)
    }

    fn tick(&mut self, now: Instant) -> bool {
        if self.deadline().is_some_and(|at| now >= at) {
            self.shown = false;
            self.left = None;
            return true;
        }
        false
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowChange {
    Keep,
    Toggle,
}

#[derive(Debug, Clone, Default)]
pub struct FullScreen {
    on: bool,
    made_window_full: bool,
    seen_full: bool,
    pub top: Reveal,
    pub bottom: Reveal,
    pointer: Option<Pointer>,
    moved: Option<Instant>,
    pointer_hidden: bool,
    /// `None` before the first frame, and after the mode ends.
    last_window_full: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Pointer {
    y: f32,
    height: f32,
    bars: (f32, f32),
}

impl Pointer {
    fn over_top(&self) -> bool {
        self.y < self.bars.0
    }

    fn over_bottom(&self) -> bool {
        self.y > self.height - self.bars.1
    }
}

impl FullScreen {
    pub fn on(&self) -> bool {
        self.on
    }

    pub fn shows_top(&self) -> bool {
        !self.on || self.top.shown
    }

    pub fn shows_bottom(&self) -> bool {
        !self.on || self.bottom.shown
    }

    pub fn toggle(&mut self, window_full: bool) -> WindowChange {
        if self.on {
            self.leave(window_full)
        } else {
            *self = FullScreen {
                on: true,
                made_window_full: !window_full,
                seen_full: window_full,
                ..FullScreen::default()
            };
            if window_full {
                WindowChange::Keep
            } else {
                WindowChange::Toggle
            }
        }
    }

    pub fn leave(&mut self, window_full: bool) -> WindowChange {
        let change = if self.on && self.made_window_full && window_full {
            WindowChange::Toggle
        } else {
            WindowChange::Keep
        };
        *self = FullScreen::default();
        change
    }

    pub fn follow_window(&mut self, window_full: bool) -> bool {
        let last = self.last_window_full.replace(window_full);
        if !self.on {
            if window_full && last == Some(false) {
                *self = FullScreen {
                    on: true,
                    made_window_full: true,
                    seen_full: true,
                    last_window_full: Some(true),
                    ..FullScreen::default()
                };
                return true;
            }
            return false;
        }
        if window_full {
            self.seen_full = true;
            false
        } else if self.seen_full {
            *self = FullScreen {
                last_window_full: Some(false),
                ..FullScreen::default()
            };
            true
        } else {
            false
        }
    }

    pub fn pointer(&mut self, y: f32, height: f32, bars: (f32, f32), now: Instant) -> bool {
        if !self.on {
            return false;
        }
        let was_hidden = std::mem::take(&mut self.pointer_hidden);
        let pointer = Pointer { y, height, bars };
        self.pointer = Some(pointer);
        self.moved = Some(now);
        let top = self.top.pointer(y <= EDGE, pointer.over_top(), now);
        let bottom = self
            .bottom
            .pointer(y >= height - EDGE, pointer.over_bottom(), now);
        top || bottom || was_hidden
    }

    pub fn hold(&mut self, top: bool, bottom: bool, now: Instant) -> bool {
        if !self.on {
            return false;
        }
        let over_top = self.pointer.is_some_and(|p| p.over_top());
        let over_bottom = self.pointer.is_some_and(|p| p.over_bottom());
        let top = self.top.hold(top, over_top, now);
        let bottom = self.bottom.hold(bottom, over_bottom, now);
        top || bottom
    }

    pub fn pointer_hidden(&self) -> bool {
        self.on && self.pointer_hidden
    }

    pub fn deadline(&self) -> Option<Instant> {
        if !self.on {
            return None;
        }
        let pointer = self.moved.map(|moved| moved + POINTER_REST);
        [self.top.deadline(), self.bottom.deadline(), pointer]
            .into_iter()
            .flatten()
            .min()
    }

    pub fn tick(&mut self, now: Instant) -> bool {
        if !self.on {
            return false;
        }
        let bars = self.top.tick(now) | self.bottom.tick(now);
        if bars && self.moved.is_none() {
            self.moved = Some(now);
        }
        let rested = self.moved.is_some_and(|moved| now >= moved + POINTER_REST);
        if !rested {
            return bars;
        }
        self.moved = None;
        if self.top.shown || self.bottom.shown {
            return bars;
        }
        self.pointer_hidden = true;
        true
    }
}

#[cfg(test)]
#[path = "full_screen_tests.rs"]
mod tests;
