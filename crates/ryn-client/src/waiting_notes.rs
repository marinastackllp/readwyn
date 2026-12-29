//! The typed notes and reviews that the app could not store before its end. Their library gets them before
//! the app shows a page of it: a save on an older page would replace them.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use parking_lot::Mutex;
use ryn_api::calls::*;
use ryn_api::fault::io_error;
use ryn_api::{
    ApiError, ApiResult, BookId, ErrorKind, LibraryId, ReviewAnswer, ReviewStep, Timestamp,
    WaitingNote,
};
use ryn_core::config::{set_aside, write_if_changed};

use crate::client::Client;

enum Took {
    /// The library has the text of the note.
    Text,
    /// The user emptied a review, and the library has another one: the note has no text for it.
    Nothing,
}

#[derive(Default)]
struct StoredNotes {
    /// The notes that still wait.
    left: Vec<WaitingNote>,
    /// The ones that need no store any more.
    ended: Vec<WaitingNote>,
    /// The ended ones of [`Took::Nothing`]. The reviews that such a note is over still wait.
    without_text: Vec<WaitingNote>,
}

pub(crate) struct WaitingNotes {
    file: PathBuf,
    /// The libraries of which the UI has a page. Held while notes go to a library.
    pub(crate) shown: Mutex<HashSet<LibraryId>>,
    pub(crate) come_first: AtomicBool,
    /// The texts of the file that are also in an open field of this run. Held while they change.
    typed_now: Mutex<Vec<WaitingNote>>,
}

/// One text for each of `old`. An earlier session can have the same text: if no note is equal to the
/// old one, the newest one with its text goes, because a later save can have changed `replaces`.
fn remove_each(notes: &mut Vec<WaitingNote>, old: &[WaitingNote]) {
    for old in old {
        let equal = notes.iter().rposition(|note| note == old);
        let with_its_text = || notes.iter().rposition(|note| note.has_text_of(old));
        if let Some(at) = equal.or_else(with_its_text) {
            notes.remove(at);
        }
    }
}

fn parse(bytes: &[u8]) -> serde_json::Result<Vec<WaitingNote>> {
    serde_json::from_slice(bytes)
}

impl WaitingNotes {
    pub(crate) fn new(app_support: &Path) -> Self {
        Self {
            file: app_support.join("waiting-notes.json"),
            shown: Mutex::default(),
            come_first: AtomicBool::new(false),
            typed_now: Mutex::default(),
        }
    }

    fn bytes(&self) -> ApiResult<Option<Vec<u8>>> {
        match std::fs::read(&self.file) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(io_error(&self.file, &error)),
        }
    }

    fn read(&self) -> Vec<WaitingNote> {
        let notes = self.bytes().and_then(|bytes| {
            let notes = bytes.map_or(Ok(Vec::new()), |bytes| parse(&bytes));
            notes.map_err(|error| ApiError::other(error.to_string()))
        });
        notes.unwrap_or_else(|error| {
            log::warn!("the notes that wait do not read: {}", error.message);
            Vec::new()
        })
    }

    fn update(&self, change: impl FnOnce(&mut Vec<WaitingNote>)) -> ApiResult<()> {
        // Another copy of the app can write the file too.
        let _lock = ryn_api::fs_temp::hold_lock(&self.file.with_extension("lock"));
        let old = match self.bytes()? {
            None => Vec::new(),
            Some(bytes) => match parse(&bytes) {
                Ok(notes) => notes,
                Err(_) => {
                    set_aside(&self.file, &bytes, "damaged", Timestamp::now())?;
                    Vec::new()
                }
            },
        };
        let mut notes = old.clone();
        change(&mut notes);
        if notes == old {
            return Ok(());
        }
        if notes.is_empty() {
            // Not an empty list: a full disk refuses a new file, but it can remove this one.
            return ryn_api::fs_retry::remove_file(&self.file)
                .map_err(|error| io_error(&self.file, &error));
        }
        let json =
            serde_json::to_vec(&notes).map_err(|error| ApiError::other(error.to_string()))?;
        write_if_changed(&self.file, &json).map(|_| ())
    }

    pub(crate) fn change(&self, add: &[WaitingNote], remove: &[WaitingNote]) -> ApiResult<()> {
        self.update(|notes| {
            remove_each(notes, remove);
            // The newest one is last: `store_in_libraries` asks for that order.
            notes.extend_from_slice(add);
        })
    }

    /// The texts are still in the open fields: the user can take them back.
    pub(crate) fn keep_typed(&self, add: &[WaitingNote], remove: &[WaitingNote]) -> ApiResult<()> {
        let mut typed = self.typed_now.lock();
        self.change(add, remove)?;
        remove_each(&mut typed, remove);
        typed.extend_from_slice(add);
        Ok(())
    }

    /// The fields of `typed` are closed.
    fn end_typed(&self, typed: &[WaitingNote], stored: &StoredNotes) -> ApiResult<()> {
        let mut typed_now = self.typed_now.lock();
        typed_now.clear();
        self.update(|notes| {
            remove_each(notes, typed);
            let mut decided = typed.to_vec();
            remove_each(&mut decided, &stored.without_text);
            notes.retain(|older| !decided.iter().any(|note| note.is_over(older)));
            // A review that still waited can be there already. The newest one is last.
            notes.retain(|note| note.highlight.is_some() || !stored.left.contains(note));
            notes.extend_from_slice(&stored.left);
        })
    }

    pub(crate) fn undecided_reviews(
        &self,
        library: &LibraryId,
        book: BookId,
        stored: Option<&str>,
    ) -> Vec<WaitingNote> {
        let typed = self.typed_now.lock();
        let mut notes = self.read();
        remove_each(&mut notes, &typed);
        notes.retain(|note| note.is_of(library, book, None));
        let is_undecided = |(at, note): &(usize, &WaitingNote)| match note.review_step(stored) {
            ReviewStep::Done => false,
            ReviewStep::KeepBoth => true,
            // An older review does not go into the library while a newer one waits.
            ReviewStep::Store => {
                let newer = &notes[at + 1..];
                newer
                    .iter()
                    .any(|newer| newer.review_step(stored) == ReviewStep::KeepBoth)
                    && !newer.iter().any(|newer| newer.is_over(note))
            }
        };
        let undecided = notes.iter().enumerate().filter(is_undecided);
        undecided.map(|(_, note)| note.clone()).collect()
    }

    /// Call it before the save: the process can end between the two.
    pub(crate) fn keep_later_save(
        &self,
        library: &LibraryId,
        book: BookId,
        highlight: Option<&str>,
        text: Option<&str>,
    ) -> ApiResult<()> {
        let is_of = |note: &WaitingNote| note.is_of(library, book, highlight);
        if !self.read().iter().any(is_of) {
            return Ok(());
        }
        self.update(|notes| {
            for note in notes.iter_mut().filter(|note| is_of(note)) {
                note.keep_later_save(text);
            }
        })
    }
}

impl Client {
    pub(crate) fn after_waiting_notes<T>(
        &self,
        library: &LibraryId,
        page: impl FnOnce() -> ApiResult<T>,
    ) -> ApiResult<T> {
        let mut shown = self.waiting_notes.shown.lock();
        let first =
            self.waiting_notes.come_first.load(Ordering::SeqCst) && !shown.contains(library);
        if !first || !self.store_notes_of(library) {
            shown.insert(library.clone());
            drop(shown);
            return page();
        }
        let page = page();
        if page.is_ok() {
            shown.insert(library.clone());
        }
        page
    }

    pub(crate) fn store_all_waiting_notes(&self) {
        let shown = self.waiting_notes.shown.lock();
        let notes = self.waiting_notes.read().into_iter();
        let libraries: HashSet<LibraryId> = notes.map(|note| note.library).collect();
        for library in libraries.difference(&shown) {
            self.store_notes_of(library);
        }
    }

    /// Call it with the lock of `shown`. `false`: no note of the library waited.
    fn store_notes_of(&self, library: &LibraryId) -> bool {
        let mut notes = self.waiting_notes.read();
        notes.retain(|note| note.library == *library);
        if notes.is_empty() {
            return false;
        }
        let stored = self.store_in_libraries(&notes);
        if let Err(error) = self.waiting_notes.change(&[], &stored.ended) {
            log::warn!("stored notes still wait in the file: {}", error.message);
        }
        true
    }

    pub(crate) fn end_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        let _shown = self.waiting_notes.shown.lock();
        let stored = self.store_in_libraries(notes);
        if let Err(error) = self.waiting_notes.end_typed(notes, &stored) {
            log::warn!("the notes that wait are not in the file: {}", error.message);
        }
        let in_file = self.waiting_notes.read();
        let mut left = stored.left;
        left.retain(|note| !in_file.contains(note));
        left
    }

    /// Gives the notes that still wait.
    pub(crate) fn store_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        self.store_in_libraries(notes).left
    }

    fn store_in_libraries(&self, notes: &[WaitingNote]) -> StoredNotes {
        let mut notes = notes.to_vec();
        let mut has_ended = vec![false; notes.len()];
        let mut without_text = Vec::new();
        let mut away = HashSet::new();
        // The newest review of a book first: an older one must not replace it, and must not go
        // into the library while the newest one waits.
        let (highlights, mut order): (Vec<_>, Vec<_>) =
            (0..notes.len()).partition(|at| notes[*at].highlight.is_some());
        order.reverse();
        order.splice(0..0, highlights);
        let mut newer_waits = HashSet::new();
        for at in order {
            let note = notes[at].clone();
            let of_book = (note.library.clone(), note.book);
            // Each call to a computer that is away waits some seconds.
            if has_ended[at] || away.contains(&note.library) || newer_waits.contains(&of_book) {
                continue;
            }
            let took = self.store_waiting_note(&note);
            has_ended[at] = took.is_ok();
            if let Err(error) = &took {
                log::warn!("a typed note waits: {}", error.message);
                if error.kind == ErrorKind::Network {
                    away.insert(note.library.clone());
                }
            }
            if note.highlight.is_some() {
                continue;
            }
            match took {
                Ok(Took::Nothing) => without_text.push(note),
                // The user decided about the older reviews that this one is over: it goes on alone.
                _ => {
                    for (older, has_ended) in notes[..at].iter().zip(&mut has_ended) {
                        *has_ended |= note.is_over(older);
                    }
                    if took.is_err() {
                        newer_waits.insert(of_book);
                        continue;
                    }
                    for older in &mut notes[..at] {
                        if older.is_of(&note.library, note.book, None) {
                            older.keep_later_save(note.text.as_deref());
                        }
                    }
                }
            }
        }
        let mut stored = StoredNotes {
            without_text,
            ..StoredNotes::default()
        };
        for (note, has_ended) in notes.into_iter().zip(has_ended) {
            if has_ended {
                stored.ended.push(note);
            } else {
                stored.left.push(note);
            }
        }
        stored
    }

    fn store_waiting_note(&self, note: &WaitingNote) -> ApiResult<Took> {
        let (library, book) = (&note.library, note.book);
        let Some(id) = note.highlight.as_deref() else {
            return self.store_waiting_review(note);
        };
        // A queued change of the same highlight is newer than the note of the other computer.
        let detail = match self.queue_sent() {
            Ok(()) => self.read_book(library, book)?,
            Err(error) => self.offline.detail_with_queue(library, book).ok_or(error)?,
        };
        let mut highlights = detail.annotations.into_iter();
        let Some(highlight) = highlights.find(|a| a.id == id) else {
            // Not UI text: only the log shows it.
            return Err(ApiError::not_found("the highlight is gone"));
        };
        // Also if the library has the text: an older waiting note can replace it later.
        self.waiting_notes
            .keep_later_save(library, book, Some(id), note.text.as_deref())?;
        let mut note = note.clone();
        self.offline.follow(&mut note);
        match note.change_of(highlight.note.as_deref()) {
            Some(change) => {
                self.update_highlight(library, book, id, &change)?;
                Ok(Took::Text)
            }
            None => Ok(Took::Text),
        }
    }

    fn store_waiting_review(&self, note: &WaitingNote) -> ApiResult<Took> {
        let change = note.review_change();
        let ReviewAnswer::Other(stored) = self.change_review(&note.library, note.book, &change)?
        else {
            return Ok(Took::Text);
        };
        match note.review_step(stored.as_deref()) {
            ReviewStep::Done if note.text.is_some() => Ok(Took::Text),
            ReviewStep::Done => Ok(Took::Nothing),
            // Not UI text: only the log shows it.
            _ => Err(ApiError::other("the library has another review")),
        }
    }
}
