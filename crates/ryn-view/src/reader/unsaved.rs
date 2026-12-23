//! The notes that the user typed in the reader and that no library stored yet. A store that
//! fails never loses the text (`docs/process.md`, "The data of the user"): the text stays here
//! until a store of the same highlight works, or the user drops it with Cancel or Escape. The
//! next note editor of the highlight opens with it, also after the book closed. The app holds
//! one [`UnsavedNotes`] for all its readers, in memory: it ends with the app.
//!
//! The stored note can change after the failure: in the Notebook, or on another computer. The
//! kept text never replaces that newer note unseen: the editor then opens with both texts, and
//! stores them only if the user changes them or presses "Save note".

use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiResult, Backend};

use super::highlights::store_highlight;
use super::model::{ReaderMarks, ReaderModel};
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
    /// The stored notes that the text replaces: the one that its editor started from, and an
    /// earlier text of the user whose store ended later. The page shows the later one only
    /// after it read the chapter again.
    bases: Vec<Option<String>>,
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
    /// The first note of a highlight that "Add note" made (`ReaderMarks::made_for_note`).
    first: bool,
    number: u64,
    notes: UnsavedNotes,
}

impl UnsavedNotes {
    /// Begins the store of `edit`, whose editor started from the stored note `base`, and keeps
    /// its text. The text takes the place of an earlier text of the same highlight. An edit
    /// that removes the note has no text to keep.
    fn begin(
        &self,
        target: BookTarget,
        edit: NoteEdit,
        base: Option<String>,
        first: bool,
    ) -> NoteStore {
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
                bases: vec![base],
                failure: None,
            });
        }
        NoteStore {
            target,
            edit,
            first,
            number,
            notes: self.clone(),
        }
    }

    /// The kept text of highlight `id`, and the stored notes that it replaces.
    fn text(&self, target: &BookTarget, id: &str) -> Option<(String, Vec<Option<String>>)> {
        let notes = self.0.lock();
        let kept = notes
            .kept
            .iter()
            .find(|kept| kept.target == *target && kept.id == id)?;
        Some((kept.text.clone(), kept.bases.clone()))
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
            Ok(()) => {
                notes.kept.retain(|kept| kept.number != self.number);
                // A newer text of the user replaces this one.
                for kept in &mut notes.kept {
                    if kept.target == self.target && kept.id == self.edit.id {
                        kept.bases.push(self.edit.change.note.clone().flatten());
                    }
                }
            }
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
    /// "Save" of the note editor ([`ReaderMarks::save_note`]), and the begin of its store. A
    /// file has no highlights.
    pub fn save_note(&mut self, text: String) -> Option<NoteStore> {
        self.end_note(|marks| marks.save_note(text))
    }

    /// The typed text of an editor that ends without Cancel and without Escape
    /// ([`ReaderMarks::take_typed_note`]), and the begin of its store.
    pub fn take_typed_note(&mut self, typed: &str) -> Option<NoteStore> {
        self.end_note(|marks| marks.take_typed_note(typed))
    }

    /// Closes the popover without an end by the user ([`ReaderMarks::leave_popover`]): its page
    /// goes, the book closes, or the app ends. It begins the store of the typed text.
    pub fn leave_popover(&mut self, typed: &str) -> Option<NoteStore> {
        self.end_note(|marks| marks.leave_popover(typed))
    }

    fn end_note(
        &mut self,
        end: impl FnOnce(&mut ReaderMarks) -> Option<NoteEdit>,
    ) -> Option<NoteStore> {
        let popover = self.marks.popover.as_ref();
        let base = popover.and_then(|popover| popover.note.clone());
        let first = popover.is_some_and(|p| self.marks.made_for_note.as_ref() == Some(&p.id));
        let edit = end(&mut self.marks)?;
        let target = self.highlight_target()?;
        Some(self.marks.unsaved.begin(target, edit, base, first))
    }

    /// Opens the note editor of the open popover. It returns the text of the editor: the note,
    /// or the typed text that is not stored yet. If the stored note changed since the user typed
    /// the text, it returns both: the stored note, then the typed text. `None` if no popover is
    /// open.
    pub fn begin_note_edit(&mut self) -> Option<String> {
        let note = self.marks.begin_note_edit()?;
        self.marks.both_texts = None;
        let popover = self.marks.popover.as_ref()?;
        let kept = self
            .highlight_target()
            .and_then(|target| self.marks.unsaved.text(&target, &popover.id));
        let Some((text, bases)) = kept else {
            return Some(note);
        };
        if bases.contains(&popover.note) || note == text {
            return Some(text);
        }
        // A note that was removed since leaves only the typed text.
        let shown = if note.is_empty() {
            text
        } else {
            format!("{note}\n\n{text}")
        };
        self.marks.both_texts = Some(shown.clone());
        Some(shown)
    }

    /// "Save" of `store` failed: its editor opens again, and this returns its text. `None` if
    /// something else started since, or if the text is not kept. The front end asks only while
    /// the page shows the highlight.
    pub fn reopen_note(&mut self, store: &NoteStore) -> Option<String> {
        let id = &store.edit.id;
        let marks = &self.marks;
        if marks.popover.is_some() || marks.selection.is_some() || marks.lookup.is_some() {
            return None;
        }
        marks.unsaved.text(&store.target, id)?;
        let chapter = self.chapter_of_highlight(id)?;
        let highlight = self.pages.placed_highlight(chapter, id)?.clone();
        if !self.open_highlight(&highlight) {
            return None;
        }
        // It is still the first note: Cancel removes the highlight that "Add note" made.
        if store.first && highlight.note.is_none() {
            self.marks.made_for_note = Some(id.clone());
        }
        self.begin_note_edit()
    }

    /// The highlight whose note editor is open.
    pub fn edited_highlight(&self) -> Option<String> {
        let popover = self.marks.popover.as_ref().filter(|p| p.editing)?;
        Some(popover.id.clone())
    }

    /// Cancel or Escape ended the note editor of highlight `id`: a text whose store failed
    /// goes.
    pub fn forget_unsaved_note(&self, id: &str) {
        if let Some(target) = self.highlight_target() {
            self.marks.unsaved.forget(&target, id);
        }
    }
}

#[cfg(test)]
#[path = "unsaved_tests.rs"]
mod tests;
