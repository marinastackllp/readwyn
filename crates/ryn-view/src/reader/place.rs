//! The place of the reader in the book: the spread that shows, the end of a page turn, and
//! the saved reading position.

use std::time::Instant;

use ryn_api::reading_place::share_at;
use ryn_api::{
    ApiResult, Backend, BookId, FileId, LibraryId, LinkTarget, PageTurn, ReaderSettings,
    ReadingPosition, ReadingView, TimeLeft,
};

use ryn_text::text;

use super::flow::{Column, Place};
use super::folio;
use super::geometry::Geometry;
use super::layout::Measure;
use super::model::{
    KeptFor, LayoutKey, ReaderDoc, ReaderModel, ReaderPlace, SpreadRef, Turn, turn_duration,
};
use super::pages::spread_need;
use super::source::Source;
use super::turn::Direction;
use super::unsaved::NoteStore;

/// What a click on a link of the page does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkAction {
    /// The footnote popover opens.
    Footnote,
    /// The reader goes to the target of the link in the book.
    GoTo { chapter: u32, offset: u32 },
    /// The system opens the address of a link that leaves the book, without a question.
    Open(String),
    /// Nothing: the address of the link is not one that a book can open.
    Nothing,
}

impl LinkAction {
    /// A footnote reference opens the footnote popover. A link that leaves the book opens
    /// its address. Another link goes to its target. The address goes through
    /// `ryn_api::web_link_address` again, because a server can send any `LinkTarget`: an
    /// address that fails the check does nothing.
    pub fn of(link: &LinkTarget) -> LinkAction {
        if let Some(web) = &link.web {
            match ryn_api::web_link_address(web) {
                Some(address) => LinkAction::Open(address.to_owned()),
                None => LinkAction::Nothing,
            }
        } else if link.footnote.is_some() {
            LinkAction::Footnote
        } else {
            LinkAction::GoTo {
                chapter: link.chapter,
                offset: link.offset,
            }
        }
    }
}

/// The title of the footnote popover: "Note 1" with the text of the reference, else
/// "Note".
pub fn footnote_title(label: Option<&str>) -> String {
    match label {
        Some(label) if !label.is_empty() => text!("reader-footnote-title-label", label = label),
        _ => text!("reader-footnote-title").to_owned(),
    }
}

/// The offset of the first character of text of `chapter` at or after `offset`: where the
/// caret of the screen reader goes for "Go to the note". The place of a footnote is the
/// start of its `aside`, which can be before the first character of its text; a caret
/// there was in no run, and the document put it at the start of the chapter. `offset` if no
/// text follows it.
pub fn text_start_at(chapter: &ryn_api::RenderChapter, offset: u32) -> u32 {
    fn starts(block: &ryn_api::TextBlock) -> impl Iterator<Item = u32> + '_ {
        block.inlines.iter().filter_map(|inline| match inline {
            ryn_api::Inline::Text(run) if !run.text.is_empty() => Some(run.start),
            _ => None,
        })
    }
    chapter
        .blocks
        .iter()
        .flat_map(|block| -> Vec<u32> {
            match block {
                ryn_api::RenderBlock::Text(text) => starts(text).collect(),
                ryn_api::RenderBlock::Table { rows, .. } => {
                    rows.iter().flatten().flatten().flat_map(starts).collect()
                }
                _ => Vec::new(),
            }
        })
        .filter(|start| *start >= offset)
        .min()
        .unwrap_or(offset)
}

/// A reading position to store, or the position that the time left is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositionRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub position: ReadingPosition,
}

/// What the end of a reading needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloseRequest {
    pub source: Source,
    pub book: BookId,
    /// The file that became a book of a library. Its copy goes now.
    pub spent: Option<FileId>,
    /// The last position to store, if it is new.
    pub position: Option<ReadingPosition>,
}

/// What the close of the book stores, in this order.
#[derive(Debug, Clone)]
pub struct BookClose {
    /// The text that the user typed in the open note editor.
    pub note: Option<NoteStore>,
    /// The position of the turn that the close ended.
    pub save: Option<PositionRequest>,
    pub close: CloseRequest,
}

pub fn save_position(backend: &dyn Backend, request: &PositionRequest) -> ApiResult<()> {
    backend.set_reading_position(&request.library, request.book, &request.position)
}

/// Asks for the time left from a position. Without an answer the footer shows no time: it
/// is no error of the reader.
pub fn update_time_left(
    backend: &dyn Backend,
    request: PositionRequest,
) -> ApiResult<(Option<TimeLeft>, ReadingPosition)> {
    let left = backend
        .reading_time_left(&request.library, request.book, &request.position)
        .ok();
    Ok((left, request.position))
}

pub fn set_settings(backend: &dyn Backend, settings: ReaderSettings) -> ApiResult<()> {
    backend.set_reader_settings(settings)
}

/// Ends a reading. The core releases the book after the last position is stored: storing it
/// reads the book.
pub fn close_book(backend: &dyn Backend, request: CloseRequest) -> ApiResult<()> {
    if let Some(file) = request.spent {
        backend.close_file(file)?;
    }
    let stored = match (request.source.library(), request.position) {
        (Some(library), Some(position)) => {
            backend.set_reading_position(library, request.book, &position)
        }
        _ => Ok(()),
    };
    request.source.close(backend, request.book)?;
    stored
}

/// Stores the typed note and the position of the turn that the close ended, then ends the
/// reading ([`close_book`]). The error of the note stays in its [`NoteStore`], and the typed
/// text stays for the next note editor. Another error goes nowhere: the reader that could show
/// it is gone.
pub fn finish_close(backend: &dyn Backend, close: &BookClose) {
    if let Some(note) = &close.note {
        // `NoteStore::failure` gives the error.
        let _ = note.run(backend);
    }
    if let Some(save) = &close.save {
        let _ = save_position(backend, save);
    }
    let _ = close_book(backend, close.close.clone());
}

/// Releases a book that never showed. No position is stored.
pub fn discard(backend: &dyn Backend, source: &Source, book: BookId) -> ApiResult<()> {
    source.close(backend, book)
}

impl ReaderPlace {
    pub fn is_turning(&self) -> bool {
        self.turn.is_some()
    }

    pub fn turn_target(&self) -> Option<SpreadRef> {
        self.turn.map(|t| t.to)
    }

    pub fn turning(&self) -> Option<PageTurn> {
        self.turn.map(|t| t.kind)
    }

    /// Keeps the time left. An answer for a spread that went is dropped.
    pub fn apply_time_left(&mut self, left: Option<TimeLeft>, position: &ReadingPosition) {
        if self.time_left_for.as_ref() == Some(position) {
            self.time_left = left;
        }
    }

    /// The chapter that the selection, the popovers, and the menu belong to: the chapter of
    /// the last press in the view Scroll, else the chapter of the spread.
    pub fn text_chapter(&self) -> u32 {
        self.pressed_chapter.unwrap_or(self.spread.chapter)
    }

    /// Puts the place at `offset` of `chapter`. The spread that holds it shows once the
    /// chapter is laid out. The column of the view Scroll starts again there, and the
    /// place counts as not settled.
    pub fn go_to(&mut self, chapter: u32, offset: u32) {
        self.a11y_caret = None;
        self.note_wash = None;
        self.quiet_place = None;
        self.relaid = None;
        self.opening = None;
        self.spread = SpreadRef { chapter, page: 0 };
        self.target = Some(offset);
        self.awaited_highlight = None;
        self.scroll_y = 0.0;
        self.anchor = None;
        self.pressed_chapter = None;
        self.column_chapters = (chapter, chapter);
        self.settled_page = None;
        self.jumped = true;
        self.end = None;
    }
}

impl ReaderDoc {
    /// The length of the canonical text of `chapter`: 0 for a chapter that the book does
    /// not have.
    pub fn chapter_length(&self, chapter: u32) -> u32 {
        let lengths = &self.book.chapter_lengths;
        lengths.get(chapter as usize).copied().unwrap_or(0)
    }
}

impl ReaderModel {
    pub fn scrolls(&self) -> bool {
        self.doc.settings.view == ReadingView::Scroll
    }

    /// The turn of a click at `x` in pages `width` pixels wide, if the settings turn the
    /// page on a side click. The column of the view Scroll stays: a click is on its text.
    pub fn side_click(&self, x: f32, width: f32) -> Option<Direction> {
        if !self.doc.settings.turn_on_side_click || self.scrolls() {
            return None;
        }
        super::turn::side_click(x, width)
    }

    /// The chapters that are laid out, as the column of the view Scroll.
    pub fn column(&self) -> Column<'_> {
        Column {
            layouts: &self.pages.layouts,
            heads: &self.pages.chapter_heads,
        }
    }

    /// The place in the column of the view Scroll.
    pub fn column_place(&self) -> Place {
        Place {
            chapter: self.place.spread.chapter,
            page: self.place.spread.page,
            y: self.place.scroll_y,
        }
    }

    /// True when the spread shows its pages: its chapter is laid out up to the spread, and
    /// no place waits to be found.
    pub fn shows_spread(&self) -> bool {
        self.place.target.is_none()
            && self
                .pages
                .layouts
                .get(&self.place.spread.chapter)
                .is_some_and(|l| self.place.spread.page < l.pages.len())
    }

    /// The offset that a new layout keeps. In the view Pages it is the offset of the last
    /// jump (`anchor`) until a turn moves the spread, else the start of the spread: so a
    /// new size, style, or panel does not move the place back to the start of the left
    /// page at each new layout. In the view Scroll it is the place of the column. A new
    /// font, size, spacing, margin, or view, and a narrower window, keep the place: the
    /// offset goes to the new layout as a jump does. In the view Scroll, `anchor` keeps that
    /// offset until the column moves. Without it, each new layout would move the place back
    /// to the start of its line.
    pub fn kept_offset(&self) -> Option<u32> {
        match self.place.anchor {
            Some(anchor) if !self.scrolls() => Some(anchor),
            _ => self.current_offset(),
        }
    }

    pub fn current_offset(&self) -> Option<u32> {
        let layout = self.pages.layouts.get(&self.place.spread.chapter)?;
        if self.scrolls() {
            // At the end of the book, the place is the end of the text. After a jump to the
            // end of the column (⌘↓ puts the end of the text into the view), it is the line
            // at the top of the view: the jump did not read the book to its end.
            if self.at_last_spread() {
                if self.place.jumped {
                    return self.column().offset(self.column_place());
                }
                return layout.pages.last().map(|p| p.end);
            }
            return self
                .place
                .anchor
                .or_else(|| self.column().offset(self.column_place()));
        }
        layout.pages.get(self.place.spread.page).map(|p| p.start)
    }

    /// The place that the user reads: a chapter and an offset. A place that waits to be
    /// found (the book just opened, or a jump) comes before the start of the spread: until
    /// the chapter is laid out, no spread shows it. The start of the chapter if neither is
    /// known. Listen and a search start here, and the chapter of the last press
    /// ([`ReaderPlace::text_chapter`]) does not change it.
    pub fn reading_place(&self) -> (u32, u32) {
        let offset = self.place.target.or_else(|| self.current_offset());
        (self.place.spread.chapter, offset.unwrap_or(0))
    }

    pub fn next_spread(&self) -> Option<SpreadRef> {
        let layout = self.pages.layouts.get(&self.place.spread.chapter)?;
        // "The last spread" that is not resolved yet has no known spread after it.
        let next = self
            .place
            .spread
            .page
            .checked_add(self.pages.pages_per_spread())?;
        if next < layout.pages.len() {
            Some(SpreadRef {
                chapter: self.place.spread.chapter,
                page: next,
            })
        } else if !layout.complete {
            None
        } else if (self.place.spread.chapter as usize + 1) < self.doc.book.chapters.len() {
            Some(SpreadRef {
                chapter: self.place.spread.chapter + 1,
                page: 0,
            })
        } else {
            None
        }
    }

    pub fn previous_spread(&self) -> Option<SpreadRef> {
        // "The last spread" that is not resolved yet has no known spread before it.
        if self.place.spread.page == usize::MAX {
            None
        } else if self.place.spread.page > 0 {
            let page = self
                .place
                .spread
                .page
                .saturating_sub(self.pages.pages_per_spread());
            Some(SpreadRef {
                chapter: self.place.spread.chapter,
                page: self.pages.spread_start(page),
            })
        } else if self.place.spread.chapter > 0 {
            Some(SpreadRef {
                chapter: self.place.spread.chapter - 1,
                page: usize::MAX,
            })
        } else {
            None
        }
    }

    pub fn at_last_spread(&self) -> bool {
        let Some(layout) = self.pages.layouts.get(&self.place.spread.chapter) else {
            return false;
        };
        if let Some(geometry) = self.pages.geometry.filter(|g| g.scroll) {
            return self
                .column()
                .at_end(self.column_place(), geometry.view_height);
        }
        let after = self
            .place
            .spread
            .page
            .saturating_add(self.pages.pages_per_spread());
        layout.complete
            && self.place.spread.chapter as usize + 1 >= self.doc.book.chapters.len()
            && after >= layout.pages.len()
    }

    /// True on the last spread of the book that a turn or a scroll reached: the end of the
    /// book. There the footer says 100 %, and the stored reading position is the end of the
    /// text, so the book is read to its end. A jump to the last spread (End, the contents,
    /// the slider) and the open there do not read the book to its end: the place and the
    /// percent are those of the start of the spread, so a jump to the last page does not
    /// mark the book finished (a choice of 2026-12-08). A new layout keeps the end that was
    /// reached (`ReaderPlace::end`), also if it shows an earlier spread.
    pub fn at_end_of_book(&self) -> bool {
        self.place.end.is_some() || (!self.place.jumped && self.at_last_spread())
    }

    /// The geometry and the layout key of the pages that show (`ReaderPlace::moved_in`).
    pub(super) fn shown_in(&self) -> (Option<Geometry>, Option<LayoutKey>) {
        (self.pages.geometry, self.pages.layout_key)
    }

    /// Keeps the end of the book if a turn or a scroll reached it (`ReaderPlace::end`).
    fn keep_end_of_book(&mut self) {
        if self.place.end.is_none()
            && self.place.moved_in == Some(self.shown_in())
            && self.at_end_of_book()
        {
            self.place.end = self.book_end().map(|(_, _, end)| end);
        }
    }

    /// Ends the page turn that runs. True if one ran: the front end stores the position.
    pub fn finish_turn(&mut self) -> bool {
        let Some(turn) = self.place.turn.take() else {
            return false;
        };
        self.place.spread = turn.to;
        // A place that still waits is an offset of the chapter that left: a jump to a chapter
        // that did not arrive, and then a turn back.
        self.place.target = None;
        self.place.anchor = None;
        self.place.jumped = false;
        self.place.kept_jump = None;
        self.place.end = None;
        self.place.moved_in = Some(self.shown_in());
        self.resolve_last_spread();
        self.keep_end_of_book();
        // A caret that stayed in the chapter that left is at the start of the new spread.
        if self
            .place
            .a11y_caret
            .is_some_and(|(chapter, _)| chapter != turn.to.chapter)
        {
            self.place.a11y_caret = None;
        }
        true
    }

    /// The start of the text of `spread`, once its chapter is laid out up to it.
    fn spread_start_offset(&self, spread: SpreadRef) -> Option<u32> {
        let layout = self.pages.layouts.get(&spread.chapter)?;
        let page = if spread.page == usize::MAX {
            if !layout.complete {
                return None;
            }
            self.pages.spread_start(layout.pages.len().checked_sub(1)?)
        } else {
            spread.page
        };
        layout.pages.get(page).map(|p| p.start)
    }

    /// The first part of a page turn of the view Pages, after the turn that ran ended. A
    /// turn starts from the spread that shows: a place to keep is no longer wanted. A turn
    /// forward lays out the next spread with `measure`, if the front end has a measure. It
    /// returns the spread that the turn goes to, and the selection goes with the spread
    /// that shows. It returns `None` if there is no spread in `direction`: then the
    /// selection stays.
    pub fn turn_destination(
        &mut self,
        direction: Direction,
        measure: Option<&dyn Measure>,
    ) -> Option<SpreadRef> {
        if self.place.target.is_some()
            && self.pages.layouts.contains_key(&self.place.spread.chapter)
        {
            self.place.target = None;
        }
        if direction == Direction::Forward
            && let Some(measure) = measure
        {
            let need = spread_need(self.place.spread, self.pages.pages_per_spread());
            self.lay_out(self.place.spread.chapter, need, None, measure);
        }
        self.resolve_last_spread();
        let to = match direction {
            Direction::Forward => self.next_spread(),
            Direction::Backward => self.previous_spread(),
        }?;
        self.marks.selection = None;
        Some(to)
    }

    /// Says the end of the book to a screen reader after a turn forward on the last spread,
    /// and the start of the book after a turn back on the first spread. A spread that is
    /// not laid out yet says nothing: the turn waits for it.
    pub fn say_edge_of_book(&mut self, direction: Direction) {
        let words = match direction {
            Direction::Forward if self.at_last_spread() => text!("reader-end-of-book"),
            Direction::Backward if self.at_first_spread() => text!("reader-start-of-book"),
            _ => return,
        };
        self.say(words);
    }

    /// The second part of a page turn: the turn to `to` starts at `now`, in the kind of the
    /// settings. It returns true if the kind has no animation: the front end then ends the
    /// turn at once. The caret of the screen reader goes to the start of the spread that
    /// comes ([`Self::begin_turn_with`]).
    pub fn begin_turn(&mut self, to: SpreadRef, direction: Direction, now: Instant) -> bool {
        self.begin_turn_with(to, direction, now, true)
    }

    /// [`Self::begin_turn`]. With `moves_caret` false, the caret of the screen reader stays
    /// where it is, in the spread that leaves: the front end asks for that for a turn with
    /// ← or → on a system whose screen reader says one character for each caret move after
    /// these keys (Orca on Linux said a stray letter after each turn).
    /// A caret key then goes on from the start of the spread that comes, as for each caret
    /// outside the pages that show ([`ReaderModel::move_caret`]).
    pub fn begin_turn_with(
        &mut self,
        to: SpreadRef,
        direction: Direction,
        now: Instant,
        moves_caret: bool,
    ) -> bool {
        let kind = match self.doc.settings.page_turn {
            PageTurn::Slide | PageTurn::Cover | PageTurn::Curl | PageTurn::Flip
                if self.doc.less_motion =>
            {
                PageTurn::Fade
            }
            kind => kind,
        };
        // The description of the page stays while the page turns, and changes once when
        // the turn ends: the caret below leaves the spread that shows, and a change of the
        // description is a new announcement of Orca.
        let held = self.document_place(&self.percent_text());
        self.place.spoken.hold(held);
        // The caret of the screen reader goes to the start of the spread that comes, at
        // once: at the start of the spread that left, Orca reads a line of the old page
        // before the new place. A turn to another chapter, whose document is another node,
        // keeps the caret of the chapter that leaves until the turn ends
        // (`ReaderModel::finish_turn`).
        if !moves_caret {
            // The caret stays at its place: without a caret, the document puts it at the
            // start of the spread that shows, which is a caret move too.
            let from = self.place.spread;
            self.place.a11y_caret = self.place.a11y_caret.or_else(|| {
                self.spread_start_offset(from)
                    .map(|offset| (from.chapter, offset))
            });
        } else if to.chapter == self.place.spread.chapter {
            self.place.a11y_caret = self
                .spread_start_offset(to)
                .map(|offset| (to.chapter, offset));
        }
        self.place.quiet_place = None;
        self.place.relaid = None;
        self.place.opening = None;
        self.place.note_wash = None;
        self.place.turn = Some(Turn {
            from: self.place.spread,
            to,
            direction,
            kind,
            started: now,
            duration: turn_duration(kind),
        });
        kind == PageTurn::None
    }

    /// Takes the page that shows as settled, once no turn runs and no place waits. It
    /// returns true if the front end stores the position and asks for the time left now:
    /// always in the view Pages, and in the view Scroll only on a new page, or when the end
    /// of the book comes into the view.
    pub fn settle(&mut self, scroll: bool) -> bool {
        // The last chapter can arrive after the turn that went to it.
        self.keep_end_of_book();
        let page = (self.place.spread, self.at_last_spread());
        if !scroll || self.place.settled_page != Some(page) {
            self.place.settled_page = Some(page);
            return true;
        }
        false
    }

    /// The place of ⌘↑ (`end` false) or ⌘↓ (`end` true), Ctrl+Home and Ctrl+End on Linux,
    /// in both views: the place of Home and End ([`Self::end_of_book`]). A screen reader
    /// user presses these keys for the start and the end of a document.
    pub fn end_of_text(&self, end: bool) -> (u32, u32) {
        self.end_of_book(end)
    }

    /// The place of Home (`end` false) or End (`end` true): the start or the end of the
    /// text of the book. In the view Pages, it shows the first or the last spread.
    pub fn end_of_book(&self, end: bool) -> (u32, u32) {
        let last = self.doc.book.chapters.len().saturating_sub(1) as u32;
        if end {
            (last, self.doc.chapter_length(last))
        } else {
            (0, 0)
        }
    }

    /// The path of the chapter of the spread: "Book II · Chapter XX". A place that waits
    /// to be found names its own chapter entry.
    pub fn chapter_title(&self) -> Option<String> {
        let (chapter, offset) = self.reading_place();
        ryn_api::reading_place::chapter_path(&self.doc.book.toc, chapter, offset)
    }

    /// The share of the book's text before the current spread, from 0 to 1.
    pub fn percent_share(&self) -> f32 {
        // The end of the column, and the last spread, is the end of the book.
        if (self.scrolls() || self.place.target.is_none()) && self.at_end_of_book() {
            return 1.0;
        }
        let offset = self
            .opening_offset()
            .or(self.place.target)
            .or(self.current_offset())
            .unwrap_or(0);
        share_at(
            &self.doc.book.chapter_lengths,
            self.place.spread.chapter,
            offset,
        )
    }

    /// The offset of the place where the book opened (`ReaderPlace::opening`), in the
    /// chapter of the spread of the view Pages, until the first turn or jump. Its percent
    /// is the percent of the book page: the start of its spread can say 83% for a place of
    /// 88%.
    fn opening_offset(&self) -> Option<u32> {
        if self.scrolls() {
            return None;
        }
        self.place
            .opening
            .filter(|(chapter, _)| *chapter == self.place.spread.chapter)
            .map(|(_, offset)| offset)
    }

    /// Replaces "the last spread of the chapter" with its first page, once the chapter is
    /// laid out.
    pub fn resolve_last_spread(&mut self) {
        if self.place.spread.page == usize::MAX
            && let Some(layout) = self.pages.layouts.get(&self.place.spread.chapter)
            && layout.complete
        {
            let last = layout.pages.len().saturating_sub(1);
            self.place.spread.page = self.pages.spread_start(last);
        }
    }

    /// Takes new settings. A new layout keeps the place: it shows the start of the current
    /// spread.
    pub fn use_settings(&mut self, settings: ReaderSettings) {
        let relayout = (
            settings.font,
            settings.font_size,
            settings.line_spacing,
            settings.letter_spacing,
            settings.word_spacing,
            settings.margins,
        ) != (
            self.doc.settings.font,
            self.doc.settings.font_size,
            self.doc.settings.line_spacing,
            self.doc.settings.letter_spacing,
            self.doc.settings.word_spacing,
            self.doc.settings.margins,
        ) || settings.view != self.doc.settings.view;
        if relayout {
            // The place where the book opened stays until the first turn or jump; else the
            // offset of the last jump (`kept_offset`).
            if let Some(offset) = self.opening_offset().or_else(|| self.kept_offset()) {
                self.place.target = Some(offset);
            }
            self.place.scroll_y = 0.0;
            self.place.anchor = None;
            self.place.pressed_chapter = None;
            self.place.column_chapters = (self.place.spread.chapter, self.place.spread.chapter);
            // The layouts no longer fit the settings: none shows until the next render lays
            // the chapters out again.
            self.pages.layouts.clear();
            self.pages.paginators.clear();
            self.pages.forget_counts();
            self.pages.layout_key = None;
        }
        self.doc.settings = settings;
        self.place.turn = None;
    }

    /// The request that stores the reading position of the current spread, if it changed.
    /// Private reading stores nothing. A file has no library: its place counts as stored.
    pub fn save_position_request(&mut self) -> Option<PositionRequest> {
        if self.doc.private {
            return None;
        }
        let position = self.unsaved_position()?;
        let library = self.doc.source.library()?.clone();
        self.place.unstored = Some(position.clone());
        Some(PositionRequest {
            library,
            book: self.doc.book.book,
            position,
        })
    }

    /// The store of `position` worked: the close does not store it again.
    pub fn position_stored(&mut self, position: &ReadingPosition) {
        if self.place.unstored.as_ref() == Some(position) {
            self.place.unstored = None;
        }
    }

    /// The request of the time left from the current spread, once for each new spread.
    /// Private reading asks for none: the footer names the saved place.
    pub fn time_left_request(&mut self) -> Option<PositionRequest> {
        if self.doc.private {
            return None;
        }
        let offset = self.current_offset()?;
        let position = ReadingPosition {
            chapter: self.doc.book.chapters[self.place.spread.chapter as usize].clone(),
            offset,
        };
        if self.place.time_left_for.as_ref() == Some(&position) {
            return None;
        }
        self.place.time_left_for = Some(position.clone());
        Some(PositionRequest {
            library: self.doc.source.library()?.clone(),
            book: self.doc.book.book,
            position,
        })
    }

    /// The reading position of the current spread: the start of its first page, or the end
    /// of the text on the last spread of the book.
    pub(crate) fn spread_position(&self) -> Option<ReadingPosition> {
        // On the last spread of the book, the place is the end of the text: the book is
        // read to the end. At the end of the column of the view Scroll, the page at the top
        // of the view can be in an earlier chapter than the end of the book.
        // A new layout keeps that end (`ReaderPlace::end`).
        let end = self.place.end.or_else(|| {
            let (_, _, end) = self.book_end().filter(|_| self.at_end_of_book())?;
            Some(end)
        });
        if let Some(offset) = end {
            return Some(ReadingPosition {
                chapter: self.doc.book.chapters.last()?.clone(),
                offset,
            });
        }
        Some(ReadingPosition {
            chapter: self
                .doc
                .book
                .chapters
                .get(self.place.spread.chapter as usize)?
                .clone(),
            offset: self.current_offset()?,
        })
    }

    /// The last page of the book, once its chapter is laid out: the chapter, the index of
    /// the page in it, and the end of its text.
    fn book_end(&self) -> Option<(u32, usize, u32)> {
        let chapter = u32::try_from(self.doc.book.chapters.len().checked_sub(1)?).ok()?;
        let layout = self.pages.layouts.get(&chapter)?;
        let last = layout.pages.last()?;
        Some((chapter, layout.pages.len() - 1, last.end))
    }

    /// The reading position of the current spread, if it is not stored yet. It counts as
    /// stored from now on.
    fn unsaved_position(&mut self) -> Option<ReadingPosition> {
        // A search never moves the user's place: while it is kept, the stored position
        // stays there. After a jump, the position goes with the page.
        if self.place.back_to.is_some() && self.place.kept_for == KeptFor::Look {
            return None;
        }
        let position = self.spread_position()?;
        if self.place.saved.as_ref() == Some(&position) {
            return None;
        }
        self.place.saved = Some(position.clone());
        Some(position)
    }

    /// The request that ends the reading. Private reading forgets the position. If the place
    /// is not new, the request has the last position whose store did not work yet.
    pub fn close_request(&mut self) -> CloseRequest {
        let unstored = self.place.unstored.take();
        let position = if self.doc.private {
            None
        } else {
            self.unsaved_position().or(unstored)
        };
        CloseRequest {
            source: self.doc.source.clone(),
            book: self.doc.book.book,
            spent: self.doc.spent_file,
            position,
        }
    }

    /// Closes the book: the highlight popover and the selection close, the pages count no
    /// more, and a turn that runs ends. It gives the position that the end of the turn
    /// stores, and then the request that ends the reading.
    pub fn begin_close(&mut self, typed: &str) -> BookClose {
        let note = self.leave_popover(typed);
        self.marks.selection = None;
        self.pages.closed = true;
        let save = if self.finish_turn() {
            self.save_position_request()
        } else {
            None
        };
        if save.is_some() {
            // The close stores this position itself, before it ends the reading.
            self.place.unstored = None;
        }
        BookClose {
            note,
            save,
            close: self.close_request(),
        }
    }

    /// Shows the spread that holds `offset` in `chapter`, without an animation: a turn
    /// that runs stops, and the selection ends.
    pub fn go_to(&mut self, chapter: u32, offset: u32) {
        if self.place.kept_jump != Some((chapter, offset)) {
            self.leave_kept_jump();
        }
        self.place.turn = None;
        self.marks.selection = None;
        self.place.go_to(chapter, offset);
    }

    /// "Go to the note" reached the printed note at `offset` of `chapter`: the page draws
    /// the accent wash on the block of the note (`ReaderPlace::note_wash`) until the page
    /// turns, the reader jumps, or a click on the page (`ReaderFootnoteEnd.dc.html`). The
    /// caller goes to the note first: a jump ends the wash.
    pub fn wash_note(&mut self, chapter: u32, offset: u32) {
        self.place.note_wash = self
            .pages
            .chapters
            .get(&chapter)
            .and_then(|render| super::structure::text_block_at(render, offset))
            .map(|range| (chapter, range));
    }

    /// The progress in the book, in whole percent: the share of the text before the current
    /// spread.
    pub fn percent(&self) -> u64 {
        // The last spread of the book that a turn or a scroll reached is its end: it says
        // 100%, and the book is stored as read to 100%.
        if (self.scrolls() || self.place.target.is_none()) && self.at_end_of_book() {
            return 100;
        }
        self.percent_at(
            self.place.spread.chapter,
            self.opening_offset().or(self.current_offset()).unwrap_or(0),
        )
    }

    pub fn percent_at(&self, chapter: u32, offset: u32) -> u64 {
        ryn_api::reading_place::percent_at(&self.doc.book.chapter_lengths, chapter, offset)
    }

    /// The page under the pages: the number of the first page of the spread in the book,
    /// and the pages of the book.
    pub fn page_line(&self) -> Option<String> {
        folio::page_line(self.current_page(), self.page_total())
    }

    /// The pages that show, for a screen reader ([`folio::spoken_place`]): the page of
    /// [`ReaderModel::page_line`], and in a spread of two pages the page beside it too
    /// ("Pages 12 to 13 of 300"). A turn of a spread moves two pages, and a screen reader
    /// hears both.
    pub fn pages(&self) -> Option<folio::Pages> {
        let first = self.current_page()?;
        let shown = if self.scrolls() {
            1
        } else {
            self.spread_layout_pages().len().max(1)
        };
        Some(folio::Pages {
            first,
            last: first + shown - 1,
            total: self.page_total(),
        })
    }

    /// The pages that a screen reader hears of the place ([`ReaderModel::pages`]), once the
    /// place shows: no place waits to be found. With them, the page of the caret and the
    /// view ([`folio::At`]).
    pub fn spoken_pages(&self) -> (Option<folio::Pages>, folio::At) {
        let pages = self.pages().filter(|_| self.place.target.is_none());
        let at = folio::At {
            caret_page: self.caret_page(),
            scrolls: self.scrolls(),
        };
        (pages, at)
    }

    /// The number in the book of the page that holds the caret of the screen reader, if it
    /// is a page of the spread after its first page: the page of a line on the right page
    /// of a spread. `None` in the view Scroll.
    pub fn caret_page(&self) -> Option<usize> {
        let index = self.caret_page_index()?;
        folio::book_page(
            &self.page_counts(),
            self.place.spread.chapter as usize,
            index,
        )
    }

    /// The index in its chapter of the page that holds the caret of the screen reader, if
    /// it is a page of the spread after its first page ([`ReaderModel::caret_page`]). `None`
    /// in the view Scroll.
    pub fn caret_page_index(&self) -> Option<usize> {
        if self.scrolls() {
            return None;
        }
        let (chapter, offset) = self.place.a11y_caret?;
        let spread = self.place.spread;
        if chapter != spread.chapter || spread.page == usize::MAX {
            return None;
        }
        let layout = self.pages.layouts.get(&chapter)?;
        let index = layout.page_for_offset(offset);
        let per = self.pages.pages_per_spread().max(1);
        if index <= spread.page || index >= spread.page.saturating_add(per) {
            return None;
        }
        Some(index)
    }

    /// The percent of the place as the footer shows it ("28%").
    pub fn percent_text(&self) -> String {
        ryn_text::percent(super::footer::footer_percent(self.percent_share()))
    }

    /// The description of the document of the page, which Where Am I of a screen reader
    /// says, at `percent` ("28%"): the place before the first turn of Say All while the
    /// screen reader turns the pages itself (`ReaderPlace::quiet_place`), the place of the
    /// spread that left while a page turns ([`ReaderModel::begin_turn`]), else the place
    /// ([`folio::SpokenPlace::peek_at`]).
    pub fn document_place(&self, percent: &str) -> String {
        if let Some(quiet) = &self.place.quiet_place {
            return quiet.clone();
        }
        if self.place.turn.is_some()
            && let Some(held) = self.place.spoken.held()
        {
            return held.to_owned();
        }
        let (pages, at) = self.spoken_pages();
        self.place.spoken.peek_at(pages, percent, at)
    }

    /// The number of pages of the book, once every chapter is counted.
    pub fn page_total(&self) -> Option<usize> {
        folio::total_pages(&self.page_counts())
    }

    /// The number in the book of the page that shows (from 1), as the page line gives it.
    pub fn current_page(&self) -> Option<usize> {
        let layout = self.pages.layouts.get(&self.place.spread.chapter)?;
        // At the end of the column the last page of the book shows, under the page at the
        // top. The page at the top can be in an earlier chapter.
        let (chapter, page) = if self.scrolls() && self.at_last_spread() {
            self.book_end().map_or(
                (
                    self.place.spread.chapter,
                    layout.pages.len().saturating_sub(1),
                ),
                |(chapter, page, _)| (chapter, page),
            )
        } else {
            (self.place.spread.chapter, self.place.spread.page)
        };
        folio::book_page(&self.page_counts(), chapter as usize, page)
    }

    /// The chapter and the text offset of the page `page` of the book, for "Go to page…":
    /// the start of the page if its chapter's pages are kept or counted, else the page's
    /// share of the chapter's text. `None` for a page outside the counted pages.
    pub fn page_place(&self, page: usize) -> Option<(u32, u32)> {
        let counts = self.page_counts();
        let (chapter, index) = folio::locate_page(&counts, page)?;
        let chapter = u32::try_from(chapter).ok()?;
        if let Some(start) = self.pages.page_start(chapter, index) {
            return Some((chapter, start));
        }
        let count = counts.get(chapter as usize).copied().flatten()?.max(1);
        let length = u64::from(self.doc.chapter_length(chapter));
        let offset = length * index as u64 / count as u64;
        Some((chapter, u32::try_from(offset).unwrap_or(u32::MAX)))
    }
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "place_panic_tests.rs"]
mod panic_tests;

#[cfg(test)]
#[path = "place_scroll_book_end_tests.rs"]
mod scroll_book_end_tests;

#[cfg(test)]
#[path = "place_far_page_starts_tests.rs"]
mod far_page_starts_tests;

#[cfg(test)]
#[path = "place_picture_page_tests.rs"]
mod picture_page_tests;

#[cfg(test)]
#[path = "place_two_picture_pages_tests.rs"]
mod two_picture_pages_tests;

#[cfg(test)]
#[path = "place_turn_caret_tests.rs"]
mod turn_caret_tests;

#[cfg(test)]
#[path = "place_reading_place_tests.rs"]
mod reading_place_tests;

#[cfg(test)]
#[path = "place_note_start_tests.rs"]
mod note_start_tests;

#[cfg(test)]
#[path = "place_note_wash_tests.rs"]
mod note_wash_tests;

#[cfg(test)]
#[path = "place_jump_to_the_end_tests.rs"]
mod jump_to_the_end_tests;
