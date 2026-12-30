//! The typed notes and reviews that the app could not store before its end. Their library gets them before
//! the app shows a page of it: a save on an older page would replace them.

use std::borrow::Borrow;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use parking_lot::Mutex;
use ryn_api::calls::*;
use ryn_api::fault::io_error;
use ryn_api::{
    ApiError, ApiResult, BookId, ErrorKind, LibraryId, NoteEnd, ReviewAnswer, ReviewStep,
    Timestamp, WaitingNote, review_text,
};
use ryn_core::config::{set_aside, write_if_changed};
use serde::{Deserialize, Serialize};

use crate::client::{Client, can_have_run};
use crate::offline::Offline;

enum Took {
    Text,
    Nothing,
}

#[derive(Default)]
pub(crate) struct StoredNotes {
    pub(crate) ends: Vec<NoteEnd>,
    left: Vec<WaitingNote>,
    without_text: Vec<WaitingNote>,
}

pub(crate) struct WaitingNotes {
    file: PathBuf,
    /// The libraries of which the UI has a page. Held while notes go to a library.
    pub(crate) shown: Mutex<HashSet<LibraryId>>,
    pub(crate) come_first: AtomicBool,
    typed_now: Mutex<Vec<WaitingNote>>,
    /// The IDs of the entries that the start ended. The file can still have them.
    ended: Mutex<HashSet<String>>,
    /// The IDs of the reviews that the library can have: the reply of the start was lost.
    without_reply: Mutex<HashSet<String>>,
}

/// Two entries can have the same text, also from two processes: only the ID says which one it is.
#[derive(Serialize, Deserialize)]
struct Entry {
    #[serde(default = "Offline::new_mark")]
    id: String,
    #[serde(flatten)]
    note: WaitingNote,
}

impl Entry {
    fn new(note: &WaitingNote) -> Self {
        Self {
            id: Offline::new_mark(),
            note: note.clone(),
        }
    }
}

impl Borrow<WaitingNote> for Entry {
    fn borrow(&self) -> &WaitingNote {
        &self.note
    }
}

fn remove_each<T: Borrow<WaitingNote>>(notes: &mut Vec<T>, old: &[WaitingNote]) {
    for old in old {
        let equal = notes.iter().rposition(|note| note.borrow() == old);
        let changed = || {
            let mut notes = notes.iter();
            notes.rposition(|note| note.borrow().is_same_entry(old))
        };
        if let Some(at) = equal.or_else(changed) {
            notes.remove(at);
        }
    }
}

fn waits(end: NoteEnd) -> bool {
    matches!(end, NoteEnd::Left | NoteEnd::NoReply)
}

fn parse(bytes: &[u8]) -> serde_json::Result<Vec<Entry>> {
    serde_json::from_slice(bytes)
}

impl WaitingNotes {
    pub(crate) fn new(app_support: &Path) -> Self {
        Self {
            file: app_support.join("waiting-notes.json"),
            shown: Mutex::default(),
            come_first: AtomicBool::new(false),
            typed_now: Mutex::default(),
            ended: Mutex::default(),
            without_reply: Mutex::default(),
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
        let mut entries = self.entries();
        let ended = self.ended.lock();
        entries.retain(|entry| !ended.contains(&entry.id));
        entries.into_iter().map(|entry| entry.note).collect()
    }

    fn entries(&self) -> Vec<Entry> {
        let notes = self.bytes().and_then(|bytes| {
            let notes = bytes.map_or(Ok(Vec::new()), |bytes| parse(&bytes));
            notes.map_err(|error| ApiError::other(error.to_string()))
        });
        notes.unwrap_or_else(|error| {
            log::warn!("the notes that wait do not read: {}", error.message);
            Vec::new()
        })
    }

    fn update(&self, change: impl FnOnce(&mut Vec<Entry>)) -> ApiResult<()> {
        // Another copy of the app can write the file too.
        let _lock = ryn_api::fs_temp::hold_lock(&self.file.with_extension("lock"));
        let mut notes = match self.bytes()? {
            None => Vec::new(),
            Some(bytes) => match parse(&bytes) {
                Ok(notes) => notes,
                Err(_) => {
                    set_aside(&self.file, &bytes, "damaged", Timestamp::now())?;
                    Vec::new()
                }
            },
        };
        let had_notes = !notes.is_empty();
        change(&mut notes);
        if notes.is_empty() {
            if !had_notes {
                return Ok(());
            }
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
            notes.extend(add.iter().map(Entry::new));
        })
    }

    pub(crate) fn keep_typed(&self, add: &[WaitingNote], remove: &[WaitingNote]) -> ApiResult<()> {
        let mut typed = self.typed_now.lock();
        self.change(add, remove)?;
        remove_each(&mut typed, remove);
        typed.extend_from_slice(add);
        Ok(())
    }

    fn end_typed(&self, typed: &[WaitingNote], stored: &StoredNotes) -> ApiResult<()> {
        let mut typed_now = self.typed_now.lock();
        typed_now.clear();
        self.update(|notes| {
            remove_each(notes, typed);
            let mut decided = typed.to_vec();
            remove_each(&mut decided, &stored.without_text);
            notes.retain(|older| !decided.iter().any(|note| note.is_over(&older.note)));
            notes.retain(|Entry { note, .. }| {
                note.highlight.is_some() || !stored.left.contains(note)
            });
            notes.extend(stored.left.iter().map(Entry::new));
        })
    }

    /// The page shows a review that the library did not take yet instead of `stored`: it is the last
    /// one, below the ones that it replaces and the ones that wait for a decision.
    pub(crate) fn reviews_of_page(
        &self,
        library: &LibraryId,
        book: BookId,
        stored: Option<&str>,
        is_away: bool,
    ) -> Vec<WaitingNote> {
        let typed = self.typed_now.lock();
        let mut notes = self.read();
        remove_each(&mut notes, &typed);
        notes.retain(|note| note.is_of(library, book, None));
        let is_not_stored = |note: &mut WaitingNote| match note.review_step(stored) {
            ReviewStep::Store => true,
            // The offline copy can have a text that the library does not have.
            ReviewStep::Done => is_away && review_text(note.text.as_deref()) == review_text(stored),
            ReviewStep::KeepBoth => false,
        };
        if let Some(newest) = notes.pop_if(is_not_stored) {
            let text = newest.text.as_deref();
            notes.retain(|older| {
                let mut after = older.clone();
                after.keep_later_save(text);
                newest.is_over(older) || after.review_step(text) == ReviewStep::KeepBoth
            });
            notes.push(newest);
            return notes;
        }
        let is_undecided = |(at, note): &(usize, &WaitingNote)| match note.review_step(stored) {
            ReviewStep::Done => false,
            ReviewStep::KeepBoth => true,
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

    /// `review` is an answer of the library, not of the offline copy.
    pub(crate) fn end_without_reply(
        &self,
        library: &LibraryId,
        book: BookId,
        review: Option<&str>,
    ) {
        let mut without_reply = self.without_reply.lock();
        if without_reply.is_empty() {
            return;
        }
        let mut in_library = self.entries();
        in_library.retain(|Entry { id, note }| {
            note.is_of(library, book, None)
                && note.review_step(review) == ReviewStep::Done
                && without_reply.remove(id)
        });
        let ids = in_library.into_iter().map(|entry| entry.id);
        self.ended.lock().extend(ids);
        self.drop_ended();
    }

    fn drop_ended(&self) {
        let ended = self.ended.lock();
        if ended.is_empty() {
            return;
        }
        if let Err(error) = self.update(|notes| notes.retain(|entry| !ended.contains(&entry.id))) {
            log::warn!("stored notes still wait in the file: {}", error.message);
        }
    }

    /// Call it before the save: the process can end between the two.
    pub(crate) fn keep_later_save(
        &self,
        library: &LibraryId,
        book: BookId,
        highlight: Option<&str>,
        text: Option<&str>,
    ) -> ApiResult<()> {
        self.drop_ended();
        let is_of = |note: &WaitingNote| note.is_of(library, book, highlight);
        // Not `read`: an ended entry that the file still has comes back at the next start.
        if !self.entries().iter().any(|entry| is_of(&entry.note)) {
            return Ok(());
        }
        self.update(|notes| {
            for entry in notes.iter_mut().filter(|entry| is_of(&entry.note)) {
                entry.note.keep_later_save(text);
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
        let mut entries = self.waiting_notes.entries();
        entries.retain(|entry| entry.note.library == *library);
        if entries.is_empty() {
            return false;
        }
        // A second store would put them below a later note of another computer.
        let ended = self.waiting_notes.ended.lock().clone();
        entries.retain(|entry| !ended.contains(&entry.id));
        let notes: Vec<_> = entries.iter().map(|entry| entry.note.clone()).collect();
        let ends = self.store_in_libraries(&notes).ends;
        for (entry, end) in entries.into_iter().zip(ends) {
            let ids = match end {
                NoteEnd::InLibrary | NoteEnd::BehindNewer => &self.waiting_notes.ended,
                NoteEnd::NoReply => &self.waiting_notes.without_reply,
                NoteEnd::Left => continue,
            };
            ids.lock().insert(entry.id);
        }
        self.waiting_notes.drop_ended();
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
        left.retain(|note| !in_file.iter().any(|kept| kept.is_same_entry(note)));
        left
    }

    pub(crate) fn store_in_libraries(&self, notes: &[WaitingNote]) -> StoredNotes {
        let mut notes = notes.to_vec();
        let mut ends = vec![NoteEnd::Left; notes.len()];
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
            let has_ended = ends[at] != NoteEnd::Left;
            if has_ended || away.contains(&note.library) || newer_waits.contains(&of_book) {
                continue;
            }
            let took = self.store_waiting_note(&note);
            let mut of_older = NoteEnd::InLibrary;
            if let Err(error) = &took {
                of_older = NoteEnd::BehindNewer;
                log::warn!("a typed note waits: {}", error.message);
                if error.kind == ErrorKind::Network {
                    away.insert(note.library.clone());
                }
                if note.highlight.is_none() && can_have_run(error, true) {
                    ends[at] = NoteEnd::NoReply;
                }
            } else {
                ends[at] = NoteEnd::InLibrary;
            }
            if note.highlight.is_some() {
                continue;
            }
            match took {
                Ok(Took::Nothing) => without_text.push(note),
                _ => {
                    for (older, end) in notes[..at].iter().zip(&mut ends) {
                        if *end == NoteEnd::Left && note.is_over(older) {
                            *end = of_older;
                        }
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
        for (note, end) in notes.into_iter().zip(&ends) {
            if waits(*end) {
                stored.left.push(note);
            }
        }
        stored.ends = ends;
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
