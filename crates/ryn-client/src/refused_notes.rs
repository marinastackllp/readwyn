//! The typed notes that the library of another computer refused, for example because the book is gone
//! there. They wait in a file of this computer, and go to the library again when it can take them.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::calls::*;
use ryn_api::notebook::clean_note;
use ryn_api::{
    Annotation, ApiResult, BookDetail, BookId, BookQuery, Filter, HighlightChange, Level,
    LibraryId, LinkState, NewHighlight, Queued, RefusedNote, book_rows,
};
use serde::{Deserialize, Serialize};

use crate::chosen_server;
use crate::client::Client;
use crate::list_file::ListFile;
use crate::offline::{Offline, epub_hashes, refuses};
use crate::wired::Wired;

#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    #[serde(flatten)]
    note: RefusedNote,
    /// The hashes of the EPUBs: a book that somebody adds again has a new ID.
    epubs: Vec<String>,
    changes: Vec<Marked>,
}

/// The mark is the one of the queue, so a library that has the change does not apply it again.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Marked {
    pub(crate) mark: String,
    pub(crate) change: Queued,
}

impl Entry {
    fn is_of(&self, of: &Entry) -> bool {
        (&self.note.server_id, &self.note.library, self.note.book)
            == (&of.note.server_id, &of.note.library, of.note.book)
            && self.highlight_id() == of.highlight_id()
    }

    fn highlight_id(&self) -> Option<&str> {
        self.changes.first().and_then(|first| match &first.change {
            Queued::Highlight { local_id: id, .. }
            | Queued::Update { id, .. }
            | Queued::Delete { id, .. } => Some(id.as_str()),
            _ => None,
        })
    }

    fn has(&self, mark: &str) -> bool {
        self.changes.iter().any(|change| change.mark == mark)
    }

    /// The user typed the note of `change` over this one.
    fn is_under(&self, change: &HighlightChange) -> bool {
        change.note.is_none()
            || self.note.text.is_empty()
            || change.replaces.contains(&Some(self.note.text.clone()))
    }

    fn is_replaced_by(&self, taken: &Queued) -> bool {
        let Queued::Update { id, change, .. } = taken else {
            return false;
        };
        taken.book() == (&self.note.library, self.note.book)
            && self.highlight_id() == Some(id)
            && change.replaces.contains(&Some(self.note.text.clone()))
    }

    fn set(&mut self, change: &HighlightChange) {
        if let Some(text) = &change.note {
            self.note.text = clean_note(text.clone()).unwrap_or_default();
        }
        if let Some(highlight) = &mut self.note.highlight {
            highlight.note = Some(self.note.text.clone());
            highlight.color = change.color.unwrap_or(highlight.color);
        }
    }

    fn add(&mut self, later: Entry, change: &HighlightChange) {
        self.set(change);
        self.changes.extend(later.changes);
        // The user can end only the text that the window shows.
        self.note.id = later.note.id;
    }
}

fn types_a_text(change: &Queued) -> bool {
    let note = match change {
        Queued::Highlight { annotation, .. } => annotation.note.clone(),
        Queued::Update { change, .. } => change.note.clone().flatten(),
        _ => None,
    };
    clean_note(note).is_some()
}

/// Gives the marks of the changes that are in an entry.
fn add_refused(entries: &mut Vec<Entry>, refused: Vec<Entry>) -> HashSet<String> {
    for mut new in refused {
        let Some(Marked { mark, change }) = new.changes.first().cloned() else {
            continue;
        };
        if entries.iter().any(|entry| entry.has(&mark)) {
            continue;
        }
        match change {
            Queued::Delete { .. } => entries.retain(|entry| !entry.is_of(&new)),
            Queued::Update { change, .. } => {
                let mut older = entries.iter_mut().rev();
                match older.find(|entry| entry.is_of(&new) && entry.is_under(&change)) {
                    Some(entry) => entry.add(new, &change),
                    None => {
                        new.set(&change);
                        entries.push(new);
                    }
                }
            }
            _ => entries.push(new),
        }
    }
    entries.retain(|entry| !entry.note.text.is_empty());
    let changes = entries.iter().flat_map(|entry| &entry.changes);
    changes.map(|change| change.mark.clone()).collect()
}

/// What the last try saw. A second try waits for a change of it.
#[derive(PartialEq)]
struct Tried {
    ids: Vec<String>,
    versions: BTreeMap<LibraryId, Option<u64>>,
}

pub(crate) struct RefusedNotes {
    file: ListFile,
    tried: Mutex<Option<Tried>>,
}

impl RefusedNotes {
    pub(crate) fn new(app_support: &Path) -> Self {
        Self {
            file: ListFile(app_support.join("refused-notes.json")),
            tried: Mutex::default(),
        }
    }

    pub(crate) fn read(&self) -> ApiResult<Vec<RefusedNote>> {
        let entries = self.file.read::<Entry>()?;
        Ok(entries.into_iter().map(|entry| entry.note).collect())
    }

    pub(crate) fn end(&self, ids: &[String]) -> ApiResult<()> {
        self.file
            .update(|entries: &mut Vec<Entry>| entries.retain(|e| !ids.contains(&e.note.id)))
    }
}

impl Client {
    pub(crate) fn copy_of(&self, library: &LibraryId, book: BookId) -> Option<BookDetail> {
        self.offline
            .detail(library, book)
            .or_else(|| self.offline.copy_detail(library, book))
    }

    /// Call it in the place of `wired`. `false`: the app shows another computer now, and the next
    /// connection to this one does it.
    pub(crate) fn keep_refused_notes(&self, wired: &Arc<Wired>) -> ApiResult<bool> {
        let Some(computer) = self.computer_of(wired) else {
            return Ok(false);
        };
        self.offline.settle_refused(|refused| {
            let refused = refused.into_iter();
            let refused = refused.filter_map(|change| self.refused_entry(change, &computer));
            let refused: Vec<Entry> = refused.collect();
            let mut in_notes = HashSet::new();
            if !refused.is_empty() {
                self.refused_notes
                    .file
                    .update(|entries| in_notes = add_refused(entries, refused))?;
            }
            Ok(in_notes)
        })?;
        self.end_replaced_notes(wired)?;
        Ok(true)
    }

    /// The user typed over a refused note, and the library took the new text.
    pub(crate) fn end_replaced_notes(&self, wired: &Arc<Wired>) -> ApiResult<()> {
        let Some((server_id, _)) = self.computer_of(wired) else {
            return Ok(());
        };
        self.offline.sent_notes.settle_taken(|taken| {
            let replaced = |entry: &Entry| {
                let of_server = entry.note.server_id == server_id;
                of_server && taken.iter().any(|change| entry.is_replaced_by(change))
            };
            let entries: Vec<Entry> = self.refused_notes.file.read()?;
            let ids = entries.into_iter().filter(replaced);
            let ids: Vec<String> = ids.map(|entry| entry.note.id).collect();
            if ids.is_empty() {
                return Ok(());
            }
            self.refused_notes.end(&ids)
        })
    }

    /// `None`: the change is not one of a highlight.
    fn refused_entry(&self, refused: Marked, computer: &(String, String)) -> Option<Entry> {
        let (library, book) = refused.change.book();
        let copy = self.copy_of(library, book);
        let highlight = match &refused.change {
            Queued::Highlight { annotation, .. } => Some(annotation.as_ref().clone()),
            Queued::Update { id, .. } => copy
                .as_ref()
                .and_then(|copy| copy.annotations.iter().find(|a| a.id == *id).cloned()),
            Queued::Delete { .. } => None,
            _ => return None,
        };
        let text = highlight
            .as_ref()
            .filter(|_| matches!(refused.change, Queued::Highlight { .. }))
            .and_then(|highlight| clean_note(highlight.note.clone()))
            .unwrap_or_default();
        Some(Entry {
            note: RefusedNote {
                id: Offline::new_mark(),
                server_id: computer.0.clone(),
                server_name: computer.1.clone(),
                library: library.clone(),
                book,
                title: copy.as_ref().map(|copy| copy.row.title.clone()),
                text,
                highlight,
            },
            epubs: copy.map_or_else(Vec::new, |copy| epubs_of(&copy)),
            changes: vec![refused],
        })
    }

    /// It tries again only after a change of the library or of the level: most refused notes stay
    /// refused.
    pub(crate) fn send_refused_notes(&self) -> ApiResult<()> {
        let place = self.place();
        let Some(wired) = place.wired.clone() else {
            return Ok(());
        };
        let Some((server_id, _)) = self.computer_of(&wired) else {
            return Ok(());
        };
        let mut entries: Vec<Entry> = self.refused_notes.file.read()?;
        entries.retain(|entry| entry.note.server_id == server_id);
        let can_change = self.change_state_of(&wired, |state| {
            state.state == LinkState::Connected && state.level > Some(Level::Guest)
        });
        if entries.is_empty() || can_change != Some(true) {
            *self.refused_notes.tried.lock() = None;
            return Ok(());
        }
        let now = Tried {
            ids: entries.iter().map(|entry| entry.note.id.clone()).collect(),
            versions: (entries.iter().map(|entry| &entry.note.library))
                .map(|library| (library.clone(), wired.version(Some(library)).ok()))
                .collect(),
        };
        if self.refused_notes.tried.lock().as_ref() == Some(&now) {
            return Ok(());
        }
        chosen_server::with_place(place, || -> ApiResult<()> {
            for entry in &entries {
                if self.send_refused_note(&wired, entry)? {
                    self.refused_notes
                        .end(std::slice::from_ref(&entry.note.id))?;
                }
            }
            Ok(())
        })?;
        *self.refused_notes.tried.lock() = Some(now);
        Ok(())
    }

    /// `false`: the library refuses the note still.
    fn send_refused_note(&self, wired: &Arc<Wired>, entry: &Entry) -> ApiResult<bool> {
        let mut took = false;
        for Marked { mark, change } in &entry.changes {
            let sent = self.took_again(wired, mark, change)?;
            if types_a_text(change) {
                took = sent;
            }
        }
        if took {
            return Ok(true);
        }
        let Some(highlight) = &entry.note.highlight else {
            return Ok(false);
        };
        for book in self.same_books(wired, entry)? {
            if self.put_refused_note(wired, entry, highlight, book)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn took_again(&self, wired: &Arc<Wired>, mark: &str, change: &Queued) -> ApiResult<bool> {
        match self.offline.send_again(wired.as_ref(), mark, change) {
            Ok(()) => Ok(true),
            Err(error) if refuses(&error) => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// The put changes nothing if the book has the highlight, for example from another refused note
    /// of it: the update then joins the two texts.
    fn put_refused_note(
        &self,
        wired: &Arc<Wired>,
        entry: &Entry,
        highlight: &Annotation,
        book: BookId,
    ) -> ApiResult<bool> {
        let RefusedNote {
            id, library, text, ..
        } = &entry.note;
        let place = highlight.anchor.clone().unwrap_or_default();
        let put = Queued::Highlight {
            library: library.clone(),
            book,
            local_id: highlight.id.clone(),
            highlight: NewHighlight {
                chapter: highlight.chapter_index.unwrap_or_default(),
                start: place.start,
                end: place.end,
                color: highlight.color,
                note: Some(text.clone()),
            },
            annotation: Box::new(highlight.clone()),
        };
        let update = Queued::Update {
            library: library.clone(),
            book,
            id: highlight.id.clone(),
            change: HighlightChange::note(Some(text.clone())),
        };
        Ok(
            self.took_again(wired, &format!("{id}-{}-put", book.0), &put)?
                && self.took_again(wired, &format!("{id}-{}", book.0), &update)?,
        )
    }

    /// The book of the note, then each book with the same EPUB: somebody can have added the file
    /// again.
    fn same_books(&self, wired: &Arc<Wired>, entry: &Entry) -> ApiResult<Vec<BookId>> {
        let RefusedNote { library, book, .. } = &entry.note;
        let mut books = vec![*book];
        let Some(title) = &entry.note.title else {
            return Ok(books);
        };
        let query = BookQuery {
            filter: Filter {
                text: Some(title.clone()),
                ..Filter::default()
            },
            ..BookQuery::default()
        };
        let rows = match wired.list_books(library, &query) {
            Err(error) if refuses(&error) => return Ok(books),
            rows => rows?,
        };
        for row in book_rows(&rows).filter(|row| row.title == *title && row.id != *book) {
            let epubs = match wired.book(library, row.id) {
                Err(error) if refuses(&error) => continue,
                detail => epubs_of(&detail?),
            };
            if epubs.iter().any(|epub| entry.epubs.contains(epub)) {
                books.push(row.id);
            }
        }
        Ok(books)
    }
}

fn epubs_of(detail: &BookDetail) -> Vec<String> {
    let hashes = epub_hashes(&detail.files).into_iter();
    hashes.map(str::to_owned).collect()
}
