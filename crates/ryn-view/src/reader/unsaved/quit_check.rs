//! The check of a quit: which typed texts does the end of the app lose? Only a write tells whether a
//! place takes a text, and the app can go on after the check: the user cancels, or the system ends
//! nothing. So each write of the check can go back.

use std::collections::HashMap;

use ryn_api::{ApiError, ApiResult, Backend, BookDetail, BookId, HighlightChange, LibraryId};
use ryn_api::{ErrorKind, WaitingNote};

use super::{Kept, Notes, UnsavedNotes, store_reviews};
use crate::book::ReviewSave;

#[derive(Debug, Clone, Default)]
pub(super) struct Writes {
    checks: u64,
    on_disk: Vec<WaitingNote>,
    in_library: Vec<InLibrary>,
}

/// A note or a review that the check changed in its library.
#[derive(Debug, Clone)]
struct InLibrary {
    /// The typed texts of this one place, in the order of their stores.
    texts: Vec<Kept>,
    before: Option<String>,
    after: Option<String>,
}

/// The list of the unsaved texts together with the texts of the open fields.
#[derive(Debug, Clone)]
pub struct TypedTexts {
    notes: Notes,
    reviews: Vec<ReviewSave>,
    /// The last number of the list without the fields.
    listed: u64,
}

/// The user discarded or changed a text that a check wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OldWrites {
    check: u64,
    typed: Vec<WaitingNote>,
}

type Books = HashMap<(LibraryId, BookId), BookDetail>;

fn read_books(backend: &dyn Backend, notes: &[WaitingNote]) -> Books {
    let mut books = Books::new();
    let mut away = Vec::new();
    for note in notes {
        let key = (note.library.clone(), note.book);
        // Each call to a computer that is away waits some seconds.
        if books.contains_key(&key) || away.contains(&note.library) {
            continue;
        }
        match backend.book(&note.library, note.book) {
            Ok(book) => {
                books.insert(key, book);
            }
            Err(error) if error.kind == ErrorKind::Network => away.push(note.library.clone()),
            Err(error) => log::warn!("a book does not read at the quit: {}", error.message),
        }
    }
    books
}

/// `None`: the highlight is gone.
fn stored_text(book: &BookDetail, highlight: Option<&str>) -> Option<Option<String>> {
    let Some(id) = highlight else {
        return Some(book.review.clone());
    };
    let highlight = book.annotations.iter().find(|a| a.id == id)?;
    Some(highlight.note.clone())
}

impl InLibrary {
    fn place(&self) -> &WaitingNote {
        &self.texts[0].note
    }

    fn is_typed(&self, typed: &[WaitingNote]) -> bool {
        let typed = typed.iter().filter(|note| is_of_place(note, self.place()));
        typed
            .map(|note| &note.text)
            .eq(self.texts.iter().map(|kept| &kept.note.text))
    }

    /// A note that is not the one of the check came after it, and stays.
    fn put_back(&self, backend: &dyn Backend) -> ApiResult<()> {
        let place = self.place();
        let (library, book) = (&place.library, place.book);
        let highlight = place.highlight.as_deref();
        let detail = match backend.book(library, book) {
            Err(error) if error.kind == ErrorKind::NotFound => return Ok(()),
            detail => detail?,
        };
        if stored_text(&detail, highlight).as_ref() != Some(&self.after) {
            return Ok(());
        }
        match highlight {
            Some(id) => {
                let change = HighlightChange::note(self.before.clone());
                backend.update_highlight(library, book, id, &change)
            }
            None => backend.set_review(library, book, self.before.clone()),
        }
    }
}

fn is_of_place(note: &WaitingNote, place: &WaitingNote) -> bool {
    note.is_of(&place.library, place.book, place.highlight.as_deref())
}

impl Writes {
    fn is_empty(&self) -> bool {
        self.on_disk.is_empty() && self.in_library.is_empty()
    }

    fn old_on_disk(&self, typed: &[WaitingNote]) -> Vec<WaitingNote> {
        let mut old = self.on_disk.clone();
        old.retain(|note| !typed.iter().any(|typed| typed.has_text_of(note)));
        old
    }

    /// The user stored a text at this place: the text of the check does not go back.
    pub(super) fn forget_library(&mut self, place: &WaitingNote) {
        self.in_library
            .retain(|text| !is_of_place(text.place(), place));
    }

    /// The texts of this place that the library has since the check: a newer text replaces them.
    pub(super) fn library_texts<'a>(
        &'a self,
        place: &'a WaitingNote,
    ) -> impl Iterator<Item = &'a Kept> {
        let of_place = move |text: &&InLibrary| is_of_place(text.place(), place);
        self.in_library
            .iter()
            .filter(of_place)
            .flat_map(|text| &text.texts)
    }

    fn note_library(&mut self, texts: Vec<Kept>, before: Option<String>, after: Option<String>) {
        let mut known = self.in_library.iter_mut();
        match known.find(|known| is_of_place(known.place(), &texts[0].note)) {
            Some(known) => (known.texts, known.after) = (texts, after),
            None => self.in_library.push(InLibrary {
                texts,
                before,
                after,
            }),
        }
    }
}

impl TypedTexts {
    pub fn waiting(&self) -> Vec<WaitingNote> {
        self.notes.waiting()
    }

    /// The store that ran can have taken a text.
    fn drop_stored(&mut self, list: &Notes) {
        let listed = self.listed;
        let waits = |kept: &Kept| list.kept.iter().any(|other| other.number == kept.number);
        self.notes
            .kept
            .retain(|kept| kept.number > listed || waits(kept));
    }
}

impl UnsavedNotes {
    /// `add_typed` gives the texts of the open fields to a copy of the list.
    pub fn typed_texts(&self, add_typed: impl FnOnce(&Self) -> Vec<ReviewSave>) -> TypedTexts {
        let list = self.notes.lock().clone();
        let listed = list.serial;
        let copy = self.with_list(list);
        let reviews = add_typed(&copy);
        let notes = copy.notes.lock().clone();
        TypedTexts {
            notes,
            reviews,
            listed,
        }
    }

    /// The typed texts that a quit loses, because neither the disk nor the library takes them.
    pub fn lost_at_end(&self, backend: &dyn Backend, mut typed: TypedTexts) -> Vec<WaitingNote> {
        let waiting = typed.waiting();
        if waiting.is_empty() {
            return waiting;
        }
        let old = {
            let mut notes = self.notes.lock();
            notes.writes.checks += 1;
            notes.writes.old_on_disk(&waiting)
        };
        match backend.keep_waiting_notes(&waiting, &old) {
            Ok(()) => {
                self.notes.lock().writes.on_disk = waiting;
                return Vec::new();
            }
            Err(error) => log::warn!("the typed notes are not on the disk: {}", error.message),
        }
        let _turn = self.turn.lock();
        typed.drop_stored(&self.notes.lock());
        let waiting = typed.waiting();
        self.put_back_in_library(backend, &waiting);
        let before = read_books(backend, &waiting);
        store_reviews(backend, std::mem::take(&mut typed.reviews));
        let mut nowhere = backend.store_waiting_notes(&waiting);
        let after = read_books(backend, &waiting);
        self.note_library(&typed.notes, &before, &after);
        nowhere.retain(|note| note.text.is_some());
        nowhere
    }

    fn note_library(&self, typed: &Notes, before: &Books, after: &Books) {
        let mut places: Vec<Vec<Kept>> = Vec::new();
        for kept in typed.in_order() {
            match places
                .iter_mut()
                .find(|place| is_of_place(&kept.note, &place[0].note))
            {
                Some(place) => place.push(kept.clone()),
                None => places.push(vec![kept.clone()]),
            }
        }
        let mut notes = self.notes.lock();
        for texts in places {
            let place = &texts[0].note;
            let text_in = |books: &Books| {
                let book = books.get(&(place.library.clone(), place.book))?;
                stored_text(book, place.highlight.as_deref())
            };
            if let (Some(before), Some(after)) = (text_in(before), text_in(after))
                && before != after
            {
                notes.writes.note_library(texts, before, after);
            }
        }
    }

    /// `typed`: the texts that the user still has. `None`: a check wrote no other text.
    pub fn old_writes(&self, typed: Vec<WaitingNote>) -> Option<OldWrites> {
        let notes = self.notes.lock();
        let writes = &notes.writes;
        let is_old = !writes.old_on_disk(&typed).is_empty()
            || writes.in_library.iter().any(|text| !text.is_typed(&typed));
        is_old.then_some(OldWrites {
            check: writes.checks,
            typed,
        })
    }

    pub fn has_writes_of_check(&self) -> bool {
        !self.notes.lock().writes.is_empty()
    }

    /// The disk and the libraries are then as they were before the check.
    pub fn take_back(&self, backend: &dyn Backend, old: &OldWrites) {
        let _turn = self.turn.lock();
        let on_disk = {
            let notes = self.notes.lock();
            // A newer check knows newer texts.
            if notes.writes.checks != old.check {
                return;
            }
            notes.writes.old_on_disk(&old.typed)
        };
        if !on_disk.is_empty() {
            match backend.keep_waiting_notes(&[], &on_disk) {
                Ok(()) => {
                    let mut notes = self.notes.lock();
                    notes.writes.on_disk.retain(|note| !on_disk.contains(note));
                }
                Err(error) => log::warn!("an old note stays on the disk: {}", error.message),
            }
        }
        self.put_back_in_library(backend, &old.typed);
    }

    /// Call it with the lock of `turn`.
    fn put_back_in_library(&self, backend: &dyn Backend, typed: &[WaitingNote]) {
        let texts = self.notes.lock().writes.in_library.clone();
        for text in texts.iter().filter(|text| !text.is_typed(typed)) {
            match text.put_back(backend) {
                Ok(()) => self.notes.lock().writes.forget_library(text.place()),
                Err(ApiError { message, .. }) => {
                    log::warn!("an old text stays in the library: {message}")
                }
            }
        }
    }

    /// All texts go to the disk before the wait for a store: the system can end the app during a
    /// slow one. No store of the session runs after this.
    pub fn stop_at_end(&self, backend: &dyn Backend) -> Vec<WaitingNote> {
        let (waiting, old) = {
            let notes = self.notes.lock();
            let waiting = notes.waiting();
            if waiting.is_empty() && notes.writes.is_empty() {
                return waiting;
            }
            let old = notes.writes.old_on_disk(&waiting);
            (waiting, old)
        };
        if let Err(error) = backend.keep_waiting_notes(&waiting, &old) {
            log::warn!("the typed notes are not on the disk: {}", error.message);
        }
        let _turn = self.turn.lock();
        self.put_back_in_library(backend, &waiting);
        let mut notes = self.notes.lock();
        notes.kept.clear();
        notes.stored.clear();
        notes.writes = Writes::default();
        waiting
    }
}
