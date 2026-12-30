use std::ops::Range;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::reading_place::range_text;
use ryn_api::{
    Annotation, ApiError, ApiResult, Backend, ChangedNote, HighlightColor, NewHighlight,
    PlacedHighlight, RenderChapter, WaitingNote,
};

use super::layout::Page;
use super::model::{
    HighlightPopover, PendingHighlight, ReaderMarks, ReaderModel, ReaderPages, read_chapter,
};
use crate::book::actions::{delete_annotation, save_annotation};
use crate::book::picked_colours::is_new_colour;
use crate::book::{BookTarget, NoteEdit, UndoDelete};

const SPOKEN_QUOTE: usize = 60;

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

pub fn not_saved_text(error: &ApiError) -> String {
    ryn_text::text!(
        "reader-highlight-not-saved",
        reason = error.message.as_str()
    )
}

pub fn colour_not_saved_text(error: &ApiError) -> String {
    ryn_text::text!(
        "reader-highlight-colour-not-saved",
        reason = error.message.as_str()
    )
}

pub fn not_deleted_text(error: &ApiError) -> String {
    ryn_text::text!(
        "reader-highlight-not-deleted",
        reason = error.message.as_str()
    )
}

const PENDING: &str = "pending-";

pub fn pending_id(number: u64) -> String {
    // Not UI text: the id of a highlight that waits for its store.
    format!("{PENDING}{number}")
}

pub fn is_pending(id: &str) -> bool {
    id.starts_with(PENDING)
}

pub struct HighlightRequest {
    pub target: BookTarget,
    pub highlight: NewHighlight,
    pub reads: Arc<Mutex<u64>>,
    pub number: u64,
}

impl HighlightRequest {
    pub fn range(&self) -> Range<u32> {
        self.highlight.start..self.highlight.end
    }
}

pub struct MadeHighlight {
    pub made: Annotation,
    pub render: Option<(RenderChapter, u64)>,
    pub number: u64,
    pub chapter: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewHighlightApplied {
    Stale,
    Shown { edit: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightRolledBack {
    pub selection_back: bool,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColorPicked {
    Store(NoteEdit),
    Same,
    NoPopover,
}

impl ReaderModel {
    pub fn highlight_target(&self) -> Option<BookTarget> {
        Some(BookTarget {
            library: self.doc.source.library()?.clone(),
            book: self.doc.book.book,
        })
    }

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
            message: not_saved_text(error),
        }
    }

    fn shows_new_highlight(&self, number: u64, chapter: u32, pressing: bool) -> bool {
        number == self.marks.highlight_serial
            && chapter == self.place.text_chapter()
            && !pressing
            && self.marks.selection.is_none()
            && self.marks.popover.is_none()
            && self.marks.lookup.is_none()
    }

    pub fn open_highlight(&mut self, highlight: &PlacedHighlight) -> bool {
        if self.doc.private || is_pending(&highlight.id) {
            return false;
        }
        self.marks.made_for_note = None;
        self.marks.popover = Some(HighlightPopover {
            id: highlight.id.clone(),
            color: highlight.color,
            note: highlight.note.clone(),
            editing: false,
        });
        true
    }

    pub fn roll_back_color(&mut self, id: &str, failed: HighlightColor) {
        let stored = self
            .chapter_of_highlight(id)
            .and_then(|chapter| self.pages.placed_highlight(chapter, id))
            .map(|h| h.color);
        if let Some(stored) = stored
            && let Some(popover) = &mut self.marks.popover
            && popover.id == id
            && popover.color == failed
        {
            popover.color = stored;
        }
    }

    pub(super) fn follow_cards(&mut self, index: u32, mut chapter: RenderChapter) -> RenderChapter {
        let Some(before) = self.pages.chapters.get(&index).cloned() else {
            return chapter;
        };
        for old in &before.highlights {
            let gone = self.marks.gone.iter().any(|(_, id)| *id == old.id);
            let kept = gone && self.keeps_text(&old.id);
            let card = self.marks.popover.as_mut().filter(|p| p.id == old.id);
            if let Some(new) = chapter.highlights.iter().find(|h| h.id == old.id) {
                self.marks.gone.retain(|(_, id)| *id != old.id);
                let Some(card) = card else {
                    continue;
                };
                if new.color != old.color && card.color == old.color {
                    card.color = new.color;
                }
                if new.note != old.note && !card.editing {
                    card.note.clone_from(&new.note);
                }
            } else if card.is_some() || kept {
                if !gone {
                    self.marks.gone.push((index, old.id.clone()));
                }
                chapter.highlights.push(old.clone());
            }
        }
        chapter
    }

    pub fn take_closed_gone(&mut self) -> Vec<u32> {
        if self.marks.gone.is_empty() {
            return Vec::new();
        }
        let gone = std::mem::take(&mut self.marks.gone);
        let open = self.marks.popover.as_ref().map(|p| p.id.clone());
        let (kept, closed): (Vec<_>, Vec<_>) = gone
            .into_iter()
            .partition(|(_, id)| open.as_ref() == Some(id) || self.keeps_text(id));
        self.marks.gone = kept;
        closed.into_iter().map(|(chapter, _)| chapter).collect()
    }

    pub fn drop_gone(&mut self, id: &str) -> bool {
        let gone = self.marks.gone.iter().any(|(_, gone)| gone == id);
        if gone {
            self.forget_unsaved_note(id);
        }
        gone
    }

    pub fn show_stored_note(&mut self) {
        let Some(id) = self.marks.popover.as_ref().map(|p| p.id.clone()) else {
            return;
        };
        let placed = self
            .chapter_of_highlight(&id)
            .and_then(|chapter| self.pages.placed_highlight(chapter, &id));
        if let (Some(placed), Some(card)) = (placed, &mut self.marks.popover) {
            card.note.clone_from(&placed.note);
        }
    }

    /// The chapter loads again after a store. Until then, no note field must open with the old note.
    /// A shown note that the user did not replace stays: it can be newer than the stored one.
    pub fn note_stored(&mut self, stored: &WaitingNote) {
        let target = self.highlight_target();
        if !target.is_some_and(|of| of.library == stored.library && of.book == stored.book) {
            return;
        }
        let is_old = |id: &str, note: &Option<String>| {
            stored.highlight.as_deref() == Some(id) && stored.replaces.contains(note)
        };
        let chapters = self.pages.chapters.iter();
        let behind = chapters.filter(|(_, c)| c.highlights.iter().any(|h| is_old(&h.id, &h.note)));
        let behind: Vec<_> = behind
            .map(|(at, c)| (*at, RenderChapter::clone(c)))
            .collect();
        for (index, mut chapter) in behind {
            for highlight in &mut chapter.highlights {
                if is_old(&highlight.id, &highlight.note) {
                    highlight.note.clone_from(&stored.text);
                }
            }
            self.show_chapter(index, chapter);
        }
        if let Some(card) = &mut self.marks.popover
            && !card.editing
            && is_old(&card.id, &card.note)
        {
            card.note.clone_from(&stored.text);
        }
    }

    pub fn await_highlight(&mut self, chapter: u32, id: String) {
        if !self.pages.chapters.contains_key(&chapter) {
            self.place.held.await_highlight(chapter, id);
        }
    }

    pub fn place_awaited_highlight(&mut self, index: u32) {
        let Some(id) = self.place.held.take_highlight(index) else {
            return;
        };
        if self.place.spread.chapter == index
            && self.place.target().is_some()
            && let Some(placed) = self.pages.placed_highlight(index, &id)
        {
            let start = placed.start;
            self.move_before_layout(start);
        }
    }

    pub fn chapter_of_highlight(&self, id: &str) -> Option<u32> {
        let here = self.place.text_chapter();
        std::iter::once(here)
            .chain(self.pages.chapters.keys().copied())
            .find(|chapter| self.pages.placed_highlight(*chapter, id).is_some())
    }

    pub fn acted_range(
        &self,
        menu: Option<Range<u32>>,
        pressing: bool,
    ) -> Option<(u32, Range<u32>)> {
        let selection = || self.marks.selection.clone().filter(|_| !pressing);
        if let Some(range) = menu.or_else(selection) {
            return Some((self.place.text_chapter(), range));
        }
        let id = &self.marks.popover.as_ref()?.id;
        let chapter = self.chapter_of_highlight(id)?;
        let h = self.pages.placed_highlight(chapter, id)?;
        Some((chapter, h.start..h.end))
    }

    pub fn acted_text(&self, range: Range<u32>, chapter: u32) -> Option<String> {
        let chapter = self.pages.chapters.get(&chapter)?;
        Some(range_text(chapter, range)).filter(|t| !t.is_empty())
    }

    pub fn spoken_acted_text(&self, range: Range<u32>, chapter: u32) -> Option<String> {
        let chapter = self.pages.chapters.get(&chapter)?;
        Some(spoken_range_text(chapter, range)).filter(|t| !t.is_empty())
    }
}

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
        if at < formula.start {
            push_spoken(&mut out, &range_text(chapter, at..formula.start));
        }
        match ryn_api::math::words_of(formula.description.as_deref(), &formula.mathml) {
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
    pub fn placed_highlight(&self, chapter: u32, id: &str) -> Option<&PlacedHighlight> {
        self.chapters
            .get(&chapter)?
            .highlights
            .iter()
            .find(|h| h.id == id)
    }

    pub fn highlight_at(&self, chapter: u32, offset: u32) -> Option<&PlacedHighlight> {
        self.chapters
            .get(&chapter)?
            .highlights
            .iter()
            .find(|h| h.start <= offset && offset < h.end)
    }

    /// The layout stays: a highlight without a note takes no room in a line.
    pub fn add_highlight(&mut self, chapter: u32, highlight: PlacedHighlight) {
        if let Some(render) = self.chapters.get_mut(&chapter) {
            Arc::make_mut(render).highlights.push(highlight);
        }
    }

    pub fn remove_highlight(&mut self, chapter: u32, id: &str) {
        if let Some(render) = self
            .chapters
            .get_mut(&chapter)
            .filter(|render| render.highlights.iter().any(|h| h.id == id))
        {
            Arc::make_mut(render).highlights.retain(|h| h.id != id);
        }
    }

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

    pub fn noted_highlights(&self, chapter: u32) -> impl Iterator<Item = &PlacedHighlight> {
        self.chapters
            .get(&chapter)
            .into_iter()
            .flat_map(|render| render.highlights.iter().filter(|h| h.note.is_some()))
    }
}

pub fn range_on(range: &Range<u32>, page: &Page) -> bool {
    range.start < page.end && range.end > page.start
}

pub fn note_mark_on(highlight: &PlacedHighlight, page: &Page) -> bool {
    highlight.note.is_some() && highlight.end > page.start && highlight.end <= page.end
}

impl ReaderMarks {
    pub fn end_selection(&mut self) {
        self.selection = None;
        self.key_selection = None;
    }

    pub fn select(&mut self, range: Range<u32>) -> bool {
        self.selection = (!range.is_empty()).then_some(range);
        self.selection.is_some()
    }

    /// `last`: the last pick of the user for the highlight of the card.
    pub fn pick_color(
        &mut self,
        color: HighlightColor,
        last: Option<HighlightColor>,
    ) -> ColorPicked {
        self.new_color = color;
        let Some(popover) = &mut self.popover else {
            return ColorPicked::NoPopover;
        };
        if !is_new_colour(popover.color, last, color) {
            return ColorPicked::Same;
        }
        popover.color = color;
        ColorPicked::Store(NoteEdit::color(popover.id.clone(), color))
    }

    fn take_pending(&mut self, number: u64) -> Option<PendingHighlight> {
        let index = self.pending.iter().position(|p| p.number == number)?;
        Some(self.pending.remove(index))
    }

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

    pub fn show_new_highlight(&mut self, made: Annotation, edit: bool) -> NewHighlightApplied {
        self.selection = None;
        self.both_texts = None;
        self.kept_text = None;
        self.in_check = false;
        self.made_for_note = edit.then(|| made.id.clone());
        self.popover = Some(HighlightPopover {
            id: made.id,
            color: made.color,
            note: None,
            editing: edit,
        });
        NewHighlightApplied::Shown { edit }
    }

    pub fn begin_note_edit(&mut self) -> Option<String> {
        let popover = self.popover.as_mut()?;
        popover.editing = true;
        Some(popover.note.clone().unwrap_or_default())
    }

    /// Gives the id of a highlight that "Add note" made for this first note: the front end deletes
    /// it.
    pub fn cancel_note(&mut self) -> Option<String> {
        let made = self.made_for_note.take();
        let popover = self.popover.as_mut()?;
        if popover.editing && made.as_deref() == Some(popover.id.as_str()) {
            return self.popover.take().map(|popover| popover.id);
        }
        popover.editing = false;
        None
    }

    /// For Escape: gives the id of a highlight to delete, as [`Self::cancel_note`] does. Another
    /// end calls [`Self::take_typed_note`] first.
    pub fn close_popover(&mut self) -> Option<String> {
        let made = self.made_for_note.take();
        let popover = self.popover.take()?;
        (popover.editing && made.as_deref() == Some(popover.id.as_str())).then_some(popover.id)
    }

    pub fn typed_note(&self, typed: &str) -> Option<NoteEdit> {
        let popover = self.popover.as_ref()?;
        let differs = |text: &Option<String>| text.as_ref().is_some_and(|text| text != typed);
        let is_new = popover.note.as_deref().unwrap_or_default() != typed;
        let changed = popover.editing
            && !typed.trim().is_empty()
            && (self.in_check
                || self.both_texts.as_deref() != Some(typed)
                    && (is_new || differs(&self.kept_text)));
        changed.then(|| NoteEdit::note(popover.id.clone(), typed.to_owned()))
    }

    pub fn take_typed_note(&mut self, typed: &str) -> Option<NoteEdit> {
        self.typed_note(typed)?;
        self.save_note(typed.to_owned())
    }

    /// For a popover whose page goes: the user asked for no end of the note, so a highlight that
    /// "Add note" made stays.
    pub fn leave_popover(&mut self, typed: &str) -> Option<NoteEdit> {
        let edit = self.take_typed_note(typed);
        self.made_for_note = None;
        self.popover = None;
        edit
    }

    pub fn save_note(&mut self, text: String) -> Option<NoteEdit> {
        self.made_for_note = None;
        let popover = self.popover.take()?;
        Some(NoteEdit::note(popover.id, text))
    }

    pub fn delete_highlight(&mut self) -> Option<String> {
        self.made_for_note = None;
        self.popover.take().map(|popover| popover.id)
    }
}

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

pub fn store_highlight(
    backend: &dyn Backend,
    target: &BookTarget,
    edit: NoteEdit,
) -> ApiResult<ChangedNote> {
    save_annotation(backend, target, edit)
}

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
