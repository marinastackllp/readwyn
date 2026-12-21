//! The selection of the keyboard in the reader (`ryn_view::reader::keyselect`): Shift
//! with the arrow keys selects by character and by line, the word keys with Shift by word,
//! the menu key (⌃Return or ⇧F10) opens
//! the menu of the selection, ⌘C copies it, and Escape ends it.

use gpui::{Context, Window};
use ryn_text::text;
use ryn_view::reader::keyselect::{CaretMove, KeyStep};
use ryn_view::reader::turn::Direction;

use super::ReaderView;

impl ReaderView {
    /// ↑ and ↓, and the word keys (⌥← and ⌥→, Ctrl+← and Ctrl+→ on Linux). The view Scroll
    /// moves the column by lines with ↑ and ↓. The view Pages moves the caret of the screen
    /// reader by a line or a word, and turns the page past the end or the start of the
    /// pages that show: Orca says the line or the word at the new caret, and Shift with an
    /// arrow key selects from it.
    ///
    /// A key while a page turns goes on from the spread that the turn goes to: the turn
    /// ends first. Otherwise ↑ on a spread that is still turning turns back from it once
    /// more, and ↓ moves the caret in the spread that leaves.
    pub(super) fn caret_key(&mut self, step: KeyStep, cx: &mut Context<Self>) {
        if self.scrolls() {
            match step {
                KeyStep::NextLine => self.scroll_lines(Direction::Forward, cx),
                KeyStep::PreviousLine => self.scroll_lines(Direction::Backward, cx),
                KeyStep::NextCharacter
                | KeyStep::PreviousCharacter
                | KeyStep::NextWord
                | KeyStep::PreviousWord
                | KeyStep::LineStart
                | KeyStep::LineEnd => {}
            }
            return;
        }
        self.finish_turn(cx);
        match self.model.move_caret(step) {
            CaretMove::Moved => cx.notify(),
            CaretMove::Stayed => {}
            // At the end of the book a screen reader hears it: otherwise ↓ says the last
            // line again.
            CaretMove::NextSpread if self.model.at_last_spread() => {
                self.model.say(text!("reader-end-of-book"));
                cx.notify();
            }
            CaretMove::NextSpread => self.next_page(cx),
            CaretMove::PreviousSpread => {
                let before = self.model.place.spread;
                self.previous_page(cx);
                // The caret goes on at the end of the spread before, not at its start.
                let to = self
                    .model
                    .place
                    .turn
                    .map_or(self.model.place.spread, |turn| turn.to);
                if to != before {
                    let by_word = step == KeyStep::PreviousWord;
                    self.model.place.a11y_caret = self
                        .model
                        .last_caret_of(to, by_word)
                        .map(|offset| (to.chapter, offset));
                }
            }
        }
    }

    /// Home (`end` false) and End (`end` true): in the view Pages the start and the end of
    /// the line of the caret of the screen reader, in the view Scroll the start and the end
    /// of the book. In the view Pages, `mod.rs` calls it only while a screen reader reads
    /// the window; without one, Home and End show the first and the last spread.
    pub(super) fn home_or_end(&mut self, end: bool, cx: &mut Context<Self>) {
        if self.scrolls() {
            self.go_to_end_of_book(end, cx);
        } else if end {
            self.caret_key(KeyStep::LineEnd, cx);
        } else {
            self.caret_key(KeyStep::LineStart, cx);
        }
    }

    /// Moves the selection one `step`. An open menu or popover of the selection closes.
    pub(super) fn select_by_key(&mut self, step: KeyStep, cx: &mut Context<Self>) {
        // A key while a page turns selects in the spread that the turn goes to.
        self.finish_turn(cx);
        self.popovers.word_menu = None;
        self.popovers.selection_open = false;
        if self.model.select_by_key(step) {
            cx.notify();
        }
    }

    /// Opens the menu of the selection under its last line, as a right-click on its first
    /// word does. Without a selection, the menu of the word at the caret of the screen
    /// reader opens, or of the highlight there, as a right-click on it. Pages without text
    /// say so. The menu key thus does something without a selection, and the reader need
    /// not know to select first.
    pub(super) fn open_selection_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(range) = self
            .model
            .marks
            .selection
            .clone()
            .or_else(|| self.model.caret_word())
        else {
            self.model.say(text!("reader-menu-no-text"));
            cx.notify();
            return;
        };
        let measure = self.page_measure(window);
        let Some((_, last)) = self.range_anchor(range.clone(), &measure) else {
            return;
        };
        let key = self.model.marks.key_selection;
        self.open_word_menu_at(range.start, (last.x, last.y + last.height), cx);
        // The menu keeps the selection; the keys go on from its ends.
        self.model.marks.key_selection = key;
    }
}
