//! Only a write tells whether a place takes a typed text. The app can go on after the check (the user
//! cancels, or the sign-out stops): then the disk follows the typed texts, and the library keeps its.

use std::collections::{HashMap, HashSet};

use ryn_api::{Backend, ErrorKind, NoteEnd, WaitingNote};

use super::{Field, Kept, NO_REVIEW_FIELD, Notes, Page, UnsavedNotes, drop_decided};
use crate::book::ReviewSave;

#[derive(Debug, Clone)]
pub struct TypedTexts {
    notes: Notes,
    reviews: Vec<ReviewSave>,
    /// The last number of the list without the fields.
    listed: u64,
}

/// The answer of the check about the `asked` texts.
#[derive(Debug, Clone, Default)]
pub struct Checked {
    pub asked: Vec<WaitingNote>,
    in_library: Vec<Kept>,
    pub reviews_in_library: Vec<ReviewSave>,
    pub reviews_without_reply: Vec<ReviewSave>,
    left: Vec<WaitingNote>,
    behind_newer: Vec<WaitingNote>,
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
        let is_alone = |note: &WaitingNote| {
            let mut others = typed.iter().filter(|other| !other.has_text_of(note));
            !others.any(|newer| newer.is_over(note))
        };
        let is_lost = |note: &&WaitingNote| {
            let waits_alone = has_text(&self.behind_newer, note) && is_alone(note);
            note.text.is_some() && (has_text(&self.left, note) || waits_alone)
        };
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
    /// The notes of the highlights that have a text here.
    fn in_libraries(&self, backend: &dyn Backend) -> HashMap<Field, Option<String>> {
        let notes = self.kept.iter().filter(|kept| !kept.is_review());
        let books: HashSet<_> = notes
            .map(|kept| (&kept.note.library, kept.note.book))
            .collect();
        let (mut found, mut away) = (HashMap::new(), HashSet::new());
        for (library, book) in books {
            // Each call to a computer that is away waits some seconds.
            if away.contains(library) {
                continue;
            }
            match backend.book(library, book) {
                Ok(detail) => found.extend(detail.annotations.into_iter().map(|shown| {
                    let field = (library.clone(), book, Some(shown.id));
                    (field, shown.note)
                })),
                Err(error) if error.kind == ErrorKind::Network => {
                    away.insert(library);
                }
                Err(_) => {}
            }
        }
        found
    }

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

    fn library_took(
        &mut self,
        texts: &TypedTexts,
        taken: &[Kept],
        mut before: HashMap<Field, Option<String>>,
        mut now: HashMap<Field, Option<String>>,
    ) {
        for (at, text) in taken.iter().enumerate() {
            let place = text.place();
            let is_newer = |number| number > texts.listed;
            let is_decided = |kept: &Kept| {
                let mut over = text.over.iter();
                text.note.text.is_some() && over.any(|note| note.has_text_of(&kept.note))
            };
            self.kept.retain(|kept| {
                let has_ended = if kept.page == NO_REVIEW_FIELD {
                    kept.number == text.number || is_decided(kept)
                } else {
                    kept.place() == place
                };
                is_newer(kept.number) || !has_ended
            });
            let is_shown = text.page == NO_REVIEW_FIELD || self.newer_ones_replace(text, texts);
            if !text.is_review() {
                let joined = self.joined.entry(place.1.clone()).or_default();
                let before = before.remove(&place.1).unwrap_or_else(|| joined.note());
                let mut later = taken[at + 1..].iter();
                let is_last = !later.any(|later| later.place().1 == place.1);
                let now = is_last.then(|| now.remove(&place.1)).flatten();
                let change = texts.notes.with_joined(text).change();
                let mut changed = change.changed(before);
                if let Some(now) = now {
                    changed.now = now;
                }
                *joined = joined.after(text.page, &text.note, &changed);
            }
            if is_shown {
                self.stored.insert(place, vec![text.note.text.clone()]);
            }
        }
    }

    fn library_can_have(&mut self, texts: &TypedTexts, without_reply: &[WaitingNote]) {
        let is_sent = |text: &&Kept| {
            text.page != NO_REVIEW_FIELD && text.is_review() && has_text(without_reply, &text.note)
        };
        for text in texts.notes.kept.iter().filter(is_sent) {
            if self.newer_ones_replace(text, texts) {
                let stored = self.stored.entry(text.place()).or_default();
                stored.push(text.note.text.clone());
            }
        }
    }

    /// `false`: the field opened again since the look at `texts`, and it does not show this text.
    fn newer_ones_replace(&mut self, text: &Kept, texts: &TypedTexts) -> bool {
        let place = text.place();
        let opened = self.opened.get(&place).copied();
        let opened = opened.filter(|number| *number > texts.listed);
        for newer in &mut self.kept {
            let is_later = newer.number > texts.listed && newer.place() == place;
            if is_later && opened.is_none_or(|opened| newer.number < opened) {
                newer.note.replaces.push(text.note.text.clone());
            }
        }
        opened.is_none()
    }
}

impl UnsavedNotes {
    /// `add_open` gives the texts of the open fields to a copy of the list. A check can change the list
    /// meanwhile, so no old state of the copy goes back.
    pub fn typed_texts(&self, add_open: impl FnOnce(&Self) -> Vec<ReviewSave>) -> TypedTexts {
        let list = self.notes.lock().clone();
        let listed = list.serial;
        let copy = self.with_list(list);
        let reviews = add_open(&copy);
        let notes = copy.notes.lock().clone();
        let mut list = self.notes.lock();
        list.typed = notes.waiting();
        // The user of an open field can have seen the whole note that the list has now.
        for text in notes.kept.iter().filter(|text| text.number > listed) {
            if let Some(joined) = list.joined.get_mut(&text.place().1) {
                joined.see(text.page, &text.seen);
            }
        }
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
        self.write_typed(backend, WaitingNote::until_the_end)
    }

    fn write_typed(
        &self,
        backend: &dyn Backend,
        entry: fn(&WaitingNote) -> WaitingNote,
    ) -> Option<Vec<WaitingNote>> {
        let _disk = self.disk.lock();
        let (typed, written) = {
            let notes = self.notes.lock();
            (notes.typed.clone(), notes.on_disk.clone())
        };
        let entries: Vec<_> = typed.iter().map(entry).collect();
        if let Err(error) = backend.keep_waiting_notes(&entries, &written) {
            log::warn!("the typed notes are not on the disk: {}", error.message);
            return None;
        }
        self.notes.lock().on_disk = entries;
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
        let before = texts.notes.in_libraries(backend);
        texts.drop_old(&self.notes.lock());
        let asked = texts.notes.waiting();
        let ends = backend.store_notes_in_libraries(&asked);
        let with_end = |wanted: &[NoteEnd]| {
            let notes = asked.iter().zip(&ends);
            let notes = notes.filter(|(_, end)| wanted.contains(end));
            notes.map(|(note, _)| note.clone()).collect::<Vec<_>>()
        };
        let mut left = with_end(&[NoteEnd::Left, NoteEnd::NoReply]);
        let mut behind_newer = with_end(&[NoteEnd::BehindNewer]);
        let without_reply = with_end(&[NoteEnd::NoReply]);
        let waits = |note| has_text(&left, note) || has_text(&behind_newer, note);
        let kept = texts.notes.in_order().into_iter();
        let taken = kept.filter(|kept| !waits(&kept.note));
        let in_library: Vec<Kept> = taken.cloned().collect();
        let stored = Notes {
            kept: in_library.clone(),
            ..Notes::default()
        };
        let now = stored.in_libraries(backend);
        for kept in in_library.iter().filter(|kept| kept.note.text.is_some()) {
            drop_decided(backend, &kept.over);
        }
        {
            let mut notes = self.notes.lock();
            notes.library_took(&texts, &in_library, before, now);
            notes.library_can_have(&texts, &without_reply);
        }
        self.drop_replaced_on_disk(backend, &in_library, &left);
        let reviews_of = |notes: &[&WaitingNote]| {
            let mut saves = texts.reviews.clone();
            saves.retain(|save| {
                let (library, book) = (&save.target.library, save.target.book);
                let mut notes = notes.iter();
                notes.any(|note| note.is_of(library, book, None) && note.text == save.review)
            });
            saves
        };
        let taken: Vec<_> = in_library.iter().map(|kept| &kept.note).collect();
        let reviews_in_library = reviews_of(&taken);
        let reviews_without_reply = reviews_of(&without_reply.iter().collect::<Vec<_>>());
        // An earlier check wrote these ones, and they are still there.
        let on_disk = self.notes.lock().on_disk.clone();
        for waiting in [&mut left, &mut behind_newer] {
            waiting.retain(|note| !has_text(&on_disk, note));
        }
        Checked {
            asked,
            in_library,
            reviews_in_library,
            reviews_without_reply,
            left,
            behind_newer,
        }
    }

    /// True while the store of a text runs: [`Self::stop_at_end`] would wait for its end.
    pub fn is_storing(&self) -> bool {
        self.turn.try_lock().is_none()
    }

    /// All texts go to the disk before the wait for a store: the system can end the app during a
    /// slow one. No store of the session runs after this.
    pub fn stop_at_end(&self, backend: &dyn Backend) -> Vec<WaitingNote> {
        let waiting = {
            let mut notes = self.notes.lock();
            notes.typed = notes.waiting();
            notes.typed.clone()
        };
        if waiting.is_empty() {
            return waiting;
        }
        let is_written = self.write_typed(backend, WaitingNote::clone).is_some();
        let _turn = self.turn.lock();
        // A write that still runs changes `on_disk` at its end.
        let _disk = self.disk.lock();
        let mut notes = self.notes.lock();
        // The texts that wait belong to the next start. A quit ends the window two times, and the
        // second end tries again to remove an old text.
        notes.on_disk = if is_written {
            Vec::new()
        } else {
            notes.old_on_disk()
        };
        notes.typed.clear();
        notes.kept_at_end = std::mem::take(&mut notes.kept);
        notes.stored.clear();
        waiting
    }

    /// The user does not want to wait for a library that hangs. A store that hangs holds `turn`, so
    /// this takes only the disk. The texts then belong to the next start.
    pub fn leave_to_next_start(&self, backend: &dyn Backend) {
        {
            let mut notes = self.notes.lock();
            notes.typed = notes.waiting();
        }
        if self.disk_can_have_old_texts() || !self.typed().is_empty() {
            self.write_typed(backend, WaitingNote::clone);
        }
    }

    /// A write that still runs can bring a text that the user cancelled. This call does not wait for it.
    pub fn disk_can_have_old_texts(&self) -> bool {
        self.disk.try_lock().is_none() || self.has_texts_on_disk()
    }
}
