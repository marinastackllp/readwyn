//! The end of a composition of an input method in a text field. The field ends it itself at a
//! press, at Select All, and when it loses the focus. At a press, GPUI also ends the composition
//! of the input method (`vendor/gpui/READWYN.md`, "a press ends a composition"). While the field
//! has marked text, each edit without a range replaces that text (`edit_range`), also after the
//! caret moved away from it.

use gpui::Context;

use super::TextInput;

impl TextInput {
    /// Keeps the marked text as normal text.
    pub(super) fn end_composition(&mut self) {
        self.marked_range = None;
    }

    /// Another field takes the selection: this one keeps no selection and no composition.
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
