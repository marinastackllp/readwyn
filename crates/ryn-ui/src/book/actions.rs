use std::collections::BTreeSet;

use ryn_view::book::dialog::moved_index;
use ryn_view::book::{
    BookChange, BookTarget, DetailLoaded, FieldChangeApplied, FieldChangeRequest, UndoDelete,
};
use ryn_view::failure::already_said;
use ryn_view::sync::DeviceIdentity;

use crate::window::prelude::*;

pub(crate) const QUOTE_MARK_HEIGHT: f32 = 29.0;
pub(crate) const CONTEXT_MARK_HEIGHT: f32 = 25.0;

const HIGHLIGHTS_SAID_FOR: Duration = Duration::from_secs(6);
const OFFLINE_SAID_FOR: Duration = Duration::from_secs(6);

pub(crate) struct DialogItem {
    pub(crate) quote: Entity<TextInput>,
    pub(crate) note: Option<Entity<TextInput>>,
    pub(crate) context: Option<ContextView>,
    pub(crate) editing: Option<NoteEditor>,
    pub(crate) row: FocusHandle,
}

pub(crate) struct NoteEditor {
    pub(crate) computer: ryn_api::Computer,
    pub(crate) input: Entity<TextInput>,
    /// The stored note can change below an open editor, so this text says if the user changed
    /// something. `None`: the editor opened with a typed text that was not stored.
    pub(crate) opened: Option<OpenedNote>,
    pub(crate) saved: bool,
    /// The late check of a quit has the typed text.
    pub(crate) in_check: bool,
}

pub(crate) struct OpenedNote {
    /// The text of the field: it can have other line ends than the note.
    pub(crate) text: String,
    pub(crate) note: Option<String>,
    /// The field opened with a text whose store still ran, so the page showed an older note.
    pub(crate) is_on_its_way: bool,
}

impl NoteEditor {
    /// The text of the editor is the one that `UnsavedNotes` has.
    pub(crate) fn has_unsaved(&self) -> bool {
        self.saved || self.opened.is_none()
    }

    /// The note of the page can be older than the last text of the user. The same words as in that
    /// note are then a change.
    pub(crate) fn is_over_old_note(&self, text: &str) -> bool {
        let opened = self.opened.as_ref();
        self.saved || self.in_check || opened.is_some_and(|o| o.is_on_its_way && o.text != text)
    }
}

pub(crate) struct ContextView {
    pub(crate) lead: Entity<TextInput>,
    pub(crate) rest: Option<Entity<TextInput>>,
    pub(crate) footnotes: Vec<ryn_api::Footnote>,
}

pub(crate) struct AnnotationsDialog {
    pub(crate) items: Vec<DialogItem>,
    pub(crate) focus: FocusHandle,
    /// The turn makes each text a new node, so a screen reader says each one.
    pub(crate) said: Option<(u64, String)>,
    pub(crate) said_turn: u64,
}

/// The same copy can need a sync first at its second try.
pub(crate) fn copy_step(
    line: &str,
    place: Place,
    book: BookId,
    device: Option<DeviceIdentity>,
) -> Step {
    Step::quiet("copy-to-device", place, (book, device)).with_line(line)
}

fn delete_step(place: Place, shown: &UndoDelete) -> Step {
    Step::of(
        ryn_text::text!("book-deleting-highlight"),
        place,
        (shown.target.book, &shown.annotation.id),
    )
}

impl LibraryWindow {
    fn dialog_items(annotations: &[Annotation], cx: &mut Context<Self>) -> Vec<DialogItem> {
        annotations
            .iter()
            .map(|annotation| {
                let quote = cx.new(|cx| {
                    TextInput::read_only(&annotation.text, cx).with_mark(
                        0..annotation.text.len(),
                        annotation.color,
                        false,
                        QUOTE_MARK_HEIGHT,
                    )
                });
                let note = annotation
                    .note
                    .as_ref()
                    .map(|note| cx.new(|cx| TextInput::read_only(note, cx)));
                DialogItem {
                    quote,
                    note,
                    context: None,
                    editing: None,
                    row: cx.focus_handle().tab_stop(true),
                }
            })
            .collect()
    }

    /// With the keyboard, the focus goes to the first highlight: the list has no name, and Orca
    /// says only "Readwyn frame" for it.
    fn show_annotations(&mut self, opened: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(detail) = self.state.book.detail.clone() else {
            return;
        };
        self.state.book.book_tab = BookTab::Highlights;
        self.build_highlights(&detail, cx);
        let first = self
            .highlight_order()
            .first()
            .and_then(|index| self.annotations.as_ref()?.items.get(*index))
            .map(|item| item.row.clone());
        if opened && detail.annotations.is_empty() {
            self.say_in_highlights(ryn_text::text!("book-no-highlights").to_owned(), cx);
        }
        match first {
            Some(row) if window.focus_visible() => window.focus(&row),
            None if window.focus_visible() => window.focus(&self.book.tabs_focus),
            _ => {
                if let Some(dialog) = &self.annotations {
                    window.focus(&dialog.focus);
                }
            }
        }
    }

    fn carry_items(
        &mut self,
        annotations: &[Annotation],
        kept: &[Option<usize>],
        cx: &mut Context<Self>,
    ) -> Vec<DialogItem> {
        let mut old: Vec<Option<DialogItem>> = self
            .annotations
            .as_mut()
            .map(|dialog| std::mem::take(&mut dialog.items))
            .unwrap_or_default()
            .into_iter()
            .map(Some)
            .collect();
        let mut items = LibraryWindow::dialog_items(annotations, cx);
        for (item, from) in items.iter_mut().zip(kept) {
            if let Some(was) = from.and_then(|i| old.get_mut(i)).and_then(Option::take) {
                item.editing = was.editing;
                item.context = was.context;
                item.row = was.row;
            }
        }
        self.desk.hovered_highlight = moved_index(kept, self.desk.hovered_highlight);
        self.desk.focused_highlight = moved_index(kept, self.desk.focused_highlight);
        if let Some(Menu::HighlightColour(index)) = self.desk.menu {
            self.desk.menu = moved_index(kept, Some(index)).map(Menu::HighlightColour);
        }
        items
    }

    pub(crate) fn build_highlights(&mut self, detail: &BookDetail, cx: &mut Context<Self>) {
        if self.highlight_book() != Some(detail.row.id) {
            let notes = self.typed_notes(cx);
            self.store_typed_notes(notes, cx);
        }
        let kept = self.state.build_highlights(detail);
        let items = self.carry_items(&detail.annotations, &kept, cx);
        let (focus, said, said_turn) = match &self.annotations {
            Some(dialog) => (dialog.focus.clone(), dialog.said.clone(), dialog.said_turn),
            None => (cx.focus_handle(), None, 0),
        };
        self.annotations = Some(AnnotationsDialog {
            items,
            focus,
            said,
            said_turn,
        });
        cx.notify();
    }

    pub(crate) fn reload_annotations(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.annotations_request() else {
            return;
        };
        let asked = request.clone();
        self.call(
            None,
            |reason| ryn_text::text!("reader-highlights-not-loaded-spoken", reason = reason),
            cx,
            move |backend| ryn_view::book::actions::reload_annotations(backend, &request),
            move |view, detail: BookDetail, cx| view.apply_reloaded(detail, &asked, cx),
        );
    }

    fn reload_annotations_then_focus(
        &mut self,
        focus: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(request) = self.state.annotations_request() else {
            return;
        };
        let asked = request.clone();
        self.call_in(
            None,
            |reason| ryn_text::text!("reader-highlights-not-loaded-spoken", reason = reason),
            window,
            cx,
            move |backend| ryn_view::book::actions::reload_annotations(backend, &request),
            move |view, detail: BookDetail, window, cx| {
                view.apply_reloaded(detail, &asked, cx);
                view.focus_highlight_with_id(focus.as_deref(), window, cx);
            },
        );
    }

    fn apply_reloaded(
        &mut self,
        detail: BookDetail,
        asked: &ryn_view::book::AnnotationsRequest,
        cx: &mut Context<Self>,
    ) {
        let reloaded = self.state.apply_reloaded_annotations(detail, asked);
        if reloaded.rebuild {
            let annotations = self
                .state
                .book
                .loaded_annotations(asked.target.book)
                .unwrap_or_default()
                .to_vec();
            let items = self.carry_items(&annotations, &reloaded.kept, cx);
            if let Some(dialog) = &mut self.annotations {
                dialog.items = items;
            }
        }
        if reloaded.notebook_books {
            self.load_notebook_books(cx);
        }
    }

    fn focus_highlight_with_id(
        &mut self,
        id: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let index = id.and_then(|id| self.state.book.dialog_index_of(id));
        let row = index
            .and_then(|index| self.annotations.as_ref()?.items.get(index))
            .map(|item| item.row.clone());
        match row {
            Some(row) => window.focus(&row),
            None if self.state.screen == Screen::Notebook => window.focus(&self.notebook.tabs),
            None => {
                if let Some(dialog) = &self.annotations {
                    window.focus(&dialog.focus);
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn say_in_highlights(&mut self, text: String, cx: &mut Context<Self>) {
        let Some(dialog) = &mut self.annotations else {
            return;
        };
        dialog.said_turn += 1;
        let turn = dialog.said_turn;
        dialog.said = Some((turn, text));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HIGHLIGHTS_SAID_FOR).await;
            // No frame: the status draws nothing, and the next frame takes it away.
            let _ = this.update(cx, |view, _| {
                if let Some(dialog) = &mut view.annotations
                    && dialog.said.as_ref().is_some_and(|(t, _)| *t == turn)
                {
                    dialog.said = None;
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn highlight_book(&self) -> Option<BookId> {
        self.state.book.highlights_book()
    }

    pub fn edit_annotation(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(annotation) = self.state.book.dialog_annotation(index) else {
            return;
        };
        let (id, shown) = (annotation.id.clone(), annotation.note.clone());
        let unsaved = crate::shared::unsaved_notes(cx).of_book_page();
        let target = self.state.highlight_target();
        let on_its_way = (target.as_ref()).and_then(|target| unsaved.on_its_way(target, &id));
        let is_on_its_way = on_its_way.is_some();
        if let Some(target) = target.filter(|_| !is_on_its_way) {
            unsaved.open_field(&target, &id, &shown);
        }
        let note = on_its_way.or(shown);
        let text = note.clone().unwrap_or_default();
        if let Some(editor) = self.open_note_editor(index, &text, window, cx) {
            let text = editor.input.read(cx).text();
            editor.opened = Some(OpenedNote {
                text,
                note,
                is_on_its_way,
            });
            window.focus(&editor.input.focus_handle(cx));
            cx.notify();
        }
    }

    pub(crate) fn open_note_editor(
        &mut self,
        index: usize,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<&mut NoteEditor> {
        let item = self
            .annotations
            .as_mut()
            .and_then(|d| d.items.get_mut(index))?;
        let input = cx.new(|cx| {
            // The 5 px over and under the text and the 1 px edge.
            let mut input = TextInput::multiline(ryn_text::text!("book-note-placeholder"), cx)
                .bare()
                .min_height(crate::book::highlights::NOTE_EDITOR_HEIGHT - 12.);
            input.set_text(text, cx);
            input
        });
        cx.subscribe_in(
            &input,
            window,
            |this, input, event: &InputEvent, window, cx| {
                if !matches!(event, InputEvent::Submitted(_)) {
                    return;
                }
                let index = this.annotations.as_ref().and_then(|d| {
                    d.items
                        .iter()
                        .position(|item| item.editing.as_ref().is_some_and(|e| e.input == *input))
                });
                if let Some(index) = index {
                    this.save_annotation(index, window, cx);
                }
            },
        )
        .detach();
        Some(item.editing.insert(NoteEditor {
            computer: self.state.server.computer(),
            input,
            opened: None,
            saved: false,
            in_check: false,
        }))
    }

    pub fn cancel_annotation_edit(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let edited = self.state.highlight_target();
        let edited = edited.zip(self.state.book.dialog_annotation(index));
        let edited = edited.map(|(target, annotation)| (target, annotation.id.clone()));
        if let Some(item) = self
            .annotations
            .as_mut()
            .and_then(|d| d.items.get_mut(index))
        {
            let editor = item.editing.take().filter(NoteEditor::has_unsaved);
            if let Some(((target, id), editor)) = edited.zip(editor) {
                let unsaved = crate::shared::unsaved_notes(cx).of_computer(editor.computer);
                unsaved.of_book_page().forget(&target, &id);
            }
            window.focus(&item.row);
            cx.notify();
        }
    }

    pub fn annotation_editor(&self, index: usize) -> Option<Entity<TextInput>> {
        let item = self.annotations.as_ref()?.items.get(index)?;
        Some(item.editing.as_ref()?.input.clone())
    }

    pub fn save_annotation(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.state.highlight_target() else {
            return;
        };
        let items = self.annotations.as_mut().map(|dialog| &mut dialog.items);
        let Some(item) = items.and_then(|items| items.get_mut(index)) else {
            return;
        };
        let Some(editor) = &mut item.editing else {
            return;
        };
        let text = editor.input.read(cx).text();
        let Some(edit) = self.state.book.note_edit(index, text.clone()) else {
            return;
        };
        editor.saved = true;
        let opened = editor.opened.as_ref().map(|opened| opened.note.clone());
        let computer = editor.computer.clone();
        let id = edit.id.clone();
        let said = if matches!(edit.change.note, Some(Some(_))) {
            ryn_text::text!("book-note-saved")
        } else {
            ryn_text::text!("book-note-removed")
        };
        let shown = self.state.book.dialog_annotation(index);
        let shown = shown.and_then(|annotation| annotation.note.clone());
        let step = Step::of(
            ryn_text::text!("book-saving-note"),
            self.state.place_of(&target.library),
            (target.book, &id),
        );
        let store = crate::shared::unsaved_notes(cx)
            .of_computer(computer)
            .book_page_note(target, edit, opened)
            .over_page(shown)
            .begin(&open_stores(cx));
        self.store_in(
            Some(step),
            already_said,
            window,
            cx,
            store,
            move |view, stored, window, cx| {
                // The user can have closed the saved field and opened another one.
                if view.editor_of(&id).is_some_and(|editor| editor.saved)
                    && let Some((_, row)) = view.close_stored_editor(&id, &text, cx)
                {
                    window.focus(&row);
                }
                view.show_stored_note(stored.as_ref(), cx);
                view.say_in_highlights(said.to_owned(), cx);
                view.reload_annotations(cx)
            },
        );
    }

    /// Gives the closed editor and its row. An editor with a newer text stays open.
    pub(crate) fn close_stored_editor(
        &mut self,
        id: &str,
        text: &str,
        cx: &App,
    ) -> Option<(NoteEditor, FocusHandle)> {
        let index = self.state.book.dialog_index_of(id)?;
        let item = self.annotations.as_mut()?.items.get_mut(index)?;
        let is_stored = |editor: &mut NoteEditor| editor.input.read(cx).text() == text;
        let editor = item.editing.take_if(is_stored)?;
        Some((editor, item.row.clone()))
    }

    pub fn delete_annotation_in(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let refocus = self.desk.focused_highlight == Some(index);
        let next = self.highlight_beside(index);
        let Some(shown) = self.shown_highlight(index) else {
            return;
        };
        let step = delete_step(self.state.place_of(&shown.target.library), &shown);
        let store = ryn_view::book::actions::begin_delete_shown(&open_stores(cx), shown);
        let window = window.window_handle();
        self.store_before_quit(step, already_said, cx, store, move |view, undo, cx| {
            view.annotation_deleted(undo.target, undo.annotation, cx);
            if refocus {
                Self::after_update_in(window, cx, |view, window, cx| {
                    view.reload_annotations_then_focus(next, window, cx);
                });
            } else {
                view.reload_annotations(cx);
            }
        });
    }

    fn shown_highlight(&self, index: usize) -> Option<UndoDelete> {
        Some(UndoDelete {
            target: self.state.highlight_target()?,
            annotation: self.state.book.dialog_annotation(index).cloned()?,
        })
    }

    pub(crate) fn annotation_deleted(
        &mut self,
        restore: BookTarget,
        annotation: Annotation,
        cx: &mut Context<Self>,
    ) {
        self.desk.hovered_highlight = None;
        let undo = self.state.apply_delete_annotation(restore, annotation);
        self.message_shown(cx);
        cx.notify();
        self.state.undos.offer(undo, self.desk.message_seq);
    }

    pub fn close_annotations(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let notes = self.typed_notes(cx);
        self.store_typed_notes(notes, cx);
        self.state.book.close_highlights();
        self.state.book.drop_highlights();
        if self.annotations.take().is_some() {
            window.focus(&self.focus.main);
        }
        cx.notify();
    }

    pub fn annotations_open(&self) -> bool {
        self.state.screen == Screen::Book
            && self.state.book.book_tab == BookTab::Highlights
            && self.annotations.is_some()
    }

    pub fn focus_annotation(&self, index: usize, window: &mut Window, cx: &App) {
        if let Some(item) = self.annotations.as_ref().and_then(|d| d.items.get(index)) {
            window.focus(&item.quote.focus_handle(cx));
        }
    }

    pub fn annotation_input(&self, index: usize) -> Option<Entity<TextInput>> {
        let dialog = self.annotations.as_ref()?;
        dialog.items.get(index).map(|item| item.quote.clone())
    }

    pub fn shelf_name_input(&self) -> Entity<TextInput> {
        self.inputs.shelf_name.clone()
    }

    pub fn search_input(&self) -> Entity<TextInput> {
        self.inputs.search.clone()
    }

    pub fn note_input(&self, index: usize) -> Option<Entity<TextInput>> {
        self.annotations.as_ref()?.items.get(index)?.note.clone()
    }

    pub fn toggle_context(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(annotation) = self.state.book.dialog_annotation(index) else {
            return;
        };
        let Some(item) = self
            .annotations
            .as_mut()
            .and_then(|d| d.items.get_mut(index))
        else {
            return;
        };
        if item.context.take().is_none()
            && let Some(shown) = state::context_display(annotation)
        {
            let color = annotation.color;
            let drawn = |text: &str, ranges: Vec<std::ops::Range<usize>>| {
                ranges
                    .into_iter()
                    .map(|range| {
                        let label = text.get(range.clone()).unwrap_or_default();
                        (range, SharedString::from(state::label_drawn(label)))
                    })
                    .collect::<Vec<_>>()
            };
            let labels = drawn(&shown.lead, shown.labels);
            let rest = shown.rest.as_deref().unwrap_or_default();
            let rest_labels = drawn(rest, shown.rest_labels);
            item.context = Some(ContextView {
                lead: cx.new(|cx| {
                    TextInput::read_only(&shown.lead, cx)
                        .with_mark(shown.marked, color, true, CONTEXT_MARK_HEIGHT)
                        .with_note_labels(labels)
                        .paragraph_gap(12.)
                }),
                rest: shown.rest.map(|rest| {
                    cx.new(|cx| {
                        TextInput::read_only(&rest, cx)
                            .with_note_labels(rest_labels)
                            .paragraph_gap(12.)
                    })
                }),
                footnotes: shown.footnotes,
            });
        }
        cx.notify();
    }

    pub(crate) fn copy_text(&mut self, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.info(ryn_text::text!("book-copied"), cx);
    }

    pub fn copy_all_annotations(&mut self, cx: &mut Context<Self>) {
        if self.annotations.is_none() {
            return;
        }
        let Some(text) = self.state.highlights_copy_text() else {
            return;
        };
        self.copy_text(text, cx);
    }

    pub fn select_book(&mut self, book: BookId, cx: &mut Context<Self>) {
        self.select_book_by(book, |s| s.open_book(book), cx);
    }

    pub(crate) fn select_book_by(
        &mut self,
        book: BookId,
        open: impl FnOnce(&mut ViewState),
        cx: &mut Context<Self>,
    ) {
        self.show_book_page(book, open, cx);
        self.book.focus_action = true;
        self.load_detail(book, cx);
    }

    pub(crate) fn show_book_page(
        &mut self,
        book: BookId,
        open: impl FnOnce(&mut ViewState),
        cx: &mut Context<Self>,
    ) {
        self.nav(cx, open);
        self.book.after_focus = None;
        self.book.edit_waiting = None;
        self.book.held = crate::book::held::Held::No;
        self.book.said = None;
        self.book.rating_timer = Task::ready(());
        self.book.focus_tabs = false;
        self.leave_highlights_of_other(book, cx);
    }

    pub(crate) fn load_detail(&mut self, book: BookId, cx: &mut Context<Self>) {
        let Some(request) = self.state.detail_request(book) else {
            return;
        };
        self.wait_for_detail(book, cx);
        let asked = request.clone();
        let unsaved = crate::shared::unsaved_notes(cx);
        self.call_result(
            None,
            cx,
            move |backend| {
                let detail = ryn_view::book::actions::load_detail(backend, &request);
                let waiting = match &detail {
                    Ok(Some(detail)) => ryn_view::book::actions::load_waiting_reviews(
                        backend, &unsaved, &request, detail,
                    ),
                    _ => Vec::new(),
                };
                let only_a_copy = ryn_view::edit::writes::why_only_a_copy(backend);
                (detail, waiting, only_a_copy)
            },
            move |view, (detail, waiting, only_a_copy), cx| {
                let detail = match detail {
                    Ok(detail) => detail,
                    Err(error) => {
                        view.state.notices.failure(error, |reason| {
                            ryn_text::text!("book-details-not-loaded", reason = reason)
                        });
                        view.close_menu_without_detail(&asked.target);
                        if view.state.failed_load_left_no_detail(&asked) {
                            view.detail_failed(cx);
                        }
                        view.end_edit_wait(book);
                        return;
                    }
                };
                let gone = detail.is_none();
                let loaded = view.state.apply_book_detail(&asked, detail);
                view.stop_sample_of_closed_sheet(cx);
                match loaded {
                    DetailLoaded::Ignored if gone => view.close_menu_without_detail(&asked.target),
                    DetailLoaded::Ignored => {}
                    DetailLoaded::BackToLibrary => view.back_to_library(cx),
                    DetailLoaded::Stored { highlights } => {
                        view.state.page_took_details(&asked, only_a_copy.is_some());
                        if let Some(why) = only_a_copy
                            && view.end_edit_wait(book)
                        {
                            view.error(why, cx);
                        }
                        view.detail_came(book);
                        let Some(detail) = view.state.book.detail.clone() else {
                            return;
                        };
                        view.state.book.apply_waiting_reviews(&asked, waiting);
                        view.detail_loaded(&asked, &detail, cx);
                        if highlights {
                            view.build_highlights(&detail, cx);
                        }
                    }
                }
            },
        );
    }

    /// Such a menu does not draw, but its backdrop takes the next click.
    fn close_menu_without_detail(&mut self, of: &BookTarget) {
        if self.library().as_ref() == Some(&of.library)
            && self.open_menu_book() == Some(of.book)
            && self.state.held_menu_detail(of.book).is_none()
        {
            self.desk.menu = None;
            self.book.in_place = None;
        }
    }

    fn change_book(
        &mut self,
        task: LongTask,
        busy: &str,
        failed: impl FnOnce(&str) -> String + 'static,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend, &BookTarget) -> ApiResult<String> + Send + 'static,
    ) {
        let Some(target) = self.state.book_target() else {
            return;
        };
        let step = Step::of(busy, self.state.place_of(&target.library), target.book);
        let work = long_tasks(cx).during(task, self.state.server.computer(), move |backend| {
            work(backend, &target)
        });
        self.call(Some(step), failed, cx, work, move |view, message, cx| {
            view.book_changed(message, None, None, cx)
        });
    }

    /// A book menu over the library or Stats keeps its book: the new list can leave the book out.
    fn book_changed(
        &mut self,
        message: String,
        said: Option<String>,
        done: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.state.apply_book_change(message);
        if let Some(words) = done {
            self.state.checked(words);
        }
        if let Some(words) = said {
            self.say_on_page(words);
        }
        let held = self.book_menu_in_place().map(|(book, _)| book);
        self.refresh_then(cx, move |view, cx| {
            if let Some(book) = held
                && view.book_menu_in_place().is_some()
                && view.state.book.selected != Some(book)
            {
                view.state.hold_book_menu(book);
                view.load_detail(book, cx);
            }
        });
    }

    pub(super) fn change_field(&mut self, change: BookChange, cx: &mut Context<Self>) {
        let stores = crate::shared::open_stores(cx);
        let request = self.state.begin_field_change(&stores, change);
        cx.notify();
        if let Some(request) = request {
            self.send_field_change(request, cx);
        }
    }

    fn send_field_change(&mut self, request: FieldChangeRequest, cx: &mut Context<Self>) {
        let asked = request.clone();
        self.call_result(
            None,
            cx,
            move |backend| ryn_view::book::actions::send_field_change(backend, &request),
            move |view, result, cx| view.field_change_ended(asked, result, cx),
        );
    }

    pub(crate) fn field_change_ended(
        &mut self,
        asked: FieldChangeRequest,
        result: ApiResult<()>,
        cx: &mut Context<Self>,
    ) {
        let store = asked.store_at_end();
        self.end_change(&store, cx, |view, cx| {
            view.take_field_change(asked, result, cx);
        });
    }

    fn take_field_change(
        &mut self,
        asked: FieldChangeRequest,
        result: ApiResult<()>,
        cx: &mut Context<Self>,
    ) {
        let shows_refusal = self.shows_refusal_of_quit();
        let refused = self.state.refused_field_changes();
        let applied = self.state.apply_field_change(&asked, result);
        if self.state.refused_field_changes() != refused {
            self.change_refused(shows_refusal, cx);
        }
        match applied {
            FieldChangeApplied::Confirmed => {
                self.book_changed(String::new(), asked.change.said(), asked.reread, cx)
            }
            FieldChangeApplied::RolledBack => {
                self.progress_rolled_back(&asked, cx);
                cx.notify();
            }
            FieldChangeApplied::Next(next) => self.send_field_change(next, cx),
            FieldChangeApplied::Stale => {}
        }
    }

    fn progress_rolled_back(&mut self, asked: &FieldChangeRequest, cx: &mut Context<Self>) {
        if !matches!(asked.change, BookChange::Progress(_)) {
            return;
        }
        let row = self
            .state
            .book
            .detail
            .as_ref()
            .filter(|d| d.row.id == asked.target.book)
            .map(|d| d.row.clone());
        if let Some(row) = row {
            self.fill_progress(Some(asked.target.library.clone()), &row, cx);
        }
    }

    pub(crate) fn fill_progress(
        &mut self,
        library: Option<LibraryId>,
        row: &ryn_api::BookRow,
        cx: &mut Context<Self>,
    ) {
        let book = &mut self.state.book;
        self.inputs.progress.update(cx, |input, cx| {
            input.set_a11y_label(ryn_text::text!("book-progress-spoken"));
            if let Some(text) = book.progress_field(library, row, &input.text()) {
                input.sync_text(&text, cx);
            }
        });
    }

    pub(crate) fn say_on_page(&mut self, words: String) {
        self.book.said_count += 1;
        self.book.said = Some(words);
        self.book.said_on = Some(self.state.screen);
    }

    /// No words of the page: the status button has the focus again when the menu closes, and says
    /// the new status.
    pub fn set_status(&mut self, status: Option<ReadingStatus>, cx: &mut Context<Self>) {
        self.change_field(BookChange::Status(status), cx);
    }

    pub fn set_rating(&mut self, rating: Option<u8>, cx: &mut Context<Self>) {
        self.change_field(BookChange::Rating(rating), cx);
    }

    pub fn set_shelf(&mut self, shelf: String, on: bool, cx: &mut Context<Self>) {
        self.change_field(BookChange::Shelf { name: shelf, on }, cx);
    }

    pub(crate) fn add_shelf(&mut self, name: String, cx: &mut Context<Self>) {
        let Some(name) = ryn_api::smart::shelf_name(&name) else {
            return;
        };
        self.inputs
            .shelf_name
            .update(cx, |input, cx| input.set_text("", cx));
        if self.desk.menu == Some(Menu::SelectionShelves) {
            let count = self.state.selected_rows().len();
            let said = ryn_view::many::shelf_added(count, &name);
            self.set_selection_shelf(name, true, Some(said), cx);
            return;
        }
        self.desk.menu = None;
        self.book.more_sub.close();
        self.set_shelf(name, true, cx);
    }

    pub fn save_review(&mut self, cx: &mut Context<Self>) {
        self.state.book.editing_review = false;
        self.flush_review(cx);
    }

    pub(crate) fn save_progress(&mut self, cx: &mut Context<Self>) {
        let text = self.inputs.progress.read(cx).text();
        let Some(percent) = self.state.progress_request(&text) else {
            cx.notify();
            return;
        };
        self.state.book.progress_field_set(text);
        self.change_field(BookChange::Progress(percent), cx);
    }

    pub fn fetch_metadata(&mut self, cx: &mut Context<Self>) {
        self.change_book(
            LongTask::FetchDetails,
            ryn_text::text!("book-fetching-metadata"),
            |reason| ryn_text::text!("book-metadata-not-fetched", reason = reason),
            cx,
            ryn_view::book::actions::fetch_metadata,
        );
    }

    pub fn count_words(&mut self, cx: &mut Context<Self>) {
        self.change_book(
            LongTask::CountWords,
            ryn_text::text!("book-counting-words"),
            |reason| ryn_text::text!("book-words-not-counted", reason = reason),
            cx,
            ryn_view::book::actions::count_words,
        );
    }

    pub fn send_progress(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.send_progress_request() else {
            return;
        };
        cx.notify();
        self.call(
            Some(Step::of(
                ryn_text::text!("book-sending-progress"),
                self.state.place_of(&request.target.library),
                (request.target.book, &request.service),
            )),
            |reason| ryn_text::text!("book-progress-not-sent", reason = reason),
            cx,
            {
                let request = request.clone();
                move |backend| ryn_view::book::actions::send_service_progress(backend, &request)
            },
            move |view, sent, _| view.state.apply_progress_sent(&request, sent),
        );
    }

    pub(crate) fn copy_step_here(&self, target: &BookTarget) -> Step {
        let device = self.state.sync.device();
        copy_step(
            ryn_text::text!("book-copying-to-device"),
            self.state.place_of(&target.library),
            target.book,
            device.map(|device| DeviceIdentity::of(device.key.as_deref(), &device.mount_point)),
        )
    }

    pub fn send_to_device(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.state.book_target() else {
            return;
        };
        let step = self.copy_step_here(&target);
        let work = long_tasks(cx).during(
            LongTask::SendToDevice,
            self.state.server.computer(),
            move |backend| ryn_view::book::actions::send_to_device(backend, &target),
        );
        self.call(
            Some(step),
            |reason| ryn_text::text!("book-not-copied-to-device", reason = reason),
            cx,
            work,
            |view, report, cx| {
                view.sent_to_device(report);
                view.refresh(cx);
                view.load_device_contents(cx);
            },
        );
    }

    pub fn remove_book(&mut self, cx: &mut Context<Self>) {
        if !self.state.book.confirm_removal() {
            cx.notify();
            return;
        }
        let Some(book) = self.state.book.selected else {
            return;
        };
        self.hold_book_removal(book, cx);
    }

    pub fn hold_book_removal(&mut self, book: BookId, cx: &mut Context<Self>) {
        let Some(library) = self.state.library.current.clone() else {
            return;
        };
        let text = self.state.removed_book_text(book);
        let key = self.state.pend_removal(library.clone(), vec![book]);
        let target = BookTarget {
            library: library.clone(),
            book,
        };
        self.hold_removal(library, vec![book], key, text, cx, move |backend| {
            ryn_view::book::actions::remove_book(backend, &target)
        });
    }

    pub(crate) fn hold_removal(
        &mut self,
        library: LibraryId,
        books: Vec<BookId>,
        key: u64,
        text: String,
        cx: &mut Context<Self>,
        run: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
    ) {
        let id = self.hold_change(
            text,
            run,
            move |view, _, _| view.state.end_removal(key),
            move |view, cx| {
                view.state.undo_removal(key);
                view.refresh(cx);
            },
            cx,
        );
        if let Some(entry) = self.desk.held.iter_mut().find(|entry| entry.id == id) {
            let target: BTreeSet<_> = books.iter().copied().collect();
            entry.step = Step::quiet("removal", self.state.place_of(&library), target);
            entry.touched = Touched::whole_books(&library, books);
            entry.removes_from = Some(library);
        }
    }

    pub fn set_available_offline(&mut self, on: bool, cx: &mut Context<Self>) {
        let Some(target) = self.state.book_target() else {
            return;
        };
        let asked = target.clone();
        let step = Step::of(
            ryn_text::text!("book-keeping-offline"),
            self.state.place_of(&target.library),
            target.book,
        );
        let work = move |backend: &dyn Backend| {
            ryn_view::book::actions::set_available_offline(backend, &target, on)
        };
        let done = move |view: &mut Self, books, cx: &mut Context<Self>| {
            let said = ryn_view::book::offline_said(on);
            view.state.apply_available_offline(&asked, books);
            if let Some(words) = said {
                view.say_offline_kept(words, cx);
            }
            cx.notify();
        };
        let failed = |reason: &str| ryn_text::text!("library-list-not-updated", reason = reason);
        if on {
            let work =
                long_tasks(cx).during(LongTask::KeepOffline, self.state.server.computer(), work);
            self.call(Some(step), failed, cx, work, done);
        } else {
            self.store_change(step, failed, cx, Touched::default(), work, done);
        }
    }

    fn say_offline_kept(&mut self, words: &'static str, cx: &mut Context<Self>) {
        self.desk.announcement = Some(words);
        self.book.offline_said = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(OFFLINE_SAID_FOR).await;
            let _ = this.update(cx, |view, cx| {
                if view.desk.announcement == Some(words) {
                    view.desk.announcement = None;
                    cx.notify();
                }
            });
        });
    }

    pub fn open_book(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.state.book_target() else {
            return;
        };
        self.call(
            None,
            |reason| ryn_text::text!("book-not-opened", reason = reason),
            cx,
            move |backend| ryn_view::book::actions::open_book(backend, &target),
            |_, path, cx| cx.open_with_system(&path),
        );
    }

    pub fn set_book_tab(&mut self, tab: BookTab, window: &mut Window, cx: &mut Context<Self>) {
        self.show_book_tab(tab, true, window, cx);
    }

    pub(crate) fn show_book_tab(
        &mut self,
        tab: BookTab,
        opened: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.book.book_tab = tab;
        self.book.rating_hover = None;
        if tab == BookTab::Highlights {
            self.show_annotations(opened, window, cx);
        } else if tab == BookTab::Accessibility {
            self.load_accessibility(cx);
        }
        cx.notify();
    }
}
