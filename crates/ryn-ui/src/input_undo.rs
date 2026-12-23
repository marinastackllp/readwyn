//! The undo of a text field: each field has its own Undo and Redo (Edit › Undo and Edit ›
//! Redo, ⌘Z and ⇧⌘Z). The field keeps the text and the selection before each step.
//!
//! One step holds a run of typing: letters typed one after the other at the caret. The
//! first letter of a run can replace a selection. A run of Backspace or Delete is one step
//! too. Any other edit is a step of its own: a paste, a cut, a line break, and the text of
//! an input method. A move of the caret ends a run.

use std::ops::Range;

use gpui::{Context, Window};

use super::{Redo, TextInput, Undo, kept_range};

/// The most steps that a field keeps. The oldest step goes first.
pub(crate) const MOST_STEPS: usize = 100;

/// The text and the selection of a field at one time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Snapshot {
    pub text: String,
    pub selection: Range<usize>,
}

/// The kind of a run of edits that one step holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Run {
    Typing,
    Deleting,
}

/// The steps of a field to undo and to redo.
#[derive(Debug, Default)]
pub(crate) struct History {
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    /// The run that the last step holds, and the caret after its last edit. The next edit
    /// of the same kind at that caret joins the step.
    run: Option<(Run, usize)>,
}

impl History {
    /// Records the edit that replaces `range` of the text of `before` with `inserted`.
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

    /// Records a step that no later edit joins: a paste, a cut, and the start of the text
    /// of an input method.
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

    /// Takes back the last step: returns the field before it. `current` becomes the step
    /// to redo.
    pub fn undo(&mut self, current: Snapshot) -> Option<Snapshot> {
        let before = self.undo.pop()?;
        self.redo.push(current);
        self.run = None;
        Some(before)
    }

    /// Does the last step that Undo took back again: returns the field after it.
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

    /// Forgets every step: the screen gave the field a new text.
    pub fn clear(&mut self) {
        *self = History::default();
    }
}

impl TextInput {
    /// The text and the selection now: a step of the history.
    pub(super) fn snapshot(&self) -> Snapshot {
        Snapshot {
            text: self.content.to_string(),
            selection: self.selected_range.clone(),
        }
    }

    /// True if the field has nothing to do for an edit that puts `new_text` in `range`: no
    /// text goes and none comes. Such an edit is no step to undo. The repeats of a held
    /// Backspace in an empty field would push out the step that brings the text back.
    pub(super) fn changes_nothing(&self, range: &Range<usize>, new_text: &str) -> bool {
        self.marked_range.is_none() && range.is_empty() && new_text.is_empty()
    }

    /// Edit › Undo and ⌘Z: the field goes back to the text and the selection before its
    /// last step. The field has the handler only while it has a step to undo, so the menu
    /// shows Undo enabled only then.
    pub(super) fn undo(&mut self, _: &Undo, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(before) = self.history.undo(self.snapshot()) {
            self.restore(before, cx);
        }
    }

    /// Edit › Redo and ⇧⌘Z: the field does again the last step that Undo took back.
    pub(super) fn redo(&mut self, _: &Redo, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(after) = self.history.redo(self.snapshot()) {
            self.restore(after, cx);
        }
    }

    fn restore(&mut self, step: Snapshot, cx: &mut Context<Self>) {
        self.selected_range = kept_range(&step.text, step.selection);
        self.content = step.text.into();
        self.selection_reversed = false;
        self.marked_range = None;
        self.goal_x = None;
        self.changed(cx);
    }
}

#[cfg(test)]
#[path = "input_undo_tests.rs"]
mod tests;
