use serde::{Deserialize, Serialize};

use crate::{
    Annotation, AnnotationKind, BookId, Bookmark, HighlightChange, LibraryId, NewHighlight,
    ReadingPosition, ReadingStatus, Timestamp,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum Queued {
    /// `at` is the time on the Mac that queued it: the server keeps a place that is newer. `None`
    /// for a change that the client sends online: the server dates it.
    Position {
        library: LibraryId,
        book: BookId,
        position: ReadingPosition,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<Timestamp>,
    },
    Progress {
        library: LibraryId,
        book: BookId,
        percent: f32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<Timestamp>,
    },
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
        local_id: String,
        highlight: NewHighlight,
        /// The flush stores it with the local ID, so a highlight that goes again is the same
        /// highlight.
        annotation: Box<Annotation>,
    },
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<Timestamp>,
    },
    Close {
        library: LibraryId,
        book: BookId,
    },
}

impl Queued {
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

    pub fn at(&self) -> Option<Timestamp> {
        match self {
            Queued::Position { at, .. }
            | Queued::Progress { at, .. }
            | Queued::Status { at, .. }
            | Queued::Word { at, .. } => *at,
            _ => None,
        }
    }

    pub fn same_change(&self, other: &Queued) -> bool {
        let undated = |change: &Queued| {
            let mut change = change.clone();
            if let Queued::Position { at, .. }
            | Queued::Progress { at, .. }
            | Queued::Status { at, .. }
            | Queued::Word { at, .. } = &mut change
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

    pub fn apply_to_highlights(&self, annotations: &mut Vec<Annotation>) {
        match self {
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

    pub fn apply_to_bookmarks(&self, bookmarks: &mut Vec<Bookmark>) {
        match self {
            Queued::Bookmark { bookmark, .. } => {
                bookmarks.retain(|m| m.id != bookmark.id);
                bookmarks.push(bookmark.clone());
            }
            Queued::BookmarkRemoved { id, .. } => bookmarks.retain(|m| m.id != *id),
            _ => {}
        }
    }
}

pub fn add_highlight(annotations: &mut Vec<Annotation>, annotation: &Annotation) {
    if !annotations.iter().any(|a| a.id == annotation.id) {
        annotations.push(annotation.clone());
    }
}

pub fn apply_change(a: &mut Annotation, change: &HighlightChange) {
    let (note, color) = change.applied(a.note.take(), a.color);
    a.note = crate::notebook::clean_note(note);
    a.kind = AnnotationKind::of_note(a.note.as_deref());
    a.color = color;
}

#[cfg(test)]
#[path = "queue_kind_of_a_changed_note_tests.rs"]
mod kind_of_a_changed_note_tests;
