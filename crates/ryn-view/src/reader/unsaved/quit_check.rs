//! Only a write tells whether a place takes a typed text. The app can go on after the check (the user
//! cancels, or the sign-out stops): then the disk follows the typed texts, and the library keeps its.

use ryn_api::{Backend, WaitingNote};

use super::{Kept, Notes, Page, UnsavedNotes, store_reviews};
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
    in_library: Vec<Kept>,
    pub reviews_in_library: Vec<ReviewSave>,
    left: Vec<WaitingNote>,
}

fn has_text(notes: &[WaitingNote], text: &WaitingNote) -> bool {
    notes.iter().any(|note| note.has_text_of(text))
}

impl Checked {
    /// The notes of highlights, each with the page that the user typed it on.
    pub fn notes_in_library(&self) -> impl Iterator<Item = (Page, &WaitingNote)> {
        let notes = self.in_library.iter().filter(|kept| !kept.is_review());
        notes.map(|kept| (kept.page, &kept.note))
    }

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

    /// An old text stays while a newer one of its place is in no other place.
    fn replaced_on_disk(&self, taken: &[Kept], left: &[WaitingNote]) -> Vec<WaitingNote> {
        let is_taken = |note: &WaitingNote| taken.iter().any(|kept| kept.note.has_text_of(note));
        let typed = self.typed.iter().filter(|note| !is_taken(note));
        let nowhere: Vec<_> = left.iter().chain(typed).collect();
        let mut old = self.on_disk.clone();
        old.retain(|old| {
            let highlight = old.highlight.as_deref();
            !(nowhere.iter()).any(|note| note.is_of(&old.library, old.book, highlight))
        });
        old
    }

    fn library_took(&mut self, texts: &TypedTexts, taken: &[Kept]) {
        for text in taken {
            let place = text.place();
            let is_newer = |number| number > texts.listed;
            self.kept
                .retain(|kept| is_newer(kept.number) || kept.place() != place);
            for newer in self.kept.iter_mut().filter(|kept| kept.place() == place) {
                newer.note.replaces.push(text.note.text.clone());
                newer.note.drafts.extend(text.note.text.clone());
                let others = text.note.others.iter();
                newer.note.add_others(others.map(String::as_str));
            }
            let (_, library, book, highlight) = text.place();
            self.joined.insert((library, book, highlight));
            self.library_has(place, text.note.clone());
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
        let (typed, written) = {
            let notes = self.notes.lock();
            (notes.typed.clone(), notes.on_disk.clone())
        };
        if let Err(error) = backend.keep_waiting_notes(&typed, &written) {
            log::warn!("the typed notes are not on the disk: {}", error.message);
            return None;
        }
        self.notes.lock().on_disk.clone_from(&typed);
        Some(typed)
    }

    /// Call it after a store in the libraries. A full disk can still allow it: the file goes with its
    /// last text.
    pub(super) fn drop_replaced_on_disk(
        &self,
        backend: &dyn Backend,
        taken: &[Kept],
        left: &[WaitingNote],
    ) {
        let _disk = self.disk.lock();
        let old = self.notes.lock().replaced_on_disk(taken, left);
        if old.is_empty() {
            return;
        }
        match backend.keep_waiting_notes(&[], &old) {
            Ok(()) => (self.notes.lock().on_disk).retain(|note| !old.contains(note)),
            Err(error) => log::warn!("old notes are still on the disk: {}", error.message),
        }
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
        store_reviews(backend, texts.reviews.clone());
        let (mut left, mut stored) = backend.store_notes_in_libraries(&asked);
        let mut in_library = Vec::new();
        for kept in texts.notes.in_order() {
            // Two pages can have the same text, each with its own `others`.
            if let Some(at) = stored.iter().position(|note| note.has_text_of(&kept.note)) {
                let note = stored.remove(at);
                in_library.push(Kept {
                    note,
                    ..kept.clone()
                });
            }
        }
        self.notes.lock().library_took(&texts, &in_library);
        self.drop_replaced_on_disk(backend, &in_library, &left);
        let mut reviews_in_library = std::mem::take(&mut texts.reviews);
        reviews_in_library.retain(|save| {
            let (library, book) = (&save.target.library, save.target.book);
            !(left.iter()).any(|note| note.is_of(library, book, None))
        });
        // An earlier check wrote these ones, and they are still there.
        let on_disk = self.notes.lock().on_disk.clone();
        left.retain(|note| !has_text(&on_disk, note));
        Checked {
            asked,
            in_library,
            reviews_in_library,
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
        notes.joined.clear();
        waiting
    }
}
