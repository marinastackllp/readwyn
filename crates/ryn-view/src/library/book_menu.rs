//! The menu of a book in the library (`LibraryBookMenu.dc.html`): a right click on a book
//! of the grid, the list, or the page of a series, or ⌃Return, ⇧F10, or the Menu key on the
//! book under the keyboard cursor. The menu opens over the library, at the pointer or at the
//! book. It has "Open" (the page of the book), the main action of the page, and the items
//! of the "…" menu of the page ([`crate::book::more_actions`]). A right click on a selected
//! book of a selection of two or more books opens the "…" menu of the selection bar
//! instead, at the pointer, and the selection stays.

use ryn_api::{BookDetail, BookId, PrimaryAction};

use crate::book::MoreAction;
use crate::state::{Screen, ViewState};

/// What a right click on a book of the library opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookMenuOf {
    /// The menu of one book. The book is the selected book of the book component, so the
    /// actions of the menu act on it; the front end loads its details.
    Book(BookId),
    /// The "…" menu of the selection bar: the book is one of two or more selected books.
    Selection,
    /// The book is not available offline: the front end says so, as a click does
    /// ([`ViewState::book_open`]), and no menu opens.
    Away,
}

/// One line of the menu of one book, in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookMenuItem {
    /// "Open": the page of the book.
    Open,
    /// The main button of the page: "Read", "Continue reading", "Read again", or "Read
    /// privately" on a Guest device.
    Primary(PrimaryAction),
    /// An item of the "…" menu of the page, with the same action.
    More(MoreAction),
}

// These methods span the library, selection, book, and server components.
impl ViewState {
    /// A right click on `book` (or the key of the menu on the book under the cursor). On the
    /// library, a book that is not selected becomes the only selected book, as in a file
    /// manager. The page of a series shows no selection, and keeps it as it is. The screen
    /// stays.
    pub fn book_menu_of(&mut self, book: BookId) -> BookMenuOf {
        let list = self.screen != Screen::Series;
        if list {
            let selected = self.selected_books();
            if selected.len() >= 2 && selected.contains(&book) {
                return BookMenuOf::Selection;
            }
        }
        if self.book_away(book) {
            return BookMenuOf::Away;
        }
        if list {
            self.selection.clear();
            self.selection.toggle(book);
        }
        self.hold_book_menu(book);
        self.book.picked = Some(book);
        BookMenuOf::Book(book)
    }

    /// The lines of the menu of the book of `detail`: "Open", the main action, then the
    /// items of the "…" menu that the level shows. A book without an EPUB has no main
    /// action here: "Open in …" of the "…" items opens its file, as the main button of its
    /// page does. A Guest device has no "…" menu.
    pub fn book_menu_items(&self, detail: &BookDetail) -> Vec<BookMenuItem> {
        let row = &detail.row;
        let mut items = vec![BookMenuItem::Open];
        let primary = PrimaryAction::of(row.readable, self.can_save(), row.percent_read);
        if primary != PrimaryAction::Open {
            items.push(BookMenuItem::Primary(primary));
        }
        if !self.can_save() {
            return items;
        }
        let more = self.book_more_actions(detail);
        // "Read privately" joins the reads; any other first item starts a group.
        if more.first() != Some(&MoreAction::ReadPrivately) {
            items.push(BookMenuItem::More(MoreAction::Rule));
        }
        items.extend(more.into_iter().map(BookMenuItem::More));
        items
    }

    /// The book that ⌥⌘R reads privately: the book of the open menu `menu`, else the book
    /// that the actions act on ([`Self::can_read_privately`]), else the one selected book of
    /// the library. `None` if the reader does not read the file of that book.
    pub fn read_privately_book(&self, menu: Option<BookId>) -> Option<BookId> {
        if let Some(book) = menu {
            return self
                .held_menu_detail(book)
                .is_some_and(|d| d.row.readable)
                .then_some(book);
        }
        if self.can_read_privately() {
            return self.book.selected;
        }
        if self.screen != Screen::Library {
            return None;
        }
        match self.selected_rows()[..] {
            [row] if row.readable => Some(row.id),
            _ => None,
        }
    }

    /// True if the actions of a book (Edit details, Remove, the alerts of the "…" menu) act
    /// on the selected book of the book component on this screen: on the page of the book,
    /// and on the library or the page of a series while the book of the menu of a book is
    /// picked. On the library it stays picked while it is the one selected book that shows.
    pub fn acts_on_book(&self) -> bool {
        let picked = self.book.picked.filter(|b| self.book.selected == Some(*b));
        match self.screen {
            Screen::Book => true,
            Screen::Library => {
                let others = |b| self.selected_books().iter().any(|&other| other != b);
                picked.is_some_and(|b| self.selection.contains(b) && !others(b))
            }
            Screen::Series => picked.is_some(),
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "book_menu_tests.rs"]
mod tests;
