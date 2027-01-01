use serde::{Deserialize, Serialize};

use crate::notebook::annotation_copy_text;
use crate::{Annotation, BookId, LibraryId};

/// A typed note that the library of another computer refused. It stays on this computer until the
/// user copies or closes it, or until the library takes it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RefusedNote {
    pub id: String,
    pub server_id: String,
    pub server_name: String,
    pub library: LibraryId,
    pub book: BookId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub text: String,
    /// The highlight with the typed note. `None`: this computer has no copy of the highlight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highlight: Option<Annotation>,
}

impl RefusedNote {
    fn copy_text(&self) -> String {
        match &self.highlight {
            Some(highlight) => annotation_copy_text(highlight),
            None => self.text.clone(),
        }
    }
}

/// One note as "Copy" of a highlight gives it. More notes come below the titles of their books.
pub fn refused_notes_copy_text(notes: &[RefusedNote]) -> String {
    if let [note] = notes {
        return note.copy_text();
    }
    let mut parts = Vec::new();
    let mut last = None;
    for note in notes {
        let book = Some((&note.library, note.book));
        if book != last {
            parts.extend(note.title.clone());
            last = book;
        }
        parts.push(note.copy_text());
    }
    parts.join("\n\n")
}

#[cfg(test)]
#[path = "refused_note_tests.rs"]
mod tests;
