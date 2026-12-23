//! The highlights and the notes of the reader: the popover of a highlight, the save of a
//! highlight, and the text that Copy and Find act on.

use std::ops::Range;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::reading_place::range_text;
use ryn_api::{
    Annotation, ApiError, ApiResult, Backend, HighlightColor, NewHighlight, PlacedHighlight,
    RenderChapter,
};

use super::layout::Page;
use super::model::{
    HighlightPopover, PendingHighlight, ReaderMarks, ReaderModel, ReaderPages, read_chapter,
};
use crate::book::actions::{delete_annotation, save_annotation};
use crate::book::{BookTarget, NoteEdit, UndoDelete};

/// The longest quote of the words of a new highlight that a screen reader hears.
const SPOKEN_QUOTE: usize = 60;

/// What a screen reader hears when a selection becomes a highlight: its colour and its
/// words, cut after about 60 characters ("Green highlight made: “It is a truth…”").
pub fn spoken_new_highlight(colour: HighlightColor, words: &str) -> String {
    let words = super::selection::quote(words, SPOKEN_QUOTE);
    if words.is_empty() {
        ryn_text::text!("reader-highlight-made-no-text", colour = colour.label())
    } else {
        ryn_text::text!(
            "reader-highlight-made",
            colour = colour.label(),
            text = words.as_str()
        )
    }
}

/// The start of the id of a new highlight that waits for its store. A server id is a UUID:
/// no server id starts with it.
const PENDING: &str = "pending-";

/// The id of the new highlight `number` on the page while it waits for its store
/// ([`ReaderModel::begin_highlight`]).
pub fn pending_id(number: u64) -> String {
    // Not UI text: the id of a highlight that waits for its store.
    format!("{PENDING}{number}")
}

/// True if `id` is the id of a new highlight that waits for its store. Such a highlight
/// has no popover and no menu of its own: the server does not know its id.
pub fn is_pending(id: &str) -> bool {
    id.starts_with(PENDING)
}

/// The request of [`highlight_selection`].
pub struct HighlightRequest {
    pub target: BookTarget,
    pub highlight: NewHighlight,
    /// The count of chapter reads of the reader.
    pub reads: Arc<Mutex<u64>>,
    /// The number of the new highlight ([`ReaderMarks::highlight_serial`]). The reply of an
    /// older highlight opens no popover.
    pub number: u64,
}

impl HighlightRequest {
    /// The selection that becomes the highlight.
    pub fn range(&self) -> Range<u32> {
        self.highlight.start..self.highlight.end
    }
}

/// The reply of [`highlight_selection`]: the new highlight, and its chapter with the number
/// of the read that gave the chapter. `number` and `chapter` are those of the request.
pub struct MadeHighlight {
    pub made: Annotation,
    /// The chapter after the store, with the number of the read that gave it. `None` if the
    /// read failed after the store: the highlight is stored, and stays on the page under its
    /// stored id.
    pub render: Option<(RenderChapter, u64)>,
    pub number: u64,
    pub chapter: u32,
}

/// What the front end does after [`ReaderModel::apply_highlight_selection`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewHighlightApplied {
    /// The highlight stays on the page, and no popover opens: a newer highlight began, a
    /// new selection, a press, or another popover started something else, or the page
    /// shows another chapter.
    Stale,
    /// The popover of the new highlight shows. With `edit`, the front end empties the note
    /// editor and gives it the focus.
    Shown { edit: bool },
}

/// What the front end does after [`ReaderModel::roll_back_highlight`]: the new highlight
/// is gone from the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightRolledBack {
    /// The selection of the highlight is back: the front end opens its popover again.
    pub selection_back: bool,
    /// The line of the footer (`reader-highlight-not-saved`).
    pub message: String,
}

/// What the front end does after [`ReaderMarks::pick_color`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColorPicked {
    /// The highlight of the open popover takes the colour: the front end stores the edit.
    Store(NoteEdit),
    /// The highlight of the open popover has the colour already.
    Same,
    /// No highlight popover is open. If the selection popover is open, the front end closes
    /// it, and the selection becomes a highlight in the colour.
    NoPopover,
}

impl ReaderModel {
    /// The book of a change of a highlight. A file has none.
    pub fn highlight_target(&self) -> Option<BookTarget> {
        Some(BookTarget {
            library: self.doc.source.library()?.clone(),
            book: self.doc.book.book,
        })
    }

    /// Begins to store the selection as a highlight of `chapter` in the current colour, with
    /// the note editor after the store if `edit`. The highlight shows on the page at once
    /// and waits for its store ([`PendingHighlight`]): the selection gives way to it. The
    /// return value is the request of the store. Private reading, a book file, and no
    /// selection make no highlight.
    pub fn begin_highlight(&mut self, chapter: u32, edit: bool) -> Option<HighlightRequest> {
        if self.doc.private {
            return None;
        }
        let range = self.marks.selection.clone()?;
        let target = self.highlight_target()?;
        let color = self.marks.new_color;
        self.marks.highlight_serial += 1;
        let number = self.marks.highlight_serial;
        self.pages.add_highlight(
            chapter,
            PlacedHighlight {
                id: pending_id(number),
                start: range.start,
                end: range.end,
                color,
                note: None,
            },
        );
        self.marks.selection = None;
        self.marks.pending.push(PendingHighlight {
            number,
            chapter,
            range: range.clone(),
            color,
            edit,
        });
        Some(HighlightRequest {
            target,
            highlight: NewHighlight {
                chapter,
                start: range.start,
                end: range.end,
                color,
                note: None,
            },
            reads: self.pages.reads.clone(),
            number,
        })
    }

    /// The store of new highlight `made.number` answered: the chapter of the server, with
    /// the stored highlight, takes the place of the waiting highlight. The popover of the
    /// highlight opens, with the note editor if "Add note" made it, unless something else
    /// started since the highlight began ([`NewHighlightApplied::Stale`]). `pressing` is true
    /// if a press of the pointer runs.
    pub fn apply_highlight_selection(
        &mut self,
        made: MadeHighlight,
        pressing: bool,
    ) -> NewHighlightApplied {
        let MadeHighlight {
            made,
            render,
            number,
            chapter,
        } = made;
        let pending = self.marks.take_pending(number);
        match render {
            Some((render, read)) => {
                // A later read of the chapter keeps its render: it has the stored highlight
                // too.
                self.pages.remove_highlight(chapter, &pending_id(number));
                self.keep_chapter(chapter, read, render);
            }
            None => self
                .pages
                .rename_highlight(chapter, &pending_id(number), &made.id),
        }
        let shows = self.shows_new_highlight(number, chapter, pressing);
        match pending.filter(|_| shows) {
            Some(pending) => self.marks.show_new_highlight(made, pending.edit),
            None => NewHighlightApplied::Stale,
        }
    }

    /// The store of new highlight `number` failed with `error`: the highlight goes from the
    /// page. Its selection comes back unless something else started since the highlight
    /// began. The footer shows the returned message.
    pub fn roll_back_highlight(
        &mut self,
        number: u64,
        error: &ApiError,
        pressing: bool,
    ) -> HighlightRolledBack {
        let mut selection_back = false;
        if let Some(pending) = self.marks.take_pending(number) {
            self.pages
                .remove_highlight(pending.chapter, &pending_id(number));
            if self.shows_new_highlight(number, pending.chapter, pressing) {
                self.marks.selection = Some(pending.range);
                selection_back = true;
            }
        }
        HighlightRolledBack {
            selection_back,
            message: ryn_text::text!(
                "reader-highlight-not-saved",
                reason = error.message.as_str()
            ),
        }
    }

    /// True if nothing started since new highlight `number` of `chapter` began: no newer
    /// highlight, selection, press, or popover, and the page shows the chapter still.
    fn shows_new_highlight(&self, number: u64, chapter: u32, pressing: bool) -> bool {
        number == self.marks.highlight_serial
            && chapter == self.place.text_chapter()
            && !pressing
            && self.marks.selection.is_none()
            && self.marks.popover.is_none()
            && self.marks.lookup.is_none()
    }

    /// Opens the popover of `highlight`. Private reading changes no highlight: a click on
    /// one does nothing, and this method returns false. A new highlight that waits for its
    /// store has no popover yet: a click on it does nothing too.
    pub fn open_highlight(&mut self, highlight: &PlacedHighlight) -> bool {
        if self.doc.private || is_pending(&highlight.id) {
            return false;
        }
        // A highlight that the user opens again stays after Cancel of its note.
        self.marks.made_for_note = None;
        self.marks.popover = Some(HighlightPopover {
            id: highlight.id.clone(),
            color: highlight.color,
            note: highlight.note.clone(),
            editing: false,
        });
        true
    }

    pub fn await_highlight(&mut self, chapter: u32, id: String) {
        if !self.pages.chapters.contains_key(&chapter) {
            self.place.awaited_highlight = Some((chapter, id));
        }
    }

    pub fn place_awaited_highlight(&mut self, index: u32) {
        let Some((_, id)) = self
            .place
            .awaited_highlight
            .take_if(|(chapter, _)| *chapter == index)
        else {
            return;
        };
        if self.place.spread.chapter == index
            && self.place.target.is_some()
            && let Some(placed) = self.pages.placed_highlight(index, &id)
        {
            self.place.target = Some(placed.start);
        }
    }

    /// The chapter that has the highlight `id`, of the chapters that the reader holds. Most
    /// often it is the chapter of the place. In the view Scroll it can be the next one, and
    /// after a jump the one before.
    pub fn chapter_of_highlight(&self, id: &str) -> Option<u32> {
        let here = self.place.text_chapter();
        std::iter::once(here)
            .chain(self.pages.chapters.keys().copied())
            .find(|chapter| self.pages.placed_highlight(*chapter, id).is_some())
    }

    /// The canonical range that Copy and Find act on: the target of the right-click menu
    /// (`menu`), the selection unless a press runs, or the highlight of the open popover.
    pub fn acted_range(
        &self,
        menu: Option<Range<u32>>,
        pressing: bool,
        chapter: u32,
    ) -> Option<Range<u32>> {
        if let Some(range) = menu {
            return Some(range);
        }
        if let Some(selection) = self.marks.selection.clone().filter(|_| !pressing) {
            return Some(selection);
        }
        let id = &self.marks.popover.as_ref()?.id;
        let h = self.pages.placed_highlight(chapter, id)?;
        Some(h.start..h.end)
    }

    /// The text of `range` in `chapter`, as the page shows it. An empty text is no text.
    pub fn acted_text(&self, range: Range<u32>, chapter: u32) -> Option<String> {
        let chapter = self.pages.chapters.get(&chapter)?;
        Some(range_text(chapter, range)).filter(|t| !t.is_empty())
    }

    /// The text of `range` in `chapter` as a screen reader hears it on the page: each
    /// formula in it is its words ([`spoken_range_text`]). An empty text is no text.
    pub fn spoken_acted_text(&self, range: Range<u32>, chapter: u32) -> Option<String> {
        let chapter = self.pages.chapters.get(&chapter)?;
        Some(spoken_range_text(chapter, range)).filter(|t| !t.is_empty())
    }
}

/// The text of canonical range `range` of `chapter` ([`range_text`]), with each formula
/// that it touches as the words that the page speaks for it: the description of the
/// publisher, else the words of its MathML (`super::structure::spoken_formulas`). A formula
/// without words keeps its text. The menu of a selection quotes the formula as the page
/// says it ("d equals 3.57 times the square root of h"), not its raw text ("d=3.57h").
pub fn spoken_range_text(chapter: &RenderChapter, range: Range<u32>) -> String {
    let mut out = String::new();
    let mut at = range.start;
    let mut formulas: Vec<_> = chapter
        .formulas
        .iter()
        .filter(|f| f.start < range.end && f.end > range.start && f.start < f.end)
        .collect();
    formulas.sort_by_key(|f| f.start);
    for formula in formulas {
        if formula.end <= at {
            continue;
        }
        // A range that starts or ends in a formula says the whole formula.
        if at < formula.start {
            push_spoken(&mut out, &range_text(chapter, at..formula.start));
        }
        let words = formula
            .description
            .as_deref()
            .map(str::trim)
            .filter(|d| !d.is_empty())
            .map(str::to_owned)
            .or_else(|| {
                ryn_api::math::parse(&formula.mathml)
                    .ok()
                    .map(|f| f.words())
            })
            .filter(|w| !w.trim().is_empty());
        match words {
            Some(words) => push_spoken(&mut out, &words),
            None => push_spoken(
                &mut out,
                &range_text(chapter, at.max(formula.start)..formula.end.min(range.end)),
            ),
        }
        at = formula.end;
    }
    if at < range.end {
        push_spoken(&mut out, &range_text(chapter, at..range.end));
    }
    out
}

/// Adds `piece` to the spoken text `out`, with a space between them unless the piece starts
/// with closing punctuation or `out` ends with opening punctuation.
fn push_spoken(out: &mut String, piece: &str) {
    let piece = piece.trim();
    if piece.is_empty() {
        return;
    }
    let closes = piece
        .chars()
        .next()
        .is_some_and(|c| matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']' | '”' | '’'));
    let opens = out
        .chars()
        .last()
        .is_some_and(|c| matches!(c, '(' | '[' | '“' | '‘'));
    if !out.is_empty() && !closes && !opens {
        out.push(' ');
    }
    out.push_str(piece);
}

impl ReaderPages {
    /// The highlight `id` of `chapter`, if the reader holds the chapter.
    pub fn placed_highlight(&self, chapter: u32, id: &str) -> Option<&PlacedHighlight> {
        self.chapters
            .get(&chapter)?
            .highlights
            .iter()
            .find(|h| h.id == id)
    }

    /// The highlight of `chapter` that holds the character at `offset`, if the reader
    /// holds the chapter.
    pub fn highlight_at(&self, chapter: u32, offset: u32) -> Option<&PlacedHighlight> {
        self.chapters
            .get(&chapter)?
            .highlights
            .iter()
            .find(|h| h.start <= offset && offset < h.end)
    }

    /// Adds `highlight` to the kept `chapter`, if the reader holds it. The layout stays: a
    /// highlight without a note takes no room in a line (`layout::note_ends`).
    pub fn add_highlight(&mut self, chapter: u32, highlight: PlacedHighlight) {
        if let Some(render) = self.chapters.get_mut(&chapter) {
            Arc::make_mut(render).highlights.push(highlight);
        }
    }

    /// Removes the highlight `id` from the kept `chapter`, if it is there.
    pub fn remove_highlight(&mut self, chapter: u32, id: &str) {
        if let Some(render) = self
            .chapters
            .get_mut(&chapter)
            .filter(|render| render.highlights.iter().any(|h| h.id == id))
        {
            Arc::make_mut(render).highlights.retain(|h| h.id != id);
        }
    }

    /// Gives the highlight `id` of the kept `chapter` the id `to`, if it is there: a new
    /// highlight that is stored, whose chapter did not read again.
    pub fn rename_highlight(&mut self, chapter: u32, id: &str, to: &str) {
        if let Some(render) = self
            .chapters
            .get_mut(&chapter)
            .filter(|render| render.highlights.iter().any(|h| h.id == id))
        {
            for highlight in &mut Arc::make_mut(render).highlights {
                if highlight.id == id {
                    to.clone_into(&mut highlight.id);
                }
            }
        }
    }

    /// The highlights of `chapter` that have a note: each has a note mark. None if the
    /// reader does not hold the chapter.
    pub fn noted_highlights(&self, chapter: u32) -> impl Iterator<Item = &PlacedHighlight> {
        self.chapters
            .get(&chapter)
            .into_iter()
            .flat_map(|render| render.highlights.iter().filter(|h| h.note.is_some()))
    }
}

/// Whether a part of the canonical range `range` is on `page`.
pub fn range_on(range: &Range<u32>, page: &Page) -> bool {
    range.start < page.end && range.end > page.start
}

/// Whether the note mark of `highlight` is on `page`: the highlight has a note and ends on
/// the page.
pub fn note_mark_on(highlight: &PlacedHighlight, page: &Page) -> bool {
    highlight.note.is_some() && highlight.end > page.start && highlight.end <= page.end
}

impl ReaderMarks {
    /// Selects the canonical range. An empty range selects nothing. It returns true if
    /// there is a selection: the selection popover then opens.
    pub fn select(&mut self, range: Range<u32>) -> bool {
        self.selection = (!range.is_empty()).then_some(range);
        self.selection.is_some()
    }

    /// Picks the colour for the next highlight. If a highlight popover is open, its
    /// highlight takes the colour too.
    pub fn pick_color(&mut self, color: HighlightColor) -> ColorPicked {
        self.new_color = color;
        let Some(popover) = &mut self.popover else {
            return ColorPicked::NoPopover;
        };
        if popover.color == color {
            return ColorPicked::Same;
        }
        popover.color = color;
        // Only the colour: the note of the popover can be older than the stored note.
        ColorPicked::Store(NoteEdit::color(popover.id.clone(), color))
    }

    /// Takes the record of new highlight `number` out of the waiting highlights.
    fn take_pending(&mut self, number: u64) -> Option<PendingHighlight> {
        let index = self.pending.iter().position(|p| p.number == number)?;
        Some(self.pending.remove(index))
    }

    /// `chapter` as chapter `index`, with each new highlight of the chapter that waits for
    /// its store and that it does not have: a read of the chapter that ends before the
    /// store does not take the highlight from the page.
    pub fn with_pending(&self, index: u32, mut chapter: RenderChapter) -> RenderChapter {
        for pending in self.pending.iter().filter(|p| p.chapter == index) {
            let id = pending_id(pending.number);
            if !chapter.highlights.iter().any(|h| h.id == id) {
                chapter.highlights.push(PlacedHighlight {
                    id,
                    start: pending.range.start,
                    end: pending.range.end,
                    color: pending.color,
                    note: None,
                });
            }
        }
        chapter
    }

    /// The stored highlight `made` is new: its popover opens, with the note editor if
    /// `edit`.
    pub fn show_new_highlight(&mut self, made: Annotation, edit: bool) -> NewHighlightApplied {
        self.selection = None;
        self.both_texts = None;
        // "Add note" made the highlight for its note: Cancel of the note removes it.
        self.made_for_note = edit.then(|| made.id.clone());
        self.popover = Some(HighlightPopover {
            id: made.id,
            color: made.color,
            note: None,
            editing: edit,
        });
        NewHighlightApplied::Shown { edit }
    }

    /// Opens the note editor of the open popover. It returns the text of the note, or
    /// `None` if no popover is open. The front end calls [`ReaderModel::begin_note_edit`].
    pub fn begin_note_edit(&mut self) -> Option<String> {
        let popover = self.popover.as_mut()?;
        popover.editing = true;
        Some(popover.note.clone().unwrap_or_default())
    }

    /// Closes the note editor and keeps the note as it was. If "Add note" of a selection
    /// made the highlight for this first note, the popover closes too, and this returns
    /// the id of the highlight: the front end deletes it.
    pub fn cancel_note(&mut self) -> Option<String> {
        let made = self.made_for_note.take();
        let popover = self.popover.as_mut()?;
        if popover.editing && made.as_deref() == Some(popover.id.as_str()) {
            return self.popover.take().map(|popover| popover.id);
        }
        popover.editing = false;
        None
    }

    /// Closes the popover without a save, as Escape does. If the popover was the note editor
    /// of the first note of a highlight that "Add note" of a selection made, this returns the
    /// id of that highlight, as Cancel does: the front end deletes it. An end that is not
    /// Escape calls [`Self::take_typed_note`] first.
    pub fn close_popover(&mut self) -> Option<String> {
        let made = self.made_for_note.take();
        let popover = self.popover.take()?;
        (popover.editing && made.as_deref() == Some(popover.id.as_str())).then_some(popover.id)
    }

    /// The text `typed` of an open note editor that ends without Cancel and without Escape,
    /// for example at a press beside it: the popover closes, the front end stores the returned
    /// edit, and a highlight that "Add note" made stays. A blank text, the text of the stored
    /// note, and the unchanged [`Self::both_texts`] give no edit, and the popover stays open.
    pub fn take_typed_note(&mut self, typed: &str) -> Option<NoteEdit> {
        let popover = self.popover.as_ref()?;
        let changed = popover.editing
            && !typed.trim().is_empty()
            && self.both_texts.as_deref() != Some(typed)
            && popover.note.as_deref().unwrap_or_default() != typed;
        if !changed {
            return None;
        }
        self.save_note(typed.to_owned())
    }

    /// Closes the popover because its page goes or a panel opens: the user asked for no end
    /// of the note. The typed text is stored ([`Self::take_typed_note`]), and a highlight that
    /// "Add note" made stays also without a text.
    pub fn leave_popover(&mut self, typed: &str) -> Option<NoteEdit> {
        let edit = self.take_typed_note(typed);
        self.made_for_note = None;
        self.popover = None;
        edit
    }

    /// "Save" of the note editor: the popover closes, and its highlight is stored with the
    /// note `text` (an empty text removes the note). `None` if no popover is open.
    pub fn save_note(&mut self, text: String) -> Option<NoteEdit> {
        self.made_for_note = None;
        let popover = self.popover.take()?;
        // Only the note: the colour of the popover can be older than the stored colour.
        Some(NoteEdit::note(popover.id, text))
    }

    /// The trash button of the popover: the popover closes, and it gives the highlight to
    /// delete. `None` if no popover is open.
    pub fn delete_highlight(&mut self) -> Option<String> {
        self.made_for_note = None;
        self.popover.take().map(|popover| popover.id)
    }
}

/// Stores the highlight, then reads its chapter again. Only an error of the store is an
/// error: the highlight then goes from the page.
pub fn highlight_selection(
    backend: &dyn Backend,
    request: &HighlightRequest,
) -> ApiResult<MadeHighlight> {
    let BookTarget { library, book } = &request.target;
    let made = backend.create_highlight(library, *book, &request.highlight)?;
    // The highlight is stored: a read that fails now does not take it back.
    let render = read_chapter(&request.reads, || {
        backend.reader_chapter(library, *book, request.highlight.chapter)
    })
    .ok();
    Ok(MadeHighlight {
        made,
        render,
        number: request.number,
        chapter: request.highlight.chapter,
    })
}

/// Stores the note and the colour of a highlight.
pub fn store_highlight(
    backend: &dyn Backend,
    target: &BookTarget,
    edit: NoteEdit,
) -> ApiResult<()> {
    save_annotation(backend, target, edit)
}

/// Deletes the highlight `id`, and gives what its Undo restores: the highlight as the library
/// had it, with its note, its colour, its place, and its dates. If the library cannot be read,
/// nothing is deleted. `None` if the library does not list the highlight.
pub fn delete_highlight_id(
    backend: &dyn Backend,
    target: &BookTarget,
    id: &str,
) -> ApiResult<Option<UndoDelete>> {
    let annotation = backend
        .book(&target.library, target.book)?
        .annotations
        .into_iter()
        .find(|annotation| annotation.id == id);
    delete_annotation(backend, target, id)?;
    Ok(annotation.map(|annotation| UndoDelete {
        target: target.clone(),
        annotation,
    }))
}

#[cfg(test)]
#[path = "highlights_one_field_tests.rs"]
mod one_field_tests;
#[cfg(test)]
#[path = "highlights_pending_tests.rs"]
mod pending_tests;
#[cfg(test)]
#[path = "highlights_spoken_tests.rs"]
mod spoken_tests;
#[cfg(test)]
#[path = "highlights_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "highlights_undo_tests.rs"]
mod undo_tests;
