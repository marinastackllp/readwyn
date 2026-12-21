//! A text field with a single-line mode and a multi-line mode.
//!
//! Adapted from the `input` example of GPUI (Apache-2.0, Zed Industries). It supports
//! typing, IME composition, selection, the clipboard, and Unicode text such as Tamil.
//!
//! In the multi-line mode, the text wraps to the width of the field, Shift+Enter inserts
//! a line break, Up and Down move between visual rows, and Home and End go to the start
//! and end of the line. Enter submits in both modes, and Cmd+Enter always submits.
//!
//! The field takes the macOS editing keys: Option with an arrow or Backspace acts on
//! words, Command with an arrow or Backspace acts on lines, and Shift selects.

use std::ops::Range;

use gpui::{
    App, AvailableSpace, Bounds, ClipboardItem, Context, CursorStyle, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable, Global,
    GlobalElementId, Hsla, KeyBinding, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PaintQuad, Pixels, Point, ScrollHandle, ShapedLine, SharedString, Style,
    TextAlign, TextRun, UTF16Selection, UnderlineStyle, WeakEntity, Window, WrappedLine, actions,
    anchored, deferred, div, fill, point, prelude::*, px, relative, size,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::theme::{self, Theme};

actions!(
    text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        Up,
        Down,
        SelectLeft,
        SelectRight,
        SelectUp,
        SelectDown,
        SelectAll,
        Home,
        End,
        Paste,
        Cut,
        Copy,
        Submit,
        SubmitAlways,
        Newline,
        CloseMenu,
        WordLeft,
        WordRight,
        SelectWordLeft,
        SelectWordRight,
        SelectToLineStart,
        SelectToLineEnd,
        DocumentStart,
        DocumentEnd,
        SelectToDocumentStart,
        SelectToDocumentEnd,
        DeleteWordLeft,
        DeleteWordRight,
        DeleteToLineStart,
        DeleteToLineEnd,
        Undo,
        Redo,
    ]
);

#[path = "input_undo.rs"]
mod undo;

#[path = "input_text.rs"]
mod text;
pub(crate) use text::*;

#[path = "input_line.rs"]
mod line;
use line::TextElement;

pub const CONTEXT: &str = "TextInput";

/// The text that a single-line field draws. A single-line layout cannot hold a line
/// break, so each one is drawn as a space; the content keeps it. A line break and a space
/// are both one byte, so offsets into the content stay valid for the drawn text.
pub(crate) fn display_text(content: &str) -> SharedString {
    if content.contains(['\n', '\r']) {
        content.replace(['\n', '\r'], " ").into()
    } else {
        SharedString::from(content.to_owned())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuCommand {
    Cut,
    Copy,
    Paste,
    SelectAll,
}

impl MenuCommand {
    fn label(self) -> &'static str {
        match self {
            MenuCommand::Cut => ryn_text::text!("ui-input-cut"),
            MenuCommand::Copy => ryn_text::text!("ui-input-copy"),
            MenuCommand::Paste => ryn_text::text!("ui-input-paste"),
            MenuCommand::SelectAll => ryn_text::text!("ui-input-select-all"),
        }
    }

    fn shortcut(self) -> &'static str {
        match self {
            MenuCommand::Cut => "⌘X",
            MenuCommand::Copy => "⌘C",
            MenuCommand::Paste => "⌘V",
            MenuCommand::SelectAll => "⌘A",
        }
    }
}

pub(crate) fn menu_items(
    read_only: bool,
    has_selection: bool,
    can_paste: bool,
) -> Vec<(MenuCommand, bool)> {
    if read_only {
        return vec![
            (MenuCommand::Copy, has_selection),
            (MenuCommand::SelectAll, true),
        ];
    }
    vec![
        (MenuCommand::Cut, has_selection),
        (MenuCommand::Copy, has_selection),
        (MenuCommand::Paste, can_paste),
        (MenuCommand::SelectAll, true),
    ]
}

pub(crate) fn normalize_newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn bindings() -> Vec<KeyBinding> {
    let context = Some(CONTEXT);
    vec![
        crate::keys::binding("backspace", Backspace, context),
        crate::keys::binding("delete", Delete, context),
        crate::keys::binding("left", Left, context),
        crate::keys::binding("right", Right, context),
        crate::keys::binding("up", Up, context),
        crate::keys::binding("down", Down, context),
        crate::keys::binding("shift-left", SelectLeft, context),
        crate::keys::binding("shift-right", SelectRight, context),
        crate::keys::binding("shift-up", SelectUp, context),
        crate::keys::binding("shift-down", SelectDown, context),
        crate::keys::binding("cmd-a", SelectAll, context),
        crate::keys::binding("cmd-v", Paste, context),
        crate::keys::binding("cmd-c", Copy, context),
        crate::keys::binding("cmd-x", Cut, context),
        crate::keys::binding("home", Home, context),
        crate::keys::binding("end", End, context),
        crate::keys::binding("enter", Submit, context),
        crate::keys::binding("cmd-enter", SubmitAlways, context),
        crate::keys::binding("shift-enter", Newline, context),
        crate::keys::binding("escape", CloseMenu, context),
        crate::keys::binding("alt-left", WordLeft, context),
        crate::keys::binding("alt-right", WordRight, context),
        crate::keys::binding("alt-shift-left", SelectWordLeft, context),
        crate::keys::binding("alt-shift-right", SelectWordRight, context),
        crate::keys::binding("cmd-left", Home, context),
        crate::keys::binding("cmd-right", End, context),
        crate::keys::binding("ctrl-a", Home, context),
        crate::keys::binding("ctrl-e", End, context),
        crate::keys::binding("cmd-shift-left", SelectToLineStart, context),
        crate::keys::binding("cmd-shift-right", SelectToLineEnd, context),
        crate::keys::binding("cmd-up", DocumentStart, context),
        crate::keys::binding("cmd-down", DocumentEnd, context),
        crate::keys::binding("cmd-shift-up", SelectToDocumentStart, context),
        crate::keys::binding("cmd-shift-down", SelectToDocumentEnd, context),
        crate::keys::binding("alt-backspace", DeleteWordLeft, context),
        crate::keys::binding("alt-delete", DeleteWordRight, context),
        crate::keys::binding("cmd-backspace", DeleteToLineStart, context),
        crate::keys::binding("cmd-delete", DeleteToLineEnd, context),
        crate::keys::binding("ctrl-k", DeleteToLineEnd, context),
        crate::keys::binding("cmd-z", Undo, context),
        crate::keys::binding("cmd-shift-z", Redo, context),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
}

/// The height of a hard line of `rows` visual rows. An empty line is the space between
/// two paragraphs: with a `gap`, it is that high, not a whole line (`.ctx p + p` of
/// `NotebookContext.dc.html`: 12 px).
fn hard_line_height(rows: usize, empty: bool, line_height: Pixels, gap: Option<Pixels>) -> Pixels {
    match gap {
        Some(gap) if empty => gap,
        _ => line_height * rows as f32,
    }
}

/// How far a single-line field shows its text moved to the left: `scroll`, kept between
/// the start of the text and its end with the caret. A field aligned right and wider than
/// its text moves the text to its right edge: the scroll is then negative.
fn field_scroll(
    scroll: Pixels,
    text_width: Pixels,
    width: Pixels,
    caret_width: Pixels,
    align_right: bool,
) -> Pixels {
    let room = width - caret_width - text_width;
    if align_right && room > px(0.) {
        return -room;
    }
    scroll
        .min((text_width + caret_width - width).max(px(0.)))
        .max(px(0.))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputEvent {
    Changed(String),
    Submitted(String),
}

#[derive(Clone)]
struct LaidLine {
    start: usize,
    /// The top of the line, relative to the text origin.
    y: Pixels,
    line: WrappedLine,
    /// The height of an empty line between two paragraphs (`TextInput::paragraph_gap`).
    gap: Option<Pixels>,
}

impl LaidLine {
    fn height(&self, line_height: Pixels) -> Pixels {
        hard_line_height(
            self.line.wrap_boundaries().len() + 1,
            self.line.len() == 0,
            line_height,
            self.gap,
        )
    }

    /// The local start offset of each visual row.
    fn row_starts(&self) -> Vec<usize> {
        let runs = self.line.runs();
        std::iter::once(0)
            .chain(
                self.line
                    .wrap_boundaries()
                    .iter()
                    .map(|b| runs[b.run_ix].glyphs[b.glyph_ix].index),
            )
            .collect()
    }
}

#[derive(Debug, Clone)]
struct Mark {
    range: Range<usize>,
    color: ryn_api::HighlightColor,
    reader_ink: bool,
    height: f32,
}

pub struct TextInput {
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    multiline: bool,
    read_only: bool,
    italic: bool,
    /// A range of the content drawn as a highlight of a book (`mark`): a rounded fill
    /// a little lower than the line, so the lines of a mark stay apart.
    mark: Option<Mark>,
    /// The ranges of the content drawn as the label of a footnote, with the label that
    /// is drawn over each (`with_note_labels`).
    note_labels: Vec<(Range<usize>, SharedString)>,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_layout: Option<ShapedLine>,
    last_lines: Vec<LaidLine>,
    last_line_height: Pixels,
    last_bounds: Option<Bounds<Pixels>>,
    /// The x position that Up and Down keep while the cursor moves between rows.
    goal_x: Option<Pixels>,
    is_selecting: bool,
    /// Where the right-click text menu is open, in window coordinates.
    menu: Option<Point<Pixels>>,
    palette: &'static Theme,
    /// Draws no field chrome: the screen draws it (the search field).
    bare: bool,
    /// Up and Down go to the owner (a menu under the field) instead of moving the
    /// cursor. Single-line fields only.
    passes_arrows: bool,
    /// Return starts a new line and Cmd+Return submits. Multi-line fields only.
    return_breaks_lines: bool,
    /// How far a single-line field shows its text scrolled to the left, so the caret
    /// stays in view.
    scroll_x: Pixels,
    /// Where the caret was drawn in the last frame, in window coordinates.
    last_caret: Option<Bounds<Pixels>>,
    /// The scroll container of a multi-line field: it scrolls the caret into view after
    /// each move of the caret or edit.
    reveal_in: Option<ScrollHandle>,
    /// The caret offset and the content length that were last scrolled into view.
    revealed: Option<(usize, usize)>,
    /// The least height of a multi-line field, with its padding and edge.
    min_height: Pixels,
    /// The name of the field for a screen reader: the label beside it. Without it, the
    /// placeholder names the field.
    a11y_label: Option<SharedString>,
    /// The placeholder for a screen reader, if it is not the placeholder that the field
    /// shows: `Some(None)` gives none. A field whose placeholder is a sample value ("None",
    /// "–") then says only its label.
    a11y_placeholder: Option<Option<SharedString>>,
    /// The description of the field for a screen reader: a hint that it says after the name
    /// and the role when the field takes the focus.
    a11y_description: Option<SharedString>,
    /// The height of the space between two paragraphs of a multi-line text, in place of
    /// an empty line.
    paragraph_gap: Option<Pixels>,
    /// A single-line field shows a text narrower than the field at its right edge.
    align_right: bool,
    /// The steps of the edits for Undo and Redo (`undo`).
    history: undo::History,
    /// The next edit is a step of its own: a paste or a cut.
    own_step: bool,
}

/// The text field where the user selected last. Only that field keeps a selection, as in
/// macOS, where selecting text in one place clears the selection elsewhere.
#[derive(Default)]
struct SelectionOwner(Option<WeakEntity<TextInput>>);

impl Global for SelectionOwner {}

impl EventEmitter<InputEvent> for TextInput {}

impl TextInput {
    pub fn new(placeholder: impl Into<SharedString>, cx: &mut Context<Self>) -> TextInput {
        TextInput {
            focus_handle: cx.focus_handle().tab_stop(true),
            content: SharedString::default(),
            placeholder: placeholder.into(),
            multiline: false,
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_lines: Vec::new(),
            last_line_height: px(20.),
            last_bounds: None,
            goal_x: None,
            is_selecting: false,
            menu: None,
            read_only: false,
            italic: false,
            mark: None,
            note_labels: Vec::new(),
            palette: theme::Theme::default_theme(),
            bare: false,
            passes_arrows: false,
            return_breaks_lines: false,
            scroll_x: px(0.),
            last_caret: None,
            reveal_in: None,
            revealed: None,
            min_height: px(72.),
            a11y_label: None,
            a11y_placeholder: None,
            a11y_description: None,
            paragraph_gap: None,
            align_right: false,
            history: undo::History::default(),
            own_step: false,
        }
    }

    /// Draws the empty line between two paragraphs `gap` px high, as the margin between
    /// two paragraphs of a board, not as a whole empty line. The text keeps the line
    /// break: a copy has the blank line.
    pub fn paragraph_gap(mut self, gap: f32) -> TextInput {
        self.paragraph_gap = Some(px(gap));
        self
    }

    /// Shows a text narrower than the single-line field at its right edge (`.tnum` in a field with
    /// `justify-content: flex-end`: the 64 px field of Progress of `BookDetails.dc.html`).
    pub fn align_right(mut self) -> TextInput {
        self.align_right = true;
        self
    }

    pub fn reveal_in(mut self, handle: ScrollHandle) -> TextInput {
        self.reveal_in = Some(handle);
        self
    }

    pub fn caret_bounds(&self) -> Option<Bounds<Pixels>> {
        self.last_caret
    }

    /// Makes a multi-line field at least `height` px high instead of 72 px. A bare field
    /// inside a box with its own padding and edge gives the box the rest.
    pub fn min_height(mut self, height: f32) -> TextInput {
        self.min_height = px(height);
        self
    }

    pub fn bare(mut self) -> TextInput {
        self.bare = true;
        self
    }

    pub fn set_placeholder(&mut self, placeholder: &str, cx: &mut Context<Self>) {
        if self.placeholder != placeholder {
            self.placeholder = SharedString::from(placeholder.to_owned());
            cx.notify();
        }
    }

    pub fn passes_arrows(mut self) -> TextInput {
        self.passes_arrows = true;
        self
    }

    /// Return starts a new line, and Cmd+Return submits: for long text such as a
    /// description. Without it, Return submits and Shift+Return starts a new line.
    pub fn return_breaks_lines(mut self) -> TextInput {
        self.return_breaks_lines = true;
        self
    }

    pub fn read_only(text: &str, cx: &mut Context<Self>) -> TextInput {
        let mut input = TextInput {
            multiline: true,
            read_only: true,
            ..TextInput::new("", cx)
        };
        // A read-only text is not a stop of Tab.
        input.focus_handle = input.focus_handle.clone().tab_stop(false);
        input.content = normalize_newlines(text).into();
        input
    }

    /// Draws `range` of a read-only multi-line text as a highlight of `color` (`mark`):
    /// the `mark-*` fill of the theme behind it, `height` px high in the middle of each
    /// line and 1 px wider at each end. With `reader_ink`, the marked text is in
    /// `reader-ink` (`.ctx mark`).
    pub fn with_mark(
        mut self,
        range: Range<usize>,
        color: ryn_api::HighlightColor,
        reader_ink: bool,
        height: f32,
    ) -> TextInput {
        self.mark = Some(Mark {
            range,
            color,
            reader_ink,
            height,
        });
        self
    }

    /// Draws each range of `labels` of a read-only text as the label of a footnote: the
    /// `<sup>` of `NotebookContext.dc.html`, its label ("1") in `accent-ink` and the UI face
    /// at 11 px and weight 600, raised as `vertical-align: super`. The glyph of the range in
    /// the text ("¹") keeps its room in the line and draws nothing (`note_label_room`).
    pub fn with_note_labels(mut self, labels: Vec<(Range<usize>, SharedString)>) -> TextInput {
        self.note_labels = labels;
        self
    }

    /// The name of the field for a screen reader: the label beside it.
    pub fn a11y_label(mut self, label: impl Into<SharedString>) -> TextInput {
        self.a11y_label = Some(label.into());
        self
    }

    /// Changes the name of the field for a screen reader.
    pub fn set_a11y_label(&mut self, label: impl Into<SharedString>) {
        self.a11y_label = Some(label.into());
    }

    /// The description of the field for a screen reader: a hint that Orca says after the
    /// name and the role when the field takes the focus. Orca says no description of a
    /// panel or a group around the field.
    pub fn a11y_description(mut self, description: impl Into<SharedString>) -> TextInput {
        self.a11y_description = Some(description.into());
        self
    }

    /// Gives a screen reader `placeholder` in place of the placeholder that the field
    /// shows, or no placeholder for `None`: a placeholder that is a sample value ("None",
    /// "–") sounds like the text of the field.
    pub fn set_a11y_placeholder(&mut self, placeholder: Option<SharedString>) {
        self.a11y_placeholder = Some(placeholder);
    }

    pub fn italic(mut self) -> TextInput {
        self.italic = true;
        self
    }

    pub fn selected_text(&self) -> Option<String> {
        (!self.selected_range.is_empty())
            .then(|| self.content[self.selected_range.clone()].to_owned())
    }

    pub fn multiline(placeholder: impl Into<SharedString>, cx: &mut Context<Self>) -> TextInput {
        TextInput {
            multiline: true,
            ..TextInput::new(placeholder, cx)
        }
    }

    pub fn text(&self) -> String {
        self.content.to_string()
    }

    /// The placeholder that the field shows while it is empty.
    pub fn placeholder(&self) -> &str {
        &self.placeholder
    }

    /// Replaces the text without reporting a change. The cursor goes to the end.
    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        let text = if self.multiline {
            normalize_newlines(text)
        } else {
            text.to_owned()
        };
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self.selection_reversed = false;
        self.marked_range = None;
        self.goal_x = None;
        self.history.clear();
        cx.notify();
    }

    /// Selects the whole text, so that a key replaces it.
    pub fn select_all_text(&mut self, cx: &mut Context<Self>) {
        self.selected_range = 0..self.content.len();
        self.selection_reversed = false;
        cx.notify();
    }

    /// Gives the field `text` from elsewhere (a reload, another Mac) and keeps the caret and the
    /// selection where they were, inside the new text. The same text changes nothing.
    pub fn sync_text(&mut self, text: &str, cx: &mut Context<Self>) {
        let text = if self.multiline {
            normalize_newlines(text)
        } else {
            text.to_owned()
        };
        if text == self.content.as_ref() {
            return;
        }
        self.selected_range = kept_range(&text, self.selected_range.clone());
        self.content = text.into();
        self.marked_range = None;
        self.goal_x = None;
        // A step of the field does not undo a text that came from elsewhere.
        self.history.clear();
        cx.notify();
    }

    /// The text and the selection now: a step of the history.
    fn snapshot(&self) -> undo::Snapshot {
        undo::Snapshot {
            text: self.content.to_string(),
            selection: self.selected_range.clone(),
        }
    }

    /// Edit › Undo and ⌘Z: the field goes back to the text and the selection before its
    /// last step. The field has the handler only while it has a step to undo, so the menu
    /// shows Undo enabled only then.
    fn undo(&mut self, _: &Undo, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(before) = self.history.undo(self.snapshot()) {
            self.restore(before, cx);
        }
    }

    /// Edit › Redo and ⇧⌘Z: the field does again the last step that Undo took back.
    fn redo(&mut self, _: &Redo, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(after) = self.history.redo(self.snapshot()) {
            self.restore(after, cx);
        }
    }

    fn restore(&mut self, step: undo::Snapshot, cx: &mut Context<Self>) {
        self.selected_range = kept_range(&step.text, step.selection);
        self.content = step.text.into();
        self.selection_reversed = false;
        self.marked_range = None;
        self.goal_x = None;
        self.changed(cx);
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        cx.emit(InputEvent::Changed(self.content.to_string()));
        cx.notify();
    }

    fn left(&mut self, _: &Left, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), cx);
        } else {
            self.move_to(self.selected_range.start, cx)
        }
    }

    fn right(&mut self, _: &Right, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), cx);
        } else {
            self.move_to(self.selected_range.end, cx)
        }
    }

    /// Up and Down go to the owner instead of moving the caret: in a field that passes the
    /// arrows, and in a single-line field of a menu, where they move through the items.
    /// Otherwise the field of a new shelf at the end of a menu of shelves keeps Up and
    /// Down, and the arrow keys cannot go back to the shelves (`docs/ui/accessibility.md`,
    /// "The robots").
    fn passes_arrows_in(&self, window: &Window) -> bool {
        !self.multiline
            && (self.passes_arrows
                || window
                    .context_stack()
                    .iter()
                    .any(|context| context.contains(crate::ui::MENU_ARROWS)))
    }

    fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        if self.passes_arrows_in(window) {
            cx.propagate();
            return;
        }
        self.move_vertically(-1.0, false, cx);
    }

    fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        if self.passes_arrows_in(window) {
            cx.propagate();
            return;
        }
        self.move_vertically(1.0, false, cx);
    }

    fn select_up(&mut self, _: &SelectUp, _: &mut Window, cx: &mut Context<Self>) {
        self.move_vertically(-1.0, true, cx);
    }

    fn select_down(&mut self, _: &SelectDown, _: &mut Window, cx: &mut Context<Self>) {
        self.move_vertically(1.0, true, cx);
    }

    fn select_left(&mut self, _: &SelectLeft, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), cx);
    }

    fn select_right(&mut self, _: &SelectRight, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), cx);
    }

    fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        self.claim_selection(cx);
        self.move_to(0, cx);
        self.select_to(self.content.len(), cx)
    }

    fn home(&mut self, _: &Home, _: &mut Window, cx: &mut Context<Self>) {
        let offset = if self.multiline {
            line_start(&self.content, self.cursor_offset())
        } else {
            0
        };
        self.move_to(offset, cx);
    }

    fn end(&mut self, _: &End, _: &mut Window, cx: &mut Context<Self>) {
        let offset = if self.multiline {
            line_end(&self.content, self.cursor_offset())
        } else {
            self.content.len()
        };
        self.move_to(offset, cx);
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.select_to(self.previous_boundary(self.cursor_offset()), cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.select_to(self.next_boundary(self.cursor_offset()), cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn submit(&mut self, _: &Submit, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        if self.multiline && self.return_breaks_lines {
            self.replace_text_in_range(None, "\n", window, cx);
            return;
        }
        cx.emit(InputEvent::Submitted(self.content.to_string()));
    }

    fn submit_always(&mut self, _: &SubmitAlways, _: &mut Window, cx: &mut Context<Self>) {
        if !self.read_only {
            cx.emit(InputEvent::Submitted(self.content.to_string()));
        }
    }

    fn line_start_of(&self, offset: usize) -> usize {
        if self.multiline {
            line_start(&self.content, offset)
        } else {
            0
        }
    }

    fn line_end_of(&self, offset: usize) -> usize {
        if self.multiline {
            line_end(&self.content, offset)
        } else {
            self.content.len()
        }
    }

    fn word_left(&mut self, _: &WordLeft, _: &mut Window, cx: &mut Context<Self>) {
        let from = if self.selected_range.is_empty() {
            self.cursor_offset()
        } else {
            self.selected_range.start
        };
        self.move_to(word_left(&self.content, from), cx);
    }

    fn word_right(&mut self, _: &WordRight, _: &mut Window, cx: &mut Context<Self>) {
        let from = if self.selected_range.is_empty() {
            self.cursor_offset()
        } else {
            self.selected_range.end
        };
        self.move_to(word_right(&self.content, from), cx);
    }

    fn select_word_left(&mut self, _: &SelectWordLeft, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(word_left(&self.content, self.cursor_offset()), cx);
    }

    fn select_word_right(&mut self, _: &SelectWordRight, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(word_right(&self.content, self.cursor_offset()), cx);
    }

    fn select_to_line_start(
        &mut self,
        _: &SelectToLineStart,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.line_start_of(self.cursor_offset()), cx);
    }

    fn select_to_line_end(&mut self, _: &SelectToLineEnd, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.line_end_of(self.cursor_offset()), cx);
    }

    fn document_start(&mut self, _: &DocumentStart, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, cx);
    }

    fn document_end(&mut self, _: &DocumentEnd, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.content.len(), cx);
    }

    fn select_to_document_start(
        &mut self,
        _: &SelectToDocumentStart,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(0, cx);
    }

    fn select_to_document_end(
        &mut self,
        _: &SelectToDocumentEnd,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.content.len(), cx);
    }

    fn delete_to(&mut self, target: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.select_to(target, cx);
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn delete_word_left(
        &mut self,
        _: &DeleteWordLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = word_left(&self.content, self.cursor_offset());
        self.delete_to(target, window, cx);
    }

    fn delete_word_right(
        &mut self,
        _: &DeleteWordRight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = word_right(&self.content, self.cursor_offset());
        self.delete_to(target, window, cx);
    }

    /// At the start of a line, it deletes the line break.
    fn delete_to_line_start(
        &mut self,
        _: &DeleteToLineStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cursor = self.cursor_offset();
        let mut target = self.line_start_of(cursor);
        if target == cursor {
            target = self.previous_boundary(cursor);
        }
        self.delete_to(target, window, cx);
    }

    /// At the end of a line, it deletes the line break.
    fn delete_to_line_end(
        &mut self,
        _: &DeleteToLineEnd,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cursor = self.cursor_offset();
        let mut target = self.line_end_of(cursor);
        if target == cursor {
            target = self.next_boundary(cursor);
        }
        self.delete_to(target, window, cx);
    }

    fn newline(&mut self, _: &Newline, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.replace_text_in_range(None, "\n", window, cx);
        }
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle);
        self.claim_selection(cx);
        self.menu = None;
        match event.click_count {
            2 => {
                let at = self.char_index_for_mouse_position(event.position);
                self.select_range(word_range(&self.content, at), cx);
                return;
            }
            n if n >= 3 => {
                let at = self.char_index_for_mouse_position(event.position);
                self.select_range(line_range(&self.content, at, self.multiline), cx);
                return;
            }
            _ => {}
        }
        self.is_selecting = true;
        if event.modifiers.shift {
            self.select_to(self.index_for_mouse_position(event.position), cx);
        } else {
            self.move_to(self.index_for_mouse_position(event.position), cx)
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.is_selecting {
            self.select_to(self.index_for_mouse_position(event.position), cx);
        }
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let text = if self.multiline {
                normalize_newlines(&text)
            } else {
                text.replace(['\r', '\n'], " ")
            };
            self.own_step = true;
            self.replace_text_in_range(None, &text, window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only {
            return self.copy(&Copy, window, cx);
        }
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.own_step = true;
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        self.goal_x = None;
        cx.notify()
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn position_for_offset(&self, offset: usize) -> Option<Point<Pixels>> {
        let line_height = self.last_line_height;
        let laid = self
            .last_lines
            .iter()
            .find(|l| offset >= l.start && offset <= l.start + l.line.len())?;
        let local = laid
            .line
            .position_for_index(offset - laid.start, line_height)?;
        Some(point(local.x, local.y + laid.y))
    }

    fn offset_for_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() || self.last_lines.is_empty() {
            return 0;
        }
        let line_height = self.last_line_height;
        let laid = self
            .last_lines
            .iter()
            .rev()
            .find(|l| position.y >= l.y)
            .unwrap_or(&self.last_lines[0]);
        let height = laid.height(line_height);
        let y = (position.y - laid.y).max(px(0.)).min(height - px(1.));
        let local = match laid
            .line
            .closest_index_for_position(point(position.x.max(px(0.)), y), line_height)
        {
            Ok(index) | Err(index) => index,
        };
        laid.start + local.min(laid.line.len())
    }

    /// Moves the cursor one visual row up (`direction` -1) or down (1).
    fn move_vertically(&mut self, direction: f32, select: bool, cx: &mut Context<Self>) {
        let target = if !self.multiline {
            if direction < 0.0 {
                0
            } else {
                self.content.len()
            }
        } else {
            let Some(position) = self.position_for_offset(self.cursor_offset()) else {
                return;
            };
            let line_height = self.last_line_height;
            let x = self.goal_x.unwrap_or(position.x);
            let y = position.y + line_height / 2. + line_height * direction;
            let total = self
                .last_lines
                .last()
                .map(|l| l.y + l.height(line_height))
                .unwrap_or_default();
            let target = if y < px(0.) {
                0
            } else if y >= total {
                self.content.len()
            } else {
                self.offset_for_position(point(x, y))
            };
            self.goal_x = Some(x);
            target
        };
        let goal_x = self.goal_x;
        if select {
            self.select_to(target, cx);
        } else {
            self.move_to(target, cx);
        }
        self.goal_x = goal_x;
    }

    /// Opens the text menu. A right-click outside the selection first selects the word
    /// under the pointer, as in macOS.
    fn on_right_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle);
        self.claim_selection(cx);
        let at = self.char_index_for_mouse_position(event.position);
        let inside = !self.selected_range.is_empty()
            && self.selected_range.start <= at
            && at < self.selected_range.end;
        if !inside && !self.content.is_empty() {
            self.select_range(word_range(&self.content, at), cx);
        }
        self.menu = Some(event.position);
        cx.stop_propagation();
        cx.notify();
    }

    fn close_menu(&mut self, _: &CloseMenu, _: &mut Window, cx: &mut Context<Self>) {
        if self.menu.take().is_some() {
            cx.notify();
        } else {
            // Escape then reaches an enclosing dialog.
            cx.propagate();
        }
    }

    fn claim_selection(&mut self, cx: &mut Context<Self>) {
        let this = cx.entity().downgrade();
        let previous = cx
            .try_global::<SelectionOwner>()
            .and_then(|owner| owner.0.clone())
            .filter(|previous| previous.entity_id() != this.entity_id());
        if let Some(previous) = previous {
            let _ = previous.update(cx, |input, cx| input.clear_selection(cx));
        }
        cx.set_global(SelectionOwner(Some(this)));
    }

    fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.is_selecting = false;
        self.menu = None;
        let at = self.cursor_offset();
        self.selected_range = at..at;
        self.selection_reversed = false;
        cx.notify();
    }

    pub fn run_menu(&mut self, command: MenuCommand, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        match command {
            MenuCommand::Cut => self.cut(&Cut, window, cx),
            MenuCommand::Copy => self.copy(&Copy, window, cx),
            MenuCommand::Paste => self.paste(&Paste, window, cx),
            MenuCommand::SelectAll => self.select_all(&SelectAll, window, cx),
        }
        cx.notify();
    }

    /// Handles a mouse press as a click on the text would. Window tests use it.
    pub fn mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event.button {
            MouseButton::Right => self.on_right_mouse_down(event, window, cx),
            _ => {
                self.on_mouse_down(event, window, cx);
                self.is_selecting = false;
            }
        }
    }

    pub fn menu_open(&self) -> bool {
        self.menu.is_some()
    }

    pub fn text_bounds(&self) -> Option<Bounds<Pixels>> {
        self.last_bounds
    }

    fn select_range(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        self.selected_range = range;
        self.selection_reversed = false;
        self.goal_x = None;
        self.is_selecting = false;
        cx.notify();
    }

    /// The offset of the character under the pointer, not the nearest boundary, so a
    /// double-click on the right half of a word's last letter still picks that word.
    fn char_index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        let Some(bounds) = self.last_bounds.as_ref() else {
            return 0;
        };
        if self.content.is_empty() {
            return 0;
        }
        if self.multiline {
            if self.last_lines.is_empty() {
                return 0;
            }
            let local = position - bounds.origin;
            let line_height = self.last_line_height;
            let laid = self
                .last_lines
                .iter()
                .rev()
                .find(|l| local.y >= l.y)
                .unwrap_or(&self.last_lines[0]);
            let y = (local.y - laid.y)
                .max(px(0.))
                .min(laid.height(line_height) - px(1.));
            let index = match laid
                .line
                .index_for_position(point(local.x.max(px(0.)), y), line_height)
            {
                Ok(index) | Err(index) => index,
            };
            return laid.start + index.min(laid.line.len());
        }
        let Some(line) = self.last_layout.as_ref() else {
            return 0;
        };
        let x = position.x - bounds.left() + self.scroll_x;
        line.index_for_x(x)
            .unwrap_or_else(|| line.closest_index_for_x(x))
    }

    fn render_menu(
        &self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let has_selection = !self.selected_range.is_empty();
        let can_paste = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .is_some();
        let items = menu_items(self.read_only, has_selection, can_paste);
        let mut menu = div()
            .id("text-menu")
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.menu = None;
                cx.notify();
            }))
            .min_w(px(190.))
            .p_1()
            .flex()
            .flex_col()
            .rounded(px(self.palette.shape.card.min(10.)))
            .border_1()
            .border_color(theme::color(self.palette.colors.line))
            .bg(theme::color(self.palette.colors.panel))
            .shadow(theme::shadows(self.palette.sheet_shadow))
            .font_family(self.palette.text.body.family)
            .text_size(px(13.))
            .line_height(px(20.))
            .text_color(theme::color(self.palette.colors.ink));
        for (index, (command, enabled)) in items.into_iter().enumerate() {
            if command == MenuCommand::SelectAll {
                menu = menu.child(
                    div()
                        .my_1()
                        .h(px(1.))
                        .bg(theme::color(self.palette.colors.line)),
                );
            }
            let item = div()
                .id(("text-menu-item", index))
                .flex()
                .justify_between()
                .gap_4()
                .px_2()
                .py(px(3.))
                .rounded_sm()
                .child(command.label())
                .child(
                    div()
                        .text_color(theme::color(self.palette.colors.ink_2))
                        .child(crate::keys::label(command.shortcut())),
                );
            menu = menu.child(if enabled {
                item.cursor_pointer()
                    .hover({
                        let (fill, ink) =
                            (self.palette.colors.accent, self.palette.colors.on_accent);
                        move |style| style.bg(theme::color(fill)).text_color(theme::color(ink))
                    })
                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, window, cx| {
                        this.run_menu(command, window, cx)
                    }))
            } else {
                item.text_color(theme::color(self.palette.colors.ink_2))
            });
        }
        deferred(
            anchored()
                .position(position)
                .snap_to_window_with_margin(px(8.))
                .child(menu),
        )
        .with_priority(1)
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        let Some(bounds) = self.last_bounds.as_ref() else {
            return 0;
        };
        if self.multiline {
            return self.offset_for_position(position - bounds.origin);
        }
        if self.content.is_empty() {
            return 0;
        }
        let Some(line) = self.last_layout.as_ref() else {
            return 0;
        };
        if position.y < bounds.top() {
            return 0;
        }
        if position.y > bounds.bottom() {
            return self.content.len();
        }
        line.closest_index_for_x(position.x - bounds.left() + self.scroll_x)
    }

    fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        self.goal_x = None;
        cx.notify()
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        utf8_offset(&self.content, offset)
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;
        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }
        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }

    fn shaping(&self, window: &Window, multiline: bool) -> (SharedString, Vec<TextRun>) {
        let style = window.text_style();
        let (text, color): (SharedString, Hsla) = if self.content.is_empty() {
            (
                self.placeholder.clone(),
                theme::color(self.palette.colors.ink_2),
            )
        } else if multiline {
            (self.content.clone(), style.color)
        } else {
            (display_text(&self.content), style.color)
        };
        let mut font = style.font();
        if self.italic {
            font.style = gpui::FontStyle::Italic;
        }
        let run = TextRun {
            len: text.len(),
            font,
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs = match self
            .marked_range
            .as_ref()
            .filter(|_| !self.content.is_empty())
        {
            Some(marked) => vec![
                TextRun {
                    len: marked.start,
                    ..run.clone()
                },
                TextRun {
                    len: marked.end - marked.start,
                    underline: Some(UnderlineStyle {
                        color: Some(run.color),
                        thickness: px(1.0),
                        wavy: false,
                    }),
                    ..run.clone()
                },
                TextRun {
                    len: text.len() - marked.end,
                    ..run
                },
            ]
            .into_iter()
            .filter(|run| run.len > 0)
            .collect(),
            None => match self
                .mark
                .as_ref()
                .filter(|m| !self.content.is_empty() && m.range.end <= text.len())
            {
                Some(mark) => vec![
                    TextRun {
                        len: mark.range.start,
                        ..run.clone()
                    },
                    TextRun {
                        len: mark.range.end - mark.range.start,
                        color: if mark.reader_ink {
                            theme::color(self.palette.colors.reader_ink)
                        } else {
                            run.color
                        },
                        ..run.clone()
                    },
                    TextRun {
                        len: text.len() - mark.range.end,
                        ..run
                    },
                ]
                .into_iter()
                .filter(|run| run.len > 0)
                .collect(),
                None => vec![run],
            },
        };
        // The labels of the footnotes, while no composition is under way.
        let runs = if self.marked_range.is_none() && !self.content.is_empty() {
            let family: SharedString = self.palette.text.body.family.into();
            let room = |run: &mut TextRun| note_label_room(run, &family);
            self.note_labels
                .iter()
                .map(|(range, _)| range)
                .filter(|range| range.start < range.end && range.end <= text.len())
                .fold(runs, |runs, range| restyle(runs, range, room))
        } else {
            runs
        };
        (text, runs)
    }
}

/// The size of the label of a footnote (`<sup>` of `NotebookContext.dc.html`).
const NOTE_LABEL_SIZE: f32 = 11.;

/// The glyph of the label of a footnote in the text: it keeps its room in the line, in
/// the UI face at weight 600, and draws nothing. The label is drawn over it at
/// `NOTE_LABEL_SIZE` (`NoteRow::label_top`): a run of text has no size of its own.
fn note_label_room(run: &mut TextRun, family: &SharedString) {
    run.color = gpui::hsla(0., 0., 0., 0.);
    run.font.family = family.clone();
    run.font.weight = gpui::FontWeight(600.);
}

/// The row of wrapped text that holds the label of a footnote.
struct NoteRow {
    top: Pixels,
    line_height: Pixels,
    /// The ascent and the descent of the text of the row.
    ascent: Pixels,
    descent: Pixels,
    font_size: Pixels,
}

impl NoteRow {
    /// The top of a label whose ascent is `label_ascent`: its baseline stands over the
    /// baseline of the row by a third of the size of the text and 1 px, as a browser
    /// raises `vertical-align: super`.
    fn label_top(&self, label_ascent: Pixels) -> Pixels {
        let baseline =
            self.top + (self.line_height - self.ascent - self.descent) / 2. + self.ascent;
        baseline - (self.font_size / 3. + px(1.)) - label_ascent
    }
}

/// How far the wash of a highlight reaches past the text at its end `end`: 1 px, or none
/// where the label of a footnote follows (the `<sup>` after `</mark>` of
/// `NotebookContext.dc.html`).
fn mark_overhang_after(end: usize, labels: &[Range<usize>]) -> Pixels {
    if labels.iter().any(|label| label.start == end) {
        px(0.)
    } else {
        px(1.)
    }
}

/// `runs` with `range` of their text drawn by `style`: a run that `range` cuts is split at
/// its ends, and only the parts inside `range` take the style.
fn restyle(runs: Vec<TextRun>, range: &Range<usize>, style: impl Fn(&mut TextRun)) -> Vec<TextRun> {
    let mut out = Vec::with_capacity(runs.len() + 2);
    let mut start = 0;
    for run in runs {
        let end = start + run.len;
        let cuts = [
            start,
            range.start.clamp(start, end),
            range.end.clamp(start, end),
            end,
        ];
        for pair in cuts.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            if to > from {
                let mut part = TextRun {
                    len: to - from,
                    ..run.clone()
                };
                if from >= range.start && to <= range.end {
                    style(&mut part);
                }
                out.push(part);
            }
        }
        start = end;
    }
    out
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marked_range = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Every edit goes through here: typing, Backspace, Delete, Enter, and paste.
        let own_step = std::mem::take(&mut self.own_step);
        if self.read_only {
            return;
        }
        let range = edit_range(
            &self.content,
            range_utf16.as_ref(),
            self.marked_range.as_ref(),
            &self.selected_range,
        );
        // The text of an input method recorded its step when it started.
        if self.marked_range.is_none() {
            let before = self.snapshot();
            if own_step {
                self.history.record_step(before);
            } else {
                self.history.record(before, range.clone(), new_text);
            }
        }
        let (content, selected_range) = replace_text(&self.content, range, new_text);
        self.content = content.into();
        self.selected_range = selected_range;
        self.selection_reversed = false;
        self.marked_range.take();
        self.goal_x = None;
        self.changed(cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.read_only {
            return;
        }
        let range = edit_range(
            &self.content,
            range_utf16.as_ref(),
            self.marked_range.as_ref(),
            &self.selected_range,
        );
        if self.marked_range.is_none() {
            self.history.record_step(self.snapshot());
        }
        let (content, marked_range, selected_range) = mark_text(
            &self.content,
            range,
            new_text,
            new_selected_range_utf16.as_ref(),
        );
        self.content = content.into();
        self.marked_range = marked_range;
        self.selected_range = selected_range;
        self.selection_reversed = false;
        self.changed(cx);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range_utf16);
        if self.multiline {
            let start = self.position_for_offset(range.start)?;
            let end = self.position_for_offset(range.end).unwrap_or(start);
            let end_x = if end.y == start.y { end.x } else { start.x };
            return Some(Bounds::from_corners(
                bounds.origin + start,
                bounds.origin + point(end_x, start.y + self.last_line_height),
            ));
        }
        let last_layout = self.last_layout.as_ref()?;
        let left = bounds.left() - self.scroll_x;
        Some(Bounds::from_corners(
            point(left + last_layout.x_for_index(range.start), bounds.top()),
            point(left + last_layout.x_for_index(range.end), bounds.bottom()),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let bounds = self.last_bounds?;
        if self.multiline {
            return Some(self.offset_to_utf16(self.offset_for_position(point - bounds.origin)));
        }
        bounds.localize(&point)?;
        let last_layout = self.last_layout.as_ref()?;
        let utf8_index = last_layout.index_for_x(point.x - bounds.left() + self.scroll_x)?;
        Some(self.offset_to_utf16(utf8_index))
    }
}

fn cursor_quad(origin: Point<Pixels>, height: Pixels, palette: &Theme) -> PaintQuad {
    fill(
        Bounds::new(origin, size(px(1.5), height)),
        theme::color(palette.colors.accent_line),
    )
}

/// The fills of `mark`: one rounded box for each row of wrapped text that it covers,
/// without the space at the end of a row.
fn mark_quads(
    lines: &[LaidLine],
    content: &str,
    mark: &Mark,
    labels: &[Range<usize>],
    fill_color: theme::Rgba,
    origin: Point<Pixels>,
    line_height: Pixels,
) -> Vec<PaintQuad> {
    let range = &mark.range;
    let height = px(mark.height).min(line_height);
    let inset = (line_height - height) / 2.;
    let mut quads = Vec::new();
    for laid in lines {
        let starts = laid.row_starts();
        for (row, &row_start) in starts.iter().enumerate() {
            let row_end = starts.get(row + 1).copied().unwrap_or(laid.line.len());
            let (from, mut to) = (laid.start + row_start, laid.start + row_end);
            while to > from && content[..to].ends_with(' ') {
                to -= 1;
            }
            let (start, end) = (range.start.max(from), range.end.min(to));
            if start >= end {
                continue;
            }
            // The first index of a wrapped row is also the end of the row above, and
            // `position_for_index` gives that end. A row starts at the left edge.
            let x_of = |offset: usize| {
                if offset == from {
                    return px(0.);
                }
                laid.line
                    .position_for_index(offset - laid.start, line_height)
                    .map(|p| p.x)
                    .unwrap_or_default()
            };
            let y = laid.y + line_height * row as f32 + inset;
            quads.push(
                fill(
                    Bounds::from_corners(
                        origin + point(x_of(start) - px(1.), y),
                        origin + point(x_of(end) + mark_overhang_after(end, labels), y + height),
                    ),
                    theme::color(fill_color),
                )
                .corner_radii(px(2.)),
            );
        }
    }
    quads
}

fn selection_quad(from: Point<Pixels>, to: Point<Pixels>, palette: &Theme) -> PaintQuad {
    fill(
        Bounds::from_corners(from, to),
        theme::color(palette.colors.accent & 0xffffff00 | 0x55),
    )
}

struct TextAreaElement {
    input: Entity<TextInput>,
}

struct AreaPrepaint {
    lines: Vec<LaidLine>,
    line_height: Pixels,
    cursor: Option<PaintQuad>,
    selections: Vec<PaintQuad>,
    marks: Vec<PaintQuad>,
    /// The labels of the footnotes, at their origins (`TextInput::with_note_labels`).
    labels: Vec<(Point<Pixels>, ShapedLine)>,
}

impl IntoElement for TextAreaElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

/// The labels of the footnotes of `input`, shaped at `NOTE_LABEL_SIZE` and placed over
/// the room of their glyphs in `lines` (`note_label_room`).
fn note_labels(
    input: &TextInput,
    lines: &[LaidLine],
    origin: Point<Pixels>,
    font_size: Pixels,
    line_height: Pixels,
    window: &Window,
) -> Vec<(Point<Pixels>, ShapedLine)> {
    let mut font = window.text_style().font();
    font.family = input.palette.text.body.family.into();
    font.weight = gpui::FontWeight(600.);
    font.style = gpui::FontStyle::Normal;
    let color = theme::color(input.palette.colors.accent_ink);
    let len = input.content.len();
    input
        .note_labels
        .iter()
        .filter(|(range, label)| range.end <= len && !label.is_empty())
        .filter_map(|(range, label)| {
            let at = range.start;
            let laid = lines
                .iter()
                .find(|l| at >= l.start && at < l.start + l.line.len())?;
            let offset = at - laid.start;
            let local = laid.line.position_for_index(offset, line_height)?;
            let layout = &laid.line.unwrapped_layout;
            let row = NoteRow {
                top: laid.y + local.y,
                line_height,
                ascent: layout.ascent,
                descent: layout.descent,
                font_size,
            };
            let run = TextRun {
                len: label.len(),
                font: font.clone(),
                color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let size = px(NOTE_LABEL_SIZE);
            let shaped = window
                .text_system()
                .shape_line(label.clone(), size, &[run], None);
            let top = row.label_top(shaped.ascent);
            Some((origin + point(local.x, top), shaped))
        })
        .collect()
}

fn lay_out(
    lines: impl IntoIterator<Item = WrappedLine>,
    line_height: Pixels,
    gap: Option<Pixels>,
) -> Vec<LaidLine> {
    let mut laid = Vec::new();
    let mut start = 0;
    let mut y = px(0.);
    for line in lines {
        let item = LaidLine {
            start,
            y,
            line,
            gap,
        };
        start += item.line.len() + 1;
        y += item.height(line_height);
        laid.push(item);
    }
    laid
}

/// One row of the wrapped text of a multi-line field, as a screen reader reads it.
struct A11yRow<'a> {
    laid: &'a LaidLine,
    /// The row in its hard line.
    row: usize,
    /// The start and the end of the row in its hard line, without the line break.
    local: Range<usize>,
    /// The bytes of the content that the run of the row holds: the row, and the line
    /// break after the last row of a hard line.
    range: Range<usize>,
}

/// Gives a screen reader a run of text for each row of the wrapped text `lines` of a
/// multi-line field, with the caret and the selection `selected` (`docs/ui/accessibility.md`,
/// "The robots"). Without it, Orca reads only the placeholder of the note field. The run of
/// the last row of a hard line ends with its line break.
fn a11y_rows(
    lines: &[LaidLine],
    content: &str,
    selected: &Range<usize>,
    origin: Point<Pixels>,
    line_height: Pixels,
    window: &mut Window,
) {
    let mut rows = Vec::new();
    for laid in lines {
        let starts = laid.row_starts();
        let last_line = laid.start + laid.line.len() >= content.len();
        for (row, &row_start) in starts.iter().enumerate() {
            let row_end = starts.get(row + 1).copied().unwrap_or(laid.line.len());
            let mut end = laid.start + row_end;
            if row + 1 == starts.len() && !last_line {
                end += 1;
            }
            let range = laid.start + row_start..end.min(content.len());
            // A run without text is no run: an empty last line.
            if range.is_empty() || content.get(range.clone()).is_none() {
                continue;
            }
            rows.push(A11yRow {
                laid,
                row,
                local: row_start..row_end,
                range,
            });
        }
    }
    let ranges: Vec<Range<usize>> = rows.iter().map(|r| r.range.clone()).collect();
    for (row, part) in rows.iter().zip(row_selections(&ranges, selected)) {
        let text = &content[row.range.clone()];
        // A run measures each character from its own left edge. The first index of a
        // wrapped row is also the end of the row above: the row starts at 0.
        let x_of = |i: usize| {
            if i == 0 {
                return px(0.);
            }
            let at = (row.local.start + i).min(row.local.end);
            row.laid
                .line
                .position_for_index(at, line_height)
                .map(|p| p.x)
                .unwrap_or_default()
        };
        let chars = |byte: usize| {
            text.get(..byte.min(text.len()))
                .map_or(0, |part| part.chars().count())
        };
        let run = gpui::A11yTextRun {
            selected: part.map(|part| chars(part.start)..chars(part.end)),
            ..gpui::A11yTextRun::new(text, x_of)
        };
        let top = row.laid.y + line_height * row.row as f32;
        let box_of_run = Bounds::new(
            origin + point(px(0.), top),
            size(x_of(text.len()), line_height),
        );
        window.a11y_text_run(&run, box_of_run);
    }
}

/// The part of the selection `selected` (bytes of the content) in each run of `rows` (the
/// bytes of the content that each run holds), relative to the start of the run. An empty
/// selection is the caret: it is in the run that holds the character after it, else at the
/// end of the last run. A run without a part gives `None`.
fn row_selections(rows: &[Range<usize>], selected: &Range<usize>) -> Vec<Option<Range<usize>>> {
    if selected.is_empty() {
        let caret = selected.start;
        let at = rows
            .iter()
            .position(|row| row.contains(&caret))
            .or(rows.len().checked_sub(1));
        return rows
            .iter()
            .enumerate()
            .map(|(n, row)| {
                (Some(n) == at).then(|| {
                    let k = caret.clamp(row.start, row.end) - row.start;
                    k..k
                })
            })
            .collect();
    }
    rows.iter()
        .map(|row| {
            let (start, end) = (selected.start.max(row.start), selected.end.min(row.end));
            (start < end).then(|| start - row.start..end - row.start)
        })
        .collect()
}

impl Element for TextAreaElement {
    type RequestLayoutState = ();
    type PrepaintState = AreaPrepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let input = self.input.read(cx);
        let (text, runs) = input.shaping(window, true);
        let gap = input.paragraph_gap;
        let font_size = window.text_style().font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let layout_id =
            window.request_measured_layout(style, move |known, available, window, _cx| {
                let width = known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    _ => None,
                });
                let height = window
                    .text_system()
                    .shape_text(text.clone(), font_size, &runs, width, None)
                    .map(|lines| {
                        lines
                            .iter()
                            .map(|l| {
                                hard_line_height(
                                    l.wrap_boundaries().len() + 1,
                                    l.len() == 0,
                                    line_height,
                                    gap,
                                )
                            })
                            .fold(px(0.), |sum, h| sum + h)
                    })
                    .unwrap_or(line_height);
                size(width.unwrap_or_default(), height.max(line_height))
            });
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.input.read(cx);
        let (text, runs) = input.shaping(window, true);
        let font_size = window.text_style().font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        let shaped = window
            .text_system()
            .shape_text(text, font_size, &runs, Some(bounds.size.width), None)
            .unwrap_or_default();
        let lines = lay_out(shaped, line_height, input.paragraph_gap);
        let origin = bounds.origin;
        let position = |offset: usize| -> Option<Point<Pixels>> {
            let laid = lines
                .iter()
                .find(|l| offset >= l.start && offset <= l.start + l.line.len())?;
            let local = laid
                .line
                .position_for_index(offset - laid.start, line_height)?;
            Some(point(local.x, local.y + laid.y))
        };
        let selected = input.selected_range.clone();
        let mut selections = Vec::new();
        let mut cursor = None;
        if input.read_only && selected.is_empty() {
        } else if input.content.is_empty() || selected.is_empty() {
            let at = if input.content.is_empty() {
                Some(point(px(0.), px(0.)))
            } else {
                position(input.cursor_offset())
            };
            cursor = at.map(|p| cursor_quad(origin + p, line_height, input.palette));
        } else {
            for laid in &lines {
                let starts = laid.row_starts();
                let last_line = laid.start + laid.line.len() >= input.content.len();
                for (row, &row_start) in starts.iter().enumerate() {
                    let row_end = starts.get(row + 1).copied().unwrap_or(laid.line.len());
                    let (from, to) = (laid.start + row_start, laid.start + row_end);
                    // The line break at the end of a hard line is selectable too.
                    let reach = if row + 1 == starts.len() && !last_line {
                        to + 1
                    } else {
                        to
                    };
                    if selected.start >= reach.max(from + 1) || selected.end <= from {
                        continue;
                    }
                    let x_of = |offset: usize| {
                        laid.line
                            .position_for_index(offset - laid.start, line_height)
                            .map(|p| p.x)
                            .unwrap_or_default()
                    };
                    let x0 = if selected.start <= from {
                        px(0.)
                    } else {
                        x_of(selected.start)
                    };
                    let x1 = if selected.end >= to {
                        x_of(to) + if selected.end > to { px(4.) } else { px(0.) }
                    } else {
                        x_of(selected.end)
                    };
                    let y = laid.y + line_height * row as f32;
                    selections.push(selection_quad(
                        origin + point(x0, y),
                        origin + point(x1, y + line_height),
                        input.palette,
                    ));
                }
            }
        }
        let marks = input
            .mark
            .as_ref()
            .map(|mark| {
                let fill = input.palette.colors.mark(mark.color);
                let labels: Vec<Range<usize>> = input
                    .note_labels
                    .iter()
                    .map(|(range, _)| range.clone())
                    .collect();
                mark_quads(
                    &lines,
                    &input.content,
                    mark,
                    &labels,
                    fill,
                    origin,
                    line_height,
                )
            })
            .unwrap_or_default();
        let labels = if input.marked_range.is_none() && !input.content.is_empty() {
            note_labels(input, &lines, origin, font_size, line_height, window)
        } else {
            Vec::new()
        };
        let caret_at = if input.content.is_empty() {
            Some(point(px(0.), px(0.)))
        } else {
            position(input.cursor_offset())
        };
        let caret = caret_at.map(|p| Bounds::new(origin + p, size(px(1.5), line_height)));
        let moved = Some((input.cursor_offset(), input.content.len())) != input.revealed;
        if let (Some(caret), Some(handle), true, true) = (
            caret,
            input.reveal_in.clone(),
            moved,
            input.focus_handle.is_focused(window),
        ) {
            let view = handle.bounds();
            let mut offset = handle.offset();
            let margin = line_height / 2.;
            if caret.bottom() + margin > view.bottom() {
                offset.y -= caret.bottom() + margin - view.bottom();
            } else if caret.top() - margin < view.top() {
                offset.y += view.top() - (caret.top() - margin);
            }
            if offset != handle.offset() {
                handle.set_offset(offset);
                window.request_animation_frame();
            }
        }
        let revealed = Some((input.cursor_offset(), input.content.len()));
        self.input.update(cx, |input, _| {
            input.last_caret = caret;
            if input.focus_handle.is_focused(window) {
                input.revealed = revealed;
            }
        });
        AreaPrepaint {
            lines,
            line_height,
            cursor,
            selections,
            marks,
            labels,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        let line_height = prepaint.line_height;
        for quad in prepaint.marks.drain(..) {
            window.paint_quad(quad);
        }
        for quad in prepaint.selections.drain(..) {
            window.paint_quad(quad);
        }
        for laid in &prepaint.lines {
            laid.line
                .paint(
                    bounds.origin + point(px(0.), laid.y),
                    line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                )
                .ok();
        }
        for (at, label) in prepaint.labels.drain(..) {
            let height = label.ascent + label.descent;
            label.paint(at, height, window, cx).ok();
        }
        if focus_handle.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            window.paint_quad(cursor);
        }
        let input = self.input.read(cx);
        if window.a11y_collecting() && !input.read_only && !input.content.is_empty() {
            a11y_rows(
                &prepaint.lines,
                &input.content,
                &input.selected_range,
                bounds.origin,
                line_height,
                window,
            );
        }
        let lines = std::mem::take(&mut prepaint.lines);
        self.input.update(cx, |input, _cx| {
            // A placeholder is not content; clicks then go to offset 0.
            input.last_lines = if input.content.is_empty() {
                Vec::new()
            } else {
                lines
            };
            input.last_line_height = line_height;
            input.last_bounds = Some(bounds);
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.palette = theme::active(cx);
        let focused = self.focus_handle.is_focused(window);
        // A field in a top bar keeps its presses: the bar does not move the window
        // (`crate::chrome::claim`).
        let field = crate::chrome::claim(div())
            .flex()
            .key_context(CONTEXT)
            .track_focus(&self.focus_handle(cx))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::submit_always))
            .on_action(cx.listener(Self::newline))
            .on_action(cx.listener(Self::word_left))
            .on_action(cx.listener(Self::word_right))
            .on_action(cx.listener(Self::select_word_left))
            .on_action(cx.listener(Self::select_word_right))
            .on_action(cx.listener(Self::select_to_line_start))
            .on_action(cx.listener(Self::select_to_line_end))
            .on_action(cx.listener(Self::document_start))
            .on_action(cx.listener(Self::document_end))
            .on_action(cx.listener(Self::select_to_document_start))
            .on_action(cx.listener(Self::select_to_document_end))
            .on_action(cx.listener(Self::delete_word_left))
            .on_action(cx.listener(Self::delete_word_right))
            .on_action(cx.listener(Self::delete_to_line_start))
            .on_action(cx.listener(Self::delete_to_line_end))
            .on_action(cx.listener(Self::close_menu))
            .when(!self.read_only && self.history.can_undo(), |d| {
                d.on_action(cx.listener(Self::undo))
            })
            .when(!self.read_only && self.history.can_redo(), |d| {
                d.on_action(cx.listener(Self::redo))
            })
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::on_right_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .w_full()
            .a11y(self.a11y())
            .children(self.menu.map(|position| self.render_menu(position, cx)));
        if self.read_only {
            return fill_width(field).child(TextAreaElement { input: cx.entity() });
        }
        let palette = self.palette;
        let field = if self.bare {
            field
        } else {
            field
                .px(px(10.))
                .py(px(7.))
                .rounded(px(palette.shape.control.min(10.)))
                .border(px(if focused { 2. } else { 1. }))
                .border_color(theme::color(if focused {
                    palette.colors.accent_line
                } else {
                    palette.colors.ctrl_line
                }))
                .bg(theme::color(palette.colors.panel))
                .text_color(theme::color(palette.colors.ink))
        };
        if self.multiline {
            fill_width(field)
                .min_h(self.min_height)
                .child(TextAreaElement { input: cx.entity() })
        } else {
            field.child(TextElement { input: cx.entity() })
        }
    }
}

/// The field of a multi-line text: a block that fills its parent. A width of 100% stays
/// unresolved in some layouts (a parent that takes its width from flex grow), and the
/// text then wraps at every letter. An auto width fills a block parent, and flex grow
/// fills a flex row. In the block, the text's own width of 100% resolves.
fn fill_width(mut field: gpui::Div) -> gpui::Div {
    field.style().size.width = Some(gpui::Length::Auto);
    field.block().flex_grow().min_w_0()
}

impl TextInput {
    /// What the field tells a screen reader: a text field with its name and its text, or
    /// the text of a read-only field.
    fn a11y(&self) -> gpui::A11y {
        if self.read_only {
            return gpui::A11y::new(gpui::Role::Label).value(self.content.clone());
        }
        let role = if self.multiline {
            gpui::Role::MultilineTextInput
        } else {
            gpui::Role::TextInput
        };
        let mut a11y = gpui::A11y::new(role).value(self.content.clone());
        let placeholder = match &self.a11y_placeholder {
            Some(placeholder) => placeholder.clone().unwrap_or_default(),
            None => self.placeholder.clone(),
        };
        let label = self
            .a11y_label
            .clone()
            .unwrap_or_else(|| placeholder.clone());
        if !label.is_empty() {
            a11y = a11y.label(label);
        }
        if !placeholder.is_empty() {
            a11y = a11y.placeholder(placeholder);
        }
        if let Some(description) = &self.a11y_description {
            a11y = a11y.description(description.clone());
        }
        a11y
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

#[cfg(test)]
#[path = "input_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "input_panic_tests.rs"]
mod panic_tests;
