use std::ops::Range;

use gpui::{Context, Window};

use super::{Redo, TextInput, Undo, kept_range};

pub(crate) const MOST_STEPS: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Snapshot {
    pub text: String,
    pub selection: Range<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Run {
    Typing,
    Deleting,
}

#[derive(Debug, Default)]
pub(crate) struct History {
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    run: Option<(Run, usize)>,
}

impl History {
    pub fn record(&mut self, before: Snapshot, range: Range<usize>, inserted: &str) {
        let kind = if !inserted.is_empty() && !inserted.contains('\n') {
            Some(Run::Typing)
        } else if inserted.is_empty() && !range.is_empty() {
            Some(Run::Deleting)
        } else {
            None
        };
        let joins = match (kind, self.run) {
            (Some(Run::Typing), Some((Run::Typing, caret))) => {
                range.is_empty() && caret == range.start
            }
            (Some(Run::Deleting), Some((Run::Deleting, caret))) => {
                caret == range.end || caret == range.start
            }
            _ => false,
        };
        if !joins {
            self.push(before);
        }
        self.redo.clear();
        let caret = range.start + inserted.len();
        self.run = kind.map(|kind| (kind, caret));
    }

    pub fn record_step(&mut self, before: Snapshot) {
        self.push(before);
        self.redo.clear();
        self.run = None;
    }

    fn push(&mut self, before: Snapshot) {
        self.undo.push(before);
        if self.undo.len() > MOST_STEPS {
            self.undo.remove(0);
        }
    }

    pub fn undo(&mut self, current: Snapshot) -> Option<Snapshot> {
        let before = self.undo.pop()?;
        self.redo.push(current);
        self.run = None;
        Some(before)
    }

    pub fn redo(&mut self, current: Snapshot) -> Option<Snapshot> {
        let after = self.redo.pop()?;
        self.push(current);
        self.run = None;
        Some(after)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn clear(&mut self) {
        *self = History::default();
    }
}

impl TextInput {
    pub(super) fn snapshot(&self) -> Snapshot {
        Snapshot {
            text: self.content.to_string(),
            selection: self.selected_range.clone(),
        }
    }

    /// Such an edit is no step: the repeats of a held Backspace in an empty field would push out
    /// the step that brings the text back.
    pub(super) fn changes_nothing(&self, range: &Range<usize>, new_text: &str) -> bool {
        self.marked_range.is_none() && range.is_empty() && new_text.is_empty()
    }

    pub(super) fn undo(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(before) = self.history.undo(self.snapshot()) {
            self.restore(before, window, cx);
        }
    }

    pub(super) fn redo(&mut self, _: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(after) = self.history.redo(self.snapshot()) {
            self.restore(after, window, cx);
        }
    }

    fn restore(&mut self, step: Snapshot, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_range = kept_range(&step.text, step.selection);
        self.content = step.text.into();
        self.selection_reversed = false;
        self.marked_range = None;
        self.goal_x = None;
        self.changed(window, cx);
    }
}

#[cfg(test)]
#[path = "input_undo_tests.rs"]
mod tests;
