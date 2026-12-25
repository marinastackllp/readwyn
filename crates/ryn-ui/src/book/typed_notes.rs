use ryn_api::WaitingNote;
use ryn_view::book::{BookTarget, TypedNote};
use ryn_view::reader::unsaved::{NoteStore, UnsavedNotes};

use crate::window::prelude::*;

pub(crate) struct LeftEditor {
    target: BookTarget,
    id: String,
    /// `None`: the user emptied the field, or did not change the stored note.
    typed: Option<TypedNote>,
    opened: Option<Option<String>>,
    has_unsaved: bool,
}

impl LibraryWindow {
    /// Read it before the state changes its book or its library.
    pub(crate) fn typed_notes(&self, cx: &App) -> Vec<LeftEditor> {
        let (Some(dialog), Some(target)) = (&self.annotations, self.state.highlight_target())
        else {
            return Vec::new();
        };
        dialog
            .items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                let editor = item.editing.as_ref()?;
                let text = editor.input.read(cx).text();
                let opened = editor.opened.as_ref();
                Some(LeftEditor {
                    target: target.clone(),
                    id: self.state.book.dialog_annotation(index)?.id.clone(),
                    typed: self.state.typed_note(
                        index,
                        opened.map(|o| o.text.as_str()),
                        editor.saved,
                        text,
                    ),
                    opened: opened.map(|o| o.note.clone()),
                    has_unsaved: editor.has_unsaved(),
                })
            })
            .collect()
    }

    fn end_editors(editors: Vec<LeftEditor>, unsaved: &UnsavedNotes) -> Vec<NoteStore> {
        let unsaved = unsaved.of_book_page();
        editors
            .into_iter()
            .filter_map(|editor| {
                if let Some(note) = editor.typed {
                    let edit = note.edit();
                    return Some(unsaved.book_page_note(note.target, edit, editor.opened));
                }
                if editor.has_unsaved {
                    unsaved.forget(&editor.target, &editor.id);
                }
                None
            })
            .collect()
    }

    pub(crate) fn store_typed_notes(&mut self, editors: Vec<LeftEditor>, cx: &mut Context<Self>) {
        let unsaved = crate::shared::unsaved_notes(cx);
        for note in Self::end_editors(editors, &unsaved) {
            let target = note.target.clone();
            self.call_result(
                None,
                cx,
                move |backend| note.run(backend),
                move |view, result, cx| match result {
                    Ok(()) => view.typed_note_stored(&target, cx),
                    Err(error) => view.state.notices.error(error.message),
                },
            );
        }
    }

    /// The store comes from `UnsavedNotes::store_at_end`.
    pub(crate) fn end_typed_notes_at_end(&mut self, cx: &mut App) {
        let editors = self.typed_notes(cx);
        self.annotations = None;
        Self::end_editors(editors, &crate::shared::unsaved_notes(cx));
    }

    pub(crate) fn add_typed_notes(&self, texts: &UnsavedNotes, cx: &App) {
        Self::end_editors(self.typed_notes(cx), texts);
    }

    /// A load of the book that was asked before can hold the old note, so each place that shows the
    /// book loads it again.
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
        if self.state.screen == Screen::Notebook {
            self.load_notebook_books(cx);
        }
    }

    /// The check of a quit gave these texts to their libraries, and the app can go on.
    pub(crate) fn show_stored(
        &mut self,
        texts: &[WaitingNote],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let field = self.inputs.review.read(cx).text();
        for save in self.state.book.review.unsaved_saves(&field) {
            let (library, book) = (&save.target.library, save.target.book);
            let is_stored =
                |text: &WaitingNote| text.is_of(library, book, None) && text.text == save.review;
            if texts.iter().any(is_stored) {
                self.review_stored(&save.target, &save.text, cx);
            }
        }
        for note in texts {
            let (Some(id), Some(text)) = (&note.highlight, &note.text) else {
                continue;
            };
            let target = BookTarget {
                library: note.library.clone(),
                book: note.book,
            };
            if self.state.highlight_target().as_ref() == Some(&target)
                && let Some((editor, row)) = self.close_stored_editor(id, text, cx)
                && editor.input.focus_handle(cx).is_focused(window)
            {
                window.focus(&row);
            }
            if let Some(reader) = &self.reader {
                reader.update(cx, |reader, cx| reader.note_in_library(note, cx));
            }
            self.typed_note_stored(&target, cx);
        }
    }

    /// Call it before the state takes the new library.
    pub(crate) fn leave_highlights(&mut self, cx: &mut Context<Self>) {
        let notes = self.typed_notes(cx);
        self.annotations = None;
        self.store_typed_notes(notes, cx);
    }

    pub(crate) fn leave_highlights_of_other(&mut self, book: BookId, cx: &mut Context<Self>) {
        let notes = self.typed_notes(cx);
        if self.state.book.drop_highlights_of_other(book) {
            self.annotations = None;
            self.store_typed_notes(notes, cx);
        }
    }

    pub(crate) fn open_unstored_notes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let unsaved = crate::shared::unsaved_notes(cx).of_book_page();
        if !unsaved.has_failed() {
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
                .and_then(|a| unsaved.failed_text(&target, &a.id));
            if let Some(text) = text {
                self.open_note_editor(index, &text, window, cx);
            }
        }
    }
}
