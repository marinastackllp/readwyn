//! The keyboard cursor of the grid and the list (`docs/ui/accessibility.md`, "The keyboard"). Tab
//! reaches the books as one stop. The arrow keys, Home, End, Page Up, and Page Down move the
//! cursor, Return or Space opens the book under it, and the key of the menu of a book (⌃Return,
//! Shift-F10, Menu) opens its "More actions" over the library, at the tile or the row, without the
//! page of the book (`LibraryBookMenuKey.dc.html`, `LibraryListBookMenu.dc.html`), as a right click
//! opens the same items at the pointer (`crate::library::book_menu`), so that the keyboard reaches
//! each item that the pointer reaches. The same key opens the menu over a book of "Books finished"
//! of Stats (`StatsBookMenu.dc.html`), and on the page of a book it opens its "…" menu. The heading
//! of the menu names the book ("More actions for Middlemarch"). Over the grid the menu opens 8 px
//! right of the cover and 12 px under its top, or at the left of the tile if it has no room at its
//! right; over the list it opens beside the title, from the middle of the row
//! (`crate::library::grid`). The menu of a right click has "Open", the main action of the book,
//! then the same items. Either menu takes the focus on its first item, and a screen reader hears a
//! menu and its items. Escape closes it, and the focus goes back to the book. With two or more
//! books selected, the key gives the focus to the actions of the selection. The tile under the
//! cursor carries the focus handle of the books, so a screen reader reads that tile.

use crate::book::held::Held;
use crate::book::screen::AfterFocus;
use crate::window::prelude::*;
use gpui::{KeyDownEvent, Modifiers};
use ryn_api::BookId;

impl LibraryWindow {
    /// The book under the cursor: the book that the keys moved to, if it shows, or else the
    /// first book that shows.
    pub(crate) fn cursor_book(&self) -> Option<BookId> {
        let rows = self.state.visible_rows();
        let wanted = self.desk.book_cursor;
        rows.iter()
            .find(|row| Some(row.id) == wanted)
            .or_else(|| rows.first())
            .map(|row| row.id)
    }

    /// Moves the cursor with the arrow keys, Home, End, Page Up, and Page Down.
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
        // On a long list, End must not put the view past its end: the line of the cursor
        // would not be drawn (`docs/ui/accessibility.md`, "The robots").
        self.reveal_books_line(next / columns);
        window.set_focus_visible(true);
        cx.notify();
    }

    /// The menu of a book from the keyboard: "More actions" of the book under the cursor,
    /// over the library; on the page of a book, its "More actions". The items are those of
    /// the menu that a right click opens at the pointer (`crate::library::book_menu`). A
    /// series tile opens the page of its book with the menu. With two or more books
    /// selected, the actions of the selection take the focus: the menu of one book says
    /// nothing of the selection, and it ends the selection (`docs/ui/accessibility.md`, "The
    /// robots").
    pub(crate) fn book_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.state.screen {
            Screen::Library if self.focus.books.is_focused(window) => {
                if self.state.selection_bar_count().is_some() {
                    self.focus_selection_bar(window, cx);
                    return;
                }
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
            // The chosen result of the search, if it is a book: otherwise the key does
            // nothing in the search field (`docs/ui/accessibility.md`, "The robots").
            Screen::Library
                if self.state.library.extras.search_open
                    && self.state.library.chosen_search_book().is_some()
                    && self.inputs.search.focus_handle(cx).is_focused(window) =>
            {
                self.open_search_result(None, cx);
                self.hold_more_menu(cx);
            }
            // Only in the body of the page: a button of the sidebar does not open the menu
            // of the book (`docs/ui/accessibility.md`, "The robots").
            Screen::Book if self.book.page_focus.contains_focused(window, cx) => {
                self.book.more_sub.close();
                self.book.in_place = None;
                self.toggle_menu(Menu::More, cx)
            }
            _ => {}
        }
    }

    /// After the key of the menu of a book opened its page: "More actions" opens once the
    /// first action of the page has the focus, and the library shows again when the menu
    /// closes ([`Held`]). Escape then gives the focus back to that action. A menu that
    /// opened at once gave the focus back to the book of the library, which the page does
    /// not show, and the focus fell to the window (`docs/ui/accessibility.md`, "The robots").
    fn hold_more_menu(&mut self, cx: &mut Context<Self>) {
        if self.state.screen == Screen::Book {
            self.book.after_focus = Some(AfterFocus::MoreMenu);
            self.book.held = Held::Waiting;
            cx.notify();
        }
    }

    /// ⌘E on the books of the library: the selected books, else the book under the cursor.
    /// The library shows, and the book keeps the focus, until the detail of the book is
    /// loaded. Then the page of the book shows with its sheet "Edit details", in one frame
    /// (`Self::open_held_edit`). Without the Admin level nothing happens: the sheet needs it.
    pub(crate) fn edit_cursor_book(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.selection_bar_count().is_some() {
            self.open_edit(window, cx);
            return;
        }
        let Some(book) = self.desk.cursor_shown else {
            return;
        };
        if !self.state.is_admin() {
            return;
        }
        match self.state.plain_click_book(book) {
            ryn_view::state::BookOpen::Away => self.book_not_available(book, cx),
            ryn_view::state::BookOpen::Open => {
                self.state.hold_book_menu(book);
                self.book.edit_waiting = Some(book);
                self.load_detail(book, cx);
                cx.notify();
            }
        }
    }

    /// A click on a book of the grid or the list. A ⌘-click or a Shift-click changes the
    /// selection and keeps the library: the cursor and the focus go to the clicked book.
    /// Without it, the focus of the click went to the window, and the frame gave it to the
    /// search, so ⌘A then selected the text of the search and not the books.
    pub(crate) fn click_library_book(
        &mut self,
        book: BookId,
        modifiers: Modifiers,
        cx: &mut Context<Self>,
    ) {
        self.click_book(book, modifiers, cx);
        if self.state.screen == Screen::Library && (modifiers.secondary() || modifiers.shift) {
            self.desk.book_cursor = Some(book);
            self.book.focus_books = true;
            cx.notify();
        }
    }
}

impl LibraryWindow {
    /// Book › Open: the book under the cursor of the library, or the book of the page in the
    /// reader.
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
            _ => {}
        }
    }
}
