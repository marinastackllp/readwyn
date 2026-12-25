use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiResult, Backend, WaitingNote};

use super::highlights::store_highlight;
use super::model::{ReaderMarks, ReaderModel};
use crate::book::{BookTarget, NoteEdit};

#[derive(Debug, Clone)]
struct Kept {
    number: u64,
    /// It also replaces the earlier texts of the user: their stores can have run.
    note: WaitingNote,
    failure: Option<String>,
}

impl Kept {
    fn is_of(&self, target: &BookTarget, id: &str) -> bool {
        let WaitingNote {
            library,
            book,
            highlight,
            ..
        } = &self.note;
        *library == target.library && *book == target.book && highlight == id
    }
}

#[derive(Debug, Default)]
struct Notes {
    serial: u64,
    kept: Vec<Kept>,
}

impl Notes {
    fn keep(&mut self, note: WaitingNote, failure: Option<String>) -> u64 {
        self.serial += 1;
        self.kept.push(Kept {
            number: self.serial,
            note,
            failure,
        });
        self.serial
    }

    fn waiting(&self) -> Vec<WaitingNote> {
        self.kept.iter().map(|kept| kept.note.clone()).collect()
    }
}

#[derive(Debug, Clone, Default)]
pub struct UnsavedNotes {
    /// Held while a store runs: the end of the app waits for it, and no older text comes after a
    /// newer one. Take it before `notes`.
    turn: Arc<Mutex<()>>,
    notes: Arc<Mutex<Notes>>,
}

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
        let mut notes = self.notes.lock();
        let mut replaces = vec![base];
        for older in notes
            .kept
            .extract_if(.., |kept| kept.is_of(&target, &edit.id))
        {
            replaces.extend(older.note.replaces);
            replaces.push(older.note.text);
        }
        let note = WaitingNote {
            library: target.library.clone(),
            book: target.book,
            highlight: edit.id.clone(),
            text: edit.change.note.clone().flatten(),
            replaces,
        };
        let number = notes.keep(note, None);
        NoteStore {
            target,
            edit,
            first,
            number,
            notes: self.clone(),
        }
    }

    fn kept(&self, target: &BookTarget, id: &str) -> Option<Kept> {
        let notes = self.notes.lock();
        let kept = notes.kept.iter().find(|kept| kept.is_of(target, id))?;
        kept.note.text.is_some().then(|| kept.clone())
    }

    /// A text whose store still runs stays: the user saved it.
    fn forget(&self, target: &BookTarget, id: &str) {
        self.notes
            .lock()
            .kept
            .retain(|kept| kept.failure.is_none() || !kept.is_of(target, id));
    }

    /// The first step of the end of the app. All texts go to the disk before the wait for a store:
    /// the system can end the app during a slow one. No store of the session runs after this.
    /// [`Self::store_at_end`] takes the result.
    pub fn stop_at_end(&self, backend: &dyn Backend) -> Vec<WaitingNote> {
        let waiting = self.notes.lock().waiting();
        if waiting.is_empty() {
            return waiting;
        }
        if let Err(error) = backend.keep_waiting_notes(&waiting) {
            log::warn!("the typed notes are not on the disk: {}", error.message);
        }
        let _turn = self.turn.lock();
        self.notes.lock().kept.clear();
        waiting
    }

    /// `waiting` can have a note that the library got meanwhile: this call takes it off the disk.
    pub fn store_at_end(&self, backend: &dyn Backend, waiting: &[WaitingNote]) {
        if waiting.is_empty() {
            return;
        }
        let nowhere = backend.store_waiting_notes(waiting);
        let mut notes = self.notes.lock();
        for note in nowhere {
            // A quit ends the window two times, and the second end tries again.
            notes.keep(note, Some(String::new()));
        }
    }
}

impl NoteStore {
    pub fn run(&self, backend: &dyn Backend) -> ApiResult<()> {
        let _turn = self.notes.turn.lock();
        let is_this = |kept: &Kept| kept.number == self.number;
        // A newer text or the end of the app has the note now.
        if !self.notes.notes.lock().kept.iter().any(is_this) {
            return Ok(());
        }
        let result = store_highlight(backend, &self.target, self.edit.clone());
        let mut notes = self.notes.notes.lock();
        match &result {
            Ok(()) => notes.kept.retain(|kept| !is_this(kept)),
            Err(error) => {
                notes
                    .kept
                    .retain(|kept| !is_this(kept) || kept.note.text.is_some());
                if let Some(kept) = notes.kept.iter_mut().find(|kept| is_this(kept)) {
                    kept.failure = Some(error.message.clone());
                }
            }
        }
        result
    }

    pub fn failure(&self) -> Option<String> {
        let notes = self.notes.notes.lock();
        let kept = notes.kept.iter().find(|k| k.number == self.number)?;
        kept.failure.clone()
    }
}

impl ReaderModel {
    pub fn save_note(&mut self, text: String) -> Option<NoteStore> {
        self.end_note(|marks| marks.save_note(text))
    }

    pub fn take_typed_note(&mut self, typed: &str) -> Option<NoteStore> {
        self.leave_note(typed, |marks| marks.take_typed_note(typed))
    }

    pub fn leave_popover(&mut self, typed: &str) -> Option<NoteStore> {
        self.leave_note(typed, |marks| marks.leave_popover(typed))
    }

    /// The user can put the stored note back or empty the field. A failed text that the editor
    /// showed is then no text of the user any more.
    fn leave_note(
        &mut self,
        typed: &str,
        end: impl FnOnce(&mut ReaderMarks) -> Option<NoteEdit>,
    ) -> Option<NoteStore> {
        let edited = self.highlight_target().zip(self.edited_highlight());
        let both = self.marks.both_texts.clone();
        let note = self.end_note(end);
        if note.is_none()
            && let Some((target, id)) = edited
            && let Some(kept) = self.marks.unsaved.kept(&target, &id)
            && both.or(kept.note.text).as_deref() != Some(typed)
        {
            self.marks.unsaved.forget(&target, &id);
        }
        note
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
        let target = self.highlight_target();
        let popover = self.marks.popover.as_mut()?;
        let kept = target.and_then(|target| self.marks.unsaved.kept(&target, &popover.id));
        let Some((kept, text)) = kept.and_then(|kept| Some((kept.clone(), kept.note.text?))) else {
            return Some(note);
        };
        if kept.note.replaces.contains(&popover.note) || note == text {
            if kept.failure.is_none() {
                // The library gets this text: the note of the page is old.
                popover.note = Some(text.clone());
            }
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
        marks.unsaved.kept(&store.target, id)?;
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
#[path = "unsaved_end_of_app_tests.rs"]
mod end_of_app_tests;
#[cfg(test)]
#[path = "unsaved_tests.rs"]
mod tests;
