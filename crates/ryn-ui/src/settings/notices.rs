use super::*;
use crate::window::toast::{ToastBox, toast_place, toast_row, toast_spot};

pub(super) struct ToastFocus {
    toast: FocusHandle,
    dismiss: FocusHandle,
    /// The place of the focus before it went into the toast.
    back: Option<FocusHandle>,
}

impl ToastFocus {
    pub fn new(cx: &mut Context<SettingsWindow>) -> Self {
        Self {
            toast: cx.focus_handle(),
            dismiss: cx.focus_handle().tab_stop(true),
            back: None,
        }
    }
}

impl SettingsWindow {
    /// The toast of this frame is not drawn yet: a focus in the toast of the last frame would fall to
    /// the window.
    pub(super) fn follow_toast(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.toast.toast.contains_focused(window, cx) {
            self.toast.back = window.focused(cx);
        } else if self.state.notices.message().is_none() && !window.focus_open_trap() {
            let back = self.toast.back.take();
            let back = back.filter(|back| self.focus.contains(back, window));
            window.focus(back.as_ref().unwrap_or(&self.tab_focus));
        }
    }

    pub(super) fn render_toast(
        &self,
        t: &Theme,
        over_sheet: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let toast = ToastBox {
            text: self.state.notices.message()?.into(),
            error: true,
            given: Some(self.state.notices.given()),
            ..ToastBox::default()
        };
        let view = cx.entity().downgrade();
        let dismiss = move |_: &mut Window, cx: &mut App| {
            let _ = view.update(cx, |this, cx| {
                this.state.notices.dismiss();
                cx.notify();
            });
        };
        let (focus, button) = (&self.toast.toast, &self.toast.dismiss);
        let toast = toast.render(t, window, cx, focus, button, dismiss);
        Some(toast_place(toast_spot(over_sheet, None), 0.).child(toast_row(toast)))
    }
}
