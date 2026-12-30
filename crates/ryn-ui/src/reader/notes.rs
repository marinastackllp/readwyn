use ryn_api::WaitingNote;
use ryn_view::book::{NoteEdit, UndoDelete};
use ryn_view::reader::highlights::{self, ColorPicked, NewHighlightApplied};
use ryn_view::reader::selection::{MenuAction, menu_action};
use ryn_view::reader::source::{DeletedHighlight, Notice, UndoHighlight};
use ryn_view::reader::unsaved::{NoteStore, Page, UnsavedNotes, note_not_saved_text};

use super::*;

impl ReaderView {
    pub fn open_highlight(&mut self, highlight: &ryn_api::PlacedHighlight, cx: &mut Context<Self>) {
        self.close_popovers(cx);
        if self.model.open_highlight(highlight) {
            cx.notify();
        }
    }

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

    pub fn pick_color(&mut self, color: HighlightColor, cx: &mut Context<Self>) {
        let target = self.model.highlight_target();
        let card = self.model.marks.popover.as_ref();
        let last = target
            .zip(card)
            .and_then(|(target, card)| crate::shared::picked_colours(cx).last(&target, &card.id));
        match self.model.marks.pick_color(color, last) {
            ColorPicked::Store(edit) => self.store_color(edit, color, cx),
            ColorPicked::Same => {}
            ColorPicked::NoPopover => {
                if std::mem::take(&mut self.popovers.selection_open) {
                    self.highlight_selection(false, cx);
                }
            }
        }
        cx.notify();
    }

    fn highlight_selection(&mut self, edit: bool, cx: &mut Context<Self>) -> bool {
        let Some(request) = self.model.begin_highlight(self.text_chapter(), edit) else {
            return false;
        };
        let number = request.number;
        let chapter = request.highlight.chapter;
        let range = request.range();
        let changed = request.target.clone();
        let before = self.beside();
        cx.notify();
        self.call_past_close(
            cx,
            self.touched_mark(),
            move |backend| highlights::highlight_selection(backend, &request),
            move |view, result, cx| {
                if view.popovers.word_menu.as_ref().is_some_and(|m| m.storing) {
                    view.popovers.word_menu = None;
                }
                let pressing = view.pointer.press.is_some()
                    || view.other_popover_open()
                    || view.beside() != before;
                let made = match result {
                    Ok(made) => made,
                    Err(error) => {
                        let rolled = view.model.roll_back_highlight(number, &error, pressing);
                        if rolled.selection_back {
                            view.popovers.selection_open = true;
                        }
                        view.show_notice(Notice::failure(rolled.message), cx);
                        return;
                    }
                };
                let colour = made.made.color;
                let applied = view.model.apply_highlight_selection(made, pressing);
                if view.panels.panel == Some(ReaderPanel::Contents) {
                    view.load_highlights(cx);
                }
                if applied != NewHighlightApplied::Stale {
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
                cx.notify();
            },
            |result| {
                Some(match result {
                    Ok(_) => Change::HighlightStoredAfterClose(changed),
                    Err(error) => Change::HighlightNotStored(highlights::not_saved_text(&error)),
                })
            },
        );
        true
    }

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

    pub fn cancel_note(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.model.edited_highlight() {
            self.model.forget_unsaved_note(&id);
        }
        if let Some(id) = self.model.marks.cancel_note() {
            self.delete_highlight_id(id, cx);
        }
        self.model.show_stored_note();
        cx.notify();
    }

    pub fn save_note(&mut self, cx: &mut Context<Self>) {
        let text = self.note.note_input.read(cx).text();
        let said = if text.trim().is_empty() {
            text!("reader-highlight-saved-no-note")
        } else {
            text!("reader-note-saved")
        };
        let Some(note) = self.model.save_note(text) else {
            cx.notify();
            return;
        };
        let before = self.beside();
        self.store_note(note, said, cx, move |view, note, cx| {
            if view.beside() == before {
                view.reopen_note(note, cx);
            }
        });
        cx.notify();
    }

    pub(super) fn store_note(
        &mut self,
        note: NoteStore,
        said: &'static str,
        cx: &mut Context<Self>,
        failed: impl FnOnce(&mut Self, &NoteStore, &mut Context<Self>) + 'static,
    ) {
        let chapter = self.chapter_of(&note.edit.id);
        let kept = note.clone();
        let store = note.clone().begin(&open_stores(cx));
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { store.run(backend.as_ref()).transpose() })
                .await;
            let shown = this.update(cx, |view, cx| {
                match result {
                    _ if view.model.pages.closed => return false,
                    Ok(stored) => {
                        if let Some(stored) = stored.flatten() {
                            view.model.note_stored(&stored);
                        }
                        view.model.say(said);
                        view.highlights_changed(chapter, cx);
                    }
                    Err(error) => {
                        let message = note_not_saved_text(&error.message);
                        view.model.doc.notices.show(Notice::failure(message));
                        failed(view, &note, cx);
                    }
                }
                cx.notify();
                true
            });
            if !shown.unwrap_or(false) {
                let _ = cx.update(|cx| crate::shared::publish_note_end(&kept, cx));
            }
        })
        .detach();
    }

    fn reopen_note(&mut self, note: &NoteStore, cx: &mut Context<Self>) {
        let busy = self.pointer.press.is_some()
            || self.model.place.turn.is_some()
            || self.other_popover_open();
        if busy || !self.shows_highlight(&note.edit.id) {
            return;
        }
        if let Some(text) = self.model.reopen_note(note) {
            self.set_note_text(&text, cx);
            self.note.focus_note = true;
        }
    }

    fn beside(&self) -> (Option<ReaderPanel>, bool) {
        (self.panels.panel, self.model.find.is_some())
    }

    fn other_popover_open(&self) -> bool {
        self.popovers.word_menu.is_some()
            || self.popovers.footnote.is_some()
            || self.popovers.listen_menu.is_some()
            || self.popovers.voice_picker.is_some()
            || self.popovers.go_to_page.is_some()
            || self.popovers.picture.open.is_some()
    }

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

    pub(crate) fn add_typed_note(&self, texts: &UnsavedNotes, cx: &App) {
        self.model.add_typed_note(&self.note_text(cx), texts);
    }

    pub(crate) fn begin_check(&mut self, cx: &App) {
        let typed = self.note_text(cx);
        self.model.begin_check(&typed);
    }

    pub(crate) fn note_in_library(
        &mut self,
        page: Page,
        note: &WaitingNote,
        cx: &mut Context<Self>,
    ) {
        let typed = self.note_text(cx);
        if let Some(id) = &note.highlight
            && self.model.note_in_library(page, note, &typed)
        {
            self.model.say(text!("reader-note-saved"));
            self.highlights_changed(self.chapter_of(id), cx);
            cx.notify();
        }
    }

    /// The store comes from `UnsavedNotes::store_at_end`.
    pub(crate) fn end_note_at_end(&mut self, cx: &App) {
        let typed = self.note_text(cx);
        self.model.leave_popover(&typed);
    }

    fn store_color(&mut self, edit: NoteEdit, color: HighlightColor, cx: &mut Context<Self>) {
        let Some(target) = self.model.highlight_target() else {
            return;
        };
        let id = edit.id.clone();
        let chapter = self.chapter_of(&id);
        let pick = crate::shared::picked_colours(cx).begin(&target, &edit);
        let changed = target.clone();
        self.call_past_close(
            cx,
            Touched::highlight_edit(&target, &edit.id, &edit.change),
            move |backend| pick.store(|| highlights::store_highlight(backend, &target, edit)),
            move |view, result, cx| {
                match result {
                    Ok(_) => {
                        view.model.say(text!(
                            "reader-highlight-colour-saved",
                            colour = color.label()
                        ));
                        view.highlights_changed(chapter, cx);
                    }
                    Err(error) => {
                        let message = highlights::colour_not_saved_text(&error);
                        view.model.doc.notices.show(Notice::failure(message));
                        view.model.roll_back_color(&id, color);
                    }
                }
                cx.notify();
            },
            |result| {
                Some(match result {
                    Ok(_) => Change::HighlightStoredAfterClose(changed),
                    Err(error) => {
                        Change::HighlightNotStored(highlights::colour_not_saved_text(&error))
                    }
                })
            },
        );
    }

    pub fn delete_highlight(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.model.marks.delete_highlight() else {
            return;
        };
        self.delete_highlight_id(id, cx);
    }

    fn chapter_of(&self, id: &str) -> u32 {
        self.model
            .chapter_of_highlight(id)
            .unwrap_or_else(|| self.text_chapter())
    }

    pub(super) fn delete_highlight_id(&mut self, id: String, cx: &mut Context<Self>) {
        if self.model.drop_gone(&id) {
            cx.notify();
            return;
        }
        let Some(target) = self.model.highlight_target() else {
            return;
        };
        let chapter = self.chapter_of(&id);
        self.call_past_close(
            cx,
            Touched::highlight(&target, &id),
            move |backend| match highlights::delete_highlight_id(backend, &target, &id) {
                Ok(undo) => Ok(Box::new(DeletedHighlight {
                    target,
                    chapter,
                    undo,
                })),
                Err(error) => Err(highlights::not_deleted_text(&error)),
            },
            Self::delete_ended,
            |deleted| Some(Change::HighlightDeleted(deleted)),
        );
        cx.notify();
    }

    pub(crate) fn delete_ended(
        &mut self,
        deleted: Result<Box<DeletedHighlight>, String>,
        cx: &mut Context<Self>,
    ) {
        let deleted = match deleted {
            Ok(deleted) => *deleted,
            Err(error) => return self.show_notice(Notice::failure(error), cx),
        };
        let DeletedHighlight {
            target,
            chapter,
            undo,
        } = deleted;
        self.show_notice(Notice::highlight_deleted(undo, chapter), cx);
        self.hide_notice_later(cx);
        if self.model.highlight_target() == Some(target) {
            self.highlights_changed(chapter, cx);
        }
    }

    pub fn undo_delete(&mut self, cx: &mut Context<Self>) {
        let Some(undo) = self.model.doc.notices.take_undo() else {
            return;
        };
        self.note.focus_pages = true;
        self.model.say(text!("book-restoring-highlight"));
        self.call_past_close(
            cx,
            Touched::highlight(&undo.delete.target, &undo.delete.annotation.id),
            move |backend| {
                let UndoDelete { target, annotation } = &undo.delete;
                let result = ryn_view::book::actions::undo_delete(backend, target, annotation);
                (undo, result.err().map(|error| error.message))
            },
            |view, (undo, error), cx| view.undo_ended(undo, error, cx),
            |(undo, error)| Some(Change::HighlightUndone { undo, error }),
        );
        cx.notify();
    }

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

    fn acted_range(&self) -> Option<(u32, std::ops::Range<u32>)> {
        self.model.acted_range(
            self.popovers
                .word_menu
                .as_ref()
                .map(|menu| menu.target.range()),
            self.pointer.press.is_some(),
        )
    }

    pub fn acted_text(&self) -> Option<String> {
        let (chapter, range) = self.acted_range()?;
        self.model.acted_text(range, chapter)
    }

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

    pub fn find_selection(&mut self, cx: &mut Context<Self>) {
        let (Some((chapter, range)), Some(text)) = (self.acted_range(), self.acted_text()) else {
            return;
        };
        self.close_popovers(cx);
        let find = self.model.find_from_selection(chapter, range, &text);
        self.start_find(&find.query, Some(find.at), true, cx);
        cx.notify();
    }

    pub fn choose_menu_item(
        &mut self,
        item: MenuItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Without the check of `storing`, a second Return makes a second highlight.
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
