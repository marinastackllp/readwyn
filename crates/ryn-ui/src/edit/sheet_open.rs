use ryn_view::edit::EditTarget;

use super::*;

impl LibraryWindow {
    pub fn open_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.state.edit_target() {
            Some(EditTarget::Many) => self.open_edit_many(cx),
            Some(EditTarget::One(detail)) => self.open_edit_of(&detail, window, cx),
            None => {
                let detail = self
                    .open_menu_book()
                    .and_then(|book| self.state.held_menu_detail(book).cloned());
                if let Some(detail) = detail {
                    self.open_edit_of(&detail, window, cx);
                }
            }
        }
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
