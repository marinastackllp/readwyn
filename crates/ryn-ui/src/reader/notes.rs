//! The highlights and the notes: the popover, the editor of a note, the save of a
//! highlight, and the items of the selection menu.

use ryn_view::book::NoteEdit;
use ryn_view::reader::highlights::{self, ColorPicked, NewHighlightApplied};
use ryn_view::reader::selection::{MenuAction, menu_action};
use ryn_view::reader::source::{Notice, UndoHighlight};
use ryn_view::reader::unsaved::NoteStore;

use super::*;
use crate::shared::{Change, publish};

impl ReaderView {
    /// Opens the popover of a highlight on the page. The lookup closes: only one popover
    /// is open at a time.
    pub fn open_highlight(&mut self, highlight: &ryn_api::PlacedHighlight, cx: &mut Context<Self>) {
        self.close_popovers(cx);
        if self.model.open_highlight(highlight) {
            cx.notify();
        }
    }

    /// Selects the canonical range of the current chapter and opens the selection
    /// popover, as a drag and its release do.
    pub fn select(&mut self, range: std::ops::Range<u32>, cx: &mut Context<Self>) {
        self.close_popovers(cx);
        self.popovers.selection_open = self.model.marks.select(range);
        cx.notify();
    }

    pub fn note_text(&self, cx: &App) -> String {
        self.note.note_input.read(cx).text()
    }

    pub fn note_caret_bounds(&self, cx: &App) -> Option<gpui::Bounds<gpui::Pixels>> {
        self.note.note_input.read(cx).caret_bounds()
    }

    pub fn set_note_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.note
            .note_input
            .update(cx, |input, cx| input.set_text(text, cx));
    }

    /// Picks the colour for the next highlight. If a highlight popover is open, its
    /// highlight takes the colour too; if the selection popover is open, the selection
    /// becomes a highlight in the colour.
    pub fn pick_color(&mut self, color: HighlightColor, cx: &mut Context<Self>) {
        match self.model.marks.pick_color(color) {
            // A screen reader hears that the highlight took the colour once it is stored:
            // the radio button says only its own state.
            ColorPicked::Store(edit) => self.store_highlight_saying(
                edit,
                Some(text!(
                    "reader-highlight-colour-saved",
                    colour = color.label()
                )),
                cx,
            ),
            ColorPicked::Same => {}
            ColorPicked::NoPopover => {
                if std::mem::take(&mut self.popovers.selection_open) {
                    self.highlight_selection(false, cx);
                }
            }
        }
        cx.notify();
    }

    /// Stores the selection as a highlight in the current colour. The highlight shows at
    /// once and waits for its store. When the chapter with the stored highlight is back, it
    /// takes the place of the waiting one, its popover opens, with the note editor if
    /// `edit`, and a menu that waits for the store closes. If the store fails, the highlight
    /// goes, the selection comes back, and the footer says why. It returns false if no
    /// highlight is stored: private reading, or no selection.
    fn highlight_selection(&mut self, edit: bool, cx: &mut Context<Self>) -> bool {
        let Some(request) = self.model.begin_highlight(self.text_chapter(), edit) else {
            return false;
        };
        let number = request.number;
        let chapter = request.highlight.chapter;
        let range = request.range();
        cx.notify();
        self.call_result(
            cx,
            move |backend| highlights::highlight_selection(backend, &request),
            move |view, result, cx| {
                // The menu whose item made the highlight kept the focus until now: the
                // dialog of the highlight takes it in this frame.
                if view.popovers.word_menu.as_ref().is_some_and(|m| m.storing) {
                    view.popovers.word_menu = None;
                }
                let pressing = view.pointer.press.is_some();
                let made = match result {
                    Ok(made) => made,
                    Err(error) => {
                        let rolled = view.model.roll_back_highlight(number, &error, pressing);
                        // The popover of the selection that came back offers the highlight
                        // again.
                        if rolled.selection_back {
                            view.popovers.selection_open = true;
                        }
                        view.model.doc.notices.show(Notice::failure(rolled.message));
                        return true;
                    }
                };
                let colour = made.made.color;
                let applied = view.model.apply_highlight_selection(made, pressing);
                if view.panels.panel == Some(ReaderPanel::Contents) {
                    view.load_highlights(cx);
                }
                // A screen reader hears that the highlight is made, in which colour, and
                // over which words: the dialog that opens says only its colour.
                if applied != NewHighlightApplied::Stale {
                    // A formula is its words, as the page speaks it.
                    let words = view.model.spoken_acted_text(range.clone(), chapter);
                    view.model.say(highlights::spoken_new_highlight(
                        colour,
                        words.as_deref().unwrap_or_default(),
                    ));
                }
                if applied == (NewHighlightApplied::Shown { edit: true }) {
                    view.note
                        .note_input
                        .update(cx, |input, cx| input.set_text("", cx));
                    view.note.focus_note = true;
                } else if applied == (NewHighlightApplied::Shown { edit: false }) {
                    view.note.focus_popover = true;
                }
                true
            },
        );
        true
    }

    /// Opens the note editor of the open popover. In the selection popover, "Add note"
    /// highlights the selection in the current colour and opens the note editor of the
    /// new highlight.
    pub fn edit_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model.marks.popover.is_none() && std::mem::take(&mut self.popovers.selection_open) {
            self.highlight_selection(true, cx);
            cx.notify();
            return;
        }
        let Some(note) = self.model.begin_note_edit() else {
            return;
        };
        self.note
            .note_input
            .update(cx, |input, cx| input.set_text(&note, cx));
        window.focus(&self.note.note_input.focus_handle(cx));
        cx.notify();
    }

    /// Closes the note editor and keeps the note as it was. Cancel of the first note of a
    /// highlight that "Add note" made removes that highlight, as Escape does
    /// (`drop_popovers`).
    pub fn cancel_note(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.model.edited_highlight() {
            self.model.forget_unsaved_note(&id);
        }
        if let Some(id) = self.model.marks.cancel_note() {
            self.delete_highlight_id(id, cx);
        }
        cx.notify();
    }

    /// "Save note": the editor closes at once. If the store fails, the editor opens again with
    /// the text ([`Self::reopen_note`]), and the toast says why.
    pub fn save_note(&mut self, cx: &mut Context<Self>) {
        let text = self.note.note_input.read(cx).text();
        // The editor closes: once the note is stored, a screen reader hears that it is
        // kept, not only the place. Without a text it says that the highlight has no note:
        // "Note saved" would say that a note is there.
        let said = if text.trim().is_empty() {
            text!("reader-highlight-saved-no-note")
        } else {
            text!("reader-note-saved")
        };
        let Some(note) = self.model.save_note(text) else {
            return;
        };
        let beside = |view: &Self| (view.panels.panel, view.model.find.is_some());
        let before = beside(self);
        self.store_note(note, said, cx, move |view, note, cx| {
            if beside(view) == before {
                view.reopen_note(note, cx);
            }
        });
        cx.notify();
    }

    /// Stores a typed note, and says `said` to a screen reader once it is stored. If the store
    /// fails, the toast says why, the text stays for the next note editor of the highlight
    /// (`ryn_view::reader::unsaved`), and `failed` runs.
    pub(super) fn store_note(
        &mut self,
        note: NoteStore,
        said: &'static str,
        cx: &mut Context<Self>,
        failed: impl FnOnce(&mut Self, &NoteStore, &mut Context<Self>) + 'static,
    ) {
        let chapter = self.chapter_of(&note.edit.id);
        let (store, kept) = (note.clone(), note.clone());
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { store.run(backend.as_ref()) })
                .await;
            let shown = this.update(cx, |view, cx| {
                match result {
                    Ok(()) => {
                        view.model.say(said);
                        view.highlights_changed(chapter, cx);
                    }
                    Err(_) if view.model.pages.closed => return false,
                    Err(error) => {
                        view.model.doc.notices.show(Notice::failure(error.message));
                        failed(view, &note, cx);
                    }
                }
                cx.notify();
                true
            });
            // The book closed before the store ended: the window says why it failed.
            if !shown.unwrap_or(false) {
                let _ = cx.update(|cx| crate::shared::publish_note_failure(&kept, cx));
            }
        })
        .detach();
    }

    /// Opens the note editor of `note` again with the text that was not stored, unless the user
    /// does something else by now: then the text waits for the next "Edit note".
    fn reopen_note(&mut self, note: &NoteStore, cx: &mut Context<Self>) {
        let busy = self.pointer.press.is_some()
            || self.model.place.turn.is_some()
            || self.popovers.word_menu.is_some()
            || self.popovers.footnote.is_some()
            || self.popovers.listen_menu.is_some()
            || self.popovers.voice_picker.is_some()
            || self.popovers.go_to_page.is_some();
        if busy || !self.shows_highlight(&note.edit.id) {
            return;
        }
        if let Some(text) = self.model.reopen_note(note) {
            self.set_note_text(&text, cx);
            self.note.focus_note = true;
        }
    }

    /// True if a page that shows has a part of highlight `id`.
    fn shows_highlight(&self, id: &str) -> bool {
        let chapter = self.chapter_of(id);
        let Some(highlight) = self.model.pages.placed_highlight(chapter, id) else {
            return false;
        };
        let range = highlight.start..highlight.end;
        self.shown_pages()
            .iter()
            .any(|shown| shown.chapter == chapter && highlights::range_on(&range, &shown.page))
    }

    /// The window closes or the app quits: the text of the open note editor is stored at once,
    /// on this thread. The editor closes, so a second end stores nothing. No window is left to
    /// show an error.
    pub(crate) fn store_note_at_end(&mut self, cx: &App) {
        let typed = self.note_text(cx);
        if let Some(note) = self.model.leave_popover(&typed) {
            let _ = note.run(self.backend.as_ref());
        }
    }

    /// Stores the colour of a highlight, then loads its chapter again, and says `said` to a
    /// screen reader once the store answers. [`Self::store_note`] stores a note.
    fn store_highlight_saying(
        &mut self,
        edit: NoteEdit,
        said: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self.model.highlight_target() else {
            return;
        };
        let chapter = self.chapter_of(&edit.id);
        self.call(
            cx,
            move |backend| highlights::store_highlight(backend, &target, edit),
            move |view, (), cx| {
                if let Some(words) = said {
                    view.model.say(words);
                }
                view.highlights_changed(chapter, cx)
            },
        );
    }

    pub fn delete_highlight(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.model.marks.delete_highlight() else {
            return;
        };
        self.delete_highlight_id(id, cx);
    }

    /// The chapter of the highlight `id`. The page can show another chapter by now.
    fn chapter_of(&self, id: &str) -> u32 {
        self.model
            .chapter_of_highlight(id)
            .unwrap_or_else(|| self.text_chapter())
    }

    /// Each way to delete a highlight of the reader ends here. The toast says the delete, and
    /// its Undo brings the highlight back (`ReaderHighlightDeleted.dc.html`).
    pub(super) fn delete_highlight_id(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(target) = self.model.highlight_target() else {
            return;
        };
        let chapter = self.chapter_of(&id);
        self.call(
            cx,
            move |backend| highlights::delete_highlight_id(backend, &target, &id),
            move |view, undo, cx| {
                view.model
                    .doc
                    .notices
                    .show(Notice::highlight_deleted(undo, chapter));
                view.hide_notice_later(cx);
                view.highlights_changed(chapter, cx);
            },
        );
        cx.notify();
    }

    /// Undo of the toast after a delete: the highlight comes back as it was. If that fails,
    /// the toast says why and keeps Undo. If the book closed before the reply, the window
    /// shows the end ([`Change::HighlightUndone`]): a closed reader has no toast.
    pub fn undo_delete(&mut self, cx: &mut Context<Self>) {
        let Some(undo) = self.model.doc.notices.take_undo() else {
            return;
        };
        // Undo had the focus, and it goes.
        self.note.focus_pages = true;
        self.model.say(text!("book-restoring-highlight"));
        let backend = self.backend.clone();
        let restore = undo.delete.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    ryn_view::book::actions::undo_delete(
                        backend.as_ref(),
                        &restore.target,
                        &restore.annotation,
                    )
                })
                .await;
            let error = result.err().map(|error| error.message);
            let shown = this.update(cx, |view, cx| {
                let open = !view.model.pages.closed;
                if open {
                    view.undo_ended(undo.clone(), error.clone(), cx);
                }
                open
            });
            if !shown.unwrap_or(false) {
                let _ = cx.update(|cx| publish(Change::HighlightUndone { undo, error }, cx));
            }
        })
        .detach();
        cx.notify();
    }

    /// The end of an Undo, also of one that the user pressed in a reader that closed before.
    pub(crate) fn undo_ended(
        &mut self,
        undo: Box<UndoHighlight>,
        error: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if let Some(error) = error {
            self.show_notice(Notice::undo_failed(error, undo), cx);
            return;
        }
        if self.model.highlight_target().as_ref() == Some(&undo.delete.target) {
            self.highlights_changed(undo.chapter, cx);
        }
        self.show_waiting_notice(cx);
        cx.notify();
    }

    /// The canonical range that Copy and Find act on: the target of the right-click
    /// menu, the selection, or the highlight of the open popover.
    fn acted_range(&self) -> Option<std::ops::Range<u32>> {
        self.model.acted_range(
            self.popovers
                .word_menu
                .as_ref()
                .map(|menu| menu.target.range()),
            self.pointer.press.is_some(),
            self.text_chapter(),
        )
    }

    /// The text that Copy and Find act on, as the page shows it.
    pub fn acted_text(&self) -> Option<String> {
        let range = self.acted_range()?;
        self.model.acted_text(range, self.text_chapter())
    }

    /// Copy, or ⌘C: puts the text of the menu's target, the selection, or the open
    /// highlight on the clipboard. The menu and the selection end; a highlight popover
    /// stays open.
    pub fn copy_selection(&mut self, cx: &mut Context<Self>) {
        let Some(text) = self.acted_text() else {
            return;
        };
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        if self.popovers.word_menu.is_some() || self.popovers.selection_open {
            self.close_popovers(cx);
            self.model.marks.selection = None;
        }
        cx.notify();
    }

    /// Find in the book: opens the find bar on the text of the menu's target or the
    /// selection, with the result list. The text is the current match.
    pub fn find_selection(&mut self, cx: &mut Context<Self>) {
        let (Some(range), Some(text)) = (self.acted_range(), self.acted_text()) else {
            return;
        };
        self.close_popovers(cx);
        let find = self.model.find_from_selection(range, &text);
        self.start_find(&find.query, Some(find.at), true, cx);
        cx.notify();
    }

    pub fn choose_menu_item(
        &mut self,
        item: MenuItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A menu that waits for the store of its highlight does nothing more: a second
        // Return made a second highlight.
        let Some(target) = self
            .popovers
            .word_menu
            .as_ref()
            .filter(|m| !m.storing)
            .map(|m| m.target.clone())
        else {
            return;
        };
        match menu_action(item, target) {
            Some(MenuAction::LookUp(index)) => self.open_reading(index, cx),
            Some(MenuAction::Copy) => self.copy_selection(cx),
            Some(MenuAction::Find) => self.find_selection(cx),
            Some(MenuAction::Highlight { range, edit }) => {
                // The menu keeps the focus until the dialog of the new highlight takes it:
                // if the page takes it in between, Orca reads the page before the dialog.
                self.model.marks.selection = Some(range);
                if self.highlight_selection(edit, cx) {
                    if let Some(menu) = &mut self.popovers.word_menu {
                        menu.storing = true;
                    }
                } else {
                    self.popovers.word_menu = None;
                }
            }
            Some(MenuAction::EditNote(id)) => {
                let highlight = self
                    .model
                    .pages
                    .placed_highlight(self.text_chapter(), &id)
                    .cloned();
                if let Some(highlight) = highlight {
                    self.open_highlight(&highlight, cx);
                    self.edit_note(window, cx);
                }
            }
            Some(MenuAction::DeleteHighlight(id)) => {
                self.close_popovers(cx);
                self.delete_highlight_id(id, cx);
            }
            None => {}
        }
        cx.notify();
    }
}
