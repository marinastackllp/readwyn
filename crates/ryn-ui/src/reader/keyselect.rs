use gpui::{Context, Window};
use ryn_text::text;
use ryn_view::reader::keyselect::{CaretMove, KeyStep};
use ryn_view::reader::turn::Direction;

use super::ReaderView;

impl ReaderView {
    /// The turn ends first: otherwise ↑ during a turn turns back once more, and ↓ moves the caret
    /// in the spread that leaves.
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
            CaretMove::NextSpread if self.model.at_last_spread() => {
                self.model.say(text!("reader-end-of-book"));
                cx.notify();
            }
            CaretMove::NextSpread => self.next_page(cx),
            CaretMove::PreviousSpread => {
                let before = self.model.place.spread;
                self.previous_page(cx);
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

    pub(super) fn home_or_end(&mut self, end: bool, cx: &mut Context<Self>) {
        if self.scrolls() {
            self.go_to_end_of_book(end, cx);
        } else if end {
            self.caret_key(KeyStep::LineEnd, cx);
        } else {
            self.caret_key(KeyStep::LineStart, cx);
        }
    }

    pub(super) fn select_by_key(&mut self, step: KeyStep, cx: &mut Context<Self>) {
        self.finish_turn(cx);
        self.popovers.word_menu = None;
        self.popovers.selection_open = false;
        if self.model.select_by_key(step) {
            cx.notify();
        }
    }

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
        let offset = self
            .model
            .first_word_start(range.clone(), self.text_chapter())
            .unwrap_or(range.start);
        self.open_word_menu_at(offset, (last.x, last.y + last.height), cx);
        self.model.marks.key_selection = key;
    }
}
