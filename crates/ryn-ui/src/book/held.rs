use crate::window::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Held {
    #[default]
    No,
    Waiting,
    Open,
}

impl LibraryWindow {
    pub(super) fn keep_held_page(&mut self) {
        self.book.held = Held::No;
    }

    pub(super) fn watch_held(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.book.held == Held::No {
            return;
        }
        if self.reader.is_some() {
            self.book.held = Held::No;
            return;
        }
        let sheet = self.edit.is_some()
            || self.many.sheet.is_some()
            || self.state.book.confirm_remove
            || self.state.book.confirm_device_removal.is_some()
            || self.state.book.confirm_send_again.is_some()
            || self.book.after_focus.is_some();
        let on_page = self.desk.menu.is_none()
            && !sheet
            && (self.book.action_focus.is_focused(window)
                || self.focus.main.is_focused(window)
                || self.book.page_focus.is_focused(window)
                || window.focused(cx).is_none());
        match (self.book.held, on_page) {
            (Held::Waiting, false) => self.book.held = Held::Open,
            (Held::Open, true) => {
                self.book.held = Held::No;
                cx.defer_in(window, |this, _, cx| {
                    this.leave_book_page(cx);
                    cx.notify();
                });
            }
            _ => {}
        }
    }

    /// Leaves the page in this frame, so that the focus never visits its first action.
    pub(crate) fn leave_held_page(&mut self, cx: &mut Context<Self>) -> bool {
        if self.book.held != Held::Open || self.reader.is_some() {
            return false;
        }
        self.book.held = Held::No;
        self.desk.menu = None;
        self.leave_book_page(cx);
        cx.notify();
        true
    }
}
