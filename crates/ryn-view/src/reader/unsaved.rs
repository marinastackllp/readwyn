//! The notes that the user typed in the reader and that no library stored yet. A store that
//! fails never loses the text (`docs/process.md`, "The data of the user"): the text stays here
//! until a store of the same highlight works, or the user drops it with Cancel or Escape. The
//! next note editor of the highlight opens with it, also after the book closed. The app holds
//! one [`UnsavedNotes`] for all its readers, in memory: it ends with the app.

use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiResult, Backend};

use super::highlights::store_highlight;
use super::model::ReaderModel;
use crate::book::{BookTarget, NoteEdit};

/// A typed note that waits for its store, or whose store failed.
#[derive(Debug)]
struct Kept {
    /// The number of its store. A store that ends after a newer one began changes nothing.
    number: u64,
    target: BookTarget,
    /// The id of the highlight.
    id: String,
    text: String,
    /// The message of the store that failed.
    failure: Option<String>,
}

#[derive(Debug, Default)]
struct Notes {
    /// The number of the last store.
    serial: u64,
    kept: Vec<Kept>,
}

/// The typed notes that no library stored yet. A clone is the same list.
#[derive(Debug, Clone, Default)]
pub struct UnsavedNotes(Arc<Mutex<Notes>>);

/// The store of a note that the user typed. Its text is kept from its begin
/// ([`UnsavedNotes::begin`]), so it is not lost if the reader goes before the store ends.
#[derive(Debug, Clone)]
pub struct NoteStore {
    pub target: BookTarget,
    pub edit: NoteEdit,
    number: u64,
    notes: UnsavedNotes,
}

impl UnsavedNotes {
    /// Begins the store of `edit`, and keeps its text. The text takes the place of an earlier
    /// text of the same highlight. An edit that removes the note has no text to keep.
    pub fn begin(&self, target: BookTarget, edit: NoteEdit) -> NoteStore {
        let mut notes = self.0.lock();
        notes.serial += 1;
        let number = notes.serial;
        notes
            .kept
            .retain(|kept| kept.target != target || kept.id != edit.id);
        if let Some(Some(text)) = &edit.change.note {
            notes.kept.push(Kept {
                number,
                target: target.clone(),
                id: edit.id.clone(),
                text: text.clone(),
                failure: None,
            });
        }
        NoteStore {
            target,
            edit,
            number,
            notes: self.clone(),
        }
    }

    /// The kept text of highlight `id`.
    fn text(&self, target: &BookTarget, id: &str) -> Option<String> {
        let notes = self.0.lock();
        let kept = notes
            .kept
            .iter()
            .find(|kept| kept.target == *target && kept.id == id)?;
        Some(kept.text.clone())
    }

    /// The user dropped the text of highlight `id`. A text whose store still runs stays: the
    /// user saved it.
    fn forget(&self, target: &BookTarget, id: &str) {
        self.0
            .lock()
            .kept
            .retain(|kept| kept.failure.is_none() || kept.target != *target || kept.id != id);
    }
}

impl NoteStore {
    /// Stores the note. The kept text goes only if the store worked.
    pub fn run(&self, backend: &dyn Backend) -> ApiResult<()> {
        let result = store_highlight(backend, &self.target, self.edit.clone());
        let mut notes = self.notes.0.lock();
        match &result {
            Ok(()) => notes.kept.retain(|kept| kept.number != self.number),
            Err(error) => {
                if let Some(kept) = notes.kept.iter_mut().find(|k| k.number == self.number) {
                    kept.failure = Some(error.message.clone());
                }
            }
        }
        result
    }

    /// Why the store failed, while its text is kept.
    pub fn failure(&self) -> Option<String> {
        let notes = self.notes.0.lock();
        let kept = notes.kept.iter().find(|k| k.number == self.number)?;
        kept.failure.clone()
    }
}

impl ReaderModel {
    /// Begins the store of a note of a highlight of the book. A file has no highlights.
    pub fn begin_note_store(&self, edit: NoteEdit) -> Option<NoteStore> {
        Some(self.marks.unsaved.begin(self.highlight_target()?, edit))
    }

    /// Opens the note editor of the open popover. It returns the text of the editor: the typed
    /// text that is not stored yet, else the note. `None` if no popover is open.
    pub fn begin_note_edit(&mut self) -> Option<String> {
        let note = self.marks.begin_note_edit()?;
        let id = &self.marks.popover.as_ref()?.id;
        let target = self.highlight_target();
        let unsaved = target.and_then(|target| self.marks.unsaved.text(&target, id));
        Some(unsaved.unwrap_or(note))
    }

    /// "Save" of the note of highlight `id` failed: its editor opens again, and this returns
    /// its text. `None` if something else started since, or if the text is not kept. The front
    /// end asks only while the page shows the highlight.
    pub fn reopen_note(&mut self, id: &str) -> Option<String> {
        let marks = &self.marks;
        if marks.popover.is_some() || marks.selection.is_some() || marks.lookup.is_some() {
            return None;
        }
        marks.unsaved.text(&self.highlight_target()?, id)?;
        let chapter = self.chapter_of_highlight(id)?;
        let highlight = self.pages.placed_highlight(chapter, id)?.clone();
        if !self.open_highlight(&highlight) {
            return None;
        }
        self.begin_note_edit()
    }

    /// Cancel of the note editor ([`super::model::ReaderMarks::cancel_note`]): it also drops a
    /// text whose store failed.
    pub fn cancel_note(&mut self) -> Option<String> {
        self.forget_unsaved_note();
        self.marks.cancel_note()
    }

    /// Escape ([`super::model::ReaderMarks::close_popover`]): an open note editor also drops a
    /// text whose store failed.
    pub fn close_popover(&mut self) -> Option<String> {
        self.forget_unsaved_note();
        self.marks.close_popover()
    }

    fn forget_unsaved_note(&self) {
        let editing = self
            .marks
            .popover
            .as_ref()
            .filter(|popover| popover.editing);
        if let (Some(popover), Some(target)) = (editing, self.highlight_target()) {
            self.marks.unsaved.forget(&target, &popover.id);
        }
    }
}

#[cfg(test)]
#[path = "unsaved_tests.rs"]
mod tests;
