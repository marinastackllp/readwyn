//! While the field has marked text, each edit without a range replaces that text (`edit_range`),
//! also after the caret moved away from it.

use gpui::Context;

use super::TextInput;

impl TextInput {
    pub(super) fn end_composition(&mut self) {
        self.marked_range = None;
    }

    pub(super) fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.end_composition();
        self.is_selecting = false;
        self.menu = None;
        let at = self.cursor_offset();
        self.selected_range = at..at;
        self.selection_reversed = false;
        cx.notify();
    }
}

#[cfg(test)]
#[path = "input_composition_tests.rs"]
mod tests;
