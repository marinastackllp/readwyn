use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiResult, Backend, BookId, HighlightChange, LibraryId, WaitingNote};

use super::highlights::store_highlight;
use super::model::{ReaderMarks, ReaderModel};
use crate::book::actions::flush_review;
use crate::book::{BookTarget, NoteEdit, ReviewSave};

mod quit_check;

pub use quit_check::{Checked, TypedTexts};

/// In the order of the stores at the end of the app: a note of the reader joins a note of the book
/// page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Page {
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
    stored: HashMap<Place, WaitingNote>,
    /// The highlights of which a check of a quit gave a text to the library. It can have joined two
    /// texts there, so a later save must not replace the note without a look at it.
    joined: HashSet<(LibraryId, BookId, Option<String>)>,
    /// The texts of the user at the last look at the open fields.
    typed: Vec<WaitingNote>,
    /// The texts that a check of a quit wrote.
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

    fn library_has(&mut self, place: Place, note: WaitingNote) {
        let (page, highlight) = (place.0, note.highlight.as_deref());
        let is_of_note = |other: &WaitingNote| other.is_of(&note.library, note.book, highlight);
        let stored = self
            .stored
            .iter_mut()
            .map(|(place, other)| (place.0, other));
        let kept = (self.kept.iter_mut()).map(|kept| (kept.page, &mut kept.note));
        for (other_page, other) in stored.chain(kept) {
            if other_page != page && is_of_note(other) {
                other.add_others(note.text.as_deref());
            }
        }
        self.stored.insert(place, note);
    }

    fn in_order(&self) -> Vec<&Kept> {
        let mut kept: Vec<&Kept> = self.kept.iter().collect();
        kept.sort_by_key(|kept| kept.page);
        kept
    }

    fn waiting(&self) -> Vec<WaitingNote> {
        let kept = self.in_order().into_iter();
        kept.map(|kept| kept.note.clone()).collect()
    }
}

#[derive(Debug, Clone, Default)]
pub struct UnsavedNotes {
    page: Page,
    /// Held while a store runs: the end of the app waits for it, and no older text comes after a
    /// newer one. Take it before `notes`.
    turn: Arc<Mutex<()>>,
    /// Held while the disk gets the typed texts. Take it before `notes`.
    disk: Arc<Mutex<()>>,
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
    fn with_list(&self, list: Notes) -> Self {
        Self {
            notes: Arc::new(Mutex::new(list)),
            ..self.clone()
        }
    }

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
            drafts: Vec::new(),
            others: Vec::new(),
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
        let (mut replaced, mut others) = (Vec::new(), Vec::new());
        for older in notes
            .kept
            .extract_if(.., |kept| kept.page == self.page && is_of_note(kept))
        {
            replaced.extend(older.note.replaces);
            replaced.push(older.note.text);
            note.drafts.extend(older.note.drafts);
            others.extend(older.note.others);
        }
        for other in notes.kept.iter_mut().filter(|kept| is_of_note(kept)) {
            other.note.keep_later_save(note.text.as_deref());
        }
        let library = note.library.clone();
        let place = (self.page, library, note.book, note.highlight.clone());
        if let Some(stored) = notes.stored.get(&place) {
            replaced.push(stored.text.clone());
            note.drafts.extend(stored.text.clone());
            others.extend(stored.others.clone());
        }
        note.add_others(others.iter().map(String::as_str));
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
            drafts: Vec::new(),
            others: Vec::new(),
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

    fn joined(&self, number: u64) -> Option<WaitingNote> {
        let notes = self.notes.lock();
        let kept = notes.kept.iter().find(|kept| kept.number == number)?;
        let (_, library, book, highlight) = kept.place();
        let is_joined = notes.joined.contains(&(library, book, highlight));
        is_joined.then(|| kept.note.clone())
    }

    fn keep_others(&self, number: u64, stored: Option<&str>) {
        let mut notes = self.notes.lock();
        for kept in notes.kept.iter_mut().filter(|kept| kept.number == number) {
            kept.note.keep_others(stored);
        }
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

    /// `waiting` can have a note that the library got meanwhile: this call takes it off the disk.
    pub fn store_at_end(&self, backend: &dyn Backend, waiting: &[WaitingNote]) {
        if waiting.is_empty() {
            return;
        }
        let nowhere = backend.store_waiting_notes(waiting);
        self.drop_replaced_on_disk(backend, &[], &nowhere);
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
                notes.library_has(kept.place(), kept.note);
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
    fn join(&self, backend: &dyn Backend, note: WaitingNote) -> ApiResult<()> {
        let id = self.edit.id.clone();
        let detail = backend.book(&self.target.library, self.target.book)?;
        let shown = detail.annotations.iter().find(|a| a.id == id);
        // If the highlight is gone, the store gives the error.
        let change = match shown.map(|shown| shown.note.as_deref()) {
            Some(stored) => {
                self.notes.keep_others(self.number, stored);
                note.change_of(stored)
            }
            None => Some(HighlightChange::note(note.text)),
        };
        change.map_or(Ok(()), |change| {
            store_highlight(backend, &self.target, NoteEdit { id, change })
        })
    }

    pub fn run(&self, backend: &dyn Backend) -> ApiResult<()> {
        self.notes
            .run(self.number, || match self.notes.joined(self.number) {
                Some(note) => self.join(backend, note),
                None => store_highlight(backend, &self.target, self.edit.clone()),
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
        if self.only_restores_an_older_note(&text) {
            self.marks.made_for_note = None;
            self.marks.popover = None;
            return None;
        }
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

    /// The check of a quit is late. Until its end, the typed note is like one whose save runs: the
    /// earlier text, put back, is a change of the user.
    pub fn begin_check(&mut self, typed: &str) {
        self.marks.in_check = self.marks.typed_note(typed).is_some();
    }

    pub fn end_check(&mut self) {
        self.marks.in_check = false;
    }

    /// The check of a quit gave the note to its library. `false`: the reader has another book.
    pub fn note_in_library(&mut self, page: Page, note: &WaitingNote, typed: &str) -> bool {
        let is_shown = self
            .highlight_target()
            .is_some_and(|shown| shown.library == note.library && shown.book == note.book);
        if !is_shown || note.highlight.is_none() || self.edited_highlight() != note.highlight {
            return is_shown;
        }
        self.marks.made_for_note = None;
        // The user of the reader did not see a text of the book page.
        if page == Page::Reader {
            let is_typed = |text: &Option<String>| text.as_deref() == Some(typed);
            let in_check = self.marks.in_check;
            if is_typed(&note.text) || !in_check && is_typed(&self.marks.both_texts) {
                self.marks.popover = None;
            } else if in_check {
                self.marks.both_texts = None;
                self.marks.kept_text.clone_from(&note.text);
            }
        }
        true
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
        self.marks.in_check = false;
        let target = self.highlight_target();
        let popover = self.marks.popover.as_mut()?;
        let kept = target.and_then(|target| self.marks.unsaved.kept(&target, &popover.id));
        self.marks.kept_text = kept.as_ref().and_then(|kept| kept.note.text.clone());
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

    fn only_restores_an_older_note(&self, text: &str) -> bool {
        let Some(card) = &self.marks.popover else {
            return false;
        };
        self.marks.kept_text.is_none()
            && !self.marks.in_check
            && card.note.as_deref().unwrap_or_default() == text
            && self
                .chapter_of_highlight(&card.id)
                .and_then(|chapter| self.pages.placed_highlight(chapter, &card.id))
                .is_some_and(|placed| placed.note != card.note)
    }

    pub(super) fn keeps_text(&self, id: &str) -> bool {
        self.highlight_target()
            .is_some_and(|target| self.marks.unsaved.kept(&target, id).is_some())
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
