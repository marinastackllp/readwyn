//! The notes that the user typed in the note editors of the highlights and did not save,
//! when the highlights go: another book shows, the Highlights tab closes, or the library
//! switches. Each changed text goes to the library, as in the reader
//! (`ReaderView::leave_popovers`). Only Cancel, and Escape in the editor, drop a text. If
//! the store fails, the toast says why, and the text stays: the editor opens with it when
//! its highlight shows again.

use ryn_view::book::{BookTarget, TypedNote};

use crate::window::prelude::*;

impl LibraryWindow {
    /// The changed text of each open note editor, with the library and the book of now.
    /// Read it before the state changes its book or its library.
    pub(crate) fn typed_notes(&self, cx: &App) -> Vec<TypedNote> {
        let Some(dialog) = &self.annotations else {
            return Vec::new();
        };
        dialog
            .items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                let editor = item.editing.as_ref()?;
                let text = editor.input.read(cx).text();
                self.state.typed_note(index, editor.opened.as_deref(), text)
            })
            .collect()
    }

    pub(crate) fn store_typed_notes(&mut self, notes: Vec<TypedNote>, cx: &mut Context<Self>) {
        for note in notes {
            let (target, edit) = (note.target.clone(), note.edit());
            self.call_result(
                None,
                cx,
                move |backend| ryn_view::book::actions::save_annotation(backend, &target, edit),
                move |view, result, cx| match result {
                    Ok(()) => {
                        // The stored note replaces an older text that was not stored.
                        view.book.unstored_notes.take(&note.target, &note.id);
                        view.typed_note_stored(&note.target, cx)
                    }
                    Err(error) => {
                        view.state.notices.error(error.message);
                        view.book.unstored_notes.keep(note);
                    }
                },
            );
        }
    }

    /// The window closes or the app quits: the text of each open note editor goes to the
    /// library at once, on this thread. The editors close, so a second end stores nothing. No
    /// window is left to show an error.
    pub(crate) fn store_typed_notes_at_end(&mut self, cx: &App) {
        let notes = self.typed_notes(cx);
        self.annotations = None;
        for note in notes {
            let edit = note.edit();
            let backend = self.backend.as_ref();
            let _ = ryn_view::book::actions::save_annotation(backend, &note.target, edit);
        }
    }

    /// The library stored a typed note of the book `target`: a load of the book that was
    /// asked before can hold the old note, so each place that shows the book loads it again.
    fn typed_note_stored(&mut self, target: &BookTarget, cx: &mut Context<Self>) {
        self.say_in_highlights(ryn_text::text!("book-note-saved").to_owned(), cx);
        if self.library().as_ref() != Some(&target.library) {
            return;
        }
        let book = target.book;
        if self.highlight_book() == Some(book) {
            self.reload_annotations(cx);
            return;
        }
        if self.state.notebook.book == Some(book) {
            self.show_notebook_book(book, cx);
        }
        if self.state.book.is_selected(book) {
            self.load_detail(book, cx);
        }
        // The list of the books counts the notes of each book.
        if self.state.screen == Screen::Notebook {
            self.load_notebook_books(cx);
        }
    }

    /// The highlights go, for example because the library switches. Call it before the
    /// state takes the new library.
    pub(crate) fn leave_highlights(&mut self, cx: &mut Context<Self>) {
        let notes = self.typed_notes(cx);
        self.annotations = None;
        self.store_typed_notes(notes, cx);
    }

    /// `book` is selected: the highlights of another book go.
    pub(crate) fn leave_highlights_of_other(&mut self, book: BookId, cx: &mut Context<Self>) {
        let notes = self.typed_notes(cx);
        if self.state.book.drop_highlights_of_other(book) {
            self.annotations = None;
            self.store_typed_notes(notes, cx);
        }
    }

    /// Opens the note editor of each shown highlight whose typed note was not stored, with
    /// that text. The next leave tries the store again. The focus does not move: the user did
    /// not ask for the editor. The render of each screen that shows highlights calls it,
    /// because a new editor needs the window.
    pub(crate) fn open_unstored_notes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.book.unstored_notes.is_empty() {
            return;
        }
        let (Some(target), Some(dialog)) = (self.state.highlight_target(), &self.annotations)
        else {
            return;
        };
        let closed: Vec<usize> = (0..dialog.items.len())
            .filter(|index| dialog.items[*index].editing.is_none())
            .collect();
        for index in closed {
            let text = self
                .state
                .book
                .dialog_annotation(index)
                .and_then(|a| self.book.unstored_notes.take(&target, &a.id));
            if let Some(text) = text {
                self.open_note_editor(index, &text, window, cx);
            }
        }
    }
}
