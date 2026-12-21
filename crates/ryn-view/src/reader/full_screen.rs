//! Full screen of the reader and of the comic reader (`docs/reading/reader.md`, "Full
//! screen"): the window fills the screen, and the bars hide. A bar comes back while the
//! pointer is at its edge of the screen, and while something that it opened is open. The
//! pointer hides while it rests. These rules need no window: each front end gives the
//! state of its window and the moves of its pointer.

use std::time::{Duration, Instant};

/// The ground above the sheet of the reader in full screen (`ReaderFullScreen.dc.html`).
/// The sheet takes the room of the bars.
pub const GROUND_TOP: f32 = 24.0;
/// The ground under the sheet of the reader in full screen, with the gap under the sheet
/// (`super::geometry::SHEET_GAP`): 24 px in all.
pub const GROUND_BOTTOM: f32 = 20.0;
/// The band at the top and at the bottom of the screen where the pointer brings its bar
/// back.
pub const EDGE: f32 = 8.0;
/// A bar hides this long after the pointer leaves it. A bar stays while the pointer is
/// over it.
pub const HIDE_AFTER: Duration = Duration::from_millis(700);
/// The pointer hides after it rests this long over the page. A move shows it again. The
/// pointer does not hide while a bar shows.
pub const POINTER_REST: Duration = Duration::from_secs(2);

/// One bar in full screen: whether it shows, why it stays, and when the pointer left it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Reveal {
    shown: bool,
    /// Something that the bar opened is open, or the keyboard focus is in the bar: it
    /// stays.
    held: bool,
    /// The pointer left the bar at this time: the bar hides [`HIDE_AFTER`] later.
    left: Option<Instant>,
}

impl Reveal {
    pub fn shown(&self) -> bool {
        self.shown
    }

    /// The pointer is at the edge of the bar (`edge`), over the bar (`over`), or away.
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

    /// `held`: what the bar opened is open. A bar that is held shows. When the hold ends,
    /// the bar hides [`HIDE_AFTER`] later, unless the pointer is over it (`over`).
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

/// What the window must do after a request of the reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowChange {
    /// The window stays as it is.
    Keep,
    /// The window toggles its full screen.
    Toggle,
}

/// The full screen of one reader. It ends with the reader: the next book opens with its
/// bars.
#[derive(Debug, Clone, Default)]
pub struct FullScreen {
    on: bool,
    /// The reader made the window full screen. When the mode ends, the window leaves full
    /// screen. A window that was full screen before (the green button of macOS) stays.
    made_window_full: bool,
    /// The window was full screen during the mode. After that, a window that is not full
    /// screen ends the mode: the user left the full screen of the system.
    seen_full: bool,
    pub top: Reveal,
    pub bottom: Reveal,
    /// The last place of the pointer: its height in the window, the height of the window,
    /// and the heights of the top bar and of the footer.
    pointer: Option<Pointer>,
    /// The last move of the pointer that can still hide it: None after the pointer hid,
    /// and while it rests over a bar.
    moved: Option<Instant>,
    /// The pointer rested over the page: it hides until it moves.
    pointer_hidden: bool,
    /// The window at the last frame: full screen or not. None before the first frame, and
    /// after the mode ends.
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

    /// True if the top bar shows: always outside full screen.
    pub fn shows_top(&self) -> bool {
        !self.on || self.top.shown
    }

    /// True if the footer shows: always outside full screen.
    pub fn shows_bottom(&self) -> bool {
        !self.on || self.bottom.shown
    }

    /// The button or the key of full screen. `window_full`: the window is full screen now.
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

    /// Ends the mode: Escape, the button, or the close of the reader. The window leaves
    /// full screen if the reader made it full screen and it still is. The next book opens
    /// with its bars: full screen is not a setting, and the app does not remember it.
    pub fn leave(&mut self, window_full: bool) -> WindowChange {
        let change = if self.on && self.made_window_full && window_full {
            WindowChange::Toggle
        } else {
            WindowChange::Keep
        };
        *self = FullScreen::default();
        change
    }

    /// The state of the window at each frame. It returns true if the mode started or ended.
    ///
    /// - A window that becomes full screen with the system while the mode is off starts the
    ///   mode, and the end of the mode ends the full screen of the window. A window that was
    ///   full screen at the first frame keeps the bars.
    /// - A window that leaves full screen after it was full screen in the mode ends the
    ///   mode: the user left full screen with the system (the green button of macOS).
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

    /// A move of the pointer to `y` in a window `height` high, whose top bar and footer
    /// are `bars` high. It returns true if something shows: a bar, or the pointer. The
    /// pointer in the top band of the window ([`EDGE`]) shows the top bar, and the pointer
    /// in the bottom band shows the footer. Each bar shows alone.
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

    /// What holds the bars: what each bar opened is open, or the keyboard focus is in it.
    /// A held bar shows. It returns true if a bar shows now.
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

    /// True if the pointer hides: it rested [`POINTER_REST`] over the page.
    pub fn pointer_hidden(&self) -> bool {
        self.on && self.pointer_hidden
    }

    /// The next time that something changes without input: a bar hides, or the pointer
    /// hides. None if nothing waits.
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

    /// The time goes on to `now`. It returns true if a bar or the pointer hides now.
    pub fn tick(&mut self, now: Instant) -> bool {
        if !self.on {
            return false;
        }
        let bars = self.top.tick(now) | self.bottom.tick(now);
        if bars && self.moved.is_none() {
            // The pointer rested over the bar: it hides once it rests over the page.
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
