use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiResult, Backend};

use super::highlights::store_highlight;
use super::model::{ReaderMarks, ReaderModel};
use crate::book::{BookTarget, NoteEdit};

#[derive(Debug)]
struct Kept {
    number: u64,
    target: BookTarget,
    id: String,
    text: String,
    /// The stored notes that the text replaces: also an earlier text of the user whose store ended
    /// later.
    bases: Vec<Option<String>>,
    failure: Option<String>,
}

#[derive(Debug, Default)]
struct Notes {
    serial: u64,
    kept: Vec<Kept>,
}

#[derive(Debug, Clone, Default)]
pub struct UnsavedNotes(Arc<Mutex<Notes>>);

#[derive(Debug, Clone)]
pub struct NoteStore {
    pub target: BookTarget,
    pub edit: NoteEdit,
    first: bool,
    number: u64,
    notes: UnsavedNotes,
}

impl UnsavedNotes {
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

    fn text(&self, target: &BookTarget, id: &str) -> Option<(String, Vec<Option<String>>)> {
        let notes = self.0.lock();
        let kept = notes
            .kept
            .iter()
            .find(|kept| kept.target == *target && kept.id == id)?;
        Some((kept.text.clone(), kept.bases.clone()))
    }

    /// A text whose store still runs stays: the user saved it.
    fn forget(&self, target: &BookTarget, id: &str) {
        self.0
            .lock()
            .kept
            .retain(|kept| kept.failure.is_none() || kept.target != *target || kept.id != id);
    }
}

impl NoteStore {
    pub fn run(&self, backend: &dyn Backend) -> ApiResult<()> {
        let result = store_highlight(backend, &self.target, self.edit.clone());
        let mut notes = self.notes.0.lock();
        match &result {
            Ok(()) => {
                notes.kept.retain(|kept| kept.number != self.number);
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

    pub fn failure(&self) -> Option<String> {
        let notes = self.notes.0.lock();
        let kept = notes.kept.iter().find(|k| k.number == self.number)?;
        kept.failure.clone()
    }
}

impl ReaderModel {
    pub fn save_note(&mut self, text: String) -> Option<NoteStore> {
        if self.only_restores_an_older_note(&text) {
            self.marks.made_for_note = None;
            self.marks.popover = None;
            return None;
        }
        self.end_note(|marks| marks.save_note(text))
    }

    pub fn take_typed_note(&mut self, typed: &str) -> Option<NoteStore> {
        self.end_note(|marks| marks.take_typed_note(typed))
    }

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

    pub fn begin_note_edit(&mut self) -> Option<String> {
        let note = self.marks.begin_note_edit()?;
        self.marks.both_texts = None;
        let popover = self.marks.popover.as_ref()?;
        let kept = self
            .highlight_target()
            .and_then(|target| self.marks.unsaved.text(&target, &popover.id));
        self.marks.kept_text = kept.as_ref().map(|(text, _)| text.clone());
        let Some((text, bases)) = kept else {
            return Some(note);
        };
        if bases.contains(&popover.note) || note == text {
            return Some(text);
        }
        let shown = if note.is_empty() {
            text
        } else {
            format!("{note}\n\n{text}")
        };
        self.marks.both_texts = Some(shown.clone());
        Some(shown)
    }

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
        if store.first && highlight.note.is_none() {
            self.marks.made_for_note = Some(id.clone());
        }
        self.begin_note_edit()
    }

    fn only_restores_an_older_note(&self, text: &str) -> bool {
        let Some(card) = &self.marks.popover else {
            return false;
        };
        self.marks.kept_text.is_none()
            && card.note.as_deref().unwrap_or_default() == text
            && self
                .chapter_of_highlight(&card.id)
                .and_then(|chapter| self.pages.placed_highlight(chapter, &card.id))
                .is_some_and(|placed| placed.note != card.note)
    }

    pub(super) fn keeps_text(&self, id: &str) -> bool {
        self.highlight_target()
            .is_some_and(|target| self.marks.unsaved.text(&target, id).is_some())
    }

    pub fn edited_highlight(&self) -> Option<String> {
        let popover = self.marks.popover.as_ref().filter(|p| p.editing)?;
        Some(popover.id.clone())
    }

    pub fn forget_unsaved_note(&self, id: &str) {
        if let Some(target) = self.highlight_target() {
            self.marks.unsaved.forget(&target, id);
        }
    }
}

#[cfg(test)]
#[path = "unsaved_tests.rs"]
mod tests;
