//! The page of a book that a key on a book of the library opened only to hold a menu or a
//! sheet ([`Held`]): `impl LibraryWindow` methods.

use crate::window::prelude::*;

/// A page that a key on a book of the library opened only to hold a menu or a sheet (the
/// Menu key, ⌘E). ⌘E shows the page and its sheet in one frame
/// ([`crate::book::screen::BookScreen::edit_waiting`]). When that menu or sheet closes, the
/// library shows again, and the book has the focus: the focus fell to the first action of a
/// page that the user never asked for, and nothing said that a page had opened (the robot
/// users, `docs/ui/accessibility.md`, "The robots").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Held {
    #[default]
    No,
    /// The menu or the sheet opens once the first action of the page has the focus.
    Waiting,
    /// The menu or the sheet shows.
    Open,
}

impl LibraryWindow {
    /// A page that holds a menu or a sheet for a book of the library ([`Held`]): once that
    /// menu or sheet has shown and the focus is back on the page, the library shows again
    /// with the focus on the book.
    pub(super) fn watch_held(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.book.held == Held::No {
            return;
        }
        if self.reader.is_some() {
            // "Read privately" opened the book: the page stays when the reader closes.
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

    /// ⌘E on a book of the library ([`crate::book::screen::BookScreen::edit_waiting`]): once
    /// the detail of the book is loaded, its page shows and holds the sheet "Edit details",
    /// in one frame. The focus goes from the book straight to the field Title. The page
    /// showed first, and the focus went to the window and to the first action of the page
    /// before the sheet took it: a screen reader said three moves for one key (the robot
    /// users, `docs/ui/accessibility.md`, "The robots").
    pub(crate) fn open_held_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(book) = self.book.edit_waiting else {
            return;
        };
        if self.state.screen != Screen::Library || self.state.book.selected != Some(book) {
            self.book.edit_waiting = None;
            return;
        }
        let Some(detail) = self.state.held_menu_detail(book).cloned() else {
            return;
        };
        self.show_book_page(book, |s| s.open_book(book), cx);
        self.book.focus_action = false;
        self.book.held = Held::Open;
        self.open_edit_of(&detail, window, cx);
    }

    /// The menu or the sheet of a page that holds it for a book of the library
    /// ([`Held::Open`]) closes: the library shows again in this frame, with the focus on the
    /// book, so that the focus never visits the first action of the page. Returns false if
    /// the page holds nothing: it stays.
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
