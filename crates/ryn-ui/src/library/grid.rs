use gpui::list;
use ryn_api::{BookRow, CoverStrip, GuestSees, StripFill};
use ryn_text::text;
use ryn_view::library::ProgressCell;
use ryn_view::library::device::DeviceMarks;
use ryn_view::library::table::{self, Column};

use crate::library::book_menu::control_click;
use crate::window::prelude::*;

const KEPT_ICON_TOP: f32 = 2.;
const KEPT_INDENT: f32 = 12. + 4.;
const STRIP_STUB: f32 = 8.;
pub(crate) const COLUMN_GAP: f32 = 24.0;
pub(crate) const ROW_GAP: f32 = 28.0;
pub(crate) const TILE_MIN: f32 = 136.0;
pub(crate) const TILE_MIN_LARGE: f32 = 176.0;
pub(crate) const BODY_PAD_X: f32 = 28.0;
const MENU_WIDTH: f32 = 280.0;
const LIST_MENU_LEFT: f32 = 236.0;
pub(crate) const SEARCH_WIDTH: f32 = 300.0;
pub(crate) const SEARCH_WIDTH_FOCUSED: f32 = 360.0;
pub(crate) const OVERDRAW: f32 = 300.0;
/// The room that Larger text needs before it drops a column. The drawn widths come from
/// `measure_table`.
const COLUMNS: [(TableColumn, f32); 5] = [
    (TableColumn::Status, 140.),
    (TableColumn::Progress, 140.),
    (TableColumn::Rating, 96.),
    (TableColumn::LastRead, 110.),
    (TableColumn::Added, 110.),
];
const DEVICE_COLUMN: f32 = 96.;
const SEND_IN_ROW_CHROME: f32 = 2. * 10. + 13. + 7. + 2.;
const MENU_AT_TILE: f32 = 12.;
pub(super) const MENU_AT_ROW: f32 = 52.;
const SEND_CHROME: f32 = 2. * 8. + 2. * 10. + 13. + 7. + 2.;
const AUTHOR_COLUMNS: [(TableColumn, f32); 5] = [
    (TableColumn::Author, 180.),
    (TableColumn::Status, 112.),
    (TableColumn::Progress, 144.),
    (TableColumn::Rating, 104.),
    (TableColumn::LastRead, 92.),
];
const TITLE_MIN: f32 = 160.0;
pub(super) const CELL_PAD_X: f32 = 10.;
pub(super) const CELL_SIZE: f32 = 13.;
pub(super) const CELL_LINE: f32 = 20.;
const TITLE_CHROME: f32 = 30. + 12.;
const TITLE_TEXT_MAX: f32 = 260.;
const PROGRESS_BAR: f32 = 80. + 8.;
pub(super) const STAR_SIZE: f32 = 13.;
const STATUS_DOT: f32 = 7.;
pub(super) const STATUS_DOT_GAP: f32 = 6.;
const STATUS_SHAPE: f32 = 12.;
pub(super) const STATUS_SHAPE_GAP: f32 = 7.;
const STATUS_MAX: f32 = 140. - 2. * CELL_PAD_X;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TableColumns {
    key: TableKey,
    naturals: TableNaturals,
    widths: Vec<f32>,
}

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

#[derive(Debug, Clone, Copy, PartialEq)]
struct TableKey {
    list: Option<BooksListKey>,
    sort: SortKey,
    descending: bool,
    device: bool,
    shown: usize,
    shapes: bool,
    kept: bool,
    sees: GuestSees,
}

/// `sort`: the order, and true for descending.
fn head_text(sort: (SortKey, bool), label: &str, key: Option<SortKey>) -> (String, bool) {
    let on = key == Some(sort.0);
    if on {
        let arrow = if sort.1 { "↓" } else { "↑" };
        (format!("{label}\u{a0}{arrow}"), true)
    } else {
        (label.to_owned(), false)
    }
}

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

    fn shows(self, sees: GuestSees) -> bool {
        match self {
            TableColumn::Status => sees.status,
            TableColumn::Progress | TableColumn::LastRead => sees.progress,
            TableColumn::Rating => sees.rating,
            TableColumn::Author | TableColumn::Added => true,
        }
    }
}

pub(super) fn table_columns(
    by_author: bool,
    sees: GuestSees,
) -> impl Iterator<Item = (TableColumn, f32)> {
    let columns = if by_author { AUTHOR_COLUMNS } else { COLUMNS };
    columns
        .into_iter()
        .filter(move |(column, _)| column.shows(sees))
}

fn shown_columns(
    width: f32,
    columns: impl Iterator<Item = (TableColumn, f32)>,
    larger: bool,
) -> usize {
    if !larger {
        return columns.count();
    }
    let mut room = width - TITLE_MIN;
    let mut shown = 0;
    for (_, column) in columns {
        if room < column {
            break;
        }
        room -= column;
        shown += 1;
    }
    shown
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BooksListKey {
    layout: Layout,
    columns: usize,
    tile: u32,
    count: usize,
    rows_version: u64,
    rows_start: u64,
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

    fn same_list(self, other: BooksListKey) -> bool {
        self.rows_start == other.rows_start
            && self.only_on_device == other.only_on_device
            && self.only_offline == other.only_offline
    }
}

pub fn grid_columns(width: f32, min: f32) -> (usize, f32) {
    let columns = (((width + COLUMN_GAP) / (min + COLUMN_GAP)).floor() as usize).max(2);
    let tile = (width - COLUMN_GAP * (columns - 1) as f32) / columns as f32;
    (columns, tile)
}

impl LibraryWindow {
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
        let placeholders = self.state.library.import_placeholders();
        let count = books + placeholders;
        let asked = std::mem::take(&mut self.book.focus_books);
        if asked && books > 0 {
            window.focus(&self.focus.books);
            // The toolbar is drawn already, and the window ignores a refresh while it draws.
            window.on_next_frame(|window, _| window.refresh());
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
            rows_start: self.state.library.rows_start,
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
        let mut new_list = false;
        if !measured {
            let top = self.lists.books_list.logical_scroll_top();
            self.lists.books_list.reset(lines);
            match self.lists.books_list_key {
                Some(old) if old.same_list(key) => {
                    self.lists.books_list.scroll_to(gpui::ListOffset {
                        item_ix: top.item_ix * old.columns / columns,
                        offset_in_item: if old.columns == columns {
                            top.offset_in_item
                        } else {
                            px(0.)
                        },
                    });
                }
                _ => new_list = true,
            }
            self.lists.books_list_key = Some(key);
        }
        self.scroll_to_reveal(measured, window);
        if self.state.library.layout == Layout::List {
            self.measure_table(t, width, window, cx);
        }
        let view = cx.entity();
        if new_list {
            self.cursor_to_added_book();
        }
        self.desk.cursor_shown = self.cursor_book();
        self.desk.book_columns = columns;
        let said = self.said_selection(window, cx);
        let keeps_focus = new_list && self.focus.books.is_focused(window);
        if (asked || keeps_focus) && books > 0 {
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
        .pb(px(if self.state.selection_bar_count().is_some() {
            self.many.bar.books_bottom()
        } else {
            crate::many::bar::BOOKS_BOTTOM
        }))
        .into_any_element();
        div()
            .id("books-keys")
            // The arrow keys come here while the book with the focus is out of sight.
            .focusable()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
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

    /// The book with the focus, and whether it was selected when the focus came to it. A change of
    /// its selection keeps the description: a new description makes Orca read all of it again.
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

    /// Without a book, the focus would fall to the window, and Orca would say only "Readwyn frame".
    fn focus_without_books(&mut self, asked: bool, window: &mut Window, cx: &mut Context<Self>) {
        let library = &self.state.library;
        let answered =
            library.loaded && library.rows_answer_search() && library.rows_answer_filters();
        if !answered {
            self.book.focus_books = asked;
            return;
        }
        if library.query.filter.text.is_some()
            || self.state.unreachable()
            || !self.state.sees().status
        {
            self.focus_search(window, cx);
        } else {
            window.focus(&self.focus.status_tabs);
        }
    }

    fn cursor_to_added_book(&mut self) {
        let rows = self.state.visible_rows();
        if let Some(added) = rows.iter().find(|row| self.state.row_is_new(row)) {
            self.desk.book_cursor = Some(added.id);
        }
    }

    fn cursor_line(&self, columns: usize) -> Option<usize> {
        let book = self.desk.cursor_shown?;
        let index = self
            .state
            .visible_rows()
            .iter()
            .position(|row| row.id == book)?;
        Some(index / columns.max(1))
    }

    /// A line far from the view has no height yet: `ListState::scroll_to_reveal_item` measures it
    /// as empty and puts the view past the end of the books.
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

    /// Only the tile of the cursor is a tab stop: if it is not drawn, the books have no tab stop.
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

    pub(crate) fn set_only_offline(&mut self, only: bool, cx: &mut Context<Self>) {
        if self.state.set_only_offline(only) {
            self.refresh(cx);
        }
        cx.notify();
    }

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

    pub(super) fn render_import_done(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let done = self.state.import_done()?;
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
                            this.state.close_import_done();
                            cx.notify();
                        })),
                ),
        )
    }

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
        let marks = self.state.sync.device_marks();
        let line = div().px(px(BODY_PAD_X));
        match self.state.library.layout {
            Layout::Grid => {
                let mut tiles = div().flex().gap(px(COLUMN_GAP));
                let columns = self.desk.book_columns.max(1);
                for (k, &i) in indices.iter().enumerate() {
                    let row = &self.state.library.rows[i];
                    let place = (places.first + k + 1, places.total);
                    let drawn = self
                        .render_tile(t, row, tile, marks.as_ref(), window, cx)
                        .a11y(book_a11y(row, &self.state, place, said));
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
                    self.with_book_menu(t, drawn, row.id, LIST_MENU_LEFT, 20., false, cx)
                }))
                .into_any_element()
            }
        }
    }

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
        // GPUI measures a cut line in the first face of the family, so a Tamil line that fits would
        // be cut.
        let author_fits = ui::fits(window, &author, t.text.body.family, 12., 400., width);
        let group: SharedString = format!("tile-{}", id.0).into();
        // A hover style reaches only the paint, and the rise moves the layout: so it follows
        // `hovered_book`.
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
        let cursor = self.desk.cursor_shown == Some(id);
        let cursor_ring = cursor && window.focus_visible() && self.focus.books.is_focused(window);
        let spoken = ryn_view::library::book_name(&row.title, row, self.state.sees());
        let picked = self.state.selection.contains(id);
        let on_device = marks.is_some() && self.state.sync.on_device(id);
        let send = marks
            .filter(|_| !on_device && self.send_shown(id, window, cx))
            .map(|m| {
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
            // The ring of the cursor goes around the cover.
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
                    .children(ring.map(|color| ui::cover_rings(t, color)))
                    .children(self.tile_rings(t, row))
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
                    .when(kept, |d| {
                        let title = crate::fit::fit_text(row.title.clone(), 2);
                        d.child(kept_title(t, id, title, KEPT_ICON_TOP))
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
            // The last child: the wash lies over the whole tile.
            .when(away, |d| d.child(ui::away_wash(t)))
    }

    fn render_table_head(
        &self,
        t: &Theme,
        marks: Option<&DeviceMarks>,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = &t.colors;
        let sees = self.state.sees();
        let sort = self.state.shown_sort();
        let descending = self.state.library.query.descending;
        let cell = |id: &'static str, label: &str, key: Option<SortKey>, width: Option<f32>| {
            let key = key.filter(|key| sees.sorts(*key));
            let (text, on) = head_text((sort, descending), label, key);
            let mut d = div()
                .id(id)
                .debug_selector(move || id.to_owned())
                .px(px(CELL_PAD_X))
                .py(px(8.))
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight(if on { 600. } else { 500. }))
                .text_color(c(if on { colors.ink } else { colors.ink_2 }))
                .child(text);
            d = match width {
                Some(w) => d.w(px(w)).flex_none(),
                None => d.flex_1().min_w_0(),
            };
            if let Some(key) = key {
                let a11y = gpui::A11y::labeled(gpui::Role::Button, label.to_owned());
                let a11y = if on {
                    let (down, up) = state::sort_directions(key);
                    let order = if descending { down } else { up };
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
        let by_author = sort == SortKey::Author;
        head.children(
            table_columns(by_author, sees)
                .zip(rest.iter().copied())
                .map(|((column, _), width)| {
                    let (id, label, key) = column.head();
                    cell(id, label, key, Some(width))
                }),
        )
    }

    pub(super) fn device_column(&self) -> f32 {
        self.desk
            .table
            .as_ref()
            .filter(|table| table.key.device)
            .and_then(|table| table.widths.get(1).copied())
            .unwrap_or(DEVICE_COLUMN)
    }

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

    fn measure_table(&mut self, t: &Theme, width: f32, window: &Window, cx: &App) {
        let larger = crate::a11y::larger_text(cx).is_on();
        let shapes = crate::a11y::shapes(cx);
        let device = self.state.sync.device_marks().is_some();
        let sees = self.state.sees();
        let sort = self.state.shown_sort();
        let device_width = self.device_column_width(t, window);
        let after_device = width - if device { device_width } else { 0. };
        let columns = table_columns(sort == SortKey::Author, sees);
        let shown = shown_columns(after_device, columns, larger);
        let key = TableKey {
            list: self.lists.books_list_key,
            sort,
            descending: self.state.library.query.descending,
            device,
            shown,
            shapes,
            kept: self.state.server.connection.shows_another_mac()
                && !self.state.library.offline.is_empty(),
            sees,
        };
        let naturals = match self.desk.table.take() {
            Some(table) if table.key == key => table.naturals,
            _ => self.table_naturals(t, key, window),
        };
        let widths = table::widths(width, naturals.in_width(width));
        self.desk.table = Some(TableColumns {
            key,
            naturals,
            widths,
        });
    }

    fn table_naturals(&self, t: &Theme, key: TableKey, window: &Window) -> TableNaturals {
        let TableKey {
            sort,
            descending,
            device,
            shown,
            shapes,
            kept,
            sees,
            ..
        } = key;
        let family = t.text.body.family;
        let body = CELL_SIZE;
        let by_author = sort == SortKey::Author;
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
        let widest_figures =
            |texts: Vec<String>| ui::widest_tabular(window, texts, family, body, 400.);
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
            let (text, on) = head_text((sort, descending), label, key);
            let weight = if on { 600. } else { 500. };
            let width = |part: &str| ui::text_width(window, part, family, 12., weight);
            (width(&text), widest_head_part(&text, width))
        };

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
        let titles = titles + if kept { KEPT_INDENT } else { 0. };
        let title = TITLE_CHROME + titles.max(second_lines).min(TITLE_TEXT_MAX);
        let (title_head, title_part) = head(None);
        let mut whole = vec![Column::natural(title.max(title_head) + 2. * CELL_PAD_X)];
        let mut wrapped = vec![Column::natural(title.max(title_part) + 2. * CELL_PAD_X)];
        if device {
            let column = Column::fixed(self.device_column_width(t, window));
            whole.push(column);
            wrapped.push(column);
        }
        for (column, _) in table_columns(by_author, sees).take(shown) {
            let mut least = None;
            let cells = match column {
                TableColumn::Author => widest(texts(&|row| row.authors.first().cloned())),
                TableColumn::Status => {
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
                        // The stars have 1 px between them (`ui::stars_text`): the width that they
                        // draw, not the glyph of a fallback font.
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

#[derive(Debug, Clone, Copy)]
pub(crate) struct BookPlaces {
    first: usize,
    total: usize,
}

/// The description says the selection and the place too: Orca 46 says neither for a push button.
fn book_a11y(
    row: &BookRow,
    state: &ViewState,
    place: (usize, usize),
    said: Option<(BookId, bool)>,
) -> gpui::A11y {
    let series = row.series_group.as_ref();
    let spoken = match series {
        Some(group) => ryn_view::library::series_name(&group.name, row),
        None => ryn_view::library::book_name(&row.title, row, state.sees()),
    };
    let selected = state.row_selected(row);
    let described = match said {
        Some((book, then)) if book == row.id => then,
        _ => selected,
    };
    let list = state.library.layout == Layout::List;
    let book = series.is_none().then_some(row.id);
    let item = ryn_view::library::BookItem {
        place,
        selected: described,
        series: series.is_some(),
        list_at: list.then(ryn_api::Timestamp::now),
        reading_hidden: !(state.sees().status && state.sees().progress),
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
    pub(super) fn send_shown(&self, book: BookId, window: &Window, cx: &App) -> bool {
        self.desk.hovered_book == Some(book)
            || (self.desk.cursor_shown == Some(book)
                && window.focus_visible()
                && self.focus.books.contains_focused(window, cx))
    }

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

    fn send_book(&mut self, book: BookId, cx: &mut Context<Self>) {
        let Some(target) = self.state.send_target(book) else {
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
                view.load_device_contents(cx);
            },
        );
    }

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

const SEND_LINES: usize = 2;

fn send_label_fits(window: &Window, t: &Theme, label: &str, room: f32) -> bool {
    let family = t.text.body.family;
    if ui::widest_word_width(window, label, family, 12.5, 600.) > room {
        return false;
    }
    let mut measure = |line: &str| ui::text_width(window, line, family, 12.5, 600.);
    let lines = crate::fit::fit_lines(label, room, SEND_LINES + 1, &mut measure);
    lines.len() <= SEND_LINES
}

pub(super) fn kept_title(t: &Theme, id: BookId, title: crate::fit::FitText, icon_top: f32) -> Div {
    div()
        .relative()
        .child(
            div()
                .debug_selector(move || format!("kept-mark {}", id.0))
                .absolute()
                .left_0()
                .top(px(icon_top))
                .child(icon(Icon::Download, 12., c(t.colors.accent_ink))),
        )
        .child(title.indent(KEPT_INDENT))
}

fn device_badge(t: &Theme, book: BookId, label: &str) -> Stateful<Div> {
    let ink = t.colors.positive;
    cover_badge(
        t,
        ("device-badge", book.0 as usize),
        Icon::Device,
        ink,
        label,
    )
    .debug_selector(move || format!("device-badge {}", book.0))
}

pub(crate) fn cover_badge(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    glyph: Icon,
    ink: theme::Rgba,
    label: &str,
) -> Stateful<Div> {
    let colors = &t.colors;
    let tip: SharedString = label.to_owned().into();
    div()
        .id(id)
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
        .child(icon(glyph, 12., c(ink)))
}

pub(crate) fn pick_badge(t: &Theme) -> Div {
    let colors = &t.colors;
    corner_badge(t)
        .debug_selector(|| "pick-badge".into())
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

pub(crate) fn corner_badge(t: &Theme) -> Div {
    div()
        .absolute()
        .top(px(-9.))
        .right(px(-9.))
        .size(px(26.))
        .rounded_full()
        .bg(c(t.colors.win))
        .flex()
        .items_center()
        .justify_center()
}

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

const PLACEHOLDER_BARS: [f32; 2] = [0.7, 0.6];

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
