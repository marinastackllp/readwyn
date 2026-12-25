//! The typed notes that the app could not store before its end. They wait in a file of the app
//! folder, and their library gets them before the UI gets a page of that library: a page never
//! shows a note from before such a store.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use ryn_api::calls::*;
use ryn_api::fault::io_error;
use ryn_api::{ApiError, ApiResult, ErrorKind, LibraryId, Timestamp, WaitingNote};
use ryn_core::config::{set_aside, write_if_changed};

use crate::client::Client;

pub(crate) struct WaitingNotes {
    file: PathBuf,
    /// The libraries of which the UI has a page. Held while notes go to a library.
    shown: Mutex<HashSet<LibraryId>>,
}

fn parse(bytes: &[u8]) -> serde_json::Result<Vec<WaitingNote>> {
    serde_json::from_slice(bytes)
}

impl WaitingNotes {
    pub(crate) fn new(app_support: &Path) -> Self {
        Self {
            file: app_support.join("waiting-notes.json"),
            shown: Mutex::default(),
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

    pub(crate) fn change(&self, add: &[WaitingNote], remove: &[WaitingNote]) -> ApiResult<()> {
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
        notes.retain(|note| !remove.contains(note));
        for note in add {
            if !notes.contains(note) {
                notes.push(note.clone());
            }
        }
        if notes == old {
            return Ok(());
        }
        let json =
            serde_json::to_vec(&notes).map_err(|error| ApiError::other(error.to_string()))?;
        write_if_changed(&self.file, &json).map(|_| ())
    }
}

impl Client {
    pub(crate) fn after_waiting_notes<T>(
        &self,
        library: &LibraryId,
        page: impl FnOnce() -> ApiResult<T>,
    ) -> ApiResult<T> {
        let mut shown = self.waiting_notes.shown.lock();
        if shown.contains(library) || !self.store_notes_of(library) {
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
        let left = self.store_in_libraries(&notes);
        notes.retain(|note| !left.contains(note));
        if let Err(error) = self.waiting_notes.change(&[], &notes) {
            log::warn!("stored notes still wait in the file: {}", error.message);
        }
        true
    }

    pub(crate) fn end_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        let mut shown = self.waiting_notes.shown.lock();
        let mut left = self.store_in_libraries(notes);
        let stored: Vec<_> = notes
            .iter()
            .filter(|n| !left.contains(n))
            .cloned()
            .collect();
        if let Err(error) = self.waiting_notes.change(&left, &stored) {
            log::warn!("the notes that wait are not in the file: {}", error.message);
        }
        // The app can go on without a window: the next window gives the library the notes first.
        for note in &left {
            shown.remove(&note.library);
        }
        let in_file = self.waiting_notes.read();
        left.retain(|note| !in_file.contains(note));
        left
    }

    /// Gives the notes that still wait.
    fn store_in_libraries(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        let mut away = HashSet::new();
        let mut left = Vec::new();
        for note in notes {
            // Each call to a computer that is away waits some seconds.
            if !away.contains(&note.library) {
                let Err(error) = self.store_waiting_note(note) else {
                    continue;
                };
                log::warn!("a typed note waits: {}", error.message);
                if error.kind == ErrorKind::Network {
                    away.insert(note.library.clone());
                }
            }
            left.push(note.clone());
        }
        left
    }

    fn store_waiting_note(&self, note: &WaitingNote) -> ApiResult<()> {
        let (library, book) = (&note.library, note.book);
        // A queued change of the same highlight is newer than the note of the other computer.
        let detail = match self.queue_sent() {
            Ok(()) => self.read_book(library, book)?,
            Err(error) => self.offline.detail_with_queue(library, book).ok_or(error)?,
        };
        let mut highlights = detail.annotations.into_iter();
        let Some(highlight) = highlights.find(|a| a.id == note.highlight) else {
            // Not UI text: only the log shows it.
            return Err(ApiError::not_found("the highlight is gone"));
        };
        match note.change_of(highlight.note.as_deref()) {
            Some(change) => self.update_highlight(library, book, &note.highlight, &change),
            None => Ok(()),
        }
    }
}
