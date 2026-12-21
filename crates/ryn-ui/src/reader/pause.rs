//! The pause of the place of the page for a screen reader that says the description of the
//! focused node and each change of it (Orca on AT-SPI). When the page takes the focus with a
//! new layout (the book opens, or a panel that narrowed the column of the page closes),
//! the description of the page stays empty for [`PLACE_PAUSE`], and then says the place
//! once, as a change.
//!
//! Orca reads the description of the focused node when it handles the focus event, which
//! can be after the next frames: a description that changes one frame after the focus is
//! said twice, once with the focus and once as a change (for example "Pages 1 to 2 of 32,
//! 0%" twice when a book opens). And a change of the text of the page in the frame of the
//! focus, while the control that had the focus goes away, gives Orca the page as its focus
//! without a word: the focus event then says nothing (for example Escape from the field of
//! the contents panel). A description that comes after the pause is said once in both
//! cases.

use std::time::Duration;

use gpui::{Context, Window};

use super::bars::FOCUS_SAYS_ITS_DESCRIPTION;
use super::{ReaderView, SpreadRef};

/// How long the description of the page stays empty after the page takes the focus with a
/// new layout: longer than Orca takes to handle the focus event.
pub const PLACE_PAUSE: Duration = Duration::from_millis(800);

/// The pause of the place of the page (`super::pause`).
#[derive(Default)]
pub(super) struct PlacePause {
    /// The page had the keyboard focus in the last frame.
    focused: bool,
    /// The page had the keyboard focus since the book opened.
    had_focus: bool,
    /// The spread that showed when the pause started: the pause ends when the place moves.
    spread: Option<SpreadRef>,
    /// The wait of the pause, while it runs.
    wait: Option<gpui::Task<()>>,
}

impl ReaderView {
    /// Starts the pause of the place when the page takes the focus for the first time, or
    /// with a new layout (`relaid`), and ends it when the focus leaves the page or the place
    /// moves (a turn or a jump). Each frame calls it after the layouts and before the pages.
    pub(super) fn follow_place_pause(
        &mut self,
        relaid: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let focused = self.focus.is_focused(window);
        let entered = focused && !self.pause.focused;
        let first = !self.pause.had_focus;
        self.pause.focused = focused;
        self.pause.had_focus |= focused;
        if !FOCUS_SAYS_ITS_DESCRIPTION {
            return;
        }
        let spread = self.shown_spread();
        if entered && (first || relaid) {
            self.pause.spread = spread;
            self.pause.wait = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(PLACE_PAUSE).await;
                this.update(cx, |view, cx| {
                    view.end_place_pause();
                    cx.notify();
                })
                .ok();
            }));
            return;
        }
        if self.pause.wait.is_none() {
            return;
        }
        let moved = match (self.pause.spread, spread) {
            (Some(start), Some(now)) => start != now,
            (None, now) => {
                self.pause.spread = now;
                false
            }
            (Some(_), None) => false,
        };
        if !focused || moved {
            self.end_place_pause();
        }
    }

    /// True while the description of the page waits ([`PLACE_PAUSE`]).
    pub(super) fn place_paused(&self) -> bool {
        self.pause.wait.is_some()
    }

    fn end_place_pause(&mut self) {
        self.pause.wait = None;
        self.pause.spread = None;
    }

    /// The spread that shows, once the place is found.
    fn shown_spread(&self) -> Option<SpreadRef> {
        self.model
            .place
            .target
            .is_none()
            .then_some(self.model.place.spread)
    }
}
