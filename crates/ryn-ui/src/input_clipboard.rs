//! Cut, Copy, and Paste of a text field.

use gpui::{ClipboardEntry, ClipboardItem, Context, EntityInputHandler, Window};

use super::{Copy, Cut, Paste, TextInput, normalize_newlines};

impl TextInput {
    /// Pastes the text of the clipboard. An image without a text goes on to the view that
    /// holds the field: in "Edit details", ⌘V takes it as the new cover.
    pub(super) fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        let Some(item) = cx.read_from_clipboard() else {
            return;
        };
        if let Some(text) = item.text() {
            let text = if self.multiline {
                normalize_newlines(&text)
            } else {
                text.replace(['\r', '\n'], " ")
            };
            self.own_step = true;
            self.replace_text_in_range(None, &text, window, cx);
        } else if item
            .entries()
            .iter()
            .any(|entry| matches!(entry, ClipboardEntry::Image(_)))
        {
            cx.propagate();
        }
    }

    pub(super) fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    pub(super) fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only {
            return self.copy(&Copy, window, cx);
        }
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.own_step = true;
            self.replace_text_in_range(None, "", window, cx)
        }
    }
}
