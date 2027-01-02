use ryn_api::{Annotation, BookDetail, BookId, WaitingNote};

use super::state::{BookState, BookTarget, NoteEdit};
use crate::state::{Screen, ViewState};

#[derive(Debug, Clone, PartialEq)]
pub struct HighlightsDialog {
    pub book: BookId,
    pub title: String,
    pub authors: Vec<String>,
    pub annotations: Vec<Annotation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnotationsRequest {
    pub target: BookTarget,
    pub seq: u64,
    /// In the time of `BookState::detail_writes`.
    pub began: u64,
}

/// The window can show another book or library when the store ends, so the note keeps its `target`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedNote {
    pub target: BookTarget,
    pub id: String,
    pub text: String,
}

impl TypedNote {
    pub fn edit(&self) -> NoteEdit {
        NoteEdit::note(self.id.clone(), self.text.clone())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnnotationsReloaded {
    pub rebuild: bool,
    pub notebook_books: bool,
    /// For each annotation of the rebuilt dialog, its index before the reload.
    pub kept: Vec<Option<usize>>,
}

pub fn kept_indices(old: &[Annotation], new: &[Annotation]) -> Vec<Option<usize>> {
    new.iter()
        .map(|annotation| old.iter().position(|o| o.id == annotation.id))
        .collect()
}

pub fn moved_index(kept: &[Option<usize>], old: Option<usize>) -> Option<usize> {
    let old = old?;
    kept.iter().position(|k| *k == Some(old))
}

impl HighlightsDialog {
    pub fn of(detail: &BookDetail) -> Self {
        Self {
            book: detail.row.id,
            title: detail.row.title.clone(),
            authors: detail.row.authors.clone(),
            annotations: detail.annotations.clone(),
        }
    }

    pub fn take_row(&mut self, detail: &BookDetail) {
        self.title.clone_from(&detail.row.title);
        self.authors.clone_from(&detail.row.authors);
    }
}

impl BookState {
    pub fn highlights_book(&self) -> Option<BookId> {
        self.highlights.as_ref().map(|d| d.book)
    }

    pub fn dialog_annotation(&self, index: usize) -> Option<&Annotation> {
        self.highlights.as_ref()?.annotations.get(index)
    }

    pub fn loaded_annotations(&self, book: BookId) -> Option<&[Annotation]> {
        self.highlights
            .as_ref()
            .filter(|d| d.book == book)
            .map(|d| d.annotations.as_slice())
    }

    pub fn drop_highlights(&mut self) {
        self.highlights = None;
    }

    pub fn drop_highlights_of_other(&mut self, book: BookId) -> bool {
        if self.highlights.as_ref().is_some_and(|d| d.book != book) {
            self.highlights = None;
            return true;
        }
        false
    }

    pub fn dialog_index_of(&self, id: &str) -> Option<usize> {
        self.highlights
            .as_ref()?
            .annotations
            .iter()
            .position(|a| a.id == id)
    }

    pub fn note_edit(&self, index: usize, text: String) -> Option<NoteEdit> {
        let annotation = self.dialog_annotation(index)?;
        Some(NoteEdit::note(annotation.id.clone(), text))
    }
}

impl ViewState {
    pub fn build_highlights(&mut self, detail: &BookDetail) -> Vec<Option<usize>> {
        let shown = self.book.highlights_book();
        let kept = match &self.book.highlights {
            Some(dialog) if dialog.book == detail.row.id => {
                kept_indices(&dialog.annotations, &detail.annotations)
            }
            _ => vec![None; detail.annotations.len()],
        };
        self.show_highlights_of(shown, detail.row.id);
        self.book.highlights = Some(HighlightsDialog::of(detail));
        kept
    }

    /// `None` while the Notebook loads another book than the one whose highlights it has.
    pub fn shown_highlights(&self) -> Option<&HighlightsDialog> {
        let dialog = self.book.highlights.as_ref()?;
        (self.screen != Screen::Notebook || self.notebook.book == Some(dialog.book))
            .then_some(dialog)
    }

    pub fn highlight_target(&self) -> Option<BookTarget> {
        Some(BookTarget {
            library: self.library.current.clone()?,
            book: self.book.highlights_book()?,
        })
    }

    /// `opened` is `None` if the editor opened with a typed text that was not stored. After a "Save
    /// note" of this editor (`saved`), the shown note can be older than the stored one.
    pub fn typed_note(
        &self,
        index: usize,
        opened: Option<&str>,
        saved: bool,
        text: String,
    ) -> Option<TypedNote> {
        let annotation = self.book.dialog_annotation(index)?;
        let same = |other: Option<&str>| other == Some(text.as_str());
        let unchanged = !saved && (same(opened) || same(annotation.note.as_deref()));
        if text.trim().is_empty() || unchanged {
            return None;
        }
        Some(TypedNote {
            target: self.highlight_target()?,
            id: annotation.id.clone(),
            text,
        })
    }

    /// A shown note that the user did not replace stays: it can be newer than the stored one.
    pub fn show_stored_note(&mut self, stored: &WaitingNote) {
        let is_shown = self.library.current.as_ref() == Some(&stored.library)
            && self.server.computer() == stored.computer;
        if !is_shown {
            return;
        }
        let shown = self.book.highlights.iter_mut();
        let shown = shown.map(|dialog| (dialog.book, &mut dialog.annotations));
        let details = [&mut self.book.detail, &mut self.notebook.detail];
        let details = details.into_iter().flatten();
        let details = details.map(|detail| (detail.row.id, &mut detail.annotations));
        let of_book = shown
            .chain(details)
            .filter(|(book, _)| *book == stored.book);
        for annotation in of_book.flat_map(|(_, annotations)| annotations) {
            if stored.highlight.as_ref() == Some(&annotation.id)
                && stored.replaces.contains(&annotation.note)
            {
                annotation.note.clone_from(&stored.text);
            }
        }
    }

    /// The backend can have read the book for an earlier request before the change, so the replies
    /// to those requests are stale.
    pub fn annotations_request(&mut self) -> Option<AnnotationsRequest> {
        let target = self.highlight_target()?;
        self.book.highlights_changed(target.book);
        self.notebook.highlights_changed(target.book);
        Some(AnnotationsRequest {
            target,
            seq: self.book.reloads_asked.ask(),
            began: self.book.detail_writes.now(),
        })
    }

    /// Book IDs belong to one library: after a switch, the ID of a late reply can be that of
    /// another book.
    pub fn apply_reloaded_annotations(
        &mut self,
        detail: BookDetail,
        asked: &AnnotationsRequest,
    ) -> AnnotationsReloaded {
        if !self.book.reloads_asked.is_latest(asked.seq)
            || self.library.current.as_ref() != Some(&asked.target.library)
        {
            return AnnotationsReloaded::default();
        }
        let book = asked.target.book;
        let mut kept = Vec::new();
        let rebuild = match self.book.highlights.as_mut().filter(|d| d.book == book) {
            Some(dialog) => {
                kept = kept_indices(&dialog.annotations, &detail.annotations);
                dialog.annotations.clone_from(&detail.annotations);
                dialog.take_row(&detail);
                true
            }
            None => false,
        };
        self.book.detail_loaded = self.book.detail_loaded.min(asked.began);
        let notebook_books = self.apply_annotations(detail, book);
        AnnotationsReloaded {
            rebuild,
            notebook_books,
            kept,
        }
    }
}

#[cfg(test)]
#[path = "dialog_reload_after_switch_tests.rs"]
mod reload_after_switch_tests;
#[cfg(test)]
#[path = "dialog_tests.rs"]
mod tests;
