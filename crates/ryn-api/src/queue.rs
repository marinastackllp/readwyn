//! The changes that a Mac queues while the server of another Mac cannot be reached.
//!
//! The client keeps them in its queue file, and the flush sends each one with
//! [`crate::calls::OfflineCalls::send_queued`].

use serde::{Deserialize, Serialize};

use crate::{
    Annotation, BookId, Bookmark, HighlightChange, LibraryId, NewHighlight, ReadingPosition,
    ReadingStatus, Timestamp,
};

/// One change of the offline queue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum Queued {
    /// A page turn. `at` is the time of the page turn on the Mac that queued it: the server
    /// keeps a place or a progress that is newer. Each line of the queue has a time. A
    /// change that the client sends online has none: the server dates it.
    Position {
        library: LibraryId,
        book: BookId,
        position: ReadingPosition,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<Timestamp>,
    },
    /// A progress, with the time of the change as for [`Queued::Position`].
    Progress {
        library: LibraryId,
        book: BookId,
        percent: f32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<Timestamp>,
    },
    /// The reading status; `None` clears it. `at` is the time of the change as for
    /// [`Queued::Position`].
    Status {
        library: LibraryId,
        book: BookId,
        status: Option<ReadingStatus>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<Timestamp>,
    },
    Highlight {
        library: LibraryId,
        book: BookId,
        /// The ID that this Mac gave the highlight. The server gives its own.
        local_id: String,
        highlight: NewHighlight,
        /// The highlight as this Mac made it, with the local ID: the flush stores it on
        /// the server with that ID ([`crate::calls::NotebookCalls::restore_highlight`]), so
        /// a highlight that goes again is the same highlight.
        annotation: Box<Annotation>,
    },
    /// A change of a highlight: only the fields that the user changed. The fields of the
    /// change sit beside the others.
    Update {
        library: LibraryId,
        book: BookId,
        id: String,
        #[serde(flatten)]
        change: HighlightChange,
    },
    Delete {
        library: LibraryId,
        book: BookId,
        id: String,
    },
    /// A bookmark that this Mac made. The flush stores it on the server with its ID, so a
    /// bookmark that goes again is the same bookmark.
    Bookmark {
        library: LibraryId,
        book: BookId,
        bookmark: Bookmark,
    },
    BookmarkRemoved {
        library: LibraryId,
        book: BookId,
        id: String,
    },
    Word {
        term: String,
        library: LibraryId,
        book: BookId,
    },
    /// The close of the reading of a book on the server: before the first page that
    /// waits of a reading that went on without the server, and when that reading ends.
    /// The server writes the time read up to the drop of the connection, and the pages
    /// that wait add none (`docs/information/reader.md`, "Reading time").
    Close { library: LibraryId, book: BookId },
}

impl Queued {
    /// The library and the book of the change.
    pub fn book(&self) -> (&LibraryId, BookId) {
        match self {
            Queued::Position { library, book, .. }
            | Queued::Progress { library, book, .. }
            | Queued::Status { library, book, .. }
            | Queued::Highlight { library, book, .. }
            | Queued::Update { library, book, .. }
            | Queued::Delete { library, book, .. }
            | Queued::Bookmark { library, book, .. }
            | Queued::BookmarkRemoved { library, book, .. }
            | Queued::Word { library, book, .. }
            | Queued::Close { library, book } => (library, *book),
        }
    }

    /// The time of the change on the Mac that queued it: a page turn, a progress, or a
    /// status of a queue line. `None` for another change, and for a change that the client
    /// sends online.
    pub fn at(&self) -> Option<Timestamp> {
        match self {
            Queued::Position { at, .. }
            | Queued::Progress { at, .. }
            | Queued::Status { at, .. } => *at,
            _ => None,
        }
    }

    /// True if `other` is the same change, whatever the time of each one: a change that
    /// the client sent online without a time joins the queue with the time of the queue.
    pub fn same_change(&self, other: &Queued) -> bool {
        let undated = |change: &Queued| {
            let mut change = change.clone();
            if let Queued::Position { at, .. }
            | Queued::Progress { at, .. }
            | Queued::Status { at, .. } = &mut change
            {
                *at = None;
            }
            change
        };
        undated(self) == undated(other)
    }

    pub fn changes_highlights_or_bookmarks(&self) -> bool {
        matches!(
            self,
            Queued::Highlight { .. }
                | Queued::Update { .. }
                | Queued::Delete { .. }
                | Queued::Bookmark { .. }
                | Queued::BookmarkRemoved { .. }
        )
    }

    /// Applies the change to the highlights of its book, as the server does.
    pub fn apply_to_highlights(&self, annotations: &mut Vec<Annotation>) {
        match self {
            // A highlight whose answer was lost can be in the details already.
            Queued::Highlight { annotation, .. } => add_highlight(annotations, annotation),
            Queued::Update { id, change, .. } => {
                if let Some(a) = annotations.iter_mut().find(|a| a.id == *id) {
                    apply_change(a, change);
                }
            }
            Queued::Delete { id, .. } => annotations.retain(|a| a.id != *id),
            _ => {}
        }
    }

    /// Applies the change to the bookmarks of its book, as the server does.
    pub fn apply_to_bookmarks(&self, bookmarks: &mut Vec<Bookmark>) {
        match self {
            // A bookmark whose answer was lost replaces itself.
            Queued::Bookmark { bookmark, .. } => {
                bookmarks.retain(|m| m.id != bookmark.id);
                bookmarks.push(bookmark.clone());
            }
            Queued::BookmarkRemoved { id, .. } => bookmarks.retain(|m| m.id != *id),
            _ => {}
        }
    }
}

/// Adds `annotation` to the highlights of its book, as the server stores a highlight with
/// its ID: a highlight that is there already stays as it is.
pub fn add_highlight(annotations: &mut Vec<Annotation>, annotation: &Annotation) {
    if !annotations.iter().any(|a| a.id == annotation.id) {
        annotations.push(annotation.clone());
    }
}

/// Gives the highlight `a` the fields that `change` names, as the server does.
pub fn apply_change(a: &mut Annotation, change: &HighlightChange) {
    let (note, color) = change.applied(a.note.take(), a.color);
    a.note = crate::notebook::clean_note(note);
    a.color = color;
}
