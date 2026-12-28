use ryn_view::edit::EditTarget;

use super::*;
use crate::book::held::Held;
use crate::window::late::{AskedAt, Late};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EditStart {
    Fields,
    Section,
    Metadata,
}

#[derive(Debug, Clone)]
pub(crate) struct EditWait {
    book: BookId,
    at: AskedAt,
    start: EditStart,
    with_page: bool,
    asked: u64,
}

impl EditWait {
    pub(crate) fn with_page(book: BookId, asked: u64, at: AskedAt) -> Self {
        EditWait {
            book,
            at,
            start: EditStart::Fields,
            with_page: true,
            asked,
        }
    }
}

impl LibraryWindow {
    pub fn open_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_edit_at(EditStart::Fields, window, cx);
    }

    pub(super) fn open_edit_at(
        &mut self,
        start: EditStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.state.edit_target() {
            Some(EditTarget::Many) => self.open_edit_many(window, cx),
            Some(EditTarget::One(detail)) => self.open_edit_of_page(&detail, start, window, cx),
            None => {
                let detail = self
                    .open_menu_book()
                    .and_then(|book| self.state.held_menu_detail(book).cloned());
                if let Some(detail) = detail {
                    self.open_edit_of_page(&detail, start, window, cx);
                }
            }
        }
    }

    pub(crate) fn open_edit_of_page(
        &mut self,
        detail: &BookDetail,
        start: EditStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let book = detail.row.id;
        if self.an_edit_sheet_is_open() {
            return;
        }
        let asked = self.state.book.detail_writes.ask();
        if self.state.shows_old_details(book, asked) {
            let at = self.asked_at(window, cx);
            self.wait_for_edit(EditWait {
                book,
                at,
                start,
                with_page: false,
                asked,
            });
            cx.notify();
            return;
        }
        self.open_edit_with(detail, start, window, cx);
    }

    fn open_edit_with(
        &mut self,
        detail: &BookDetail,
        start: EditStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_edit_of(detail, window, cx);
        match start {
            EditStart::Fields => {}
            EditStart::Section => {
                if let Some(edit) = &mut self.edit {
                    edit.section_only = true;
                }
                self.show_section_menu(cx);
            }
            EditStart::Metadata => self.lookup_metadata(cx),
        }
    }

    pub(crate) fn open_waiting_edit(
        &mut self,
        covered: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(wait) = self.book.edit_waiting.clone() else {
            return;
        };
        let book = wait.book;
        let is_old = self.state.shows_old_details(book, wait.asked);
        let late = self.late(&wait.at, !is_old, covered, window, cx);
        if late == Late::Ends || self.state.book.selected != Some(book) {
            self.book.edit_waiting = None;
            return;
        }
        if is_old {
            self.load_for_waiting_edit(book, cx);
        }
        if late == Late::Waits {
            return;
        }
        let Some(detail) = self.state.held_menu_detail(book).cloned() else {
            return;
        };
        self.book.edit_waiting = None;
        // The page and its sheet show in one frame. Otherwise the focus visits the window and the
        // first action of the page, and a screen reader says three moves for one key.
        if wait.with_page {
            self.show_book_page(book, |s| s.open_book(book), cx);
            self.book.focus_action = false;
            self.book.held = Held::Open;
        }
        self.open_edit_with(&detail, wait.start, window, cx);
    }

    /// Each frame of the wait calls it, and the end of a load or of a write draws a frame.
    fn load_for_waiting_edit(&mut self, book: BookId, cx: &mut Context<Self>) {
        let writes = self.state.book.detail_writes.clone();
        if !writes.runs(book) {
            if !self.state.book.detail_loads(book) {
                self.load_detail(book, cx);
            }
        } else if (self.book.edit_waits_for_write.as_ref()).is_none_or(|(of, _)| *of != book) {
            let task = cx.spawn(async move |this, cx| {
                writes.ended(book).await;
                let _ = this.update(cx, |view, cx| {
                    view.book.edit_waits_for_write = None;
                    cx.notify();
                });
            });
            self.book.edit_waits_for_write = Some((book, task));
        }
    }

    /// Call it after a load that did not bring the details of the library. True if a sheet waited
    /// for them.
    pub(crate) fn end_edit_wait(&mut self, book: BookId) -> bool {
        let book_state = &self.state.book;
        if book_state.detail_loads(book) || book_state.detail_writes.runs(book) {
            return false;
        }
        let state = &self.state;
        self.book
            .edit_waiting
            .take_if(|wait| wait.book == book && state.shows_old_details(book, wait.asked))
            .is_some()
    }

    pub fn edit_from_reader(&mut self, cx: &mut Context<Self>) {
        if !self.state.is_admin() {
            return;
        }
        let (Some(reader), Some(book)) = (self.reader.clone(), self.state.book.selected) else {
            return;
        };
        self.select_book(book, cx);
        self.book.after_focus = Some(crate::book::screen::AfterFocus::EditDetails);
        self.say_on_page(text!("edit-reader-closed-spoken").to_owned());
        reader.update(cx, |reader, cx| reader.close_book(cx));
        cx.notify();
    }

    pub(crate) fn an_edit_sheet_is_open(&self) -> bool {
        self.edit_open() || self.many_form().is_some()
    }
}
