use ryn_api::{BookDetail, BookId, PrimaryAction};

use crate::book::MoreAction;
use crate::state::{Screen, ViewState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookMenuOf {
    Book(BookId),
    Selection,
    Away,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookMenuItem {
    Open,
    Primary(PrimaryAction),
    More(MoreAction),
}

impl ViewState {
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
        if more.first() != Some(&MoreAction::ReadPrivately) {
            items.push(BookMenuItem::More(MoreAction::Rule));
        }
        items.extend(more.into_iter().map(BookMenuItem::More));
        items
    }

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

    pub fn edit_key_book(&self, menu: Option<BookId>, cursor: Option<BookId>) -> Option<BookId> {
        let selected = match self.selected_books()[..] {
            [book] => Some(book),
            _ => None,
        };
        menu.or(selected).or(cursor)
    }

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
