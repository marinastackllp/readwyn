//! The undo of a text field: each field has its own Undo and Redo (Edit › Undo and Edit ›
//! Redo, ⌘Z and ⇧⌘Z). The field keeps the text and the selection before each step.
//!
//! One step holds a run of typing: letters typed one after the other at the caret. The
//! first letter of a run can replace a selection. A run of Backspace or Delete is one step
//! too. Any other edit is a step of its own: a paste, a cut, a line break, and the text of
//! an input method. A move of the caret ends a run.

use std::ops::Range;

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

#[cfg(test)]
#[path = "input_undo_tests.rs"]
mod tests;
