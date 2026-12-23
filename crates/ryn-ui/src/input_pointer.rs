//! The character under the pointer in a text field, and the right-click.

use gpui::{Context, MouseDownEvent, Pixels, Point, Window, point, px};

use super::{TextInput, word_range};

impl TextInput {
    /// Opens the text menu. A right-click outside the selection first selects the word
    /// under the pointer, as in macOS. Where no text is, it puts the caret there.
    pub(super) fn on_right_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle);
        self.claim_selection(cx);
        let under = self.char_index_for_mouse_position(event.position);
        let (Ok(at) | Err(at)) = under;
        if !self.selected_range.contains(&at) {
            let range = match under {
                Ok(at) => word_range(&self.content, at),
                Err(_) if self.multiline => {
                    let caret = self.index_for_mouse_position(event.position);
                    caret..caret
                }
                Err(end) => end..end,
            };
            self.select_range(range, cx);
        }
        self.menu = Some(event.position);
        cx.stop_propagation();
        cx.notify();
    }

    /// The offset of the character under the pointer, not the nearest boundary, so a
    /// double-click on the right half of a word's last letter still picks that word.
    /// `Err` with the offset beside the pointer if no text is under it.
    pub(super) fn char_index_for_mouse_position(
        &self,
        position: Point<Pixels>,
    ) -> Result<usize, usize> {
        let Some(bounds) = self.last_bounds.as_ref() else {
            return Err(0);
        };
        if self.content.is_empty() {
            return Err(0);
        }
        if self.multiline {
            if self.last_lines.is_empty() {
                return Err(0);
            }
            let local = position - bounds.origin;
            let line_height = self.last_line_height;
            let laid = self
                .last_lines
                .iter()
                .rev()
                .find(|l| local.y >= l.y)
                .unwrap_or(&self.last_lines[0]);
            let y = (local.y - laid.y)
                .max(px(0.))
                .min(laid.height(line_height) - px(1.));
            let below = local.y >= laid.y + laid.height(line_height);
            return match laid
                .line
                .index_for_position(point(local.x.max(px(0.)), y), line_height)
            {
                Ok(index) if local.x >= px(0.) && !below => Ok(laid.start + index),
                Ok(index) | Err(index) => Err(laid.start + index.min(laid.line.len())),
            };
        }
        let Some(line) = self.last_layout.as_ref() else {
            return Err(0);
        };
        let x = position.x - bounds.left() + self.scroll_x;
        line.index_for_x(x)
            .filter(|_| x >= px(0.))
            .ok_or_else(|| line.closest_index_for_x(x))
    }
}
