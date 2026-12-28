use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;
use std::path::PathBuf;

use ryn_api::{
    ApiResult, BookId, ComicBook, FileContent, FileId, LibraryId, ReaderSettings, ReadingDirection,
    ReadingPosition, TimeLeft, comic_percent,
};

use super::bookmarks::ComicMarks;
use super::layout::{self, Fit, Spread};
use crate::opened::RunningAdd;
use crate::opened::place::{PlaceInAddedBook, comic_takes_place_of};
use crate::reader::folio;
use crate::reader::geometry::TWO_PAGE_WIDTH;
use crate::reader::place::{CloseRequest, LastPlace};
use crate::reader::source::{Notice, OutsideFile, Source};
use crate::store_order::StoreOrder;

pub const AHEAD: usize = 2;

/// The backend keeps only the page files that the reader asked for last (`MAX_PAGE_FILES` in
/// `crates/ryn-reading/src/comics.rs`), so each new spread asks again also for a page in `files`.
pub const KEEP_AROUND: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavePosition {
    pub library: LibraryId,
    pub book: BookId,
    pub position: ReadingPosition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeLeftRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub position: ReadingPosition,
    pub page: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageRequest {
    pub source: Source,
    pub book: BookId,
    pub index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FooterEnd {
    Text(Option<String>),
    /// `page` counts from 1.
    SavedPlace {
        saved: bool,
        page: Option<usize>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ComicFooter {
    pub percent: f32,
    pub percent_text: String,
    pub page_line: Option<String>,
    pub spoken_place: String,
    pub end: FooterEnd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TurnButton {
    pub left: bool,
    pub next: bool,
}

pub struct ComicState {
    pub source: Source,
    pub file: Option<OutsideFile>,
    pub notice: Option<Notice>,
    /// The copy goes only when the reader closes: a page that the reader asked for before the add
    /// still comes from it.
    pub spent_file: Option<FileId>,
    pub comic: ComicBook,
    pub settings: ReaderSettings,
    pub private: bool,
    /// The last page that shows, not the first page of its spread.
    pub page: usize,
    pub saved: Option<ReadingPosition>,
    pub unstored: Option<ReadingPosition>,
    pub order: StoreOrder,
    pub fit: Fit,
    pub zoom: f32,
    pub scroll: (f32, f32),
    pub files: HashMap<usize, Result<PathBuf, String>>,
    pub loaded_for: Option<Spread>,
    pub loading: HashSet<usize>,
    pub(crate) asked: HashSet<usize>,
    pub time_left: Option<TimeLeft>,
    pub time_left_for: Option<usize>,
    pub area: (f32, f32),
    pub marks: ComicMarks,
    pub(crate) follow: crate::reader::follow::Follow,
}

impl ComicState {
    pub fn new(source: Source, comic: ComicBook, settings: ReaderSettings) -> ComicState {
        let page = comic.page_of(comic.position.as_ref());
        ComicState {
            source,
            file: None,
            notice: None,
            spent_file: None,
            saved: comic.position.clone(),
            unstored: None,
            order: StoreOrder::default(),
            comic,
            settings,
            private: false,
            page,
            fit: Fit::Page,
            zoom: 1.0,
            scroll: (0.0, 0.0),
            files: HashMap::new(),
            loaded_for: None,
            loading: HashSet::new(),
            asked: HashSet::new(),
            time_left: None,
            time_left_for: None,
            area: (0.0, 0.0),
            marks: ComicMarks::default(),
            follow: crate::reader::follow::Follow::default(),
        }
    }

    pub fn for_library(
        library: LibraryId,
        comic: ComicBook,
        settings: ReaderSettings,
        private: bool,
    ) -> ComicState {
        let mut state = ComicState::new(Source::Library(library), comic, settings);
        state.private = private;
        state
    }

    pub fn for_file(file: OutsideFile, comic: ComicBook, settings: ReaderSettings) -> ComicState {
        let mut state = ComicState::new(Source::File(file.id), comic, settings);
        state.file = Some(file);
        state.private = true;
        state
    }

    fn two_pages(&self, width: f32) -> bool {
        width >= TWO_PAGE_WIDTH && !self.settings.always_one_page && self.fit == Fit::Page
    }

    pub fn area_width(&self) -> f32 {
        self.area.0
    }

    pub fn pages_ready(&self) -> bool {
        self.spread(self.area_width())
            .is_some_and(|s| s.pages().all(|i| self.files.contains_key(&i)))
    }

    pub fn page_failed(&self, index: usize) -> bool {
        matches!(self.files.get(&index), Some(Err(_)))
    }

    pub fn spreads(&self, width: f32) -> Vec<Spread> {
        ryn_api::spreads(&self.comic.pages, self.two_pages(width))
    }

    pub fn spread(&self, width: f32) -> Option<Spread> {
        let spreads = self.spreads(width);
        spreads
            .get(ryn_api::spread_of(&spreads, self.page))
            .copied()
    }

    pub fn lay_out(&mut self, area: (f32, f32)) -> Option<Spread> {
        self.area = area;
        let spread = self.spread(area.0)?;
        self.page = spread.last;
        Some(spread)
    }

    pub fn percent(&self) -> f32 {
        comic_percent(self.page, self.comic.pages.len()).unwrap_or(0.0)
    }

    pub fn footer(&self, spread: Option<Spread>, scrub: Option<f32>) -> ComicFooter {
        let total = self.comic.pages.len();
        let (percent, page_line, pages) = match scrub {
            Some(x) => {
                let page = ryn_api::page_at_share(x, total, self.comic.direction);
                (
                    comic_percent(page, total).unwrap_or(0.0),
                    Some(ryn_text::text!(
                        "comic-page",
                        page = page + 1,
                        total = total
                    )),
                    Some(Spread {
                        first: page,
                        last: page,
                    }),
                )
            }
            None => (
                self.percent(),
                spread.map(|s| layout::page_line(s, total)),
                spread,
            ),
        };
        let percent_text = ryn_text::percent(percent as u32);
        let spoken_place = folio::spoken_place(
            pages.map(|s| folio::Pages {
                first: s.first + 1,
                last: s.last + 1,
                total: Some(total),
            }),
            &percent_text,
        );
        let end = if let Some(file) = &self.file {
            FooterEnd::Text(Some(file.footer().to_owned()))
        } else if self.private {
            let saved = self.comic.position.as_ref();
            FooterEnd::SavedPlace {
                saved: saved.is_some(),
                page: saved.map(|_| self.comic.page_of(saved) + 1),
            }
        } else {
            FooterEnd::Text(
                self.time_left
                    .and_then(|left| layout::time_left_text(left.book_seconds)),
            )
        };
        ComicFooter {
            percent,
            percent_text,
            page_line,
            spoken_place,
            end,
        }
    }

    pub fn turn_buttons(&self, spread: Spread) -> Vec<TurnButton> {
        let width = self.area_width();
        if layout::narrow(width) {
            return Vec::new();
        }
        let spreads = self.spreads(width);
        let at = ryn_api::spread_of(&spreads, spread.last);
        let first = at == 0;
        let last = at + 1 >= spreads.len();
        let rtl = self.comic.direction == ReadingDirection::RightToLeft;
        [(true, rtl), (false, !rtl)]
            .into_iter()
            .filter(|&(_, next)| if next { !last } else { !first })
            .map(|(left, next)| TurnButton { left, next })
            .collect()
    }

    pub fn frame(&self, area: (f32, f32)) -> Option<layout::Frame> {
        let spread = self.spread(area.0)?;
        Some(layout::frame(
            &self.comic.pages,
            spread,
            self.comic.direction,
            area,
            layout::narrow(area.0),
            self.fit,
            self.zoom,
            self.scroll,
        ))
    }

    pub fn turn_target(&self, delta: isize) -> Option<usize> {
        let spreads = self.spreads(self.area_width());
        let at = ryn_api::spread_of(&spreads, self.page) as isize;
        let next = spreads.get((at + delta).max(0) as usize).copied()?;
        (next.last != self.page).then_some(next.last)
    }

    pub fn side_delta(&self, left: bool) -> isize {
        match (self.comic.direction, left) {
            (ReadingDirection::LeftToRight, true) | (ReadingDirection::RightToLeft, false) => -1,
            (ReadingDirection::LeftToRight, false) | (ReadingDirection::RightToLeft, true) => 1,
        }
    }

    pub fn scrub_target(&self, x: f32) -> usize {
        let page = ryn_api::page_at_share(x, self.comic.pages.len(), self.comic.direction);
        let spreads = self.spreads(self.area_width());
        spreads
            .get(ryn_api::spread_of(&spreads, page))
            .map_or(self.page, |s| s.last)
    }

    pub fn go_to(&mut self, page: usize) {
        self.page = page.min(self.comic.pages.len().saturating_sub(1));
        self.scroll = (0.0, 0.0);
    }

    pub fn set_fit(&mut self, fit: Fit) {
        self.fit = fit;
        self.zoom = 1.0;
        self.scroll = (0.0, 0.0);
    }

    pub fn set_zoom(&mut self, zoom: f32) {
        let zoom = zoom.clamp(layout::MIN_ZOOM, layout::MAX_ZOOM);
        let ratio = zoom / self.zoom;
        let (w, h) = self.area;
        self.scroll = (
            (self.scroll.0 + w / 2.0) * ratio - w / 2.0,
            (self.scroll.1 + h / 2.0) * ratio - h / 2.0,
        );
        self.zoom = zoom;
    }

    pub fn unsaved_position(&self) -> Option<ReadingPosition> {
        if self.private {
            return None;
        }
        self.comic.position_to_save(self.page, self.saved.as_ref())
    }

    pub fn close_request(&self) -> CloseRequest {
        CloseRequest {
            source: self.source.clone(),
            book: self.comic.book,
            adding: self.file.as_ref().is_some_and(|file| file.adding),
            position: self.unsaved_position().or_else(|| self.unstored.clone()),
            spent: self.spent_file,
            added: self.leave_add(),
        }
    }

    fn leave_add(&self) -> Option<PlaceInAddedBook> {
        let file = self.file.as_ref().filter(|file| file.adding)?;
        let mut comic = self.comic.clone();
        let has_moved = self.page > 0 || self.saved.is_some() || file.place.left().is_some();
        comic.position = has_moved.then(|| comic.position_of(self.page));
        file.place.leave(FileContent::Comic(comic))
    }

    pub fn place_at_end(&mut self) -> Option<LastPlace> {
        let last = self.close_request().last_place(&self.order)?;
        self.saved = Some(last.place.position.clone());
        self.unstored = None;
        Some(last)
    }

    pub fn begin_save_position(&mut self) -> Option<SavePosition> {
        let position = self.unsaved_position()?;
        let library = self.source.library().cloned()?;
        self.saved = Some(position.clone());
        self.unstored = Some(position.clone());
        Some(SavePosition {
            library,
            book: self.comic.book,
            position,
        })
    }

    pub fn position_stored(&mut self, position: &ReadingPosition) {
        if self.unstored.as_ref() == Some(position) {
            self.unstored = None;
        }
    }

    pub fn begin_time_left(&mut self) -> Option<TimeLeftRequest> {
        if self.private || self.time_left_for == Some(self.page) {
            return None;
        }
        self.time_left_for = Some(self.page);
        let position = self.comic.position_of(self.page);
        let library = self.source.library().cloned()?;
        Some(TimeLeftRequest {
            library,
            book: self.comic.book,
            position,
            page: self.page,
        })
    }

    pub fn apply_time_left(&mut self, left: Option<TimeLeft>, page: usize) {
        if self.time_left_for == Some(page) {
            self.time_left = left;
        }
    }

    pub fn pages_around(&mut self, spread: Spread) -> RangeInclusive<usize> {
        let from = spread.first.saturating_sub(AHEAD);
        let to = (spread.last + AHEAD).min(self.comic.pages.len().saturating_sub(1));
        if self.loaded_for != Some(spread) {
            self.loaded_for = Some(spread);
            let near = from.saturating_sub(KEEP_AROUND)..=to.saturating_add(KEEP_AROUND);
            let marked: HashSet<usize> = self
                .comic
                .bookmarks
                .iter()
                .filter_map(|b| self.comic.marked_page(&b.position))
                .collect();
            self.files.retain(|index, file| {
                file.is_ok() && (near.contains(index) || marked.contains(index))
            });
            self.asked.clear();
        }
        from..=to
    }

    pub fn begin_load_page(&mut self, index: usize) -> Option<PageRequest> {
        if !self.asked.insert(index) || !self.loading.insert(index) {
            return None;
        }
        Some(PageRequest {
            source: self.source.clone(),
            book: self.comic.book,
            index,
        })
    }

    pub fn apply_page(&mut self, index: usize, result: ApiResult<PathBuf>) {
        self.loading.remove(&index);
        if result.is_err() && matches!(self.files.get(&index), Some(Ok(_))) {
            return;
        }
        self.files
            .insert(index, result.map_err(|error| error.message));
    }

    pub fn series_title(&self) -> Option<String> {
        let series = self.comic.series.as_ref()?;
        let number = ryn_api::details::series_index_text(series.index);
        Some(format!("{} · #{number}", series.name))
    }

    pub fn shows_book(&self, library: &LibraryId, book: BookId) -> bool {
        self.source.library() == Some(library) && self.comic.book == book
    }

    pub fn shows_file(&self, file: FileId) -> bool {
        self.source == Source::File(file)
    }

    pub fn running_add(&self) -> Option<RunningAdd> {
        let file = self.file.as_ref()?;
        Some(file.running_add(FileContent::Comic(self.comic.clone())))
    }

    pub fn set_adding(&mut self, adding: bool) {
        if let Some(file) = &mut self.file {
            file.adding = adding;
            file.menu = false;
        }
    }

    pub fn start_add(&mut self) -> bool {
        if self.file.as_ref().is_none_or(|f| f.adding) {
            return false;
        }
        self.set_adding(true);
        true
    }

    /// False if the book has a stored place: the page of the file must not overwrite it. The front
    /// end then opens the comic anew.
    pub fn attach(&mut self, library: LibraryId, comic: ComicBook, private: bool) -> bool {
        if !comic_takes_place_of(&comic, &self.comic) {
            return false;
        }
        self.source = Source::Library(library);
        if let Some(file) = self.file.take() {
            self.spent_file = Some(file.id);
            self.order = file.place.attached();
            // The library can have the place where an earlier reader left the file: the first page
            // replaces it too.
            let is_back = self.page == 0 && file.place.left().is_some() && !private;
            self.unstored = is_back.then(|| comic.position_of(self.page));
        }
        self.private = private;
        self.saved = comic.position.clone();
        self.comic = comic;
        true
    }

    pub fn escape_target(&self) -> ComicEscape {
        if self.file.as_ref().is_some_and(|file| file.menu) {
            ComicEscape::FileMenu
        } else if self.marks.open {
            ComicEscape::Bookmarks
        } else {
            ComicEscape::Reader
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComicEscape {
    FileMenu,
    Bookmarks,
    Reader,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pan {
    Fits,
    Zoomed,
    Moved { swipe: bool },
}

impl ComicState {
    pub fn clamp_scroll(&mut self, frame: &layout::Frame) {
        self.scroll = layout::clamp_scroll(self.scroll, frame.max_scroll);
    }

    pub fn pans(&self) -> bool {
        self.frame(self.area)
            .is_some_and(|f| f.max_scroll.0 > 0.0 || f.max_scroll.1 > 0.0)
    }

    pub fn scroll_pages(&mut self, dx: f32, dy: f32, platform: bool) -> Pan {
        if platform {
            self.wheel_zoom(dy);
            return Pan::Zoomed;
        }
        let frame = self.frame(self.area);
        let (can_x, can_y) = frame.as_ref().map_or((false, false), |f| {
            (f.max_scroll.0 > 0.0, f.max_scroll.1 > 0.0)
        });
        if !can_x && !can_y {
            return Pan::Fits;
        }
        self.scroll.0 -= if can_x { dx } else { 0.0 };
        self.scroll.1 -= if can_y { dy } else { 0.0 };
        if let Some(f) = frame {
            self.clamp_scroll(&f);
        }
        Pan::Moved {
            swipe: !can_x && dy.abs() < dx.abs(),
        }
    }

    fn wheel_zoom(&mut self, dy: f32) {
        if dy == 0.0 {
            return;
        }
        let notches = dy / crate::reader::turn::SWIPE_DISTANCE;
        let next = self.zoom * layout::ZOOM_STEP.powf(notches);
        self.set_zoom(if (next - 1.0).abs() < 0.02 { 1.0 } else { next });
    }

    pub fn drag_pages(&mut self, dx: f32, dy: f32) -> bool {
        let Some(frame) = self.frame(self.area) else {
            return false;
        };
        self.scroll.0 = (self.scroll.0 - dx).clamp(0.0, frame.max_scroll.0);
        self.scroll.1 = (self.scroll.1 - dy).clamp(0.0, frame.max_scroll.1);
        true
    }

    pub fn scroll_down_by(&mut self, dy: f32) -> bool {
        let Some(frame) = self.frame(self.area) else {
            return false;
        };
        if frame.max_scroll.1 <= 0.0 {
            return false;
        }
        self.scroll.1 = (self.scroll.1 + dy).clamp(0.0, frame.max_scroll.1);
        true
    }

    /// The thirds are those of the pages, not of the area: one page in a wide window lies in the
    /// middle third of the area.
    pub fn side_click(&self, x: f32) -> Option<isize> {
        if !self.settings.turn_on_side_click {
            return None;
        }
        let (left, width) = self
            .frame(self.area)
            .and_then(|frame| {
                let first = frame.pages.first()?;
                let last = frame.pages.last()?;
                Some((first.x, last.x + last.width - first.x))
            })
            .unwrap_or((0.0, self.area.0));
        let share = (x - left) / width.max(1.0);
        if share < 1.0 / 3.0 {
            Some(self.side_delta(true))
        } else if share > 2.0 / 3.0 {
            Some(self.side_delta(false))
        } else {
            None
        }
    }

    pub fn side_turn(&self, x: f32, click_count: usize) -> Option<isize> {
        if click_count > 1 {
            return None;
        }
        self.side_click(x)
    }
}

#[cfg(test)]
#[path = "state_attach_place_tests.rs"]
mod attach_place_tests;
#[cfg(test)]
#[path = "state_far_files_tests.rs"]
mod far_files_tests;
#[cfg(test)]
#[path = "state_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
