use std::time::Duration;

use gpui::{Context, Window};

use super::bars::FOCUS_SAYS_ITS_DESCRIPTION;
use super::{ReaderView, SpreadRef};

/// Longer than Orca takes to handle the focus event: a description that changes before that is said
/// twice, or the focus event says nothing.
pub const PLACE_PAUSE: Duration = Duration::from_millis(800);

#[derive(Default)]
pub(super) struct PlacePause {
    focused: bool,
    had_focus: bool,
    spread: Option<SpreadRef>,
    wait: Option<gpui::Task<()>>,
}

impl ReaderView {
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

    pub(super) fn place_paused(&self) -> bool {
        self.pause.wait.is_some()
    }

    fn end_place_pause(&mut self) {
        self.pause.wait = None;
        self.pause.spread = None;
    }

    fn shown_spread(&self) -> Option<SpreadRef> {
        self.model
            .place
            .target()
            .is_none()
            .then_some(self.model.place.spread)
    }
}
