use gpui::{KeystrokeEvent, MouseDownEvent, Subscription, canvas};

use super::prelude::*;

/// Where the user asked for a sheet that opens only after a reply. If the user did something else
/// since then, the sheet would take the focus and the typing from that. A menu or an alert that
/// opens moves the focus.
#[derive(Debug, Clone)]
pub(crate) struct AskedAt {
    inputs: u64,
    focus: Option<FocusHandle>,
    screen: Screen,
}

impl LibraryWindow {
    pub(crate) fn asked_at(&self, window: &Window, cx: &App) -> AskedAt {
        AskedAt {
            inputs: self.desk.inputs,
            focus: window.focused(cx),
            screen: self.state.screen,
        }
    }

    pub(crate) fn is_still_at(&self, asked: &AskedAt, window: &Window, cx: &App) -> bool {
        self.desk.inputs == asked.inputs
            && window.focused(cx) == asked.focus
            && self.state.screen == asked.screen
    }

    /// A key binding goes before the key listeners, so a listener misses its key.
    pub(super) fn count_keys(cx: &mut Context<Self>) -> Subscription {
        let view = cx.entity().downgrade();
        cx.intercept_keystrokes(move |_: &KeystrokeEvent, _, cx| {
            let _ = view.update(cx, |view, _| view.desk.inputs += 1);
        })
    }

    pub(super) fn count_presses(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity().downgrade();
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                window.on_mouse_event(move |_: &MouseDownEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Capture {
                        let _ = view.update(cx, |view, _| view.desk.inputs += 1);
                    }
                });
            },
        )
        .into_any_element()
    }
}
