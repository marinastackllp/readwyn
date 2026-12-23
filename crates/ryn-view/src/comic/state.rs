//! The state of the page reader of a comic that every front end shares: the comic and its
//! source, the place, the fit and the zoom, the extracted pages, and the time left. It
//! holds plain data. The front end holds the focus, the theme, the decoded images, the
//! pointer, and the tasks.

use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;
use std::path::PathBuf;

use ryn_api::{
    ApiResult, BookId, ComicBook, FileId, LibraryId, ReaderSettings, ReadingDirection,
    ReadingPosition, TimeLeft, comic_percent,
};

use super::bookmarks::ComicMarks;
use super::layout::{self, Fit, Spread};
use crate::reader::folio;
use crate::reader::geometry::TWO_PAGE_WIDTH;
use crate::reader::source::{Notice, OutsideFile, Source};

/// The pages around the current spread that the reader extracts and decodes ahead.
pub const AHEAD: usize = 2;

/// The pages beyond [`AHEAD`] whose files the reader keeps when the spread changes. The
/// backend keeps the page files that the reader asked for last, more than the pages
/// around a spread (`crates/ryn-reading/src/comics.rs`, `MAX_PAGE_FILES`).
pub const KEEP_AROUND: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloseRequest {
    pub source: Source,
    pub book: BookId,
    /// The place, if the backend does not have it yet.
    pub position: Option<ReadingPosition>,
    /// The file that became a book of a library. Its copy goes.
    pub spent: Option<FileId>,
}

/// The request that stores the place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavePosition {
    pub library: LibraryId,
    pub book: BookId,
    pub position: ReadingPosition,
}

/// The request that reads the time left from the place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeLeftRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub position: ReadingPosition,
    /// The page that the answer is for.
    pub page: usize,
}

/// The request that extracts the image of one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageRequest {
    pub source: Source,
    pub book: BookId,
    pub index: usize,
}

/// The right end of the footer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FooterEnd {
    /// The line of the bar of an outside file, the time left, or nothing.
    Text(Option<String>),
    /// Private reading: the saved place. `saved` is true if the comic has a stored place,
    /// and `page` is its page from 1. The front end uses the text of the book reader.
    SavedPlace { saved: bool, page: Option<usize> },
}

/// What the footer shows: the share of the comic that is read, the pages, and the right
/// end.
#[derive(Debug, Clone, PartialEq)]
pub struct ComicFooter {
    /// The share of the comic that is read, from 0 to 100. The track uses it.
    pub percent: f32,
    /// "42%".
    pub percent_text: String,
    /// "p. 3 of 24" or "pp. 2–3 of 24".
    pub page_line: Option<String>,
    /// What a screen reader says of the place: "Pages 2 to 3 of 24, 42%".
    pub spoken_place: String,
    pub end: FooterEnd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TurnButton {
    /// True if the button is at the left edge, false if it is at the right edge.
    pub left: bool,
    /// True if the button goes to the next page, false if it goes to the previous page.
    pub next: bool,
}

pub struct ComicState {
    pub source: Source,
    /// The bar of a comic file outside every library. The reader then reads privately.
    pub file: Option<OutsideFile>,
    pub notice: Option<Notice>,
    /// The file that became a book of a library. Its copy goes when the reader closes: a
    /// page that the reader asked for before the add still comes from it.
    pub spent_file: Option<FileId>,
    pub comic: ComicBook,
    pub settings: ReaderSettings,
    pub private: bool,
    /// The place: the last page that shows. Its spread shows.
    pub page: usize,
    /// The last position that the reader gave to a store or that the comic opened with: the
    /// next frame does not store it again.
    pub saved: Option<ReadingPosition>,
    /// The last position that the reader gave to a store, until the store of it worked
    /// ([`ComicState::position_stored`]). The close of the comic stores it again.
    pub unstored: Option<ReadingPosition>,
    pub fit: Fit,
    pub zoom: f32,
    pub scroll: (f32, f32),
    pub files: HashMap<usize, Result<PathBuf, String>>,
    pub loaded_for: Option<Spread>,
    pub loading: HashSet<usize>,
    pub time_left: Option<TimeLeft>,
    pub time_left_for: Option<usize>,
    pub area: (f32, f32),
    pub marks: ComicMarks,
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
            time_left: None,
            time_left_for: None,
            area: (0.0, 0.0),
            marks: ComicMarks::default(),
        }
    }

    /// The reader of `comic` of `library`. A private reader stores no place.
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

    /// The reader of a comic file outside every library. It reads privately.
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

    /// True if the image of page `index` failed to extract. The page shows the
    /// placeholder until the spread changes; then it extracts again.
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

    pub fn percent(&self) -> f32 {
        comic_percent(self.page, self.comic.pages.len()).unwrap_or(0.0)
    }

    /// The footer of `spread`. While the user drags on the track, `scrub` is the share of
    /// the track under the pointer: the footer then shows the page under it.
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

    /// The turn buttons beside `spread`, the left one first. A narrow area has none
    /// ([`layout::narrow`]). The first spread has no "Previous page" and the last spread has
    /// no "Next page". In a comic that reads from right to left, the left button is "Next
    /// page".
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

    /// The place of a turn of `delta` spreads. `None` if the turn stays on the spread.
    pub fn turn_target(&self, delta: isize) -> Option<usize> {
        let spreads = self.spreads(self.area_width());
        let at = ryn_api::spread_of(&spreads, self.page) as isize;
        let next = spreads.get((at + delta).max(0) as usize).copied()?;
        (next.last != self.page).then_some(next.last)
    }

    /// The direction of a turn to the left or to the right: in a comic that reads from
    /// right to left, the left side goes to the next page.
    pub fn side_delta(&self, left: bool) -> isize {
        match (self.comic.direction, left) {
            (ReadingDirection::LeftToRight, true) | (ReadingDirection::RightToLeft, false) => -1,
            (ReadingDirection::LeftToRight, false) | (ReadingDirection::RightToLeft, true) => 1,
        }
    }

    /// The place of the spread of the page at share `x` of the track.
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
        // The middle of the view stays in the middle.
        let ratio = zoom / self.zoom;
        let (w, h) = self.area;
        self.scroll = (
            (self.scroll.0 + w / 2.0) * ratio - w / 2.0,
            (self.scroll.1 + h / 2.0) * ratio - h / 2.0,
        );
        self.zoom = zoom;
    }

    /// The position of the place, if the backend does not have it yet. Private reading
    /// stores none, and the first page is no reading.
    pub fn unsaved_position(&self) -> Option<ReadingPosition> {
        if self.private {
            return None;
        }
        self.comic.position_to_save(self.page, self.saved.as_ref())
    }

    /// The request that ends the reading. If the place is not new, it has the last position
    /// whose store did not work yet.
    pub fn close_request(&self) -> CloseRequest {
        CloseRequest {
            source: self.source.clone(),
            book: self.comic.book,
            position: self.unsaved_position().or_else(|| self.unstored.clone()),
            spent: self.spent_file,
        }
    }

    /// Starts to store the place. A file has no library, and it stores none. If this
    /// returns a request, the place counts as saved.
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

    /// The store of `position` worked: the close does not store it again.
    pub fn position_stored(&mut self, position: &ReadingPosition) {
        if self.unstored.as_ref() == Some(position) {
            self.unstored = None;
        }
    }

    /// Starts to read the time left, once for each page. Private reading has none.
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

    /// Keeps the time left of `page`, unless the reader went to another page.
    pub fn apply_time_left(&mut self, left: Option<TimeLeft>, page: usize) {
        if self.time_left_for == Some(page) {
            self.time_left = left;
        }
    }

    /// The pages to extract for `spread`: the spread and the spreads around it. When the
    /// spread changes, the pages that failed extract again, and the reader forgets the
    /// files of the pages more than [`KEEP_AROUND`] pages away, except the pages of the
    /// bookmarks: the backend keeps only the page files that the reader asked for last,
    /// and the reader asks again for a page when it comes back to it.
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
        }
        from..=to
    }

    /// Starts to extract page `index`. `None` if the page is there, or if it extracts.
    pub fn begin_load_page(&mut self, index: usize) -> Option<PageRequest> {
        if self.files.contains_key(&index) || !self.loading.insert(index) {
            return None;
        }
        Some(PageRequest {
            source: self.source.clone(),
            book: self.comic.book,
            index,
        })
    }

    /// Keeps the image of page `index`, or the reason why it did not extract.
    pub fn apply_page(&mut self, index: usize, result: ApiResult<PathBuf>) {
        self.loading.remove(&index);
        self.files
            .insert(index, result.map_err(|error| error.message));
    }

    /// The series and the number, for the middle of the top bar.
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

    pub fn set_adding(&mut self, adding: bool) {
        if let Some(file) = &mut self.file {
            file.adding = adding;
            file.menu = false;
        }
    }

    /// Starts the add of the file. It returns false while an add runs, and for a book of a
    /// library: nothing changes then.
    pub fn start_add(&mut self) -> bool {
        if self.file.as_ref().is_none_or(|f| f.adding) {
            return false;
        }
        self.set_adding(true);
        true
    }

    /// The file is now `comic` of `library`: the place stays, and it is saved from now on.
    /// False if the book reads another archive, or if it has a stored place ("Add to that
    /// book" of a comic that the user read): nothing changes then, and the front end opens
    /// the comic anew at its stored place. The page of the file must not overwrite it.
    pub fn attach(&mut self, library: LibraryId, comic: ComicBook, private: bool) -> bool {
        if comic.pages != self.comic.pages || comic.position.is_some() {
            return false;
        }
        self.source = Source::Library(library);
        self.spent_file = self.file.take().map(|file| file.id);
        self.private = private;
        self.saved = comic.position.clone();
        self.comic = comic;
        true
    }

    /// What one Escape closes: the file menu, then the bookmarks panel, then the reader.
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

/// What Escape closes in the comic reader ([`ComicState::escape_target`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComicEscape {
    FileMenu,
    Bookmarks,
    Reader,
}

/// What a scroll does to the pages ([`ComicState::scroll_pages`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pan {
    /// The pages fit: the scroll is a swipe.
    Fits,
    /// The platform key is down (⌘ on macOS, Ctrl on Linux and Windows): the scroll
    /// zoomed the pages, and it does not pan or turn them.
    Zoomed,
    /// The pages moved. If `swipe` is true, the scroll is also a swipe: a tall page moves
    /// up and down, and a swipe to the side still turns the page.
    Moved { swipe: bool },
}

/// The pan of a zoomed or a tall page, and the clicks on the pages.
impl ComicState {
    /// Keeps the scroll inside `frame`.
    pub fn clamp_scroll(&mut self, frame: &layout::Frame) {
        self.scroll = layout::clamp_scroll(self.scroll, frame.max_scroll);
    }

    /// True if the pages do not fit the area: they move with a drag or a scroll.
    pub fn pans(&self) -> bool {
        self.frame(self.area)
            .is_some_and(|f| f.max_scroll.0 > 0.0 || f.max_scroll.1 > 0.0)
    }

    /// A scroll of (`dx`, `dy`) pixels. A zoomed or a tall page moves; a page that fits
    /// turns with a swipe. A page that moves sideways takes every scroll. `platform` is
    /// true if the platform key is down: then the scroll zooms (`wheel_zoom`).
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

    /// A scroll of `dy` pixels with the platform key zooms: one step of ⌘= for each notch
    /// of the wheel (`SWIPE_DISTANCE` pixels), in for a scroll up and out for a scroll
    /// down. A zoom that lands near the fit snaps to it, as the steps of ⌘= do.
    fn wheel_zoom(&mut self, dy: f32) {
        if dy == 0.0 {
            return;
        }
        let notches = dy / crate::reader::turn::SWIPE_DISTANCE;
        let next = self.zoom * layout::ZOOM_STEP.powf(notches);
        self.set_zoom(if (next - 1.0).abs() < 0.02 { 1.0 } else { next });
    }

    /// A drag of the pages by (`dx`, `dy`) pixels: the view moves the other way. False if
    /// no spread shows.
    pub fn drag_pages(&mut self, dx: f32, dy: f32) -> bool {
        let Some(frame) = self.frame(self.area) else {
            return false;
        };
        self.scroll.0 = (self.scroll.0 - dx).clamp(0.0, frame.max_scroll.0);
        self.scroll.1 = (self.scroll.1 - dy).clamp(0.0, frame.max_scroll.1);
        true
    }

    /// Moves a tall page down by `dy` pixels, or up if `dy` is negative. False if the page
    /// is not taller than the area.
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

    /// The turn of a click `x` pixels from the left edge of the pages area, if the settings
    /// turn the page on a side click: the left third of the pages that show turns to the
    /// left, and the right third to the right ([`ComicState::side_delta`]). The ground
    /// beside the pages belongs to the third on its side. The thirds are those of the
    /// pages, not of the area: one page in a wide window lies in the middle third of the
    /// area.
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

    /// The turn of a click as [`ComicState::side_click`], with the count of the click: the
    /// second click of a double-click does not turn, so a double-click turns one page at
    /// most.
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
