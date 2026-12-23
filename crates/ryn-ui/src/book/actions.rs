//! The desktop adapters of the book screen and of the highlights: `impl LibraryWindow`
//! methods, and the text inputs of the highlights dialog.

use ryn_view::book::dialog::moved_index;
use ryn_view::book::{
    BookChange, BookTarget, DetailLoaded, FieldChangeApplied, FieldChangeRequest,
};

use crate::window::prelude::*;

/// The height of the box behind each row of a highlight of 29 px a line (`.quote mark`:
/// the 25 px of the text and 2 px over and under it). The rows meet without a gap.
pub(crate) const QUOTE_MARK_HEIGHT: f32 = 29.0;
/// The height of the box behind each row of the highlight in its context of 26 px a line
/// (`.ctx mark`: the 23 px of the text and 1 px over and under it).
pub(crate) const CONTEXT_MARK_HEIGHT: f32 = 25.0;

/// How long the live status of the highlights says a saved note, as a toast stays.
const HIGHLIGHTS_SAID_FOR: Duration = Duration::from_secs(6);
/// How long the status of the window says "Kept on this computer", as a toast stays.
const OFFLINE_SAID_FOR: Duration = Duration::from_secs(6);

/// The text inputs of one annotation of the highlights dialog (`BookState::highlights`),
/// at the same index.
pub(crate) struct DialogItem {
    pub(crate) quote: Entity<TextInput>,
    pub(crate) note: Option<Entity<TextInput>>,
    pub(crate) context: Option<ContextView>,
    pub(crate) editing: Option<NoteEditor>,
    /// The focus of the row of the highlight: a tab stop. After a note editor closes or a
    /// highlight goes, the focus goes to a row, not to the window. A kept annotation keeps
    /// it when the dialog builds its inputs again.
    pub(crate) row: FocusHandle,
}

/// The open note editor of a highlight.
pub(crate) struct NoteEditor {
    pub(crate) input: Entity<TextInput>,
    /// The text that the editor opened with. The stored note can change below an open
    /// editor, so this text, not the note, says if the user changed something
    /// (`ViewState::typed_note`). `None`: the editor opened with a typed text that was not
    /// stored.
    pub(crate) opened: Option<String>,
}

/// The shown context of a highlight: the text up to the highlight, and with a note, the
/// text after it. The note shows between the two.
pub(crate) struct ContextView {
    pub(crate) lead: Entity<TextInput>,
    pub(crate) rest: Option<Entity<TextInput>>,
    pub(crate) footnotes: Vec<ryn_api::Footnote>,
}

/// The desk part of the highlights dialog: one read-only text for each highlight and
/// note, so the user can select and copy any part. `ryn_view::book::HighlightsDialog`
/// holds the book and its annotations.
pub(crate) struct AnnotationsDialog {
    pub(crate) items: Vec<DialogItem>,
    pub(crate) focus: FocusHandle,
    /// What the live status of the list says to a screen reader ("Note saved."), with its
    /// turn: each one is a new node, so a screen reader says each one.
    pub(crate) said: Option<(u64, String)>,
    /// The turn of the last thing that the live status said.
    pub(crate) said_turn: u64,
}

impl LibraryWindow {
    fn dialog_items(annotations: &[Annotation], cx: &mut Context<Self>) -> Vec<DialogItem> {
        annotations
            .iter()
            .map(|annotation| {
                // The highlight is marked in its colour (`.quote mark`).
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

    /// Shows the Highlights tab. With the keyboard, the focus goes to the first highlight
    /// of the list: the list itself has no name, and Orca says only "Readwyn frame" for it.
    /// Without a highlight the focus stays on the tab, and a live status says that the list
    /// is empty. After a click, the focus goes to the list.
    pub fn open_annotations(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_annotations(true, window, cx);
    }

    /// Shows the Highlights tab. `opened`: Return, Space, or a click opened the tab, and an
    /// empty list says so. An arrow key that only shows the tab says nothing more: the name
    /// of the tab already says "Highlights 0", and the status comes before it
    /// (`docs/ui/accessibility.md`, "The robots").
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

    /// Builds the inputs of `annotations` again. `kept` gives the index of each annotation
    /// in the dialog before: a kept annotation keeps its open note editor, its open
    /// context, and the focus of its row, and the hover follows it.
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
        items
    }

    /// The highlights of `detail` show. A typed note of the book that showed before goes to
    /// the library (`crate::book::typed_notes`).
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
            cx,
            move |backend| ryn_view::book::actions::reload_annotations(backend, &request),
            move |view, detail: BookDetail, cx| view.apply_reloaded(detail, &asked, cx),
        );
    }

    /// [`Self::reload_annotations`], then the focus goes to the row of the annotation
    /// `focus` (an id), else to the list (`focus_highlight_with_id`).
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

    /// Gives the focus to the row of the annotation with the id `id`. Without that row,
    /// the focus goes to the views of the Notebook, or on the book screen to the list:
    /// it does not fall to the window.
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

    /// The live status of the highlights says `text` for a few seconds.
    pub(crate) fn say_in_highlights(&mut self, text: String, cx: &mut Context<Self>) {
        let Some(dialog) = &mut self.annotations else {
            return;
        };
        dialog.said_turn += 1;
        let turn = dialog.said_turn;
        dialog.said = Some((turn, text));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HIGHLIGHTS_SAID_FOR).await;
            // No frame: the status draws nothing, and a screen reader said it already. The
            // next frame takes it away. A frame for it alone was a frame of an idle screen.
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
        let text = annotation.note.clone().unwrap_or_default();
        if let Some(editor) = self.open_note_editor(index, &text, window, cx) {
            // The text of the field: it can have other line ends than the note.
            editor.opened = Some(editor.input.read(cx).text());
            window.focus(&editor.input.focus_handle(cx));
            cx.notify();
        }
    }

    /// Opens the note editor of annotation `index` with `text`, as a text that is not stored
    /// ([`NoteEditor::opened`]). The focus does not move.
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
            // The `.inp` of the note editor draws the edge; the text has none of its own.
            // The field is `NOTE_EDITOR_HEIGHT` with the 5 px over and under the text and
            // the 1 px edge (`NotebookEdit.dc.html`).
            let mut input = TextInput::multiline(ryn_text::text!("book-note-placeholder"), cx)
                .bare()
                .min_height(crate::book::highlights::NOTE_EDITOR_HEIGHT - 12.);
            input.set_text(text, cx);
            input
        });
        // Return saves the note; Shift+Return starts a new line.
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
            input,
            opened: None,
        }))
    }

    /// Closes the note editor of annotation `index` without a save (Cancel, Escape). The
    /// focus goes back to the row of the highlight, not to the window.
    pub fn cancel_annotation_edit(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(item) = self
            .annotations
            .as_mut()
            .and_then(|d| d.items.get_mut(index))
        {
            item.editing = None;
            window.focus(&item.row);
            cx.notify();
        }
    }

    pub fn annotation_editor(&self, index: usize) -> Option<Entity<TextInput>> {
        let item = self.annotations.as_ref()?.items.get(index)?;
        Some(item.editing.as_ref()?.input.clone())
    }

    /// Stores the edited note of annotation `index`. An empty note removes the note. The
    /// editor closes, the focus goes back to the row of the highlight (it says the note),
    /// and a live status says that the note is saved.
    pub fn save_annotation(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.state.highlight_target() else {
            return;
        };
        let Some(item) = self.annotations.as_ref().and_then(|d| d.items.get(index)) else {
            return;
        };
        let Some(editor) = &item.editing else { return };
        let Some(edit) = self
            .state
            .book
            .note_edit(index, editor.input.read(cx).text())
        else {
            return;
        };
        let id = edit.id.clone();
        let saved = target.clone();
        let said = if matches!(edit.change.note, Some(Some(_))) {
            ryn_text::text!("book-note-saved")
        } else {
            ryn_text::text!("book-note-removed")
        };
        self.call_in(
            Some(ryn_text::text!("book-saving-note")),
            window,
            cx,
            move |backend| ryn_view::book::actions::save_annotation(backend, &target, edit),
            move |view, (), window, cx| {
                // The saved note replaces an older text that was not stored.
                view.book.unstored_notes.take(&saved, &id);
                // The saved note closes its editor. The editors of the other notes stay.
                if let Some(item) = view
                    .state
                    .book
                    .dialog_index_of(&id)
                    .and_then(|index| view.annotations.as_mut()?.items.get_mut(index))
                {
                    item.editing = None;
                    window.focus(&item.row);
                }
                view.say_in_highlights(said.to_owned(), cx);
                view.reload_annotations(cx)
            },
        );
    }

    /// Deletes annotation `index`. The focus does not move: [`Self::delete_annotation_in`]
    /// is the delete of the button "Delete highlight".
    pub fn delete_annotation(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some((target, annotation)) = self.begin_delete_annotation(index) else {
            return;
        };
        let id = annotation.id.clone();
        let restore = target.clone();
        self.call(
            Some(ryn_text::text!("book-deleting-highlight")),
            cx,
            move |backend| ryn_view::book::actions::delete_annotation(backend, &target, &id),
            move |view, (), cx| {
                view.annotation_deleted(restore, annotation, cx);
                view.reload_annotations(cx)
            },
        );
    }

    /// The delete of the button "Delete highlight" of annotation `index`. If the focus was
    /// in its row, it goes to the row of the highlight that shows after it, else before
    /// it, once the list loads again: it does not fall to the window.
    pub fn delete_annotation_in(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let refocus = self.desk.focused_highlight == Some(index);
        let next = self.highlight_beside(index);
        let Some((target, annotation)) = self.begin_delete_annotation(index) else {
            return;
        };
        let id = annotation.id.clone();
        let restore = target.clone();
        self.call_in(
            Some(ryn_text::text!("book-deleting-highlight")),
            window,
            cx,
            move |backend| ryn_view::book::actions::delete_annotation(backend, &target, &id),
            move |view, (), window, cx| {
                view.annotation_deleted(restore, annotation, cx);
                if refocus {
                    view.reload_annotations_then_focus(next, window, cx);
                } else {
                    view.reload_annotations(cx);
                }
            },
        );
    }

    fn begin_delete_annotation(&self, index: usize) -> Option<(BookTarget, Annotation)> {
        let target = self.state.highlight_target()?;
        let annotation = self.state.book.dialog_annotation(index).cloned()?;
        Some((target, annotation))
    }

    /// The toast says the delete, with its Undo: of a delete of this window, or of the reader
    /// that closed while its own toast offered the Undo.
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
        self.state.book.offer_undo(undo, self.desk.message_seq);
    }

    /// The Highlights tab closes. A typed note goes to the library
    /// (`crate::book::typed_notes`).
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

    /// Moves the keyboard focus to the highlighted text of annotation `index`, so Cmd+A
    /// and Cmd+C work on it.
    pub fn focus_annotation(&self, index: usize, window: &mut Window, cx: &App) {
        if let Some(item) = self.annotations.as_ref().and_then(|d| d.items.get(index)) {
            window.focus(&item.quote.focus_handle(cx));
        }
    }

    pub fn annotation_input(&self, index: usize) -> Option<Entity<TextInput>> {
        let dialog = self.annotations.as_ref()?;
        dialog.items.get(index).map(|item| item.quote.clone())
    }

    /// The field "New shelf" of the shelves menu of the book page.
    pub fn shelf_name_input(&self) -> Entity<TextInput> {
        self.inputs.shelf_name.clone()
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
            // The paragraphs of the context are 12 px apart, and the label of a footnote is
            // a `<sup>` in `accent-ink`: "1" over the room of "¹" (`NotebookContext.dc.html`).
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

    /// The read-only context text of annotation `index` up to and with the highlight,
    /// while it is shown.
    pub fn context_input(&self, index: usize) -> Option<Entity<TextInput>> {
        Some(self.context_view(index)?.lead.clone())
    }

    /// The read-only context text after the note of annotation `index`, while it is shown.
    pub fn context_rest_input(&self, index: usize) -> Option<Entity<TextInput>> {
        self.context_view(index)?.rest.clone()
    }

    fn context_view(&self, index: usize) -> Option<&ContextView> {
        self.annotations
            .as_ref()?
            .items
            .get(index)?
            .context
            .as_ref()
    }

    pub(crate) fn copy_text(&mut self, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.info(ryn_text::text!("book-copied"), cx);
    }

    pub fn copy_all_annotations(&mut self, cx: &mut Context<Self>) {
        if self.annotations.is_none() {
            return;
        }
        let Some(text) = self.state.book.highlights_copy_text() else {
            return;
        };
        self.copy_text(text, cx);
    }

    pub fn select_book(&mut self, book: BookId, cx: &mut Context<Self>) {
        self.select_book_by(book, |s| s.open_book(book), cx);
    }

    /// [`Self::select_book`], with `open` in place of `ViewState::open_book`.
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

    /// Shows the page of `book` with `open`. A menu or a sheet that an earlier book waited
    /// for does not open on this one, and what the page said of an earlier book goes.
    pub(crate) fn show_book_page(
        &mut self,
        book: BookId,
        open: impl FnOnce(&mut ViewState),
        cx: &mut Context<Self>,
    ) {
        self.nav(open);
        self.book.after_focus = None;
        self.book.edit_waiting = None;
        self.book.held = crate::book::held::Held::No;
        self.book.said = None;
        self.book.rating_timer = Task::ready(());
        self.book.focus_tabs = false;
        self.leave_highlights_of_other(book, cx);
    }

    /// Loads the detail of `book`. If it has not come after `BookScreen::skeleton_delay`,
    /// the skeleton of the page shows (`LibraryWindow::wait_for_detail`).
    pub(crate) fn load_detail(&mut self, book: BookId, cx: &mut Context<Self>) {
        let Some(request) = self.state.detail_request(book) else {
            return;
        };
        self.wait_for_detail(book, cx);
        let asked = request.clone();
        self.call(
            None,
            cx,
            move |backend| ryn_view::book::actions::load_detail(backend, &request),
            move |view, detail: Option<BookDetail>, cx| match view
                .state
                .apply_book_detail(&asked, detail)
            {
                DetailLoaded::Ignored => {}
                DetailLoaded::BackToLibrary => view.back_to_library(cx),
                DetailLoaded::Stored { highlights } => {
                    view.detail_came(book);
                    let Some(detail) = view.state.book.detail.clone() else {
                        return;
                    };
                    view.detail_loaded(&detail, cx);
                    if highlights {
                        view.build_highlights(&detail, cx);
                    }
                }
            },
        );
    }

    /// Runs `work` on the selected book. Once the change is stored, the toast says the
    /// message of `work`, and the list and the detail load again ([`Self::book_changed`]).
    fn change_book(
        &mut self,
        busy: Option<&str>,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend, &BookTarget) -> ApiResult<String> + Send + 'static,
    ) {
        let Some(target) = self.state.book_target() else {
            return;
        };
        self.call(
            busy,
            cx,
            move |backend| work(backend, &target),
            move |view, message, cx| view.book_changed(message, None, None, cx),
        );
    }

    /// The steps after the library stored a change of the selected book: the toast
    /// `message`, the toast with a check `done` (`BookReread.dc.html`), the words `said` that
    /// the page says to a screen reader, and a new list and detail. The menu of a book over
    /// the library or Stats keeps its book: the list that the change loads again can leave
    /// the book out.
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

    /// Changes one field of the selected book (`ryn_view::book::pending`): the page and the
    /// list show the new value at once, before the reply. A stored change runs the steps
    /// of [`Self::book_changed`] with `said` and `done`. A refused change shows the value
    /// from before again, and the toast says why, also after a switch of the library. The
    /// reply of an older change of the same field changes nothing.
    fn change_field(
        &mut self,
        change: BookChange,
        said: Option<String>,
        done: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(request) = self.state.begin_field_change(change) else {
            return;
        };
        cx.notify();
        let asked = request.clone();
        self.call_result(
            None,
            cx,
            move |backend| ryn_view::book::actions::send_field_change(backend, &request),
            move |view, result, cx| match view.state.apply_field_change(&asked, result) {
                FieldChangeApplied::Confirmed => view.book_changed(String::new(), said, done, cx),
                FieldChangeApplied::RolledBack => {
                    view.progress_rolled_back(&asked, cx);
                    cx.notify();
                }
                FieldChangeApplied::Stale => {}
            },
        );
    }

    /// After a refused progress, the progress field shows the progress of the book again,
    /// not the text that the library did not store.
    fn progress_rolled_back(&mut self, asked: &FieldChangeRequest, cx: &mut Context<Self>) {
        if !matches!(asked.change, BookChange::Progress(_)) {
            return;
        }
        let Some(detail) = self
            .state
            .book
            .detail
            .as_ref()
            .filter(|d| d.row.id == asked.target.book)
        else {
            return;
        };
        let text = ryn_view::book::progress_text(detail.row.percent_read);
        self.inputs
            .progress
            .update(cx, |input, cx| input.sync_text(&text, cx));
    }

    /// The page of the book says `words` to a screen reader, once: a change that nothing
    /// else on the page says (`docs/ui/accessibility.md`, "The robots").
    pub(crate) fn say_on_page(&mut self, words: String) {
        self.book.said_count += 1;
        self.book.said = Some(words);
        // The menu of a book over the library or Stats says its change there
        // (`BookScreen::book_said`).
        self.book.said_on = Some(self.state.screen);
    }

    /// The status button has the focus again when the menu closes, and says the new status:
    /// the page does not say it too. Otherwise a screen reader hears it three times, from
    /// the page, from the words of the book, and from the button (`docs/ui/accessibility.md`,
    /// "The robots").
    pub fn set_status(&mut self, status: Option<ReadingStatus>, cx: &mut Context<Self>) {
        // "Reading" of a finished book starts a new read: the toast says that the finish
        // stays (`BookReread.dc.html`).
        let reread = self.reread_said(status);
        // The button has its new name in the frame where the menu closes: otherwise it says
        // the old status first, before the reply (`docs/ui/accessibility.md`, "The robots").
        self.change_field(BookChange::Status(status), None, reread, cx);
    }

    /// The toast of a new read if `status` sets the selected book, a finished book, back to
    /// Reading (`ryn_view::book::reread_said`).
    pub(crate) fn reread_said(&self, status: Option<ReadingStatus>) -> Option<String> {
        let detail = self
            .state
            .book
            .detail
            .as_ref()
            .filter(|d| self.state.book.selected == Some(d.row.id))?;
        ryn_view::book::reread_said(detail, detail.row.status, status)
    }

    pub fn set_rating(&mut self, rating: Option<u8>, cx: &mut Context<Self>) {
        // The page shows the new rating at once: the next arrow key steps from it.
        // Otherwise each arrow key steps from the rating before the reply, so quick keys
        // give the same rating again (`docs/ui/accessibility.md`, "The robots").
        self.change_field(BookChange::Rating(rating), None, None, cx);
    }

    pub fn set_shelf(&mut self, shelf: String, on: bool, cx: &mut Context<Self>) {
        let said = ryn_view::book::shelf_said(&shelf, on);
        self.change_field(BookChange::Shelf { name: shelf, on }, Some(said), None, cx);
    }

    pub(crate) fn add_shelf(&mut self, name: String, cx: &mut Context<Self>) {
        let Some(name) = ryn_view::book::shelf_name(&name) else {
            return;
        };
        self.inputs
            .shelf_name
            .update(cx, |input, cx| input.set_text("", cx));
        if self.desk.menu == Some(Menu::SelectionShelves) {
            // The new shelf is said: otherwise Return in the field takes the books in
            // silence (`docs/ui/accessibility.md`, "The robots").
            let count = self.state.selected_rows().len();
            let said = ryn_view::many::shelf_added(count, &name);
            self.set_selection_shelf(name, true, cx);
            self.say_selection(said, cx);
            return;
        }
        // The menu closes, and the focus goes back to "Add to shelf": otherwise the field
        // keeps the focus, and the new shelf is said nowhere but in "Added to …"
        // (`docs/ui/accessibility.md`, "The robots").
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
        // Return in the field and "Set" both say the stored progress
        // (`docs/ui/accessibility.md`, "The robots").
        let said = ryn_view::book::progress_said(percent);
        self.change_field(BookChange::Progress(percent), Some(said), None, cx);
    }

    pub fn fetch_metadata(&mut self, cx: &mut Context<Self>) {
        self.change_book(
            Some(ryn_text::text!("book-fetching-metadata")),
            cx,
            ryn_view::book::actions::fetch_metadata,
        );
    }

    pub fn count_words(&mut self, cx: &mut Context<Self>) {
        self.change_book(
            Some(ryn_text::text!("book-counting-words")),
            cx,
            ryn_view::book::actions::count_words,
        );
    }

    /// The button of the alert of "Send progress to …": the backend sends the progress of the
    /// book to the service.
    pub fn send_progress(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.send_progress_request() else {
            return;
        };
        cx.notify();
        self.call(
            Some(ryn_text::text!("book-sending-progress")),
            cx,
            {
                let request = request.clone();
                move |backend| ryn_view::book::actions::send_service_progress(backend, &request)
            },
            move |view, sent, _| view.state.apply_progress_sent(&request, sent),
        );
    }

    pub fn send_to_device(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.state.book_target() else {
            return;
        };
        self.call(
            Some(ryn_text::text!("book-copying-to-device")),
            cx,
            move |backend| ryn_view::book::actions::send_to_device(backend, &target),
            |view, report, cx| {
                view.sent_to_device(report);
                view.refresh(cx);
                view.load_device_contents(cx);
            },
        );
    }

    /// "Remove book" of the alert: the book leaves the screen at once, and its removal waits
    /// in a held toast ([`Self::hold_book_removal`]).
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

    /// Hides `book` of the current library at once, and holds its removal in a held toast
    /// "Removed “Middlemarch”." (`docs/features.md`, "Remove from library"). Undo shows the
    /// book again, and nothing goes to the backend. The end of the toast removes it.
    pub fn hold_book_removal(&mut self, book: BookId, cx: &mut Context<Self>) {
        let Some(library) = self.state.library.current.clone() else {
            return;
        };
        let text = self.state.removed_book_text(book);
        let key = self.state.pend_removal(library.clone(), vec![book]);
        let target = BookTarget { library, book };
        self.hold_removal(key, text, cx, move |backend| {
            ryn_view::book::actions::remove_book(backend, &target)
        });
    }

    /// The held toast `text` of the pending removal `key` (`ViewState::pend_removal`): the
    /// end of the toast sends `run`, and Undo drops the removal. After either, the list
    /// loads again: after Undo it shows the books, after the end what the backend has.
    pub(crate) fn hold_removal(
        &mut self,
        key: u64,
        text: String,
        cx: &mut Context<Self>,
        run: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
    ) {
        self.hold_change(
            text,
            run,
            move |view, _, cx| {
                view.state.end_removal(key);
                view.refresh(cx);
            },
            move |view, cx| {
                view.state.undo_removal(key);
                view.refresh(cx);
            },
            cx,
        );
    }

    pub fn set_available_offline(&mut self, on: bool, cx: &mut Context<Self>) {
        let Some(target) = self.state.book_target() else {
            return;
        };
        let asked = target.clone();
        self.call(
            on.then_some(ryn_text::text!("book-keeping-offline")),
            cx,
            move |backend| ryn_view::book::actions::set_available_offline(backend, &target, on),
            move |view, books, cx| {
                let said = ryn_view::book::offline_said(on);
                view.state.apply_available_offline(&asked, books);
                if let Some(words) = said {
                    view.say_offline_kept(words, cx);
                }
                cx.notify();
            },
        );
    }

    /// A screen reader hears that the copy of "Available offline" is made, not only that it
    /// started (`docs/ui/accessibility.md`, "The robots"). The menu that started it can have
    /// been the menu of a book of the library, so the status of the window says it, on
    /// every screen, for a few seconds.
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
            cx,
            move |backend| ryn_view::book::actions::open_book(backend, &target),
            |_, path, cx| cx.open_with_system(&path),
        );
    }

    pub fn set_book_tab(&mut self, tab: BookTab, window: &mut Window, cx: &mut Context<Self>) {
        self.show_book_tab(tab, true, window, cx);
    }

    /// Shows `tab`. `opened` is false for an arrow key on the tabs, which only shows the
    /// tab (`show_annotations`).
    pub(crate) fn show_book_tab(
        &mut self,
        tab: BookTab,
        opened: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.book.book_tab = tab;
        if tab == BookTab::Highlights {
            self.show_annotations(opened, window, cx);
        } else if tab == BookTab::Accessibility {
            self.load_accessibility(cx);
        }
        cx.notify();
    }
}
