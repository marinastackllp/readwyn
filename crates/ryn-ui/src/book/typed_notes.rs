use ryn_api::{Computer, Connection, WaitingNote};
use ryn_view::book::{BookTarget, TypedNote};
use ryn_view::reader::unsaved::{Checked, NoteStore, Page, UnsavedNotes};

use super::actions::{DialogItem, NoteEditor};
use crate::window::prelude::*;

pub(crate) struct LeftEditor {
    computer: Computer,
    target: BookTarget,
    id: String,
    /// `None`: the user emptied the field, or did not change the stored note.
    typed: Option<TypedNote>,
    opened: Option<Option<String>>,
    shown: Option<String>,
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
                let annotation = self.state.book.dialog_annotation(index)?;
                Some(LeftEditor {
                    computer: self.state.server.computer(),
                    target: target.clone(),
                    id: annotation.id.clone(),
                    shown: annotation.note.clone(),
                    typed: self.state.typed_note(
                        index,
                        opened.map(|o| o.text.as_str()),
                        editor.is_over_old_note(&text),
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
                let unsaved = unsaved.of_computer(editor.computer);
                if let Some(note) = editor.typed {
                    let edit = note.edit();
                    let store = unsaved.book_page_note(note.target, edit, editor.opened);
                    return Some(store.over_page(editor.shown));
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
            let store = note.begin(&open_stores(cx));
            self.store_result(None, cx, store, move |view, result, cx| match result {
                Ok(stored) => {
                    view.show_stored_note(stored.as_ref(), cx);
                    view.typed_note_stored(&target, cx);
                }
                Err(error) => view.state.notices.error(error.message),
            });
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

    fn typed_note_stored(&mut self, target: &BookTarget, cx: &mut Context<Self>) {
        self.say_in_highlights(ryn_text::text!("book-note-saved").to_owned(), cx);
        self.highlights_changed(target, cx);
    }

    /// The check of a quit is late, and the user can act until its end. Each field whose text it has
    /// is then like one whose save runs: the earlier text, put back, is a change of the user.
    pub(crate) fn begin_check(&mut self, cx: &mut Context<Self>) {
        let typed = self.typed_notes(cx).into_iter();
        for note in typed.filter(|editor| editor.typed.is_some()) {
            if let Some(editor) = self.editor_of(&note.id) {
                editor.in_check = true;
            }
        }
        let field = self.inputs.review.read(cx).text();
        self.state.book.review.begin_check(&field);
        if let Some(reader) = &self.reader {
            reader.update(cx, |reader, cx| reader.begin_check(cx));
        }
    }

    fn item_of(&mut self, id: &str) -> Option<&mut DialogItem> {
        let index = self.state.book.dialog_index_of(id)?;
        self.annotations.as_mut()?.items.get_mut(index)
    }

    pub(crate) fn editor_of(&mut self, id: &str) -> Option<&mut NoteEditor> {
        self.item_of(id)?.editing.as_mut()
    }

    /// A field that opens before the page loads the book again must not start with the old note.
    pub(crate) fn show_stored_note(
        &mut self,
        stored: Option<&WaitingNote>,
        cx: &mut Context<Self>,
    ) {
        let Some(stored) = stored else { return };
        self.state.show_stored_note(stored);
        let shown = stored.highlight.as_ref().and_then(|id| {
            let index = self.state.book.dialog_index_of(id)?;
            let note = self.state.book.dialog_annotation(index)?.note.clone();
            Some((id, note))
        });
        if let Some((id, note)) = shown {
            let input = note.map(|note| cx.new(|cx| TextInput::read_only(&note, cx)));
            if let Some(item) = self.item_of(id) {
                item.note = input;
            }
        }
    }

    /// Each page takes its texts as after its own save, and the app can go on.
    pub(crate) fn end_check(
        &mut self,
        checked: &Checked,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let field = self.inputs.review.read(cx).text();
        let (ended, had_review) = self.state.book.apply_check_of_quit(checked, &field);
        for (saved, ended) in ended {
            self.review_ended(&saved, ended, cx);
        }
        if had_review {
            self.review_changed(cx);
        }
        for (page, note) in checked.notes_in_library() {
            let (Some(id), Some(text)) = (&note.highlight, &note.text) else {
                continue;
            };
            let target = BookTarget {
                library: note.library.clone(),
                book: note.book,
            };
            let is_shown = self.state.highlight_target().as_ref() == Some(&target)
                && self.state.server.computer() == note.computer;
            if page == Page::Book && is_shown {
                if let Some((editor, row)) = self.close_stored_editor(id, text, cx) {
                    if editor.input.focus_handle(cx).is_focused(window) {
                        window.focus(&row);
                    }
                } else if let Some(editor) = self.editor_of(id) {
                    editor.saved |= editor.in_check;
                }
                let stored = crate::shared::unsaved_notes(cx).in_library(note);
                self.show_stored_note(Some(&stored), cx);
            }
            if let Some(reader) = &self.reader {
                reader.update(cx, |reader, cx| reader.note_in_library(page, note, cx));
            }
            self.typed_note_stored(&target, cx);
        }
        let items = self.annotations.iter_mut().flat_map(|d| &mut d.items);
        for editor in items.filter_map(|item| item.editing.as_mut()) {
            editor.in_check = false;
        }
        if let Some(reader) = &self.reader {
            reader.update(cx, |reader, _| reader.model.end_check());
        }
    }

    /// Call it before the state takes the new library.
    pub(crate) fn leave_highlights(&mut self, cx: &mut Context<Self>) {
        let notes = self.typed_notes(cx);
        self.annotations = None;
        self.store_typed_notes(notes, cx);
    }

    /// Call it before the state takes the connection. The page of the next computer gets no text that
    /// the user typed for this one.
    pub(crate) fn leave_computer(&mut self, next: &Connection, cx: &mut Context<Self>) {
        if Computer::from(next) == self.state.server.computer() {
            return;
        }
        let notes = self.typed_notes(cx);
        for item in self.annotations.iter_mut().flat_map(|d| &mut d.items) {
            item.editing = None;
        }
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
