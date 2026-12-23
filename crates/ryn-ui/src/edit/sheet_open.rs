//! The ways into the edit sheet: ⌘E and "Edit details" of the menu Book, in the library, on
//! the page of a book, and in the reader. A sheet that is open stays as it is.

use ryn_view::edit::EditTarget;

use super::*;

impl LibraryWindow {
    pub fn open_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // On the library, Cmd+E edits the selected books (`many/sheet.rs`).
        match self.state.edit_target() {
            Some(EditTarget::Many) => self.open_edit_many(cx),
            Some(EditTarget::One(detail)) => self.open_edit_of(&detail, window, cx),
            None => {
                // The list can leave out the book of an open menu: it is not selected then.
                let detail = self
                    .open_menu_book()
                    .and_then(|book| self.state.held_menu_detail(book).cloned());
                if let Some(detail) = detail {
                    self.open_edit_of(&detail, window, cx);
                }
            }
        }
    }

    /// ⌘E in the reader: the reader closes, and the page of its book shows with the sheet
    /// open. The Voices dialog of the reader sends the reader to Edit details. The sheet
    /// opens once the first action of the page has the focus, so that the focus goes back
    /// to the page when the sheet closes. The page says that the reader closed: otherwise
    /// the focus comes back to the page after the sheet, and nothing says that the reader
    /// closed or that listening stopped. Without the Admin level nothing happens: the sheet
    /// needs it.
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

    /// True while a sheet "Edit details" is open, for one book or for many books. ⌘E and the
    /// menu bar reach the window also then, and a new sheet would drop the changes of the
    /// open one without the alert "Discard N changes?".
    pub(crate) fn an_edit_sheet_is_open(&self) -> bool {
        self.edit_open() || self.many_form().is_some()
    }
}
