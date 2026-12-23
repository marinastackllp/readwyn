//! The highlights dialog: the highlights and notes of one book, in the Highlights tab of
//! the book screen (`BookHighlights.dc.html`) and in the Notebook. The front end keeps
//! only the text inputs of the annotations, by their index in the list.

use ryn_api::{Annotation, BookDetail, BookId};

use super::state::{BookState, BookTarget, NoteEdit};
use crate::state::{Screen, ViewState};

/// The book of the highlights dialog, and its annotations in their order.
#[derive(Debug, Clone, PartialEq)]
pub struct HighlightsDialog {
    pub book: BookId,
    pub title: String,
    pub authors: Vec<String>,
    pub annotations: Vec<Annotation>,
}

/// What [`super::actions::reload_annotations`] needs. `seq` numbers the request: a reply
/// to an older reload is stale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnotationsRequest {
    pub target: BookTarget,
    pub seq: u64,
}

/// A note that the user typed in the note editor of a highlight and did not save: the text
/// goes to the library when the highlights go for a cause that is no Cancel and no Escape in
/// the editor ([`ViewState::typed_note`]). `target` is the book of the highlight `id`: the
/// window can show another book, or another library, when the store ends.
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

/// The typed notes that the library did not store, for example because the disk is full or
/// the other Mac cannot be reached. A text stays here until its highlight shows again: the
/// note editor then opens with it.
#[derive(Debug, Clone, Default)]
pub struct UnstoredNotes(Vec<TypedNote>);

impl UnstoredNotes {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Keeps `note` in the place of an older text of its highlight.
    pub fn keep(&mut self, note: TypedNote) {
        self.take(&note.target, &note.id);
        self.0.push(note);
    }

    /// Takes the text of the highlight `id` of the book `target` out, if there is one.
    pub fn take(&mut self, target: &BookTarget, id: &str) -> Option<String> {
        let at = self
            .0
            .iter()
            .position(|note| note.target == *target && note.id == id)?;
        Some(self.0.remove(at).text)
    }
}

/// What the front end does after [`ViewState::apply_reloaded_annotations`], in the order
/// of the fields. A stale reply gives the default: nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnnotationsReloaded {
    /// The dialog shows the reloaded book: the front end builds the inputs of its
    /// annotations again.
    pub rebuild: bool,
    /// The Notebook shows the book: the front end reloads the books of the Notebook.
    pub notebook_books: bool,
    /// For each annotation of the rebuilt dialog, its index before the reload, if it was
    /// there ([`kept_indices`]). The front end keeps the open note editor, the open
    /// context, and the hover of a kept annotation.
    pub kept: Vec<Option<usize>>,
}

/// For each annotation of `new`, the index of the annotation with the same id in `old`.
pub fn kept_indices(old: &[Annotation], new: &[Annotation]) -> Vec<Option<usize>> {
    new.iter()
        .map(|annotation| old.iter().position(|o| o.id == annotation.id))
        .collect()
}

/// The new index of the annotation at `old`, after a rebuild that gave `kept`.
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

    /// The title and the authors of a newer load of the book.
    pub fn take_row(&mut self, detail: &BookDetail) {
        self.title.clone_from(&detail.row.title);
        self.authors.clone_from(&detail.row.authors);
    }
}

impl BookState {
    /// The book of the highlights dialog, if it is open.
    pub fn highlights_book(&self) -> Option<BookId> {
        self.highlights.as_ref().map(|d| d.book)
    }

    /// Annotation `index` of the highlights dialog.
    pub fn dialog_annotation(&self, index: usize) -> Option<&Annotation> {
        self.highlights.as_ref()?.annotations.get(index)
    }

    /// The annotations of the highlights dialog, if it shows `book`.
    pub fn loaded_annotations(&self, book: BookId) -> Option<&[Annotation]> {
        self.highlights
            .as_ref()
            .filter(|d| d.book == book)
            .map(|d| d.annotations.as_slice())
    }

    /// The highlights dialog closes.
    pub fn drop_highlights(&mut self) {
        self.highlights = None;
    }

    /// `book` is selected: the highlights dialog of another book closes. Returns true if
    /// it closed.
    pub fn drop_highlights_of_other(&mut self, book: BookId) -> bool {
        if self.highlights.as_ref().is_some_and(|d| d.book != book) {
            self.highlights = None;
            return true;
        }
        false
    }

    /// The index of the annotation `id` in the highlights dialog.
    pub fn dialog_index_of(&self, id: &str) -> Option<usize> {
        self.highlights
            .as_ref()?
            .annotations
            .iter()
            .position(|a| a.id == id)
    }

    /// The edit of the note of annotation `index` to `text`.
    pub fn note_edit(&self, index: usize, text: String) -> Option<NoteEdit> {
        let annotation = self.dialog_annotation(index)?;
        Some(NoteEdit::note(annotation.id.clone(), text))
    }
}

// These methods span the book component and another component.
impl ViewState {
    /// The highlights of `detail` show in the dialog. The front end then builds the text
    /// inputs of its annotations. Returns, for each annotation, its index in the dialog
    /// before, if the dialog showed the same book ([`AnnotationsReloaded::kept`]).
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

    /// The highlights that the screen shows. The Notebook shows no highlights of another book
    /// than the one that its header names, for example while that book loads.
    pub fn shown_highlights(&self) -> Option<&HighlightsDialog> {
        let dialog = self.book.highlights.as_ref()?;
        (self.screen != Screen::Notebook || self.notebook.book == Some(dialog.book))
            .then_some(dialog)
    }

    /// The current library and the book of the highlights dialog: the target of the
    /// actions of the dialog, and of the reload of its annotations.
    pub fn highlight_target(&self) -> Option<BookTarget> {
        Some(BookTarget {
            library: self.library.current.clone()?,
            book: self.book.highlights_book()?,
        })
    }

    /// The note to store if the highlights go while the note editor of annotation `index`
    /// holds `text`. `opened` is the text that the editor opened with, or `None` if that was
    /// a typed text that was not stored. `None` if the user did not change `opened`: a reload
    /// can bring a newer note below the open editor, and its older text does not replace that
    /// note. `None` also for a text that is the note already, and for an empty text: only
    /// Return and "Save note" remove a note, as in the reader
    /// (`ReaderMarks::leave_popover`).
    pub fn typed_note(
        &self,
        index: usize,
        opened: Option<&str>,
        text: String,
    ) -> Option<TypedNote> {
        let annotation = self.book.dialog_annotation(index)?;
        let same = |other: Option<&str>| other == Some(text.as_str());
        if text.trim().is_empty() || same(opened) || same(annotation.note.as_deref()) {
            return None;
        }
        Some(TypedNote {
            target: self.highlight_target()?,
            id: annotation.id.clone(),
            text,
        })
    }

    /// The request of [`super::actions::reload_annotations`] for the book of the dialog,
    /// after a change of its highlights. It makes the replies of the earlier reloads
    /// stale, and the highlights in the replies of the loads and of the selections of the
    /// Notebook that were asked before it: the backend can have read the book before the
    /// change.
    pub fn annotations_request(&mut self) -> Option<AnnotationsRequest> {
        let target = self.highlight_target()?;
        self.book.highlights_changed(target.book);
        self.notebook.highlights_changed(target.book);
        Some(AnnotationsRequest {
            target,
            seq: self.book.reloads_asked.ask(),
        })
    }

    /// Takes the reply of [`super::actions::reload_annotations`]. A reply to an older
    /// reload changes nothing, and so does a reply of the library before a switch: book IDs
    /// belong to one library, so its book can have the ID of another book that shows now.
    /// A reply for a book that the dialog does not show changes only the stored details.
    /// The dialog takes the new title and authors too.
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
