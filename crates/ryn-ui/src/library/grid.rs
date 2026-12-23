//! The library (`Library.dc.html`, `LibraryList.dc.html`): the toolbar (the title,
//! search, "Add books"), one row of controls (the status, Filter, the sort, the grid or
//! the list), then the covers or the table.

use gpui::list;
use ryn_api::{BookRow, CoverStrip, StripFill};
use ryn_text::text;
use ryn_view::library::ProgressCell;
use ryn_view::library::device::DeviceMarks;
use ryn_view::library::table::{self, Column};

use crate::library::book_menu::control_click;
use crate::window::prelude::*;

/// The top of the icon of a kept book in the 17 px line of its title (`.ofl`,
/// `vertical-align: -2px`).
const KEPT_ICON_TOP: f32 = 2.;
/// The width of the fill of a book without progress (`LibraryStrips.dc.html`).
const STRIP_STUB: f32 = 8.;
/// The gaps of the grid (`.grid`): 24 px between columns, 28 px between rows.
pub(crate) const COLUMN_GAP: f32 = 24.0;
pub(crate) const ROW_GAP: f32 = 28.0;
/// The narrowest tile (`minmax(136px, 1fr)`); with "Show covers larger", 176 px.
pub(crate) const TILE_MIN: f32 = 136.0;
pub(crate) const TILE_MIN_LARGE: f32 = 176.0;
/// The padding of the body (`.body`): 12 px at the top, 28 px at the sides.
pub(crate) const BODY_PAD_X: f32 = 28.0;
/// The width of "More actions" of a book (`BookMenu.dc.html`): over the grid it opens at
/// the left of a tile that has no such room at its right.
const MENU_WIDTH: f32 = 280.0;
/// Where "More actions" of a row of the List view starts, from the left of the table
/// (`LibraryListBookMenu.dc.html`).
const LIST_MENU_LEFT: f32 = 236.0;
/// The width of the search field of the toolbar, and while it has the keyboard focus
/// (`LibrarySearch.dc.html`); the search results are as wide.
pub(crate) const SEARCH_WIDTH: f32 = 300.0;
pub(crate) const SEARCH_WIDTH_FOCUSED: f32 = 360.0;
/// The space above and below the view in which lines are built ahead, so a scroll shows
/// them at once.
pub(crate) const OVERDRAW: f32 = 300.0;
/// The room that Larger text keeps for each column of the table after the title before it
/// drops the column (`shown_columns`): status, progress, rating, last read, added. The
/// columns that stay get the widths that `measure_table` measures.
const COLUMNS: [f32; 5] = [140., 140., 96., 110., 110.];
/// The width of the column of the connected device, after the title
/// (`LibraryListOnDevice.dc.html`), at least: `device_column_width` makes it wider for a
/// longer send button or header.
const DEVICE_COLUMN: f32 = 96.;
/// What the send button of a row takes besides its label (`.btn-sm`): 10 px of padding at
/// each end, the 13 px icon, the 7 px gap, and the 1 px edge at each end.
const SEND_IN_ROW_CHROME: f32 = 2. * 10. + 13. + 7. + 2.;
/// Where the menu of a book opens from the keyboard (`crate::library::book_menu`): 12 px
/// into the cover of a tile, and under a row at its title (10 px of padding, the 30 px
/// cover, and the gap of 12 px).
const MENU_AT_TILE: f32 = 12.;
pub(super) const MENU_AT_ROW: f32 = 52.;
/// What the send button over a cover takes from the width of the tile besides its label:
/// 8 px in from each side, 10 px of padding at each end, the 13 px icon, the 7 px gap, and
/// the 1 px edge at each end (`.cover .send`, `.btn-sm`).
const SEND_CHROME: f32 = 2. * 8. + 2. * 10. + 13. + 7. + 2.;
/// The same room while Author sorts (`LibrarySortAuthor.dc.html`): author,
/// status, progress, rating, last read. The author takes the place of the second line of
/// the title, and "Added" goes.
const AUTHOR_COLUMNS: [f32; 5] = [180., 112., 144., 104., 92.];
/// The least width of the title of the table with Larger text.
const TITLE_MIN: f32 = 160.0;
/// The padding of a cell of the table at each side (`.tbl td`, `.tbl th`).
pub(super) const CELL_PAD_X: f32 = 10.;
/// The text of a cell of the table (`.tbl td{font-size:13px}` of the list boards), and its
/// line: the 20 px of `.win`, also for the 12 px second line of the title (`.bk small`).
pub(super) const CELL_SIZE: f32 = 13.;
pub(super) const CELL_LINE: f32 = 20.;
/// The title cell besides its text: the 30 px cover and the 12 px gap (`.tbl .bk`).
const TITLE_CHROME: f32 = 30. + 12.;
/// The widest title text of a row (`.tbl .bk b`, `max-width: 260px`).
const TITLE_TEXT_MAX: f32 = 260.;
/// The bar of the progress cell and the gap after it.
const PROGRESS_BAR: f32 = 80. + 8.;
/// The cell of a star of the rating cell (`.star`): the advance of the glyph ★ of the
/// 13.5 px body text on the boards, 13 px, so that with the 1 px of `letter-spacing` the
/// stars stand 14 px apart (`LibraryGroupSeriesList.dc.html`).
pub(super) const STAR_SIZE: f32 = 13.;
/// The dot of the status and the gap after it (`.st`, `LibraryList.dc.html`); with
/// "Shapes, not only colours", the shape and its gap (`LibraryShapes.dc.html`).
const STATUS_DOT: f32 = 7.;
pub(super) const STATUS_DOT_GAP: f32 = 6.;
const STATUS_SHAPE: f32 = 12.;
pub(super) const STATUS_SHAPE_GAP: f32 = 7.;
/// The widest status with its mark: a longer status wraps in its cell.
const STATUS_MAX: f32 = 140. - 2. * CELL_PAD_X;

/// The columns of the table (`ryn_view::library::table`): the title, the column of the
/// device while a device is connected, then the shown columns. The natural widths are
/// measured again only when what they were measured for changes; the widths follow the
/// width of the table at each frame.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TableColumns {
    key: TableKey,
    naturals: TableNaturals,
    widths: Vec<f32>,
}

/// The natural widths of the columns: `whole` with each header and each status on one line,
/// and `wrapped` with the headers wrapped between their words and a status no wider than
/// `STATUS_MAX`. The table takes `wrapped` only if `whole` does not fit: a translation with
/// longer headers keeps room for the titles. In `wrapped`, the status has a least width,
/// its widest word: if `wrapped` does not fit either, it gives room to the title before it
/// cuts a title (`ryn_view::library::table::widths`). A date is one unit: its column keeps
/// the width of its widest date ("12 மார். 2019").
#[derive(Debug, Clone, PartialEq)]
struct TableNaturals {
    whole: Vec<Column>,
    wrapped: Vec<Column>,
}

impl TableNaturals {
    fn in_width(&self, width: f32) -> &[Column] {
        let natural: f32 = self.whole.iter().map(|c| c.natural).sum();
        if natural <= width {
            &self.whole
        } else {
            &self.wrapped
        }
    }
}

/// What the natural widths of the table were measured for. The natural widths are measured
/// again when one of these fields changes: the rows, the sort, the device, the shown
/// columns, and the shapes (`a11y::shapes`). A change of the width alone gives new widths
/// from the same natural widths.
#[derive(Debug, Clone, Copy, PartialEq)]
struct TableKey {
    list: Option<BooksListKey>,
    sort: SortKey,
    descending: bool,
    device: bool,
    /// How many columns after the title show (`shown_columns`).
    shown: usize,
    shapes: bool,
}

/// The text of the header of a column: the label, and the arrow of the order while the
/// column sorts. The sorted column is 600, the others 500 (`.tbl th`). A no-break space
/// keeps the arrow with the last word of a header that wraps.
fn head_text(query: &ryn_api::BookQuery, label: &str, key: Option<SortKey>) -> (String, bool) {
    let on = key == Some(query.sort);
    if on {
        let arrow = if query.descending { "↓" } else { "↑" };
        (format!("{label}\u{a0}{arrow}"), true)
    } else {
        (label.to_owned(), false)
    }
}

/// The widest part of a header that wraps (`ryn_text::line_break::unbreakable_parts`): a
/// word, or the last word with the arrow of the order.
fn widest_head_part(text: &str, mut width: impl FnMut(&str) -> f32) -> f32 {
    let (label, arrow) = match text.rsplit_once('\u{a0}') {
        Some((label, arrow)) => (label, Some(arrow)),
        None => (text, None),
    };
    let parts = ryn_text::line_break::unbreakable_parts(label);
    let mut widest = parts.iter().map(|(_, part)| width(part)).fold(0., f32::max);
    if let (Some(arrow), Some((_, last))) = (arrow, parts.last()) {
        widest = widest.max(width(&format!("{last}\u{a0}{arrow}")));
    }
    widest
}

/// A column of the table after the title and the column of the device.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum TableColumn {
    Author,
    Status,
    Progress,
    Rating,
    LastRead,
    Added,
}

impl TableColumn {
    /// The debug name, the label, and the sort key of the header.
    fn head(self) -> (&'static str, &'static str, Option<SortKey>) {
        match self {
            TableColumn::Author => (
                "th-author",
                text!("library-column-author"),
                Some(SortKey::Author),
            ),
            TableColumn::Status => ("th-status", text!("library-column-status"), None),
            TableColumn::Progress => (
                "th-progress",
                text!("library-column-progress"),
                Some(SortKey::PercentRead),
            ),
            TableColumn::Rating => (
                "th-rating",
                text!("library-column-rating"),
                Some(SortKey::Rating),
            ),
            TableColumn::LastRead => (
                "th-last",
                text!("library-column-last-read"),
                Some(SortKey::LastRead),
            ),
            TableColumn::Added => (
                "th-added",
                text!("library-column-added"),
                Some(SortKey::DateAdded),
            ),
        }
    }
}

/// The columns after the title, in the order of `COLUMNS`, or of `AUTHOR_COLUMNS` while
/// Author sorts: the author takes the place of the second line of the title, and "Added"
/// goes (`LibrarySortAuthor.dc.html`).
pub(super) fn table_columns(by_author: bool) -> [TableColumn; 5] {
    use TableColumn::*;
    if by_author {
        [Author, Status, Progress, Rating, LastRead]
    } else {
        [Status, Progress, Rating, LastRead, Added]
    }
}

/// How many of `columns` the table of `width` px shows. With Larger text (`larger`) the
/// last columns go while the title would be narrower than `TITLE_MIN` (160 px)
/// (`LibraryListLarger200.dc.html`): at 200 % the table keeps Status and Progress. The Sort
/// menu still sorts by each of them.
pub(crate) fn shown_columns(width: f32, columns: &[f32; 5], larger: bool) -> usize {
    if !larger {
        return columns.len();
    }
    let mut room = width - TITLE_MIN;
    let mut shown = 0;
    for column in columns {
        if room < *column {
            break;
        }
        room -= column;
        shown += 1;
    }
    shown
}

/// What the measured lines of the books were built for. A change measures them again.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BooksListKey {
    layout: Layout,
    columns: usize,
    /// The tile width, as bits: a new width gives new tile heights.
    tile: u32,
    count: usize,
    rows_version: u64,
    only_on_device: bool,
    only_offline: bool,
    placeholders: usize,
    theme: (bool, ryn_api::Accent),
    appearance: (bool, bool),
}

impl BooksListKey {
    pub(crate) fn columns(self) -> usize {
        self.columns
    }
}

pub fn grid_columns(width: f32, min: f32) -> (usize, f32) {
    let columns = (((width + COLUMN_GAP) / (min + COLUMN_GAP)).floor() as usize).max(2);
    let tile = (width - COLUMN_GAP * (columns - 1) as f32) / columns as f32;
    (columns, tile)
}

impl LibraryWindow {
    /// "Enter the 3D library", after the grid and the list. Without books
    /// it is off, and its tooltip says why (`Library3dOff.dc.html`).
    pub(crate) fn enter_button(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let books = self.state.library.library_total();
        let on = ryn_view::library3d::state::can_enter(books);
        let tip: SharedString =
            ryn_view::library3d::state::entry_tip(books, &crate::keys::label("⇧⌘L")).into();
        ui::tab_icon(
            t,
            "enter-library-3d",
            Icon::Enter,
            text!("library-enter-3d"),
            false,
        )
        // A button, not a tab of the segmented control: it opens the 3D library and
        // selects no view. Without books it stays a Tab stop, off, and says why.
        .a11y({
            let a11y = gpui::A11y::labeled(
                gpui::accesskit::Role::Button,
                ryn_view::library3d::state::enter_name(),
            )
            .shortcut("⇧⌘L")
            .disabled(!on);
            if on {
                a11y.description(ryn_view::library3d::state::enter_description())
            } else {
                a11y.description(tip.clone())
            }
        })
        .debug_selector(|| "enter-library-3d".into())
        .tooltip(move |_, cx| cx.new(|_| ui::Tooltip(tip.clone())).into())
        .when(!on, |d| d.tab_control().opacity(0.42).cursor_default())
        .when(on, |d| {
            d.on_click(
                cx.listener(|this, _: &ClickEvent, window, cx| this.enter_library_3d(window, cx)),
            )
        })
    }

    pub fn cover_cached(&self, path: &std::path::Path, cx: &App) -> bool {
        self.covers.read(cx).contains(path)
    }

    pub fn books_list_top(&self) -> gpui::ListOffset {
        self.lists.books_list.logical_scroll_top()
    }

    pub fn scroll_books_to(&self, top: gpui::ListOffset) {
        self.lists.books_list.scroll_to(top);
    }

    pub(crate) fn render_library(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let toolbar = self.render_library_toolbar(t, window, cx);
        let bar = self.render_filter_bar(t, window, cx);
        let chips = self.render_filter_chips(t, cx);
        let viewport = f32::from(window.viewport_size().width);
        let width = viewport - crate::window::sidebar_width(viewport) - 2. * BODY_PAD_X;
        let books = self.render_books(t, width, window, cx);
        let away = self.state.unreachable().then(|| {
            let (title, text) =
                ryn_view::library::unreachable_notice(&self.state.server.connection.name);
            // `.notice` aligns its items at the top: the button stands level with the
            // first line (`LibraryOffline.dc.html`).
            ui::notice_strong_of(t, ui::NoticeKind::Warn, Icon::Unreachable, &title, &text)
                .debug_selector(|| "offline-notice".into())
                .child(
                    ui::button("try-again", Kind::Normal)
                        .size(Size::Small)
                        .label(text!("library-try-again"))
                        .build(t)
                        .debug_selector(|| "try-again".into())
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.try_again(cx))),
                )
        });
        let importing = self.render_import_notice(t, cx);
        let covers = self.render_covers_notice(t, cx);
        let details = self.render_details_notice(t, cx);
        let selection_bar = self.render_selection_bar(t, cx);
        let selection_cleared = self.render_selection_cleared();
        let review_card = self.render_review_card(t, cx);
        let language_offer = self.render_language_offer(t, cx);
        self.page(t)
            .child(toolbar)
            .child(
                div()
                    .px(px(BODY_PAD_X))
                    .pt(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(if chips.is_some() { 16. } else { 20. }))
                    .debug_selector(|| "library-body".into())
                    .children(language_offer)
                    .children(away)
                    .children(importing)
                    .children(covers)
                    .children(details)
                    .children(review_card)
                    .child(bar)
                    .children(chips),
            )
            .child(books)
            .children(selection_bar)
            .children(selection_cleared)
            .into_any_element()
    }

    fn render_books(
        &mut self,
        t: &Theme,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let visible = self.state.visible_row_indices();
        let books = visible
            .as_ref()
            .map_or(self.state.library.rows.len(), |v| v.len());
        // While an import brings books, two empty tiles stand for the next ones
        // (`ImportProgress.dc.html`).
        let placeholders = self.state.library.import_placeholders();
        let count = books + placeholders;
        // The book of a page that Escape left takes the focus back, under the cursor: the
        // focus does not fall to the window (`docs/ui/accessibility.md`, "The robots").
        let asked = std::mem::take(&mut self.book.focus_books);
        if asked && books > 0 {
            window.focus(&self.focus.books);
        } else if books == 0 && (asked || self.focus.books.is_focused(window)) {
            self.focus_without_books(asked, window, cx);
        }
        if count == 0 {
            let text = self.state.empty_books_message();
            return div()
                .px(px(BODY_PAD_X))
                .pt(px(20.))
                .children(text.map(|text| ui::sm(t).child(text)))
                .into_any_element();
        }
        let min = if self.state.appearance.larger_covers {
            TILE_MIN_LARGE
        } else {
            TILE_MIN
        };
        let (columns, tile) = match self.state.library.layout {
            Layout::Grid => grid_columns(width, min),
            Layout::List => (1, width),
        };
        let lines = count.div_ceil(columns);
        let key = BooksListKey {
            layout: self.state.library.layout,
            columns,
            tile: tile.to_bits(),
            count,
            rows_version: self.state.library.rows_version,
            only_on_device: self.state.sync.only_on_device,
            only_offline: self.state.library.extras.only_offline,
            placeholders,
            theme: (t.dark, t.accent),
            appearance: (
                self.state.appearance.progress_under_covers,
                self.state.appearance.larger_covers,
            ),
        };
        let measured = self.lists.books_list_key == Some(key);
        if self.lists.books_list_key != Some(key) {
            // Keep the first book in view where it was.
            let top = self.lists.books_list.logical_scroll_top();
            let first_book = match self.lists.books_list_key {
                Some(old) => top.item_ix * old.columns,
                None => 0,
            };
            self.lists.books_list.reset(lines);
            let same_lines = self
                .lists
                .books_list_key
                .is_some_and(|old| old.columns == columns);
            self.lists.books_list.scroll_to(gpui::ListOffset {
                item_ix: first_book / columns,
                offset_in_item: if same_lines {
                    top.offset_in_item
                } else {
                    px(0.)
                },
            });
            self.lists.books_list_key = Some(key);
        }
        self.scroll_to_reveal(measured, window);
        if self.state.library.layout == Layout::List {
            self.measure_table(t, width, window, cx);
        }
        let view = cx.entity();
        self.desk.cursor_shown = self.cursor_book();
        self.desk.book_columns = columns;
        let said = self.said_selection(window, cx);
        if asked && books > 0 {
            // The book that takes the focus back is drawn, also a book far down the list (a
            // book just added from the reader): otherwise the focus falls to the window
            // (`docs/ui/accessibility.md`, "The robots").
            if let Some(line) = self.cursor_line(columns) {
                self.reveal_books_line(line);
            }
        } else if measured && !self.focus.books.is_focused(window) {
            self.cursor_to_drawn_book(columns);
        }
        let visible = visible.map(std::rc::Rc::new);
        let books = list(self.lists.books_list.clone(), move |line, window, cx| {
            let visible = visible.clone();
            view.update(cx, |this, cx| {
                let t = theme::active(cx);
                let from = line * columns;
                let to = (from + columns).min(books);
                let indices: Vec<usize> = match &visible {
                    Some(v) if from < to => v[from..to].to_vec(),
                    None if from < to => (from..to).collect(),
                    _ => Vec::new(),
                };
                let empty = (from + columns).min(count) - from.max(books).min(from + columns);
                let places = BookPlaces {
                    first: from,
                    total: books,
                };
                this.render_books_line(
                    t,
                    &indices,
                    places,
                    empty,
                    tile,
                    line + 1 == lines,
                    said,
                    window,
                    cx,
                )
            })
        })
        .flex_1()
        .min_h_0()
        // `.body`: 16 px under the row of controls in the table, under the chips, and
        // under the line of a search (`LibrarySearch.dc.html`).
        .pt(px(
            if self.state.library.layout == Layout::List
                || !self.state.library.filter_chips().is_empty()
                || self.state.library.query.filter.text.is_some()
            {
                16.
            } else {
                20.
            },
        ))
        // The room under the books: while the selection bar shows, the last row scrolls
        // clear of the whole bar (`crate::many::bar`).
        .pb(px(if self.state.selection_bar_count().is_some() {
            self.many.bar.books_bottom()
        } else {
            crate::many::bar::BOOKS_BOTTOM
        }))
        .into_any_element();
        // The arrow keys move the cursor of the books. ⌘E edits the book under the cursor:
        // the item "Edit details…" of its menu says so (`docs/ui/accessibility.md`, "The
        // robots").
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            // What the menu of a book over the library changed: a shelf, a status, a rating.
            .children(self.book_said(Screen::Library))
            .on_key_down(cx.listener(Self::books_key))
            .on_action(
                cx.listener(|this, _: &crate::window::EditDetails, window, cx| {
                    this.edit_cursor_book(window, cx)
                }),
            )
            .child(books)
            .into_any_element()
    }

    /// The book under the cursor while the books have the focus, and whether it was
    /// selected when the focus came to it. A change of only its selection keeps its
    /// description: the live count of the selection ("2 books selected") says the change,
    /// and a new description makes Orca read the whole description again
    /// (`docs/ui/accessibility.md`, "The robots"). The book says "selected" when the focus
    /// comes to it again. The window keeps the book while the books show
    /// (`Window::use_keyed_state`).
    fn said_selection(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<(BookId, bool)> {
        let kept =
            window.use_keyed_state("books-said-selection", cx, |_, _| None::<(BookId, bool)>);
        let now = match self.desk.cursor_shown {
            Some(book) if self.focus.books.is_focused(window) => match *kept.read(cx) {
                Some((said, then)) if said == book => Some((said, then)),
                _ => {
                    let rows = self.state.visible_rows();
                    let selected = rows
                        .iter()
                        .find(|row| row.id == book)
                        .is_some_and(|row| self.state.row_selected(row));
                    Some((book, selected))
                }
            },
            _ => None,
        };
        if *kept.read(cx) != now {
            kept.update(cx, |kept, _| *kept = now);
        }
        now
    }

    /// No book shows, and the books should take the focus (`asked`), or have it: the book
    /// that should take it back left the list (it left the status tab, or no longer matches
    /// the search). The focus goes to the search field while a search is on, else to the
    /// chosen status tab, which says that it counts no book. Otherwise the focus falls to
    /// the window, and Orca says only "Readwyn frame" (`docs/ui/accessibility.md`, "The
    /// robots"). While the rows do not answer the query yet, a request waits for them.
    fn focus_without_books(&mut self, asked: bool, window: &mut Window, cx: &mut Context<Self>) {
        let library = &self.state.library;
        let answered =
            library.loaded && library.rows_answer_search() && library.rows_answer_filters();
        if !answered {
            self.book.focus_books = asked;
            return;
        }
        if library.query.filter.text.is_some() || self.state.unreachable() {
            self.focus_search(window, cx);
        } else {
            window.focus(&self.focus.status_tabs);
        }
    }

    /// The line of the books that holds the book under the cursor, with `columns` books in
    /// a line.
    fn cursor_line(&self, columns: usize) -> Option<usize> {
        let book = self.desk.cursor_shown?;
        let index = self
            .state
            .visible_rows()
            .iter()
            .position(|row| row.id == book)?;
        Some(index / columns.max(1))
    }

    /// Scrolls the books so that `line` shows whole. A line far from the view has no height
    /// yet: `ListState::scroll_to_reveal_item` measures it as empty and puts the view past
    /// the end of the books, so that the line is not drawn and the focus of the books falls
    /// to the window (`docs/ui/accessibility.md`, "The robots"). Such a line goes to the top
    /// of the view, as a dropped book does (`scroll_to_reveal`).
    pub(crate) fn reveal_books_line(&self, line: usize) {
        let list = &self.lists.books_list;
        let view = list.viewport_bounds();
        match list.bounds_for_item(line) {
            Some(bounds) if bounds.top() >= view.top() && bounds.bottom() <= view.bottom() => {}
            Some(_) => list.scroll_to_reveal_item(line),
            None => list.scroll_to(gpui::ListOffset {
                item_ix: line,
                offset_in_item: px(0.),
            }),
        }
    }

    /// The books do not have the focus, and the book under the cursor is not drawn: the
    /// cursor goes to the first book of the top line of the view. Only the tile of the
    /// cursor is the tab stop of the books, so otherwise the books have no tab stop at all
    /// (`docs/ui/accessibility.md`, "The robots").
    fn cursor_to_drawn_book(&mut self, columns: usize) {
        let Some(line) = self.cursor_line(columns) else {
            return;
        };
        let list = &self.lists.books_list;
        let view = list.viewport_bounds();
        let drawn = list
            .bounds_for_item(line)
            .is_some_and(|bounds| bounds.bottom() > view.top() && bounds.top() < view.bottom());
        if drawn {
            return;
        }
        let top = list.logical_scroll_top().item_ix;
        let Some(book) = self
            .state
            .visible_rows()
            .get(top * columns.max(1))
            .map(|row| row.id)
        else {
            return;
        };
        self.desk.book_cursor = Some(book);
        self.desk.cursor_shown = Some(book);
    }

    /// Shows only the books available offline, or all books (`LibraryOffline.dc.html`).
    pub(crate) fn set_only_offline(&mut self, only: bool, cx: &mut Context<Self>) {
        if self.state.set_only_offline(only) {
            self.refresh(cx);
        }
        cx.notify();
    }

    /// The notice of an import into this library (`ImportProgress.dc.html`): the books
    /// done, the current book and its step, the bar, and "Stop import".
    fn render_import_notice(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let Some(job) = ryn_view::library::running_import(
            &self.state.library.extras.jobs,
            self.state.library.current.as_ref(),
        ) else {
            return self.render_import_done(t, cx);
        };
        let id = job.id;
        Some(
            job_notice::running(
                t,
                job_notice::Running {
                    glyph: Icon::Import,
                    headline: ryn_view::library::import_headline(job),
                    now: ryn_view::library::import_now(job).map(|now| format!("· {now}")),
                    percent: job.percent.into(),
                    note: ryn_view::library::import_note(job).into(),
                    stop: ("stop-import", text!("library-stop-import")),
                },
                self.state
                    .is_admin()
                    .then(|| cx.listener(move |this, _: &ClickEvent, _, cx| this.stop_job(id, cx))),
            )
            .debug_selector(|| "import-notice".into()),
        )
    }

    /// The notice of an import that ended into this library (`ImportDone.dc.html`): what
    /// came in, the first problems, and a button that closes it. It stays until the user
    /// closes it.
    pub(super) fn render_import_done(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let done = self.state.library.extras.import_done.as_ref()?;
        if self.state.library.current.as_ref() != Some(&done.library) {
            return None;
        }
        let colors = &t.colors;
        let muted = |line: &String| ui::sm(t).text_color(c(colors.ink_2)).child(line.clone());
        let follow_up = done.follow_up.as_ref();
        let buttons = follow_up.and_then(|f| self.import_done_buttons(t, f, cx));
        let lines = job_notice::text_column(4.)
            .a11y(gpui::A11y::new(gpui::Role::Status).live(gpui::Live::Polite))
            .child(
                div()
                    .font_weight(FontWeight(600.))
                    .child(done.headline.clone()),
            )
            .children(done.problems.clone().map(|p| ui::sm(t).child(p)))
            .children(done.warnings.iter().map(muted))
            .children(done.more.as_ref().map(muted));
        let shell = if follow_up.is_some_and(|f| f.warn) {
            job_notice::warning_shell(t, Icon::Alert)
        } else {
            job_notice::shell(t, Icon::Check)
        };
        Some(
            shell
                .debug_selector(|| "import-done".into())
                .child(job_notice::text_column(12.).child(lines).children(buttons))
                .child(
                    ui::button("import-done-dismiss", Kind::Ghost)
                        .size(Size::Small)
                        .icon(Icon::Close)
                        .icon_px(14.)
                        .tooltip(text!("ui-job-dismiss"))
                        .build(t)
                        .debug_selector(|| "import-done-dismiss".into())
                        .flex_none()
                        .text_color(c(colors.icon))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.state.library.extras.import_done = None;
                            cx.notify();
                        })),
                ),
        )
    }

    /// The buttons of the notice of an import from an e-reader (`ImportDeviceDone.dc.html`):
    /// the new books, and the sync that brings their reading data while the e-reader is
    /// connected.
    fn import_done_buttons(
        &self,
        t: &Theme,
        follow_up: &ryn_view::library::ImportFollowUp,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let show = (!follow_up.books.is_empty()).then(|| {
            ui::button("import-show", Kind::Normal)
                .size(Size::Small)
                .label(text!("import-device-show"))
                .build(t)
                .debug_selector(|| "import-show".into())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.show_imported_books(cx)))
        });
        let bring = self.state.import_sync_offer().map(|_| {
            ui::button("import-bring", Kind::Normal)
                .size(Size::Small)
                .label(text!("import-device-bring"))
                .build(t)
                .debug_selector(|| "import-bring".into())
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.bring_import_data(window, cx)
                }))
        });
        (show.is_some() || bring.is_some()).then(|| {
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .children(show)
                .children(bring)
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn render_books_line(
        &self,
        t: &Theme,
        indices: &[usize],
        places: BookPlaces,
        placeholders: usize,
        tile: f32,
        last: bool,
        said: Option<(BookId, bool)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // The marks of the books and the first device (`LibraryOnDevice.dc.html`).
        let marks = self.state.sync.device_marks();
        let line = div().px(px(BODY_PAD_X));
        match self.state.library.layout {
            Layout::Grid => {
                // A tile is an item of the `.grid` of the boards: it stretches to the height
                // of its row, so the wash of a picked tile (`.tile.pick`) ends where the
                // tallest tile of the row ends (`LibrarySelect.dc.html`). The tiles align at
                // the top: their children do not grow.
                let mut tiles = div().flex().gap(px(COLUMN_GAP));
                let columns = self.desk.book_columns.max(1);
                for (k, &i) in indices.iter().enumerate() {
                    let row = &self.state.library.rows[i];
                    let place = (places.first + k + 1, places.total);
                    // A series tile is a book of the cursor too: it names its series, says
                    // that it is a series, and its place. Without a node of its own, Orca
                    // makes its name from its drawn texts (`docs/ui/accessibility.md`, "The
                    // robots").
                    let drawn = self
                        .render_tile(t, row, tile, marks.as_ref(), window, cx)
                        .a11y(book_a11y(row, &self.state, place, said));
                    // The Menu key opened "More actions" of this book over the grid: 8 px
                    // right of the cover and 12 px under its top, or at the left of the
                    // tile if the menu has no room at its right (`LibraryBookMenuKey.dc.html`).
                    let room = columns.saturating_sub(k + 1) as f32 * (tile + COLUMN_GAP)
                        + BODY_PAD_X
                        - 8.;
                    let at_left = room < MENU_WIDTH && k > 0;
                    tiles = tiles.child(self.with_book_menu(
                        t,
                        drawn,
                        row.id,
                        tile + 8.,
                        12.,
                        at_left,
                        cx,
                    ));
                }
                for n in 0..placeholders {
                    tiles = tiles.child(placeholder_tile(t, tile, n));
                }
                line.when(!last, |d| d.pb(px(ROW_GAP)))
                    .child(tiles)
                    .into_any_element()
            }
            Layout::List => {
                let first = indices.first().is_some_and(|&i| {
                    self.state
                        .visible_row_indices()
                        .map_or(i == 0, |v| v.first() == Some(&i))
                });
                line.when(first, |d| {
                    d.child(self.render_table_head(t, marks.as_ref(), cx))
                })
                .children(indices.iter().enumerate().map(|(k, &i)| {
                    let row = &self.state.library.rows[i];
                    let place = (places.first + k + 1, places.total);
                    let drawn = self
                        .render_list_row(t, row, marks.as_ref(), window, cx)
                        .a11y(book_a11y(row, &self.state, place, said));
                    // The Menu key opened "More actions" of this book over the list:
                    // 236 px from the left of the table, from the middle of the row
                    // (`LibraryListBookMenu.dc.html`).
                    self.with_book_menu(t, drawn, row.id, LIST_MENU_LEFT, 20., false, cx)
                }))
                .into_any_element()
            }
        }
    }

    /// A tile (`.tile`): the cover, the reading-status strip, the title on up to two lines,
    /// and the first author.
    fn render_tile(
        &self,
        t: &Theme,
        row: &BookRow,
        width: f32,
        marks: Option<&DeviceMarks>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if let Some(group) = &row.series_group {
            // A series tile keeps its whole-pixel width; the rest of the column stays empty.
            let whole = width.floor();
            return self
                .render_series_tile(t, row, group, whole, cx)
                .mr(px(width - whole));
        }
        let id = row.id;
        let colors = &t.colors;
        let author = ryn_view::library::tile_authors(row);
        let kept = self.state.book_kept(id);
        let away = self.state.book_away(id);
        // GPUI measures a cut line in the first face of the family, so a line in a
        // script that the face lacks (Tamil) gets cut although it fits. The shaped line
        // has the fallback face: cut only a line that does not fit.
        let author_fits = ui::fits(window, &author, t.text.body.family, 12., 400., width);
        let group: SharedString = format!("tile-{}", id.0).into();
        // A book of the last add keeps an accent ring (`.tile.new .cover`). Under the
        // pointer, the cover rises 3 px and has a ring in `ctrl-line` (`.tile:hover
        // .cover`); a new book keeps its accent ring and rises too. The rise moves the
        // layout, so it follows the hovered book of the window, not a hover style
        // (`docs/ui/gpui.md`, "Hover colours of text": a hover style reaches only the paint).
        let new = self.state.row_is_new(row);
        let hovered = self.desk.hovered_book == Some(id);
        let ring = if new {
            Some(colors.accent)
        } else if hovered {
            Some(colors.ctrl_line)
        } else {
            None
        };
        let strip = self.state.appearance.progress_under_covers;
        // A selected book (`.tile.pick`) sits on `sel`, 8 px around the tile, with a
        // check at the corner of the cover (`.pk`).
        let cursor = self.desk.cursor_shown == Some(id);
        let cursor_ring = cursor && window.focus_visible() && self.focus.books.is_focused(window);
        let spoken = ryn_view::library::book_name(&row.title, row);
        let picked = self.state.selection.contains(id);
        // With the contents of a device, a book on it has the mark of the device, and a book
        // that is not on it has the send button under the pointer or the keyboard focus
        // (`LibraryOnDevice.dc.html`).
        let on_device = marks.is_some() && self.state.sync.on_device(id);
        let send = marks
            .filter(|_| !on_device && self.send_shown(id, window))
            .map(|m| {
                // The button says where the book goes: a longer label ("An Kobo senden")
                // wraps to a second line, and the button grows up over the cover. A label
                // that needs more lines (a narrow tile) says "Send".
                let room = width - SEND_CHROME;
                let label = if send_label_fits(window, t, &m.send_label, room) {
                    m.send_label.as_str()
                } else {
                    text!("library-send-short")
                };
                self.send_over_cover(t, id, label, cx)
            });
        let badge = marks
            .filter(|_| on_device)
            .map(|m| device_badge(t, id, &m.on_label));
        div()
            .id(("tile", id.0 as usize))
            .a11y(gpui::A11y::labeled(gpui::Role::Button, spoken).selected(picked))
            .when(cursor, |d| d.track_focus(&self.focus.books))
            .when(!cursor, |d| d.no_tab())
            .on_hover(cx.listener(move |this, on: &bool, _, cx| this.hover_book(id, *on, cx)))
            .when(marks.is_some() && cursor, |d| {
                d.on_focus_within(
                    cx.listener(move |this, on: &bool, _, cx| this.focus_book(id, *on, cx)),
                )
            })
            // The ring of the cursor goes around the cover (`FocusRing.dc.html`).
            .focus_visible(|s| s)
            .debug_selector(move || format!("tile {}", id.0))
            .group(group)
            .relative()
            .w(px(width))
            .flex_none()
            .flex()
            .flex_col()
            .min_w_0()
            .cursor_pointer()
            .when(picked, |d| {
                d.child(
                    div()
                        .absolute()
                        .top(px(-8.))
                        .left(px(-8.))
                        .right(px(-8.))
                        .bottom(px(-8.))
                        .rounded(px(12.))
                        .bg(c(colors.sel)),
                )
            })
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                if !control_click(event.modifiers()) {
                    this.click_library_book(id, event.modifiers(), cx)
                }
            }))
            // A right click, or a Control-click on a Mac, opens the menu of the book at the
            // pointer (`LibraryBookMenu.dc.html`); ⌃Return opens "More actions" at the tile.
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    this.book_menu_at(id, event.position, cx)
                }),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    if control_click(event.modifiers) {
                        this.book_menu_at(id, event.position, cx)
                    }
                }),
            )
            .children(
                self.library_menu_at_book(t, id, cx)
                    .map(|spot| spot.top(px(MENU_AT_TILE)).left(px(MENU_AT_TILE))),
            )
            .child(
                div()
                    .debug_selector(move || format!("tile-cover {}", id.0))
                    .relative()
                    .rounded(px(t.shape.cover))
                    .when(hovered, |d| d.top(px(-3.)))
                    // A cover file that is gone or broken still shows the title and the
                    // author, as a book without a cover does.
                    .child(ui::cover_in_titled(
                        t,
                        row.thumb_path.as_ref(),
                        width,
                        &self.covers,
                        &row.title,
                        &author,
                    ))
                    .when(row.thumb_path.is_none(), |d| {
                        d.child(ui::blank_cover_words(t, width, &row.title, &author))
                    })
                    .children(ring.into_iter().flat_map(|color| ui::cover_rings(t, color)))
                    .children(self.tile_rings(t, id))
                    .children(badge)
                    .children(send)
                    .when(cursor_ring, |d| d.child(ui::focus_ring(t, t.shape.cover))),
            )
            .when(strip, |d| {
                let strip = cover_strip(t, id, row.cover_strip());
                d.child(shape_strip(t, id, strip, row.status, row.percent_read))
            })
            .child(
                div()
                    .debug_selector(move || format!("tile-title {}", id.0))
                    .mt(px(10.))
                    .w(px(width))
                    .text_size(px(13.))
                    .line_height(px(17.))
                    .font_weight(FontWeight(500.))
                    // Two lines at most; a longer title ends with "…" (`fit_text` measures
                    // as the line draws, also in a complex script).
                    // A kept book: the icon is inline before the first line, and the
                    // second line starts at the left edge (`.tile .ofl`,
                    // `LibraryOffline.dc.html`).
                    .when(kept, |d| {
                        d.child(
                            div()
                                .relative()
                                .child(
                                    div().absolute().left_0().top(px(KEPT_ICON_TOP)).child(icon(
                                        Icon::Download,
                                        12.,
                                        c(colors.accent_ink),
                                    )),
                                )
                                .child(crate::fit::fit_text(row.title.clone(), 2).indent(12. + 4.)),
                        )
                    })
                    .when(!kept, |d| {
                        d.child(crate::fit::fit_text(row.title.clone(), 2))
                    }),
            )
            .child(
                div()
                    .w(px(width))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(c(colors.ink_2))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .when(!author_fits, |d| d.text_ellipsis())
                    .child(author),
            )
            .when(picked, |d| d.child(pick_badge(t)))
            // The last child: the wash lies over the whole tile (`.tile.away`).
            .when(away, |d| d.child(ui::away_wash(t)))
    }

    /// The header of the table (`.tbl th`): the sorted column is `ink`, 600, with its
    /// arrow. A click on a column sorts by it. The columns have the widths that
    /// `measure_table` measured.
    fn render_table_head(
        &self,
        t: &Theme,
        marks: Option<&DeviceMarks>,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = &t.colors;
        let query = &self.state.library.query;
        let cell = |id: &'static str, label: &str, key: Option<SortKey>, width: Option<f32>| {
            let (text, on) = head_text(query, label, key);
            let mut d = div()
                .id(id)
                .debug_selector(move || id.to_owned())
                .px(px(CELL_PAD_X))
                .py(px(8.))
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight(if on { 600. } else { 500. }))
                .text_color(c(if on { colors.ink } else { colors.ink_2 }))
                // A header wider than its column wraps between its words
                // (`widest_head_part`).
                .child(text);
            d = match width {
                Some(w) => d.w(px(w)).flex_none(),
                None => d.flex_1().min_w_0(),
            };
            if let Some(key) = key {
                // A screen reader hears the column without its arrow, and the order of the
                // column that sorts.
                let a11y = gpui::A11y::labeled(gpui::Role::Button, label.to_owned());
                let a11y = if on {
                    let (descending, ascending) = state::sort_directions(key);
                    let order = if query.descending {
                        descending
                    } else {
                        ascending
                    };
                    a11y.description(text!("library-column-sorted", order = order))
                } else {
                    a11y
                };
                d = d.a11y(a11y).cursor_pointer().on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.choose_sort(key, cx)),
                );
            }
            d
        };
        let head = div()
            .debug_selector(|| "list-head".into())
            .flex()
            .border_b_1()
            .border_color(c(colors.line))
            .child(cell(
                "th-title",
                text!("library-column-title"),
                Some(SortKey::Title),
                None,
            ))
            .when_some(marks, |d, marks| {
                d.child(cell(
                    "th-device",
                    &marks.column,
                    None,
                    Some(self.device_column()),
                ))
            });
        let rest = self.table_rest(marks.is_some());
        let by_author = query.sort == SortKey::Author;
        head.children(
            table_columns(by_author)
                .into_iter()
                .zip(rest.iter().copied())
                .map(|(column, width)| {
                    let (id, label, key) = column.head();
                    cell(id, label, key, Some(width))
                }),
        )
    }

    /// The widths of the shown columns after the title and the column of the device.
    /// The width of the column of the device that the table measured: `DEVICE_COLUMN`, or
    /// wider for a send button with a longer label.
    pub(super) fn device_column(&self) -> f32 {
        self.desk
            .table
            .as_ref()
            .filter(|table| table.key.device)
            .and_then(|table| table.widths.get(1).copied())
            .unwrap_or(DEVICE_COLUMN)
    }

    /// The width of the column of the device: `DEVICE_COLUMN`, or the send button and the
    /// header of the column with their padding, if one of them is wider.
    fn device_column_width(&self, t: &Theme, window: &Window) -> f32 {
        let family = t.text.body.family;
        let send = SEND_IN_ROW_CHROME
            + ui::text_width(window, text!("library-send-short"), family, 12.5, 600.);
        let head = self.state.sync.device_marks().map_or(0., |marks| {
            ui::text_width(window, &marks.column, family, 12., 500.)
        });
        DEVICE_COLUMN.max(send.max(head).ceil() + 2. * CELL_PAD_X)
    }

    pub(super) fn table_rest(&self, device: bool) -> &[f32] {
        let skip = 1 + usize::from(device);
        self.desk
            .table
            .as_ref()
            .and_then(|table| table.widths.get(skip..))
            .unwrap_or(&[])
    }

    /// Measures the columns of the table of `width` px again if the rows, the sort, the
    /// device, the width, or the text changed. The boards lay out the table as a browser
    /// does (`ryn_view::library::table`): the room goes to the columns in proportion to the
    /// natural widths of their cells, so the longest title sets the title column.
    fn measure_table(&mut self, t: &Theme, width: f32, window: &Window, cx: &App) {
        let larger = crate::a11y::larger_text(cx).is_on();
        let shapes = crate::a11y::shapes(cx);
        let device = self.state.sync.device_marks().is_some();
        let query = &self.state.library.query;
        let by_author = query.sort == SortKey::Author;
        // The column of the device stays: the last columns go first.
        let device_width = self.device_column_width(t, window);
        let after_device = width - if device { device_width } else { 0. };
        let shown = if by_author {
            shown_columns(after_device, &AUTHOR_COLUMNS, larger)
        } else {
            shown_columns(after_device, &COLUMNS, larger)
        };
        let key = TableKey {
            list: self.lists.books_list_key,
            sort: query.sort,
            descending: query.descending,
            device,
            shown,
            shapes,
        };
        let naturals = match self.desk.table.take() {
            Some(table) if table.key == key => table.naturals,
            _ => self.table_naturals(t, device, shown, shapes, window),
        };
        let widths = table::widths(width, naturals.in_width(width));
        self.desk.table = Some(TableColumns {
            key,
            naturals,
            widths,
        });
    }

    /// The natural widths of the title, of the column of the device (`device`), and of the
    /// `shown` columns after them: the widths of their cells on one line, the header
    /// included, and the widths with the headers and the statuses wrapped.
    fn table_naturals(
        &self,
        t: &Theme,
        device: bool,
        shown: usize,
        shapes: bool,
        window: &Window,
    ) -> TableNaturals {
        let family = t.text.body.family;
        let body = CELL_SIZE;
        let query = &self.state.library.query;
        let by_author = query.sort == SortKey::Author;
        let now = ryn_api::Timestamp::now();
        let rows: Vec<&BookRow> = match self.state.visible_row_indices() {
            Some(v) => v
                .iter()
                .filter_map(|&i| self.state.library.rows.get(i))
                .collect(),
            None => self.state.library.rows.iter().collect(),
        };
        let texts = |text: &dyn Fn(&BookRow) -> Option<String>| -> Vec<String> {
            rows.iter().filter_map(|&row| text(row)).collect()
        };
        let widest = |texts: Vec<String>| ui::widest_text(window, texts, family, body, 400.);
        // The percents and the dates have tabular figures (`list_muted`).
        let widest_figures =
            |texts: Vec<String>| ui::widest_tabular(window, texts, family, body, 400.);
        // The widest word of `texts`: the least width of a cell that wraps.
        let widest_word = |texts: Vec<String>| {
            let mut texts = texts;
            texts.sort();
            texts.dedup();
            texts
                .iter()
                .map(|text| {
                    widest_head_part(text, |part| {
                        ui::text_width(window, part, family, body, 400.)
                    })
                })
                .fold(0., f32::max)
        };
        let head = |column: Option<TableColumn>| {
            let (label, key) = match column {
                Some(column) => {
                    let (_, label, key) = column.head();
                    (label, key)
                }
                None => (text!("library-column-title"), Some(SortKey::Title)),
            };
            // The header on one line, and its widest word: a header wraps between its
            // words (`render_table_head`).
            let (text, on) = head_text(query, label, key);
            let weight = if on { 600. } else { 500. };
            let width = |part: &str| ui::text_width(window, part, family, 12., weight);
            (width(&text), widest_head_part(&text, width))
        };

        // The title: the cover, the gap, and the wider of the title and its second line.
        let titles = ui::widest_text(
            window,
            texts(&|row| {
                Some(
                    row.series_group
                        .as_ref()
                        .map_or(row.title.clone(), |g| g.name.clone()),
                )
            }),
            family,
            body,
            500.,
        );
        let second_lines = ui::widest_text(
            window,
            texts(&|row| match &row.series_group {
                Some(group) => Some(ryn_view::library::series_tile_line(group)),
                None if by_author => None,
                None => row.authors.first().cloned(),
            }),
            family,
            12.,
            400.,
        );
        let title = TITLE_CHROME + titles.max(second_lines).min(TITLE_TEXT_MAX);
        let (title_head, title_part) = head(None);
        let mut whole = vec![Column::natural(title.max(title_head) + 2. * CELL_PAD_X)];
        let mut wrapped = vec![Column::natural(title.max(title_part) + 2. * CELL_PAD_X)];
        if device {
            let column = Column::fixed(self.device_column_width(t, window));
            whole.push(column);
            wrapped.push(column);
        }
        for column in table_columns(by_author).into_iter().take(shown) {
            // The least width of the cells of a column that wraps, without its padding.
            let mut least = None;
            let cells = match column {
                TableColumn::Author => widest(texts(&|row| row.authors.first().cloned())),
                TableColumn::Status => {
                    // The dot and its gap, or the shape and its gap
                    // (`LibraryShapes.dc.html`).
                    let mark = if shapes {
                        STATUS_SHAPE + STATUS_SHAPE_GAP
                    } else {
                        STATUS_DOT + STATUS_DOT_GAP
                    };
                    let statuses =
                        texts(&|row| row.status.map(|s| state::status_label(Some(s)).to_owned()));
                    let words = widest_word(statuses.clone());
                    let labels = widest(statuses);
                    if labels > 0. {
                        least = Some(mark + words);
                        mark + labels
                    } else {
                        0.
                    }
                }
                TableColumn::Progress => {
                    let mut bars = Vec::new();
                    let mut alone = Vec::new();
                    for row in &rows {
                        match ryn_view::library::list_cells(row).progress {
                            ProgressCell::Bar { text, .. } => bars.push(text),
                            ProgressCell::Text(text) => alone.push(text),
                        }
                    }
                    let bars = if bars.is_empty() {
                        0.
                    } else {
                        PROGRESS_BAR + widest_figures(bars)
                    };
                    bars.max(widest_figures(alone))
                }
                TableColumn::Rating => {
                    if rows
                        .iter()
                        .any(|row| ryn_view::library::list_cells(row).rating.is_some())
                    {
                        // Five stars with 1 px between them (`ui::stars_text`): the width
                        // that they draw, not the glyph ★ of a fallback font.
                        5. * STAR_SIZE + 4.
                    } else {
                        widest(vec!["–".to_owned()])
                    }
                }
                TableColumn::LastRead => {
                    widest_figures(texts(&|row| Some(state::short_date(row.last_read, now))))
                }
                TableColumn::Added => widest_figures(texts(&|row| {
                    Some(state::short_date(Some(row.date_added), now))
                })),
            };
            let (head, part) = head(Some(column));
            // A longer status wraps to a second line in the row.
            let wrapped_cells = match column {
                TableColumn::Status => cells.min(STATUS_MAX),
                _ => cells,
            };
            whole.push(Column::natural(cells.max(head) + 2. * CELL_PAD_X));
            let natural = wrapped_cells.max(part) + 2. * CELL_PAD_X;
            wrapped.push(match least {
                Some(least) => Column::shrinking(natural, least.max(part) + 2. * CELL_PAD_X),
                None => Column::natural(natural),
            });
        }
        TableNaturals { whole, wrapped }
    }
}

/// The place of the first book of a line of the grid or the list among the books shown,
/// from 0, and the count of the books shown.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BookPlaces {
    first: usize,
    total: usize,
}

/// The node of a book of the grid and of the list for a screen reader: its name with its
/// status, the facts that the name leaves out (the rating, the language, a comic), whether
/// it is selected, and its place among the items shown, "position 3 of 21". The books are
/// one tab stop: the place tells that the arrow keys reach more (`docs/ui/accessibility.md`,
/// "The robots"). The tile and the row of a series name the series, and say that it is a
/// series.
///
/// The description also says "selected", a kept book, its audiobook, the place, and that
/// Return opens the page, and a row of the list its dates
/// (`ryn_view::library::book_item_description`): Orca 46 says neither the selected state
/// nor the place of a push button.
///
/// `said` is the book under the cursor while the books have the focus, and whether it was
/// selected when the focus came to it (`LibraryWindow::render_books`): its description
/// keeps that word while its selection changes. A new description of the focused book makes
/// Orca read all of it again after "2 books selected" (`docs/ui/accessibility.md`, "The
/// robots").
fn book_a11y(
    row: &BookRow,
    state: &ViewState,
    place: (usize, usize),
    said: Option<(BookId, bool)>,
) -> gpui::A11y {
    let series = row.series_group.as_ref();
    // A series says that it is a series in its name, without the status of one of its
    // books (`ryn_view::library::series_name`).
    let spoken = match series {
        Some(group) => ryn_view::library::series_name(&group.name, row),
        None => ryn_view::library::book_name(&row.title, row),
    };
    let selected = state.row_selected(row);
    let described = match said {
        Some((book, then)) if book == row.id => then,
        _ => selected,
    };
    let list = state.library.layout == Layout::List;
    // A kept book and its audiobook show in its description too, not only in its menu and
    // on its page (`docs/ui/accessibility.md`, "The robots"). The window knows the audiobook
    // of the selected book.
    let book = series.is_none().then_some(row.id);
    let item = ryn_view::library::BookItem {
        place,
        selected: described,
        series: series.is_some(),
        list_at: list.then(ryn_api::Timestamp::now),
        kept: book.is_some_and(|id| state.book_kept(id)),
        only_on: book.and_then(|id| state.book_only_on(id)),
        audiobook: book
            .and_then(|id| state.book.audiobook_of(id))
            .and_then(ryn_view::library::BookAudiobook::of),
    };
    gpui::A11y::labeled(gpui::Role::Button, spoken)
        .selected(selected)
        .position(place.0, place.1)
        .description(ryn_view::library::book_item_description(row, item))
}

impl LibraryWindow {
    /// The send button of a book that is not on the device shows under the pointer, and
    /// while the keyboard focus is in its tile or its row (`docs/ui/components.md`).
    pub(super) fn send_shown(&self, book: BookId, window: &Window) -> bool {
        self.desk.hovered_book == Some(book)
            || (self.desk.focused_book == Some(book) && window.focus_visible())
    }

    /// The pointer goes onto the tile or the row of `book` (`on`), or leaves it: also a
    /// book of the page of a series.
    pub(crate) fn hover_book(&mut self, book: BookId, on: bool, cx: &mut Context<Self>) {
        let now = if on {
            Some(book)
        } else if self.desk.hovered_book == Some(book) {
            None
        } else {
            self.desk.hovered_book
        };
        if now != self.desk.hovered_book {
            self.desk.hovered_book = now;
            cx.notify();
        }
    }

    /// The keyboard focus goes into the tile or the row of `book` (`on`), or leaves it.
    pub(super) fn focus_book(&mut self, book: BookId, on: bool, cx: &mut Context<Self>) {
        let now = if on {
            Some(book)
        } else if self.desk.focused_book == Some(book) {
            None
        } else {
            self.desk.focused_book
        };
        if now != self.desk.focused_book {
            self.desk.focused_book = now;
            cx.notify();
        }
    }

    /// Sends `book` from its tile or its row to the device (`LibraryOnDevice.dc.html`).
    /// The toast tells the result, and the contents of the device load again, so that the
    /// book gets the mark of the device.
    fn send_book(&mut self, book: BookId, cx: &mut Context<Self>) {
        let Some(target) = self.state.send_target(book) else {
            return;
        };
        self.call(
            Some(text!("book-copying-to-device")),
            cx,
            move |backend| ryn_view::book::actions::send_to_device(backend, &target),
            |view, report, cx| {
                view.state.apply_send_to_device(report);
                view.load_device_contents(cx);
            },
        );
    }

    /// The send button over the foot of the cover (`.cover .send`): 8 px in from the
    /// sides and the bottom of the cover. It sends as "Send to device" does.
    fn send_over_cover(&self, t: &Theme, book: BookId, label: &str, cx: &mut Context<Self>) -> Div {
        div()
            .absolute()
            .left(px(8.))
            .right(px(8.))
            .bottom(px(8.))
            .flex()
            .child(
                ui::button(("tile-send", book.0 as usize), Kind::Primary)
                    .size(Size::Small)
                    .icon(Icon::Send)
                    .label(label.to_owned())
                    .full_width()
                    .build(t)
                    .debug_selector(move || format!("tile-send {}", book.0))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        this.send_book(book, cx)
                    })),
            )
    }

    /// The send button in the column of the device (`LibraryListOnDevice.dc.html`).
    pub(super) fn send_in_row(
        &self,
        t: &Theme,
        book: BookId,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        ui::button(("row-send", book.0 as usize), Kind::Normal)
            .size(Size::Small)
            .icon(Icon::Send)
            .label(text!("library-send-short"))
            .build(t)
            .debug_selector(move || format!("row-send {}", book.0))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.send_book(book, cx)
            }))
    }
}

/// The lines that the label of the send button over a cover may take.
const SEND_LINES: usize = 2;

/// True if `label` (12.5 px, the weight 600) fits a send button over a cover whose label
/// has `room`: on [`SEND_LINES`] lines at most, each word whole.
fn send_label_fits(window: &Window, t: &Theme, label: &str, room: f32) -> bool {
    let family = t.text.body.family;
    if ui::widest_word_width(window, label, family, 12.5, 600.) > room {
        return false;
    }
    let mut measure = |line: &str| ui::text_width(window, line, family, 12.5, 600.);
    let lines = crate::fit::fit_lines(label, room, SEND_LINES + 1, &mut measure);
    lines.len() <= SEND_LINES
}

/// The mark of a book on the device (`.cover .ondev`): a 22 px `panel` disc with the
/// `positive` device, 6 px in from the bottom right corner of the cover. Its tooltip and
/// its name say "On Kobo Clara 2E".
fn device_badge(t: &Theme, book: BookId, label: &str) -> Stateful<Div> {
    let colors = &t.colors;
    let tip: SharedString = label.to_owned().into();
    div()
        .id(("device-badge", book.0 as usize))
        .debug_selector(move || format!("device-badge {}", book.0))
        .a11y(gpui::A11y::labeled(gpui::Role::Image, label.to_owned()))
        .tooltip(move |_, cx| cx.new(|_| ui::Tooltip(tip.clone())).into())
        .absolute()
        .right(px(6.))
        .bottom(px(6.))
        .size(px(22.))
        .rounded_full()
        .bg(c(colors.panel))
        .shadow(theme::shadows(t.shadow.ctrl))
        .flex()
        .items_center()
        .justify_center()
        .child(icon(Icon::Device, 12., c(colors.positive)))
}

/// The check of a selected tile (`.pk`): a 22 px `accent` disc with an `on-accent`
/// check, in a 2 px ring of `win`, 7 px out from the corner of the cover.
pub(crate) fn pick_badge(t: &Theme) -> Div {
    let colors = &t.colors;
    div()
        .debug_selector(|| "pick-badge".into())
        .absolute()
        .top(px(-9.))
        .right(px(-9.))
        .size(px(26.))
        .rounded_full()
        .bg(c(colors.win))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .size(px(22.))
                .rounded_full()
                .bg(c(colors.accent))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::Check, 12., c(colors.on_accent))),
        )
}

/// The strip under a cover (`.tile .bar`): 10 px under the cover and 4 px high. The fill
/// or the dot of book `id` carries the debug selector `tile-strip-fill`.
fn cover_strip(t: &Theme, id: BookId, strip: CoverStrip) -> Div {
    let colors = &t.colors;
    let slot = div()
        .debug_selector(move || format!("tile-strip {}", id.0))
        .mt(px(10.))
        .h(px(4.))
        .rounded(px(2.));
    let mark = || div().debug_selector(move || format!("tile-strip-fill {}", id.0));
    let length = |fill| match fill {
        StripFill::Percent(percent) => gpui::relative((percent / 100.).clamp(0., 1.)),
        StripFill::Stub => px(STRIP_STUB).into(),
    };
    let (width, color) = match strip {
        CoverStrip::Blank => return slot,
        CoverStrip::Track => return slot.bg(c(colors.line)),
        CoverStrip::NextDot => {
            return slot.relative().bg(c(colors.line)).child(
                mark()
                    .absolute()
                    .left_0()
                    .top(px(-2.))
                    .size(px(8.))
                    .rounded_full()
                    .bg(c(colors.accent_line)),
            );
        }
        CoverStrip::Reading(fill) => (length(fill), colors.accent_line),
        CoverStrip::Finished => (gpui::relative(1.), colors.positive),
        CoverStrip::Stopped(fill) => (length(fill), colors.negative),
    };
    slot.bg(c(colors.line))
        .overflow_hidden()
        .child(mark().h_full().w(width).rounded(px(2.)).bg(c(color)))
}

/// The widths of the title bars of the empty tiles of an import, as parts of the tile, in
/// turn: `width: 70%` and `width: 60%` of `ImportProgress.dc.html`.
const PLACEHOLDER_BARS: [f32; 2] = [0.7, 0.6];

/// Empty tile `n` of an import (`ImportProgress.dc.html`): a cover in `well` and the bar of
/// its title, whose width changes from tile to tile.
fn placeholder_tile(t: &Theme, width: f32, n: usize) -> Div {
    let bar = PLACEHOLDER_BARS[n % PLACEHOLDER_BARS.len()];
    div()
        .debug_selector(|| "placeholder-tile".into())
        .w(px(width))
        .flex_none()
        .flex()
        .flex_col()
        .child(
            div()
                .w(px(width))
                .h(px(width * 1.5))
                .rounded(px(t.shape.cover))
                .bg(c(t.colors.well)),
        )
        .child(
            div()
                .debug_selector(move || format!("placeholder-bar {n}"))
                .mt(px(10.))
                .w(px(width * bar))
                .h(px(17.))
                .rounded(px(4.))
                .bg(c(t.colors.well)),
        )
}

#[cfg(test)]
#[path = "grid_tests.rs"]
mod tests;

/// The row of the strip under a cover (`.sbar`, `LibraryShapes.dc.html`): for every
/// user, whatever "Shapes, not only colours" says, the shape of the reading status at
/// the right end of the strip, 6 px after it, and the percent for Reading and Did not
/// finish. The row is 12 px high. A book without a status has the strip alone, in a row of
/// the same height, so that the titles of a row align.
fn shape_strip(
    t: &Theme,
    id: BookId,
    strip: Div,
    status: Option<ReadingStatus>,
    percent: Option<f32>,
) -> Div {
    let shown = matches!(
        status,
        Some(ReadingStatus::CurrentlyReading | ReadingStatus::DidNotFinish)
    );
    let percent = shown.then(|| {
        div()
            .flex_none()
            .text_size(px(11.5))
            .line_height(px(12.))
            .text_color(c(t.colors.ink_2))
            .tnum()
            .child(ryn_view::format::whole_percent(percent))
    });
    div()
        .mt(px(10.))
        .h(px(12.))
        .flex()
        .items_center()
        .gap(px(6.))
        .child(strip.mt(px(0.)).flex_1())
        .children(status.map(|status| {
            ui::status_shape(t, status).debug_selector(move || format!("tile-shape {}", id.0))
        }))
        .children(percent)
}
