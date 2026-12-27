use crate::book::held::Held;
use crate::book::screen::AfterFocus;
use crate::edit::sheet::EditWait;
use crate::window::prelude::*;
use gpui::{KeyDownEvent, Modifiers};
use ryn_api::BookId;

impl LibraryWindow {
    pub(crate) fn cursor_book(&self) -> Option<BookId> {
        let rows = self.state.visible_rows();
        let wanted = self.desk.book_cursor;
        rows.iter()
            .find(|row| Some(row.id) == wanted)
            .or_else(|| rows.first())
            .map(|row| row.id)
    }

    pub(crate) fn books_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.focus.books.is_focused(window) || event.keystroke.modifiers.modified() {
            return;
        }
        let order: Vec<BookId> = self.state.visible_rows().iter().map(|r| r.id).collect();
        if order.is_empty() {
            return;
        }
        let at = self
            .desk
            .cursor_shown
            .and_then(|id| order.iter().position(|b| *b == id))
            .unwrap_or(0);
        let grid = self.state.library.layout == Layout::Grid;
        let columns = if grid {
            self.desk.book_columns.max(1)
        } else {
            1
        };
        let Some(next) = ryn_view::library::cursor::cursor_step(
            at,
            order.len(),
            columns,
            grid,
            event.keystroke.key.as_str(),
        ) else {
            return;
        };
        cx.stop_propagation();
        self.desk.book_cursor = Some(order[next]);
        self.desk.cursor_shown = Some(order[next]);
        self.reveal_books_line(next / columns);
        window.set_focus_visible(true);
        cx.notify();
    }

    pub(crate) fn book_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let on_books = self.state.screen == Screen::Library && self.focus.books.is_focused(window);
        if on_books && self.state.selection_bar_count().is_some() {
            self.focus_selection_bar(window, cx);
            return;
        }
        if !self.state.can_save() {
            return;
        }
        match self.state.screen {
            Screen::BookSources => self.source_menu_of_cursor(window, cx),
            Screen::Library if on_books => {
                let Some(book) = self.desk.cursor_shown else {
                    return;
                };
                let series = self
                    .state
                    .library
                    .rows
                    .iter()
                    .any(|r| r.id == book && r.series_group.is_some());
                if series {
                    self.click_book(book, Modifiers::default(), cx);
                    self.hold_more_menu(cx);
                    return;
                }
                self.open_book_menu_over_library(book, cx);
            }
            Screen::Library
                if self.state.library.extras.search_open
                    && self.state.library.chosen_search_book().is_some()
                    && self.inputs.search.focus_handle(cx).is_focused(window) =>
            {
                self.open_search_result(None, cx);
                self.hold_more_menu(cx);
            }
            Screen::Book if self.book.page_focus.contains_focused(window, cx) => {
                self.book.more_sub.close();
                self.book.in_place = None;
                self.toggle_menu(Menu::More, cx)
            }
            _ => {}
        }
    }

    /// A menu that opens at once gives the focus back to the book of the library, which the page
    /// does not show, and the focus falls to the window.
    fn hold_more_menu(&mut self, cx: &mut Context<Self>) {
        if self.state.screen == Screen::Book {
            self.book.after_focus = Some(AfterFocus::MoreMenu);
            self.book.held = Held::Waiting;
            cx.notify();
        }
    }

    pub(crate) fn edit_cursor_book(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.selection_bar_count().is_some() {
            self.open_edit(window, cx);
            return;
        }
        let menu = self.open_menu_book();
        let Some(book) = self.state.edit_key_book(menu, self.desk.cursor_shown) else {
            return;
        };
        if !self.state.is_admin() {
            return;
        }
        match self.state.plain_click_book(book) {
            ryn_view::state::BookOpen::Away => self.book_not_available(book, cx),
            ryn_view::state::BookOpen::Open => {
                self.state.hold_book_menu(book);
                let asked = self.state.book.detail_writes.ask();
                self.book.edit_waiting =
                    Some(EditWait::with_page(book, asked, self.asked_at(window, cx)));
                self.load_detail(book, cx);
                cx.notify();
            }
        }
    }

    /// Without this focus, the search takes the focus after the click, and ⌘A selects its text and
    /// not the books.
    pub(crate) fn click_library_book(
        &mut self,
        book: BookId,
        modifiers: Modifiers,
        cx: &mut Context<Self>,
    ) {
        self.click_book(book, modifiers, cx);
        if self.state.screen == Screen::Library && (modifiers.secondary() || modifiers.shift) {
            self.focus_clicked_book(book, cx);
        }
    }
}

impl LibraryWindow {
    pub(crate) fn focus_clicked_book(&mut self, book: BookId, cx: &mut Context<Self>) {
        self.desk.book_cursor = Some(book);
        self.book.focus_books = true;
        cx.notify();
    }

    pub(crate) fn open_cursor_book(&mut self, cx: &mut Context<Self>) {
        match self.state.screen {
            Screen::Library => {
                if let Some(book) = self.cursor_book() {
                    self.click_book(book, Modifiers::default(), cx);
                }
            }
            Screen::Book if self.reader.is_none() => {
                self.open_reader_as(false, cx);
            }
            Screen::BookSources => self.open_source_cursor(cx),
            _ => {}
        }
    }
}
