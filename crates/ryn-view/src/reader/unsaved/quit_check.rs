//! Only a write tells whether a place takes a typed text. The app can go on after the check (the user
//! cancels, or the sign-out stops): then the disk follows the typed texts, and the library keeps its.

use ryn_api::{Backend, WaitingNote};

use super::{Notes, UnsavedNotes, store_reviews};
use crate::book::ReviewSave;

#[derive(Debug, Clone)]
pub struct TypedTexts {
    notes: Notes,
    reviews: Vec<ReviewSave>,
    /// The last number of the list without the fields.
    listed: u64,
}

/// The answer of the check about the `asked` texts. The ones that are not `left` have a place.
#[derive(Debug, Clone, Default)]
pub struct Checked {
    pub asked: Vec<WaitingNote>,
    pub in_library: Vec<WaitingNote>,
    left: Vec<WaitingNote>,
}

fn has_text(notes: &[WaitingNote], text: &WaitingNote) -> bool {
    notes.iter().any(|note| note.has_text_of(text))
}

impl Checked {
    /// `None`: the user typed another text since.
    pub fn lost(&self, typed: &[WaitingNote]) -> Option<Vec<WaitingNote>> {
        let knows_all = typed.iter().all(|note| has_text(&self.asked, note));
        let is_lost = |note: &&WaitingNote| note.text.is_some() && has_text(&self.left, note);
        knows_all.then(|| typed.iter().filter(is_lost).cloned().collect())
    }
}

impl TypedTexts {
    pub fn is_empty(&self) -> bool {
        self.notes.kept.is_empty()
    }

    /// The user can change a text while the check runs, and a store that ran can have taken it.
    fn drop_old(&mut self, now: &Notes) {
        let listed = self.listed;
        self.notes.kept.retain(|kept| {
            let waits = now.kept.iter().any(|other| other.number == kept.number);
            (kept.number > listed || waits) && has_text(&now.typed, &kept.note)
        });
        let kept = &self.notes.kept;
        self.reviews.retain(|save| {
            let (library, book) = (&save.target.library, save.target.book);
            kept.iter()
                .any(|kept| kept.note.is_of(library, book, None) && kept.note.text == save.review)
        });
    }
}

impl Notes {
    fn old_on_disk(&self) -> Vec<WaitingNote> {
        let mut old = self.on_disk.clone();
        old.retain(|note| !has_text(&self.typed, note));
        old
    }

    fn library_took(&mut self, texts: &TypedTexts, left: &[WaitingNote]) {
        let taken = texts.notes.in_order().into_iter();
        for text in taken.filter(|kept| !has_text(left, &kept.note)) {
            let place = text.place();
            let is_newer = |number| number > texts.listed;
            self.kept
                .retain(|kept| is_newer(kept.number) || kept.place() != place);
            for newer in self.kept.iter_mut().filter(|kept| kept.place() == place) {
                newer.note.replaces.push(text.note.text.clone());
            }
            self.stored.insert(place, text.note.text.clone());
        }
    }
}

impl UnsavedNotes {
    /// `add_open` gives the texts of the open fields to a copy of the list.
    pub fn typed_texts(&self, add_open: impl FnOnce(&Self) -> Vec<ReviewSave>) -> TypedTexts {
        let list = self.notes.lock().clone();
        let listed = list.serial;
        let copy = self.with_list(list);
        let reviews = add_open(&copy);
        let notes = copy.notes.lock().clone();
        self.notes.lock().typed = notes.waiting();
        TypedTexts {
            notes,
            reviews,
            listed,
        }
    }

    pub fn typed(&self) -> Vec<WaitingNote> {
        self.notes.lock().typed.clone()
    }

    pub fn has_texts_on_disk(&self) -> bool {
        !self.notes.lock().on_disk.is_empty()
    }

    /// Gives the written texts. One write, because the process can end between two.
    pub fn keep_typed_on_disk(&self, backend: &dyn Backend) -> Option<Vec<WaitingNote>> {
        let _disk = self.disk.lock();
        let (typed, old) = {
            let notes = self.notes.lock();
            (notes.typed.clone(), notes.old_on_disk())
        };
        if let Err(error) = backend.keep_waiting_notes(&typed, &old) {
            log::warn!("the typed notes are not on the disk: {}", error.message);
            return None;
        }
        self.notes.lock().on_disk.clone_from(&typed);
        Some(typed)
    }

    pub fn check_at_end(&self, backend: &dyn Backend, mut texts: TypedTexts) -> Checked {
        if let Some(asked) = self.keep_typed_on_disk(backend) {
            return Checked {
                asked,
                ..Checked::default()
            };
        }
        let _turn = self.turn.lock();
        texts.drop_old(&self.notes.lock());
        let asked = texts.notes.waiting();
        store_reviews(backend, std::mem::take(&mut texts.reviews));
        let left = backend.store_notes_in_libraries(&asked);
        self.notes.lock().library_took(&texts, &left);
        let mut in_library = asked.clone();
        in_library.retain(|note| !has_text(&left, note));
        Checked {
            asked,
            in_library,
            left,
        }
    }

    /// All texts go to the disk before the wait for a store: the system can end the app during a
    /// slow one. No store of the session runs after this.
    pub fn stop_at_end(&self, backend: &dyn Backend) -> Vec<WaitingNote> {
        let waiting = {
            let mut notes = self.notes.lock();
            notes.typed = notes.waiting();
            if notes.typed.is_empty() && notes.on_disk.is_empty() {
                return Vec::new();
            }
            notes.typed.clone()
        };
        let is_written = self.keep_typed_on_disk(backend).is_some();
        let _turn = self.turn.lock();
        let mut notes = self.notes.lock();
        // The texts that wait belong to the next start. A quit ends the window two times, and the
        // second end tries again to remove an old text.
        notes.on_disk = if is_written {
            Vec::new()
        } else {
            notes.old_on_disk()
        };
        notes.typed.clear();
        notes.kept.clear();
        notes.stored.clear();
        waiting
    }
}
