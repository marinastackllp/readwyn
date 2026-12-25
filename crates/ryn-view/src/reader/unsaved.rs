use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiResult, Backend, BookId, LibraryId, WaitingNote};

use super::highlights::store_highlight;
use super::model::{ReaderMarks, ReaderModel};
use crate::book::actions::flush_review;
use crate::book::{BookTarget, NoteEdit, ReviewSave};

/// In the order of the stores at the end of the app: a note of the reader joins a note of the book
/// page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Page {
    /// Also the Notebook.
    Book,
    #[default]
    Reader,
}

/// The highlight, or `None` for the review of the book.
type Place = (Page, LibraryId, BookId, Option<String>);

#[derive(Debug, Clone)]
struct Kept {
    number: u64,
    page: Page,
    /// It also replaces the earlier texts of the user: their stores can have run.
    note: WaitingNote,
    failure: Option<String>,
}

impl Kept {
    fn is_of(&self, page: Page, target: &BookTarget, id: &str) -> bool {
        self.page == page && self.note.is_of(&target.library, target.book, Some(id))
    }

    fn is_review(&self) -> bool {
        self.note.highlight.is_none()
    }

    fn place(&self) -> Place {
        let note = &self.note;
        let library = note.library.clone();
        (self.page, library, note.book, note.highlight.clone())
    }
}

#[derive(Debug, Clone, Default)]
struct Notes {
    serial: u64,
    kept: Vec<Kept>,
    /// The last text of each place that the library took: a page can still show the one before.
    stored: HashMap<Place, Option<String>>,
    /// The texts that `lost_at_end` put on the disk.
    on_disk: Vec<WaitingNote>,
}

impl Notes {
    fn keep(&mut self, page: Page, note: WaitingNote, failure: Option<String>) -> u64 {
        self.serial += 1;
        self.kept.push(Kept {
            number: self.serial,
            page,
            note,
            failure,
        });
        self.serial
    }

    fn waiting(&self) -> Vec<WaitingNote> {
        let mut kept: Vec<&Kept> = self.kept.iter().collect();
        kept.sort_by_key(|kept| kept.page);
        kept.into_iter().map(|kept| kept.note.clone()).collect()
    }

    /// Also a text whose store ended after `lost_at_end`: `store_at_end` takes it off the disk.
    fn waiting_at_end(&mut self) -> Vec<WaitingNote> {
        let mut waiting = self.waiting();
        let mut on_disk = std::mem::take(&mut self.on_disk);
        on_disk.retain(|old| {
            let highlight = old.highlight.as_deref();
            let mut waiting = waiting.iter();
            !waiting.any(|note| note.is_of(&old.library, old.book, highlight))
        });
        waiting.splice(0..0, on_disk);
        waiting
    }
}

#[derive(Debug, Clone, Default)]
pub struct UnsavedNotes {
    page: Page,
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

#[derive(Debug, Clone)]
pub struct ReviewStore {
    save: ReviewSave,
    number: u64,
    notes: UnsavedNotes,
}

impl UnsavedNotes {
    /// The same list. The reader shows no text of the book page, and the book page none of the
    /// reader.
    pub fn of_book_page(&self) -> Self {
        Self {
            page: Page::Book,
            ..self.clone()
        }
    }

    /// `opened` is the note that the editor opened with. `None`: it opened with a text of this list.
    pub fn book_page_note(
        &self,
        target: BookTarget,
        edit: NoteEdit,
        opened: Option<Option<String>>,
    ) -> NoteStore {
        self.of_book_page()
            .begin_note(target, edit, opened.into_iter().collect(), false)
    }

    pub fn review(&self, save: ReviewSave) -> ReviewStore {
        let of_page = self.of_book_page();
        let number = of_page.begin_text(WaitingNote {
            library: save.target.library.clone(),
            book: save.target.book,
            highlight: None,
            text: save.review.clone(),
            replaces: save.saved.clone().map(Some).into_iter().collect(),
        });
        ReviewStore {
            save,
            number,
            notes: of_page,
        }
    }

    fn begin_text(&self, mut note: WaitingNote) -> u64 {
        let mut notes = self.notes.lock();
        let is_of_note = |kept: &Kept| {
            let highlight = note.highlight.as_deref();
            kept.note.is_of(&note.library, note.book, highlight)
        };
        let mut replaced = Vec::new();
        for older in notes
            .kept
            .extract_if(.., |kept| kept.page == self.page && is_of_note(kept))
        {
            replaced.extend(older.note.replaces);
            replaced.push(older.note.text);
        }
        for other in notes.kept.iter_mut().filter(|kept| is_of_note(kept)) {
            other.note.keep_later_save(note.text.as_deref());
        }
        let library = note.library.clone();
        let place = (self.page, library, note.book, note.highlight.clone());
        replaced.extend(notes.stored.get(&place).cloned());
        for text in replaced {
            if !note.replaces.contains(&text) {
                note.replaces.push(text);
            }
        }
        notes.keep(self.page, note, None)
    }

    fn begin(
        &self,
        target: BookTarget,
        edit: NoteEdit,
        base: Option<String>,
        first: bool,
    ) -> NoteStore {
        self.begin_note(target, edit, vec![base], first)
    }

    fn begin_note(
        &self,
        target: BookTarget,
        edit: NoteEdit,
        replaces: Vec<Option<String>>,
        first: bool,
    ) -> NoteStore {
        let number = self.begin_text(WaitingNote {
            library: target.library.clone(),
            book: target.book,
            highlight: Some(edit.id.clone()),
            text: edit.change.note.clone().flatten(),
            replaces,
        });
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
        let mut kept = notes.kept.iter();
        let kept = kept.find(|kept| kept.is_of(self.page, target, id))?;
        kept.note.text.is_some().then(|| kept.clone())
    }

    pub fn has_failed(&self) -> bool {
        let notes = self.notes.lock();
        let mut of_page = notes.kept.iter().filter(|kept| kept.page == self.page);
        of_page.any(|kept| kept.failure.is_some())
    }

    pub fn failed_text(&self, target: &BookTarget, id: &str) -> Option<String> {
        let kept = self.kept(target, id)?;
        kept.failure.and(kept.note.text)
    }

    /// A text whose store still runs stays: the user saved it.
    pub fn forget(&self, target: &BookTarget, id: &str) {
        self.notes
            .lock()
            .kept
            .retain(|kept| kept.failure.is_none() || !kept.is_of(self.page, target, id));
    }

    /// The typed texts that a quit loses, because neither the disk nor the library takes them. The
    /// quit can still stop: this list stays, and `add_typed` gives the texts of the open fields to a
    /// copy of it.
    pub fn lost_at_end(
        &self,
        backend: &dyn Backend,
        add_typed: impl Fn(&Self) -> Vec<ReviewSave>,
    ) -> Vec<WaitingNote> {
        let copy = || {
            let copy = Self {
                notes: Arc::new(Mutex::new(self.notes.lock().clone())),
                ..self.clone()
            };
            let reviews = add_typed(&copy);
            (copy, reviews)
        };
        let waiting = copy().0.notes.lock().waiting();
        if waiting.is_empty() {
            return waiting;
        }
        match backend.keep_waiting_notes(&waiting) {
            Ok(()) => {
                self.notes.lock().on_disk = waiting;
                return Vec::new();
            }
            Err(error) => log::warn!("the typed notes are not on the disk: {}", error.message),
        }
        let _turn = self.turn.lock();
        // The store that ran can have taken a text.
        let (copy, reviews) = copy();
        store_reviews(backend, reviews);
        let texts = copy.notes.lock();
        let mut nowhere = backend.store_waiting_notes(&texts.waiting());
        let mut notes = self.notes.lock();
        for kept in &texts.kept {
            let is_of_kept = |lost: &WaitingNote| {
                let highlight = kept.note.highlight.as_deref();
                lost.is_of(&kept.note.library, kept.note.book, highlight)
            };
            if !nowhere.iter().any(is_of_kept) {
                notes.stored.insert(kept.place(), kept.note.text.clone());
            }
        }
        nowhere.retain(|note| note.text.is_some());
        nowhere
    }

    /// All texts go to the disk before the wait for a store: the system can end the app during a slow
    /// one. No store of the session runs after this.
    pub fn stop_at_end(&self, backend: &dyn Backend) -> Vec<WaitingNote> {
        let waiting = self.notes.lock().waiting_at_end();
        if waiting.is_empty() {
            return waiting;
        }
        if let Err(error) = backend.keep_waiting_notes(&waiting) {
            log::warn!("the typed notes are not on the disk: {}", error.message);
        }
        let _turn = self.turn.lock();
        let mut notes = self.notes.lock();
        notes.kept.clear();
        notes.stored.clear();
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
            let page = match note.highlight {
                Some(_) => self.page,
                None => Page::Book,
            };
            notes.keep(page, note, Some(String::new()));
        }
    }

    fn run(&self, number: u64, store: impl FnOnce() -> ApiResult<()>) -> ApiResult<()> {
        let _turn = self.turn.lock();
        let is_this = |kept: &Kept| kept.number == number;
        // A newer text or the end of the app has the note now.
        if !self.notes.lock().kept.iter().any(is_this) {
            return Ok(());
        }
        let result = store();
        let mut notes = self.notes.lock();
        let Some(at) = notes.kept.iter().position(is_this) else {
            return result;
        };
        match &result {
            Ok(()) => {
                let kept = notes.kept.remove(at);
                notes.stored.insert(kept.place(), kept.note.text);
            }
            // A review that the user emptied stays: the page tries again.
            Err(_) if notes.kept[at].note.text.is_none() && !notes.kept[at].is_review() => {
                notes.kept.remove(at);
            }
            Err(error) => notes.kept[at].failure = Some(error.message.clone()),
        }
        result
    }
}

/// Like each save of the page, it also replaces a review that came from another computer meanwhile.
/// `UnsavedNotes::store_at_end` keeps a review whose store fails.
pub fn store_reviews(backend: &dyn Backend, saves: Vec<ReviewSave>) {
    for save in saves {
        let _ = flush_review(backend, &save.target, save.review);
    }
}

impl ReviewStore {
    pub fn run(&self, backend: &dyn Backend) -> ApiResult<()> {
        self.notes.run(self.number, || {
            flush_review(backend, &self.save.target, self.save.review.clone())
        })
    }
}

impl NoteStore {
    pub fn run(&self, backend: &dyn Backend) -> ApiResult<()> {
        self.notes.run(self.number, || {
            store_highlight(backend, &self.target, self.edit.clone())
        })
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
        let taken_back = self.taken_back(typed);
        let note = self.end_note(end);
        if note.is_none()
            && let Some((target, id)) = taken_back
        {
            self.marks.unsaved.forget(&target, &id);
        }
        note
    }

    fn taken_back(&self, typed: &str) -> Option<(BookTarget, String)> {
        let (target, id) = self.highlight_target().zip(self.edited_highlight())?;
        let kept = self.marks.unsaved.kept(&target, &id)?;
        let shown = self.marks.both_texts.clone().or(kept.note.text);
        (shown.as_deref() != Some(typed)).then_some((target, id))
    }

    /// Does to `texts` what [`Self::leave_popover`] does to the list of the app, and the popover
    /// stays open.
    pub fn add_typed_note(&self, typed: &str, texts: &UnsavedNotes) {
        if let Some(edit) = self.marks.typed_note(typed) {
            let popover = self.marks.popover.as_ref();
            let base = popover.and_then(|popover| popover.note.clone());
            if let Some(target) = self.highlight_target() {
                texts.begin(target, edit, base, false);
            }
        } else if let Some((target, id)) = self.taken_back(typed) {
            texts.forget(&target, &id);
        }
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
