use std::collections::HashSet;

use ryn_api::{RefusedNote, refused_notes_copy_text};

/// The typed notes that another computer refused. Their message is apart from `Notices`, where the
/// next message takes the place of the last one.
#[derive(Debug, Clone, Default)]
pub struct RefusedNotes {
    notes: Vec<RefusedNote>,
    /// A poll that began before the end still has these notes.
    ending: HashSet<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RefusedNotesShown {
    pub message: String,
    /// Each note without its line breaks.
    pub texts: Vec<String>,
    pub copy: String,
    pub ids: Vec<String>,
}

impl RefusedNotes {
    pub fn apply_polled(&mut self, mut notes: Vec<RefusedNote>) -> bool {
        self.ending
            .retain(|id| notes.iter().any(|note| note.id == *id));
        notes.retain(|note| !self.ending.contains(&note.id));
        let is_new = notes != self.notes;
        self.notes = notes;
        is_new
    }

    /// The notes of one computer at a time: the message names it.
    pub fn shown(&self) -> Option<RefusedNotesShown> {
        let first = self.notes.first()?;
        let of_one = |note: &&RefusedNote| note.server_id == first.server_id;
        let notes: Vec<RefusedNote> = self.notes.iter().filter(of_one).cloned().collect();
        let name = first.server_name.as_str();
        let message = match (&first.title, notes.len()) {
            (Some(title), 1) => {
                ryn_text::text!("server-note-refused", name = name, title = title.as_str())
            }
            (_, count) => ryn_text::text!("server-notes-refused", name = name, count = count),
        };
        let on_one_line = |note: &RefusedNote| {
            let words: Vec<&str> = note.text.split_whitespace().collect();
            words.join(" ")
        };
        Some(RefusedNotesShown {
            message,
            texts: notes.iter().map(on_one_line).collect(),
            copy: refused_notes_copy_text(&notes),
            ids: notes.iter().map(|note| note.id.clone()).collect(),
        })
    }

    pub fn begin_end(&mut self, ids: &[String]) {
        self.notes.retain(|note| !ids.contains(&note.id));
        self.ending.extend(ids.iter().cloned());
    }

    /// The disk still has the notes: the next poll shows them again.
    pub fn end_failed(&mut self, ids: &[String]) {
        self.ending.retain(|id| !ids.contains(id));
    }
}

#[cfg(test)]
#[path = "refused_notes_tests.rs"]
mod tests;
