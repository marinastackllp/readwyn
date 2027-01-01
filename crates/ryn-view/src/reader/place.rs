use std::time::Instant;

use ryn_api::reading_place::share_at;
use ryn_api::{
    ApiError, ApiResult, Backend, BookId, FileContent, FileId, LibraryId, LinkTarget, PageTurn,
    ReaderSettings, ReadingPosition, ReadingView, TimeLeft,
};

use ryn_text::text;

use super::blocks::Spot;
use super::continuous::ReadBy;
use super::flow::{Column, Place};
use super::folio;
use super::held::{Arrival, PlacedCaret, ReadPlace};
use super::layout::{Measure, Need};
use super::model::{KeptFor, ReaderDoc, ReaderModel, ReaderPlace, SpreadRef, Turn, turn_duration};
use super::pages::spread_need;
use super::source::Source;
use super::turn::Direction;
use super::unsaved::NoteStore;
use crate::book::BookField;
use crate::open_stores::{OpenStore, OpenStores, Touched};
use crate::opened::place::PlaceInAddedBook;
use crate::store_order::{StoreOrder, StoreTurn};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkAction {
    Footnote,
    GoTo { chapter: u32, offset: u32 },
    Open(String),
    Nothing,
}

impl LinkAction {
    /// A server can send any `LinkTarget`, so `web_link_address` checks the address again.
    pub fn of(link: &LinkTarget) -> LinkAction {
        if let Some(web) = &link.web {
            match ryn_api::web_link_address(web) {
                Some(address) => LinkAction::Open(ryn_api::encoded_web_address(address)),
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

pub fn footnote_title(label: Option<&str>) -> String {
    match label {
        Some(label) if !label.is_empty() => text!("reader-footnote-title-label", label = label),
        _ => text!("reader-footnote-title").to_owned(),
    }
}

/// The place of a footnote is the start of its `aside`, which can be before its first text. A caret
/// there is in no run, and the document puts it at the start of the chapter.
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositionRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub position: ReadingPosition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloseRequest {
    pub source: Source,
    pub book: BookId,
    /// The add reads the copy of the file: its end closes the file.
    pub adding: bool,
    pub spent: Option<FileId>,
    pub position: Option<ReadingPosition>,
    /// The library took the file before the reader left it, and the reader does not read from the
    /// library yet.
    pub added: Option<PlaceInAddedBook>,
}

impl CloseRequest {
    pub(crate) fn last_place(self, order: &StoreOrder) -> Option<LastPlace> {
        let place = match &self.added {
            Some(added) => added.place.clone(),
            None => PositionRequest {
                library: self.source.library()?.clone(),
                book: self.book,
                position: self.position?,
            },
        };
        Some(LastPlace {
            place,
            added: self.added,
            turn: order.next(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct LastPlace {
    pub(crate) place: PositionRequest,
    added: Option<PlaceInAddedBook>,
    turn: StoreTurn,
}

impl LastPlace {
    pub fn begin(self, stores: &OpenStores) {
        let place = change_of_place(&self.place.library, self.place.book);
        stores.begin_change(place, move |backend| self.store(backend));
    }

    pub fn store(&self, backend: &dyn Backend) -> ApiResult<()> {
        self.turn.store(|| match &self.added {
            Some(added) => added.store(backend),
            None => save_position(backend, &self.place),
        })
    }
}

pub(crate) fn change_of_place(library: &LibraryId, book: BookId) -> Touched {
    Touched::fields(
        library,
        [book],
        vec![BookField::Progress, BookField::Status],
    )
}

pub struct ClosingBook {
    pub note: Option<NoteStore>,
    pub store: OpenStore<ApiResult<()>>,
}

pub fn close_failure(place: ApiResult<()>, note: Option<&NoteStore>) -> Option<String> {
    let place = place.err().map(|error| error.message);
    let failures = [place, note.and_then(NoteStore::failure)];
    let text = ryn_text::join_sentences(failures.into_iter().flatten());
    (!text.is_empty()).then_some(text)
}

#[derive(Debug, Clone)]
pub struct BookClose {
    pub note: Option<NoteStore>,
    pub save: Option<PositionRequest>,
    pub close: CloseRequest,
    pub turn: StoreTurn,
}

impl BookClose {
    pub fn begin(mut self, stores: &OpenStores) -> ClosingBook {
        let note = self.note.take();
        let note_store = note.clone().map(|note| note.begin(stores));
        let place = match &self.close.added {
            Some(added) => Some(change_of_place(&added.place.library, added.place.book)),
            None => {
                let library = self.close.source.library();
                library.map(|library| change_of_place(library, self.close.book))
            }
        };
        let work = move |backend: &dyn Backend| {
            if let Some(note) = &note_store {
                let _ = note.run(backend);
            }
            finish_close(backend, &self)
        };
        ClosingBook {
            note,
            store: match place {
                Some(place) => stores.begin_change(place, work),
                None => stores.begin(work),
            },
        }
    }

    pub fn without_place(self) -> BookClose {
        BookClose {
            save: None,
            close: CloseRequest {
                position: None,
                added: None,
                ..self.close
            },
            ..self
        }
    }
}

pub fn save_position(backend: &dyn Backend, request: &PositionRequest) -> ApiResult<()> {
    backend
        .set_reading_position(&request.library, request.book, &request.position)
        .map_err(place_not_saved)
}

pub(crate) fn place_not_saved(error: ApiError) -> ApiError {
    crate::failure::not_done(|reason| ryn_text::text!("reader-place-not-saved", reason = reason))(
        error,
    )
}

pub fn update_time_left(
    backend: &dyn Backend,
    request: PositionRequest,
) -> (Option<TimeLeft>, ReadingPosition) {
    let left = backend
        .reading_time_left(&request.library, request.book, &request.position)
        .ok();
    (left, request.position)
}

pub fn set_settings(backend: &dyn Backend, settings: ReaderSettings) -> ApiResult<()> {
    backend
        .set_reader_settings(settings)
        .map_err(setting_not_saved)
}

pub fn setting_not_saved(error: ApiError) -> ApiError {
    crate::failure::not_done(setting_not_saved_text)(error)
}

pub fn setting_not_saved_text(reason: &str) -> String {
    ryn_text::text!("reader-setting-not-saved", reason = reason)
}

/// The book closes after the position is stored: storing it reads the book.
fn close_book(backend: &dyn Backend, request: CloseRequest) -> ApiResult<()> {
    if let Some(file) = request.spent {
        let _ = backend.close_file(file);
    }
    let stored = match (request.source.library(), request.position, request.added) {
        (_, _, Some(added)) => added.store(backend),
        (Some(library), Some(position), None) => backend
            .set_reading_position(library, request.book, &position)
            .map_err(place_not_saved),
        _ => Ok(()),
    };
    if !request.adding {
        let _ = request.source.close(backend, request.book);
    }
    stored
}

pub fn finish_close(backend: &dyn Backend, close: &BookClose) -> ApiResult<()> {
    close.turn.close(|| {
        let turned_to = close.save.as_ref();
        let saved = turned_to.map_or(Ok(()), |save| save_position(backend, save));
        let closed = close_book(backend, close.close.clone());
        if close.close.position.is_some() || close.close.added.is_some() {
            closed
        } else {
            saved
        }
    })
}

pub fn discard(backend: &dyn Backend, source: &Source, book: BookId) -> ApiResult<()> {
    source.close(backend, book)
}

impl ReaderPlace {
    pub fn is_turning(&self) -> bool {
        self.turn.is_some()
    }

    pub fn turn_is_over(&self) -> bool {
        self.frozen_turn.is_none()
            && self
                .turn
                .is_some_and(|turn| turn.started.elapsed() >= turn.duration)
    }

    pub fn turn_target(&self) -> Option<SpreadRef> {
        self.turn.map(|t| t.to)
    }

    pub fn turning(&self) -> Option<PageTurn> {
        self.turn.map(|t| t.kind)
    }

    pub fn apply_time_left(&mut self, left: Option<TimeLeft>, position: &ReadingPosition) {
        if self.time_left_for.as_ref() == Some(position) {
            self.time_left = left;
        }
    }

    pub fn text_chapter(&self) -> u32 {
        self.pressed_chapter.unwrap_or(self.spread.chapter)
    }

    pub fn target(&self) -> Option<u32> {
        self.held.target()
    }

    pub fn target_spot(&self) -> Option<Spot> {
        self.held.target_in(self.spread.chapter)
    }

    pub fn relaid(&self) -> bool {
        self.held.relaid()
    }

    /// The caret that the reader placed and that nothing moved since.
    pub(super) fn placed_caret(&self) -> Option<PlacedCaret> {
        let placed = self.held.placed_caret();
        placed.filter(|placed| self.a11y_caret == Some(placed.at))
    }

    pub(super) fn place_caret(&mut self, place: Option<(u32, u32)>) {
        let other = |(chapter, _)| place.is_some_and(|(of, _)| of != chapter);
        let for_other_chapter = self.a11y_caret.is_some_and(other)
            || self.placed_caret().is_some_and(|old| old.for_other_chapter);
        self.held.place_caret(place.map(|at| PlacedCaret {
            at,
            for_other_chapter,
        }));
        self.a11y_caret = place;
    }

    /// `read`: see [`super::held::HeldPlace::jump`].
    pub(super) fn go_to(&mut self, to: Spot, read: Option<ReadPlace>) {
        let chapter = to.chapter;
        self.a11y_caret = None;
        self.end_caret = None;
        self.note_wash = None;
        self.quiet_place = None;
        self.spread = SpreadRef { chapter, page: 0 };
        self.held.jump(to, read);
        self.scroll_y = 0.0;
        self.pressed_chapter = None;
        self.column_chapters = (chapter, chapter);
        self.settled_page = None;
    }
}

impl ReaderDoc {
    pub fn chapter_length(&self, chapter: u32) -> u32 {
        ryn_api::reading_place::end_of_chapter(&self.book.chapter_lengths, chapter)
    }
}

impl ReaderModel {
    pub fn scrolls(&self) -> bool {
        self.doc.settings.view == ReadingView::Scroll
    }

    pub fn side_click(&self, x: f32, width: f32) -> Option<Direction> {
        if !self.doc.settings.turn_on_side_click || self.scrolls() {
            return None;
        }
        super::turn::side_click(x, width)
    }

    pub fn column(&self) -> Column<'_> {
        Column {
            layouts: &self.pages.layouts,
            heads: &self.pages.chapter_heads,
        }
    }

    pub fn column_place(&self) -> Place {
        Place {
            chapter: self.place.spread.chapter,
            page: self.place.spread.page,
            y: self.place.scroll_y,
        }
    }

    pub fn shows_spread(&self) -> bool {
        self.place.target().is_none()
            && self
                .pages
                .layouts
                .get(&self.place.spread.chapter)
                .is_some_and(|l| self.place.spread.page < l.pages.len())
    }

    /// The place that a new layout shows. Without the anchor, each new layout moves the place back
    /// to the start of its page.
    pub fn place_to_show(&self) -> Option<Spot> {
        let held = &self.place.held;
        held.anchor().or_else(|| match held.read() {
            Some(read) if self.scrolls() && !read.end => Some(read.at),
            _ => self.current_spot(),
        })
    }

    pub(super) fn anchor_in(&self, chapter: u32) -> Option<Spot> {
        self.place.held.anchor().filter(|at| at.chapter == chapter)
    }

    pub(super) fn show_again(&mut self, place: Option<Spot>) {
        if let Some(place) = place {
            self.leave_view();
            self.place.spread = SpreadRef {
                chapter: place.chapter,
                page: 0,
            };
            self.place.held.wait_again(place);
        }
    }

    /// Call it before the layout of the view goes.
    pub(super) fn leave_view(&mut self) {
        self.place.held.leave_view(self.start_in_view());
    }

    pub fn current_offset(&self) -> Option<u32> {
        self.current_spot().map(|at| at.offset)
    }

    fn current_spot(&self) -> Option<Spot> {
        let SpreadRef { chapter, page } = self.place.spread;
        let layout = self.pages.layouts.get(&chapter)?;
        if self.scrolls() {
            let last = self.at_last_spread();
            if last && self.at_end_of_book() {
                let end = layout.pages.last()?.end;
                return Some(Spot::text(chapter, end));
            }
            let anchor = self.anchor_in(chapter);
            return anchor
                .filter(|_| !last)
                .or_else(|| self.column().spot(self.column_place()));
        }
        layout.pages.get(page).map(|page| page.spot(chapter))
    }

    /// In the view Scroll, `current_offset` can be the anchor or the end of the book, not the first line.
    fn start_in_view(&self) -> Option<(u32, u32)> {
        if self.scrolls() {
            return self.first_line_in_view();
        }
        Some((self.place.spread.chapter, self.current_offset()?))
    }

    pub fn start_before_layout(&self) -> Option<(u32, u32)> {
        let SpreadRef { chapter, page } = self.place.spread;
        let start = (page == 0).then_some(0);
        Some((chapter, self.place.target().or(start)?))
    }

    pub fn reading_place(&self) -> (u32, u32) {
        let offset = self.place.target().or_else(|| self.current_offset());
        (self.place.spread.chapter, offset.unwrap_or(0))
    }

    /// At the end of a book in the view Scroll, `current_offset` is the end, not the top of the view.
    pub fn listen_start(&self) -> (u32, u32) {
        if self.scrolls()
            && self.place.target().is_none()
            && self.at_last_spread()
            && let Some(offset) = self.column().offset(self.column_place())
        {
            return (self.place.spread.chapter, offset);
        }
        self.reading_place()
    }

    pub fn awaits_last_page(&self) -> bool {
        let chapter = self.place.spread.chapter;
        let target = self.place.target();
        target.is_some_and(|offset| self.percent_at(chapter, offset) >= 100)
    }

    pub fn next_spread(&self) -> Option<SpreadRef> {
        let layout = self.pages.layouts.get(&self.place.spread.chapter)?;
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

    pub fn at_end_of_book(&self) -> bool {
        self.place.held.read().is_some_and(|read| read.end) || self.arrives_at_end()
    }

    fn arrives_at_end(&self) -> bool {
        match self.place.held.arrival() {
            Arrival::Opened | Arrival::Moved => self.at_last_spread(),
            Arrival::Shown => false,
            // In the view Scroll, the user can scroll back a part of a line from the end.
            Arrival::Heard { chapter, offset } => self.on_last_line(chapter, offset, ReadBy::Voice),
        }
    }

    /// `start`: of the word that the page follows.
    pub fn hear(&mut self, chapter: u32, start: u32, read_to: Option<u32>) {
        self.place.held.hear(chapter, read_to);
        self.keep_line_of_voice(Spot::text(chapter, start));
    }

    /// At the end of the column, no later line comes to the top of the view, so the view does not
    /// move with the voice.
    fn keep_line_of_voice(&mut self, line: Spot) {
        if !self.scrolls() || self.place.target().is_some() || !self.at_last_spread() {
            return;
        }
        let Some(read) = self.reading_position().filter(|read| !read.end) else {
            return;
        };
        if line.text_place() <= read.at.text_place() {
            return;
        }
        self.place.held.read_line(line);
        if line.chapter != read.at.chapter {
            self.place.settled_page = None;
        }
    }

    pub fn end_ahead(&self) -> Option<ReadPlace> {
        self.place.held.end_ahead()
    }

    pub fn keep_end(&mut self, end: Option<ReadPlace>) {
        self.place.held.keep_end(end);
    }

    /// `None`: no layout shows the place of the last move yet.
    pub(super) fn reading_position(&self) -> Option<ReadPlace> {
        if self.arrives_at_end()
            && let Some(end) = self.end_place()
        {
            return Some(end);
        }
        self.place.held.read().or_else(|| {
            let shows = self.place.target().is_none();
            let at = self.spot_of_move().filter(|_| shows)?;
            let at = self.before_end_of_book(at);
            Some(ReadPlace { at, end: false })
        })
    }

    /// A rule or an empty line after the last text is at the end or after it, which is 100 %. Only the
    /// last spread reads the book, and not each move to such a block.
    fn before_end_of_book(&self, at: Spot) -> Spot {
        if self.percent_at(at.chapter, at.offset) < 100 {
            return at;
        }
        let last = self.doc.chapter_length(at.chapter).saturating_sub(1);
        let before = Spot { offset: last, ..at };
        let layout = self.pages.layouts.get(&at.chapter);
        let has_block = layout.is_some_and(|layout| layout.block_place(before).is_some());
        if has_block {
            before
        } else {
            Spot::text(at.chapter, last)
        }
    }

    /// The line of a jump, which can be far below the start of the view that shows it.
    fn spot_of_move(&self) -> Option<Spot> {
        let shown = self.current_spot()?;
        // Without a block in the jump, `shown` also tells a picture from the text after it.
        let is_shown = |to: &Spot| to.block == 0 && to.text_place() == shown.text_place();
        let jump = self.place.held.anchor();
        let Some(to) = jump.filter(|to| !is_shown(to)) else {
            return Some(shown);
        };
        let last = self.doc.chapter_length(to.chapter).saturating_sub(1);
        let offset = if to.block == 0 {
            to.offset.min(last)
        } else {
            to.offset
        };
        Some(Spot { offset, ..to })
    }

    pub(super) fn keep_reading_position(&mut self) {
        let (read, knows) = (self.reading_position(), self.knows_last_spread());
        self.place.held.keep(read, knows);
    }

    fn knows_last_spread(&self) -> bool {
        if let Some(geometry) = self.pages.geometry.filter(|g| g.scroll) {
            let height = geometry.view_height;
            return self.column().knows_end(self.column_place(), height);
        }
        let after = self
            .place
            .spread
            .page
            .saturating_add(self.pages.pages_per_spread());
        let layout = self.pages.layouts.get(&self.place.spread.chapter);
        layout.is_some_and(|layout| layout.complete || after < layout.pages.len())
    }

    pub fn finish_turn(&mut self) -> bool {
        let Some(turn) = self.place.turn.take() else {
            return false;
        };
        // For Orca, → and ← keep a caret of this chapter, also if a layout moved it to the place. The
        // document showed no caret of another chapter: there is nothing to keep.
        let placed = self.place.placed_caret();
        if placed.is_some_and(|placed| placed.for_other_chapter) {
            self.place.a11y_caret = None;
        }
        self.place.spread = turn.to;
        let forward = turn.direction == Direction::Forward;
        self.place.held.finish_turn(forward);
        self.place.kept_jump = None;
        self.resolve_last_spread();
        self.keep_reading_position();
        let caret = self.place.a11y_caret;
        if caret.is_some_and(|(chapter, _)| chapter != turn.to.chapter) {
            self.place.a11y_caret = None;
        }
        true
    }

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

    pub fn turn_destination(
        &mut self,
        direction: Direction,
        measure: Option<&dyn Measure>,
    ) -> Option<SpreadRef> {
        let here = self.place.spread.chapter;
        if let Some(target) = self.place.target_spot()
            && self.pages.layouts.contains_key(&here)
        {
            if let Some(measure) = measure {
                self.lay_out(here, Need::of(target), None, measure);
            }
            self.reach_target();
            if self.place.target().is_some() {
                return None;
            }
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
        self.marks.end_selection();
        Some(to)
    }

    pub fn say_edge_of_book(&mut self, direction: Direction) {
        let words = match direction {
            Direction::Forward if self.at_last_spread() => text!("reader-end-of-book"),
            Direction::Backward if self.at_first_spread() => text!("reader-start-of-book"),
            _ => return,
        };
        self.say(words);
    }

    pub fn begin_turn(&mut self, to: SpreadRef, direction: Direction, now: Instant) -> bool {
        self.begin_turn_with(to, direction, now, true)
    }

    /// `moves_caret` is false for a turn with ← or → where the screen reader says one character for
    /// each caret move after these keys (Orca).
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
        // The description of the page changes once, when the turn ends: Orca announces each change.
        let held = self.document_place(&self.percent_text());
        self.place.spoken.hold(held);
        // The caret moves at once: at the start of the spread that left, Orca reads a line of the
        // old page before the new place. Another chapter is another node, so there the caret waits
        // for `finish_turn`.
        if !moves_caret {
            // Without a caret, the document puts it at the start of the spread that shows, which is
            // a caret move too.
            let from = self.place.spread;
            self.place.a11y_caret = self.place.a11y_caret.or_else(|| {
                self.spread_start_offset(from)
                    .map(|offset| (from.chapter, offset))
            });
        } else if to.chapter == self.place.spread.chapter {
            self.place.a11y_caret = self
                .spread_start_offset(to)
                .map(|offset| (to.chapter, offset));
            // VoiceOver puts back its caret of before the turn, also if a layout placed it: that
            // caret stays when the turn ends.
            self.place.held.place_caret(None);
        }
        self.place.end_caret = None;
        self.place.quiet_place = None;
        self.place.held.begin_turn();
        self.place.note_wash = None;
        self.listen.page_moved();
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

    pub fn settle(&mut self, scroll: bool) -> bool {
        let page = (self.place.spread, self.at_last_spread());
        if !scroll || self.place.settled_page != Some(page) || self.finish_differs_from_stored() {
            self.place.settled_page = Some(page);
            return true;
        }
        false
    }

    /// The book can become finished, or unfinished, on the page that settled before.
    fn finish_differs_from_stored(&self) -> bool {
        if self.doc.private || self.shows_look() {
            return false;
        }
        let is_finished = |place: &ReadingPosition| {
            let chapter = self.doc.chapter_numbers.get(&place.chapter);
            chapter.is_some_and(|chapter| self.percent_at(*chapter, place.offset) == 100)
        };
        let stored = self.place.saved.as_ref().is_some_and(is_finished);
        self.spread_position()
            .is_some_and(|shown| is_finished(&shown) != stored)
    }

    fn shows_look(&self) -> bool {
        self.place.back_to.is_some() && self.place.kept_for == KeptFor::Look
    }

    pub fn end_of_text(&self, end: bool) -> (u32, u32) {
        self.end_of_book(end)
    }

    pub fn end_of_book(&self, end: bool) -> (u32, u32) {
        let last = self.doc.book.chapters.len().saturating_sub(1) as u32;
        if end {
            (last, self.doc.chapter_length(last))
        } else {
            (0, 0)
        }
    }

    pub fn chapter_title(&self) -> Option<String> {
        let (chapter, offset) = self.reading_place();
        ryn_api::reading_place::chapter_path(&self.doc.book.toc, chapter, offset)
    }

    pub fn percent_share(&self) -> f32 {
        let (chapter, offset) = match self.reading_position() {
            Some(read) if read.end => return 1.0,
            Some(read) => read.at.text_place(),
            None => self.reading_place(),
        };
        share_at(&self.doc.book.chapter_lengths, chapter, offset)
    }

    pub fn resolve_last_spread(&mut self) {
        if self.place.spread.page == usize::MAX
            && let Some(layout) = self.pages.layouts.get(&self.place.spread.chapter)
            && layout.complete
        {
            let last = layout.pages.len().saturating_sub(1);
            self.place.spread.page = self.pages.spread_start(last);
        }
        let spread = self.place.spread;
        if self.place.turn.is_none()
            && spread.page != usize::MAX
            && let Some(caret) = self.place.end_caret.take()
            && caret.chapter == spread.chapter
        {
            self.put_caret_at_end(spread, caret.by_word);
        }
    }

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
            if self.place.target().is_none() {
                self.leave_old_caret();
                self.show_again(self.place_to_show());
            }
            self.place.scroll_y = 0.0;
            self.place.pressed_chapter = None;
            self.place.column_chapters = (self.place.spread.chapter, self.place.spread.chapter);
            self.pages.layouts.clear();
            self.pages.paginators.clear();
            self.pages.forget_counts();
            self.pages.layout_key = None;
        }
        self.doc.settings = settings;
        self.place.turn = None;
    }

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

    pub fn position_stored(&mut self, position: &ReadingPosition) {
        if self.place.unstored.as_ref() == Some(position) {
            self.place.unstored = None;
        }
    }

    pub fn time_left_request(&mut self) -> Option<PositionRequest> {
        if self.doc.private {
            return None;
        }
        let offset = self.current_offset()?;
        let position = ReadingPosition::new(
            self.doc.book.chapters[self.place.spread.chapter as usize].clone(),
            offset,
        );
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

    pub(crate) fn spread_position(&self) -> Option<ReadingPosition> {
        let at = match self.reading_position() {
            Some(read) => read.at,
            None => self.awaited_place()?,
        };
        self.position_of(at)
    }

    pub(super) fn position_of(&self, at: Spot) -> Option<ReadingPosition> {
        Some(ReadingPosition {
            chapter: self.doc.book.chapters.get(at.chapter as usize)?.clone(),
            offset: at.offset,
            block: at.block,
        })
    }

    /// The place of a jump that waits for its layout. An offset outside the chapter is no place in
    /// it.
    fn awaited_place(&self) -> Option<Spot> {
        let at = self.place.target_spot()?;
        let length = self.doc.chapter_length(at.chapter);
        let is_place =
            !self.place.held.awaits_highlight() && (at.offset == 0 || at.offset < length);
        is_place.then_some(at)
    }

    /// Hidden text can follow the last line. The end of that line is then below 100 %, and a book
    /// that was read would open there.
    fn book_end(&self) -> Option<(u32, usize, u32)> {
        let chapter = u32::try_from(self.doc.book.chapters.len().checked_sub(1)?).ok()?;
        let layout = self.pages.layouts.get(&chapter)?;
        let last = layout.pages.last()?;
        let end = last.end.max(self.doc.chapter_length(chapter));
        Some((chapter, layout.pages.len() - 1, end))
    }

    pub(super) fn end_place(&self) -> Option<ReadPlace> {
        let (chapter, _, offset) = self.book_end()?;
        Some(ReadPlace {
            at: Spot::text(chapter, offset),
            end: true,
        })
    }

    fn place_to_store(&mut self) -> Option<ReadingPosition> {
        if self.shows_look() {
            return self.place.kept_for_add.take();
        }
        self.reach_target();
        self.spread_position()
    }

    fn leave_add(&mut self) -> Option<PlaceInAddedBook> {
        if !self.doc.is_adding() {
            return None;
        }
        let mut book = self.doc.book.clone();
        book.position = self.place_to_store();
        self.doc.file.as_ref()?.place.leave(FileContent::Book(book))
    }

    fn unsaved_position(&mut self) -> Option<ReadingPosition> {
        let position = self.place_to_store()?;
        if self.place.saved.as_ref() == Some(&position) {
            return None;
        }
        self.place.saved = Some(position.clone());
        Some(position)
    }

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
            adding: self.doc.is_adding(),
            spent: self.doc.spent_file,
            position,
            added: self.leave_add(),
        }
    }

    pub fn place_at_end(&mut self) -> Option<LastPlace> {
        self.finish_turn();
        self.close_request().last_place(&self.place.order)
    }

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
            self.place.unstored = None;
        }
        BookClose {
            note,
            save,
            close: self.close_request(),
            turn: self.place.order.next(),
        }
    }

    pub fn go_to(&mut self, chapter: u32, offset: u32) {
        self.go_to_spot(Spot::text(chapter, offset));
    }

    pub fn go_to_spot(&mut self, to: Spot) {
        if self.place.kept_jump != Some(to) {
            self.leave_kept_jump();
        }
        // A search moves the place only with "Stay here".
        let is_look = self.place.kept_jump == Some(to) && self.place.looks_at_shown;
        self.reach_target();
        let shown = self.reading_position();
        let shown = shown.filter(|_| self.shows_place(to));
        let read = shown
            .filter(|read| is_look || read.end || self.is_end(read.at))
            .or_else(|| self.stored_place(to));
        self.jump(to, read);
    }

    pub(super) fn is_end(&self, at: Spot) -> bool {
        at.text_place() >= self.end_of_book(true)
    }

    pub(super) fn jump(&mut self, to: Spot, read: Option<ReadPlace>) {
        self.place.turn = None;
        self.marks.end_selection();
        self.listen.page_moved();
        self.place.go_to(to, read);
    }

    /// The user or the voice moves on in the chapter that shows, and its layout is not there yet.
    pub fn move_before_layout(&mut self, offset: u32) {
        let read = self.stored_place(Spot::text(self.place.spread.chapter, offset));
        self.place.held.move_on(Some(offset), read);
    }

    pub(super) fn stored_place(&self, at: Spot) -> Option<ReadPlace> {
        let position = self.position_of(at);
        let is_stored = position.is_some() && position == self.place.saved;
        is_stored.then_some(ReadPlace { at, end: false })
    }

    /// The caller goes to the note first: a jump ends the wash.
    pub fn wash_note(&mut self, chapter: u32, offset: u32) {
        self.place.note_wash = self
            .pages
            .chapters
            .get(&chapter)
            .and_then(|render| super::structure::text_block_at(render, offset))
            .map(|range| (chapter, range));
    }

    pub fn percent(&self) -> u64 {
        match self.reading_position() {
            Some(read) if read.end => 100,
            Some(read) => self.percent_at(read.at.chapter, read.at.offset),
            None => {
                let (chapter, offset) = self.reading_place();
                self.percent_at(chapter, offset)
            }
        }
    }

    pub fn percent_at(&self, chapter: u32, offset: u32) -> u64 {
        ryn_api::reading_place::percent_at(&self.doc.book.chapter_lengths, chapter, offset)
    }

    pub fn page_line(&self) -> Option<String> {
        folio::page_line(self.current_page(), self.page_total())
    }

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

    pub fn spoken_pages(&self) -> (Option<folio::Pages>, folio::At) {
        let pages = self.pages().filter(|_| self.place.target().is_none());
        let at = folio::At {
            caret_page: self.caret_page(),
            scrolls: self.scrolls(),
        };
        (pages, at)
    }

    pub fn caret_page(&self) -> Option<usize> {
        let index = self.caret_page_index()?;
        folio::book_page(
            &self.page_counts(),
            self.place.spread.chapter as usize,
            index,
        )
    }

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

    pub fn percent_text(&self) -> String {
        ryn_text::percent(super::footer::footer_percent(self.percent_share()))
    }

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

    pub fn page_total(&self) -> Option<usize> {
        folio::total_pages(&self.page_counts())
    }

    pub fn current_page(&self) -> Option<usize> {
        let layout = self.pages.layouts.get(&self.place.spread.chapter)?;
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

    pub fn page_place(&self, page: usize) -> Option<Spot> {
        let counts = self.page_counts();
        let (chapter, index) = folio::locate_page(&counts, page)?;
        let chapter = u32::try_from(chapter).ok()?;
        if let Some(start) = self.pages.page_spot(chapter, index) {
            return Some(start);
        }
        let count = counts.get(chapter as usize).copied().flatten()?.max(1);
        let length = u64::from(self.doc.chapter_length(chapter));
        let offset = length * index as u64 / count as u64;
        Some(Spot::text(
            chapter,
            u32::try_from(offset).unwrap_or(u32::MAX),
        ))
    }
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "place_failed_close_tests.rs"]
mod failed_close_tests;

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
#[path = "place_caret_after_a_layout_tests.rs"]
mod caret_after_a_layout_tests;

#[cfg(test)]
#[path = "place_read_on_after_a_move_tests.rs"]
mod read_on_after_a_move_tests;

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

#[cfg(test)]
#[path = "place_last_page_without_text_tests.rs"]
mod last_page_without_text_tests;

#[cfg(test)]
#[path = "place_jump_line_tests.rs"]
mod jump_line_tests;

#[cfg(test)]
#[path = "place_jump_before_a_frame_tests.rs"]
mod jump_before_a_frame_tests;

#[cfg(test)]
#[path = "place_look_after_a_move_tests.rs"]
mod look_after_a_move_tests;

#[cfg(test)]
#[path = "place_add_during_a_look_tests.rs"]
mod add_during_a_look_tests;

#[cfg(test)]
#[path = "place_end_of_book_rule_tests.rs"]
mod end_of_book_rule_tests;

#[cfg(test)]
#[path = "place_only_pictures_tests.rs"]
mod only_pictures_tests;

#[cfg(test)]
#[path = "place_only_a_move_stores_tests.rs"]
mod only_a_move_stores_tests;

#[cfg(test)]
#[path = "place_contents_panel_in_a_turn_tests.rs"]
mod contents_panel_in_a_turn_tests;

#[cfg(test)]
#[path = "place_text_after_the_last_line_tests.rs"]
mod text_after_the_last_line_tests;
