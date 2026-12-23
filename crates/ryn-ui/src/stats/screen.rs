//! Stats (`Stats.dc.html`, `StatsWeek`, `StatsYear`, `StatsAll`, `StatsEmpty`): the range
//! and the scope in the toolbar, the time read with its chart, the five figures, the books
//! finished, when the user reads, the top lists, and the years of year in review.

use gpui::{Hsla, KeyDownEvent, SharedString};
use ryn_api::{ReadingStats, StatsRange, TopEntry};
use ryn_view::stats::StatsApplied;
use ryn_view::stats::{self as view, TopOrder};

use crate::window::prelude::*;

/// The focus handles of Stats. Each row of tabs is one tab stop, on its chosen tab, and the
/// arrow keys choose (`ui::roving`). The button of the year whose story showed last takes
/// the focus back when the story closes. Stats keeps them in the state of the window
/// (`Window::use_keyed_state`) while Stats or its story shows.
pub(crate) struct StatsFocus {
    pub(crate) range: FocusHandle,
    pub(crate) scope: FocusHandle,
    pub(crate) order: FocusHandle,
    pub(crate) year: FocusHandle,
    /// The arrows Previous and Next. An arrow that its press turns off gives the focus to
    /// the other arrow.
    pub(crate) previous: FocusHandle,
    pub(crate) next: FocusHandle,
    /// Each top list is one tab stop, on the row of `top_rows`, and the Up and Down arrow
    /// keys move it (`ui::roving`).
    pub(crate) tops: [FocusHandle; 3],
    pub(crate) top_rows: [usize; 3],
    /// The books finished are one tab stop, on the tile of `finished_at`, and the arrow
    /// keys move it (`ui::roving`).
    pub(crate) finished: FocusHandle,
    pub(crate) finished_at: usize,
    /// The year of the story that showed last.
    pub(crate) story_year: Option<i32>,
}

/// The focus handles of Stats. `render_stats` and `render_story` call it at the top of
/// the render of the window, so both find the same handles.
pub(crate) fn stats_focus(window: &mut Window, cx: &mut App) -> Entity<StatsFocus> {
    window.use_keyed_state("stats-focus", cx, |_, cx| StatsFocus {
        range: cx.focus_handle(),
        scope: cx.focus_handle(),
        order: cx.focus_handle(),
        year: cx.focus_handle(),
        previous: cx.focus_handle(),
        next: cx.focus_handle(),
        tops: [cx.focus_handle(), cx.focus_handle(), cx.focus_handle()],
        top_rows: [0; 3],
        finished: cx.focus_handle(),
        finished_at: 0,
        story_year: None,
    })
}

/// A tab of the order of the top lists for a screen reader: its name, and what it orders as
/// its description. Orca 46 says no name of a row of tabs, and the heading "Top authors,
/// genres, and series" is not on the way of Tab: without the description, the tabs say "By
/// time read" without what they order.
fn order_tab(label: &'static str, on: bool) -> gpui::A11y {
    gpui::A11y::labeled(gpui::Role::Tab, label)
        .selected(on)
        .description(ryn_text::text!("stats-screen-order-tabs-spoken"))
}

/// The step of an arrow key in a top list: +1 for ↓ and -1 for ↑.
fn row_step(event: &KeyDownEvent) -> Option<isize> {
    if event.keystroke.modifiers.modified() {
        return None;
    }
    match event.keystroke.key.as_str() {
        "down" => Some(1),
        "up" => Some(-1),
        _ => None,
    }
}

/// The padding of the body of Stats (`.body` with `padding-top: 20px`).
const BODY_TOP: f32 = 20.;
const BODY_X: f32 = 28.;
const BODY_BOTTOM: f32 = 48.;
const GAP: f32 = 20.;
/// The padding of a pane (`.pane`): 16 px down, 18 px across, inside a 1 px edge.
const PANE_X: f32 = 18.;
/// The smallest tile of the books finished (`.fin`), and the gaps of its grid.
const TILE_MIN: f32 = 112.;
const SCOPE_NAME_MAX: f32 = 220.;
/// The least width of the tab of the name of the library in the toolbar: with less room,
/// the scope goes under the toolbar.
const SCOPE_NAME_MIN: f32 = 96.;
/// The least room of a name in a top list beside its figures: the figures go under a name
/// that has less than this room or less than its whole width beside them.
const TOP_NAME_MIN: f32 = 96.;
const TILE_GAP_X: f32 = 20.;
const TILE_GAP_Y: f32 = 22.;

/// A bar chart (`.chart`): the bars from the floor, `height` high, `gap` apart, with the
/// labels under them. `peak` draws the other bars at 35 %. A label wider than its bar
/// (`start`: the hours, the months of All time) starts at its bar, as the board's text
/// does when it overflows its cell.
fn chart(
    t: &Theme,
    values: &[u64],
    labels: &[String],
    small: bool,
    peak: Option<usize>,
    start: bool,
) -> Div {
    let colors = &t.colors;
    let (height, gap) = if small { (96., 3.) } else { (140., 4.) };
    let top = values.iter().copied().max().unwrap_or(0).max(1) as f32;
    let accent: Hsla = c(colors.accent);
    let bars = values.iter().enumerate().map(|(i, v)| {
        let bar = div()
            .debug_selector(move || {
                let kind = if small { "small-" } else { "" };
                format!("stats-{kind}bar-{i}")
            })
            .flex_1()
            .flex_basis(px(0.))
            .min_w_0();
        if *v == 0 {
            return bar;
        }
        let h = (*v as f32 / top * (height - 8.)).round().max(3.);
        let fill = match peak {
            Some(p) if p != i => accent.opacity(0.35),
            _ => accent,
        };
        bar.h(px(h)).bg(fill).rounded_t(px(3.))
    });
    let axis = labels.iter().map(|l| {
        div()
            .flex_1()
            .flex_basis(px(0.))
            .min_w_0()
            .flex()
            .when(!start, |d| d.justify_center())
            .child(
                div()
                    .flex_none()
                    .whitespace_nowrap()
                    .text_size(px(11.5))
                    .line_height(px(16.))
                    .text_color(c(colors.ink_2))
                    .child(l.clone()),
            )
    });
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .debug_selector(move || {
                    if small {
                        "stats-small-chart"
                    } else {
                        "stats-chart"
                    }
                    .into()
                })
                .flex()
                .items_end()
                .gap(px(gap))
                .h(px(height))
                .border_b_1()
                .border_color(c(colors.line))
                .children(bars),
        )
        .child(div().flex().gap(px(gap)).mt(px(-6. + 12.)).children(axis))
}

/// A pane (`.pane`): `line` edge, radius 12, on `win`, 16 by 18 px inside, its parts 12 px
/// apart.
fn pane(t: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .min_w_0()
        .py(px(16.))
        .px(px(PANE_X))
        .rounded(px(12.))
        .border_1()
        .border_color(c(t.colors.line))
        .bg(c(t.colors.win))
}

/// The label of a figure (`.k`): 12.5/17, 500, `ink-2`.
fn k(t: &Theme, text: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .text_size(px(12.5))
        .line_height(px(17.))
        .font_weight(FontWeight(500.))
        .text_color(c(t.colors.ink_2))
        .child(text.into())
}

/// A big figure (`.big`): 26/32, 600.
fn big(t: &Theme) -> Div {
    div()
        .flex_none()
        .face(crate::theme::TITLE_FACE, 26., 600.)
        .line_height(px(32.))
        .text_color(c(t.colors.ink))
        .tnum()
        .whitespace_nowrap()
}

impl LibraryWindow {
    pub(crate) fn load_stats(&mut self, cx: &mut Context<Self>) {
        self.count_stats(true, cx);
    }

    /// Counts Stats. An error shows only if `says_error`: a count that the user did not ask
    /// for says nothing, and the figures that show stay.
    pub(super) fn count_stats(&mut self, says_error: bool, cx: &mut Context<Self>) {
        let Some(request) = self
            .state
            .stats
            .load_request(self.state.library.current.as_ref())
        else {
            return;
        };
        if request.kept_shows {
            cx.notify();
        }
        let asked = request.clone();
        self.call_result(
            None,
            cx,
            move |backend| ryn_view::stats::actions::load_stats(backend, &request),
            move |view, result, cx| match result {
                Ok(stats) => {
                    if view.state.stats.apply_stats(stats, asked) == StatsApplied::Shown {
                        cx.notify();
                    }
                }
                Err(error) if says_error => view.state.notices.error(error.message),
                Err(_) => {}
            },
        );
    }

    /// Counts Stats again after a change of the library or of the Mac. A Guest Mac has no
    /// Stats: the window goes back to the library, and an open story closes.
    pub(crate) fn reload_stats(&mut self, cx: &mut Context<Self>) {
        let reload = self.state.stats_reload();
        if reload.close_story {
            self.close_story(cx);
        }
        if reload.leave {
            self.go(Screen::Library, cx);
        }
        if reload.load {
            self.load_stats(cx);
        }
    }

    /// Scrolls Stats to its end (for the captures of its end).
    pub fn scroll_stats_to_end(&self) {
        self.lists.stats_scroll.scroll_to_bottom();
    }

    pub fn choose_stats_range(&mut self, range: StatsRange, cx: &mut Context<Self>) {
        self.state.stats.choose_range(range);
        self.load_stats(cx);
    }

    pub fn step_stats(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.state.stats.step(forward);
        self.load_stats(cx);
    }

    /// "Today": the range that holds today.
    pub fn stats_today(&mut self, cx: &mut Context<Self>) {
        self.state.stats.go_today();
        self.load_stats(cx);
    }

    pub fn set_stats_scope(&mut self, all: bool, cx: &mut Context<Self>) {
        if self.state.stats.choose_scope(all) {
            self.load_stats(cx);
        }
    }

    /// A tile of Books finished, the tile `tile`: the book screen opens, and Back and
    /// Escape go back to Stats and to the tile.
    fn open_stats_book(
        &mut self,
        library: LibraryId,
        book: BookId,
        tile: usize,
        cx: &mut Context<Self>,
    ) {
        if let Some(library) = self.state.stats_book_library(library) {
            self.select_library(library, cx);
        }
        self.select_book_by(book, |s| s.open_book_from_stats(book, tile), cx);
        cx.notify();
    }

    /// The Menu key on the tile `tile` of Books finished: "More actions" of its book opens
    /// over Stats, at the right of the cover (`StatsBookMenu.dc.html`). Stats does not
    /// change screen, so it says nothing again, and Escape gives the focus back to the
    /// tile. A book of another library switches the library first, as its page does.
    fn open_stats_book_menu(
        &mut self,
        library: LibraryId,
        book: BookId,
        tile: usize,
        cx: &mut Context<Self>,
    ) {
        if let Some(library) = self.state.stats_book_library(library) {
            self.select_library(library, cx);
        }
        self.open_book_menu_in_place(book, crate::book::screen::InPlace::Stats(tile), cx);
    }

    /// A row of a top list: the library shows the books of the author, the genre, or the
    /// series. The books take the focus, and the line of the filter says how many show: the
    /// row that had the focus goes with Stats.
    fn open_stats_filter(&mut self, kind: FacetKind, value: String, cx: &mut Context<Self>) {
        self.nav(cx, |s| s.library_with(kind, &value));
        if self.state.screen == Screen::Library {
            self.desk.book_cursor = None;
            self.book.focus_books = true;
        }
        self.refresh(cx);
        cx.notify();
    }

    /// Scrolls the page of Stats to its section `index` when the focus goes into a control
    /// of that section: Tab reaches the top lists under the bottom of the window, and the
    /// flat review of a screen reader reads only what shows.
    fn reveal(
        &self,
        index: usize,
        cx: &mut Context<Self>,
    ) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
        cx.listener(move |this, on: &bool, _, cx| {
            if *on {
                this.lists.stats_scroll.scroll_to_item(index);
                cx.notify();
            }
        })
    }

    pub(crate) fn render_stats(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let handles = stats_focus(window, cx);
        // The window came back from a book of Books finished: its tile takes the focus
        // again, as the place that the reader left.
        if self.state.stats.stats.is_some()
            && let Some(tile) = self.state.stats.back_tile.take()
        {
            let finished = handles.update(cx, |f, _| {
                f.finished_at = tile;
                f.finished.clone()
            });
            window.focus(&finished);
        }
        // Stats opened from the sidebar: its range takes the focus
        // (`LibraryWindow::open_place`).
        if std::mem::take(&mut self.desk.focus_stats) {
            let range = handles.read(cx).range.clone();
            window.focus(&range);
        }
        let focus = handles.read(cx);
        let range_focus = focus.range.clone();
        let scope_focus = focus.scope.clone();
        let order_focus = focus.order.clone();
        let year_focus = focus.year.clone();
        let arrows = (focus.previous.clone(), focus.next.clone());
        let story_year = focus.story_year;
        let toolbar = self.render_stats_toolbar(t, &range_focus, &scope_focus, window, cx);
        let mut body = div()
            .id("stats-page")
            .debug_selector(|| "stats-page".into())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.lists.stats_scroll)
            .pt(px(BODY_TOP))
            .px(px(BODY_X))
            .pb(px(BODY_BOTTOM))
            .flex()
            .flex_col()
            .gap(px(GAP));
        if let Some(stats) = self.state.stats.stats.clone() {
            let viewport = f32::from(window.viewport_size().width);
            let width = viewport - crate::window::sidebar_width(viewport) - 2. * BODY_X;
            // Each section is a child of the page: `reveal` scrolls to it by its place.
            let nav = self.render_stats_nav(t, &stats, (&arrows, &range_focus), window, cx);
            body = body
                .child(nav)
                .child(render_time(t, &stats))
                .child(render_figures(t, &stats))
                .child(self.render_finished(t, &stats, width, (&handles, 3), cx));
            let mut place = 4;
            let sections = view::sections(&stats);
            if sections.when {
                body = body.child(render_when(t, &stats));
                place += 1;
            }
            if sections.tops {
                body = body
                    .child(self.render_top_header(t, &order_focus, place, cx))
                    .child(self.render_tops(t, &stats, &handles, place + 1, window, cx));
                place += 2;
            }
            if sections.years {
                body =
                    body.child(self.render_years(t, &stats, (&year_focus, story_year), place, cx));
            }
        }
        self.page(t).child(toolbar).child(body).into_any_element()
    }

    /// The toolbar (`.tb.line`): "Stats", the range, and the scope. The range and the scope
    /// are one tab stop each: the arrow keys choose the tab after or before at once and
    /// take the focus with them.
    fn render_stats_toolbar(
        &mut self,
        t: &Theme,
        range_focus: &FocusHandle,
        scope_focus: &FocusHandle,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let range = self.state.stats.range;
        let to_range = range_focus.clone();
        let mut seg = ui::seg(t)
            .debug_selector(|| "stats-range".into())
            .ml(px(8.))
            .a11y(gpui::A11y::labeled(
                gpui::Role::TabList,
                ryn_text::text!("stats-screen-period-tabs"),
            ))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                let now = StatsRange::ALL
                    .iter()
                    .position(|r| *r == this.state.stats.range)
                    .unwrap_or(0);
                let Some(next) = ui::choice_move(event, now, StatsRange::ALL.len()) else {
                    return;
                };
                this.choose_stats_range(StatsRange::ALL[next], cx);
                window.focus(&to_range);
                cx.stop_propagation();
            }));
        for (i, r) in StatsRange::ALL.into_iter().enumerate() {
            seg = seg.child(ui::roving(
                ui::tab(t, ("stats-range", i), r.label(), None, r == range).on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.choose_stats_range(r, cx)),
                ),
                r == range,
                range_focus,
            ));
        }
        let mut scope = None;
        if self.state.stats_scope_shows() {
            let all = self.state.stats.all;
            let name = self
                .state
                .library
                .current_library()
                .map(|l| l.name.clone())
                .unwrap_or_else(|| ryn_text::text!("stats-screen-this-library").into());
            let to_scope = scope_focus.clone();
            scope =
                Some(
                    ui::seg(t)
                        .debug_selector(|| "stats-scope".into())
                        .a11y(gpui::A11y::labeled(
                            gpui::Role::TabList,
                            ryn_text::text!("stats-screen-scope-tabs"),
                        ))
                        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                            let now = usize::from(this.state.stats.all);
                            let Some(next) = ui::choice_move(event, now, 2) else {
                                return;
                            };
                            this.set_stats_scope(next == 1, cx);
                            window.focus(&to_scope);
                            cx.stop_propagation();
                        }))
                        .flex_shrink()
                        .flex_nowrap()
                        .min_w_0()
                        .child(ui::roving(
                            ui::tab_name(t, "stats-this", &name, !all, SCOPE_NAME_MAX)
                                .debug_selector(|| "stats-this".into())
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.set_stats_scope(false, cx)
                                })),
                            !all,
                            scope_focus,
                        ))
                        .child(ui::roving(
                            ui::tab(
                                t,
                                "stats-all",
                                ryn_text::text!("stats-screen-all-libraries"),
                                None,
                                all,
                            )
                            .debug_selector(|| "stats-all".into())
                            .on_click(cx.listener(
                                |this, _: &ClickEvent, _, cx| this.set_stats_scope(true, cx),
                            )),
                            all,
                            scope_focus,
                        )),
                );
        }
        // Without room for the scope beside the range, the scope stands in a row of its own
        // under them, at the right.
        let below = scope.is_some() && !self.stats_scope_fits(t, window);
        let bar = ui::toolbar(t, !below)
            .debug_selector(|| "stats-header".into())
            .child(ui::h1(t, ryn_text::text!("stats-screen-stats")))
            .child(seg)
            .child(div().flex_1())
            .when(!below, |bar| bar.children(scope.take()))
            .children(crate::chrome::bar_controls(
                t,
                self.chrome,
                crate::chrome::Set::All,
            ));
        match scope {
            Some(scope) if below => div().flex_none().child(bar).child(
                crate::chrome::drag_area(div())
                    .debug_selector(|| "stats-scope-row".into())
                    .flex()
                    .justify_end()
                    .pl(px(28.))
                    .pr(px(crate::chrome::TOOLBAR_RIGHT))
                    .pb(px(10.))
                    .border_b_1()
                    .border_color(c(t.colors.line))
                    .child(scope),
            ),
            _ => bar,
        }
    }

    /// Whether the scope fits in the toolbar beside the title and the range: the tab "All
    /// libraries" whole, and the name of the library at least `SCOPE_NAME_MIN` wide (or
    /// whole, if it is narrower). The name ends with "…" in the room that is left.
    fn stats_scope_fits(&self, t: &Theme, window: &Window) -> bool {
        // A tab (`.seg button`): 11 px at each side; a segmented control: the 1 px of
        // padding and the 1 px edge at each side, and 2 px between its tabs.
        const TAB_SIDES: f32 = 2. * 11.;
        const SEG_SIDES: f32 = 2. * 2.;
        const SEG_GAP: f32 = 2.;
        // The gap of the toolbar between its parts, and the margin before the range.
        const BAR_GAP: f32 = 10.;
        const RANGE_MARGIN: f32 = 8.;
        const BAR_LEFT: f32 = 28.;
        let family = t.text.body.family;
        let tab = |label: &str| ui::text_width(window, label, family, 13.5, 600.) + TAB_SIDES;
        let h1 = &crate::theme::ty::H1;
        let title = ui::text_width(
            window,
            ryn_text::text!("stats-screen-stats"),
            h1.family,
            h1.size,
            h1.weight,
        );
        let ranges: Vec<f32> = StatsRange::ALL.iter().map(|r| tab(r.label())).collect();
        let range = ranges.iter().sum::<f32>() + SEG_GAP * 3. + SEG_SIDES;
        let name = self
            .state
            .library
            .current_library()
            .map(|l| l.name.clone())
            .unwrap_or_else(|| ryn_text::text!("stats-screen-this-library").into());
        let name = tab(&name).min(SCOPE_NAME_MIN);
        let all = tab(ryn_text::text!("stats-screen-all-libraries"));
        let scope = name + all + SEG_GAP + SEG_SIDES;
        let viewport = f32::from(window.viewport_size().width);
        let room = viewport
            - crate::window::sidebar_width(viewport)
            - 1.
            - BAR_LEFT
            - crate::chrome::TOOLBAR_RIGHT
            - self.chrome.end_width();
        title + BAR_GAP + RANGE_MARGIN + range + 3. * BAR_GAP + scope <= room
    }

    /// Previous, Next, and the period. `focus` holds the handles of the two arrows and of
    /// the period tabs.
    fn render_stats_nav(
        &self,
        t: &Theme,
        stats: &ReadingStats,
        focus: (&(FocusHandle, FocusHandle), &FocusHandle),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let ((prev_focus, next_focus), range_focus) = focus;
        // A screen reader hears the period that the arrow goes to, "Previous year", not
        // only "Previous".
        let range = stats.range;
        let arrow = |id: &'static str, glyph: Icon, on: bool, tip: &'static str, forward: bool| {
            ui::button(id, Kind::Normal)
                .disabled(!on)
                .tooltip(tip)
                .build(t)
                .a11y(
                    gpui::A11y::labeled(gpui::Role::Button, view::step_spoken(range, forward))
                        .disabled(!on),
                )
                .w(px(32.))
                .px_0()
                .child(icon(glyph, 14., c(t.colors.ink)))
        };
        let prev = stats.previous.is_some();
        let next = stats.next.is_some();
        // An arrow that the period turned off has no click and is no tab stop. If it had
        // the focus (Next to the current year), the focus goes to the other arrow, else to
        // the period tabs. Otherwise Orca says "Readwyn frame", and Tab starts again at the
        // rail.
        let fallback = |other: bool, handle: &FocusHandle| {
            if other {
                handle.clone()
            } else {
                range_focus.clone()
            }
        };
        if !next && next_focus.is_focused(window) {
            window.focus(&fallback(prev, prev_focus));
        } else if !prev && prev_focus.is_focused(window) {
            window.focus(&fallback(next, next_focus));
        }
        div()
            .debug_selector(|| "stats-nav".into())
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                arrow(
                    "stats-previous",
                    Icon::ChevronLeft,
                    prev,
                    ryn_text::text!("stats-screen-previous"),
                    false,
                )
                .when(prev, |d| {
                    d.track_focus(prev_focus).on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.step_stats(false, cx)),
                    )
                }),
            )
            .child(
                arrow(
                    "stats-next",
                    Icon::ChevronRight,
                    next,
                    ryn_text::text!("stats-screen-next"),
                    true,
                )
                .when(next, |d| {
                    d.track_focus(next_focus).on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.step_stats(true, cx)),
                    )
                }),
            )
            .when(self.state.stats.today_shows(), |d| {
                d.child(
                    ui::button("stats-today", Kind::Normal)
                        .label(ryn_text::text!("stats-screen-today"))
                        .build(t)
                        .debug_selector(|| "stats-today".into())
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.stats_today(cx))),
                )
            })
            .child(
                div()
                    .ml(px(6.))
                    .flex()
                    .flex_col()
                    .child(ui::h2(t, &view::range_title(stats)))
                    .child(ui::sm(t).child(view::range_sub(stats))),
            )
            .child(div().flex_1())
            .when(view::reader_label_shows(stats), |d| {
                d.child(ui::sm(t).child(ryn_text::text!("stats-screen-time-from-app-reader")))
            })
            // The period for a screen reader: a live status says it when Stats shows and
            // when the range, Previous, or Next changes it, with the time read, the books
            // finished, and the pages of finished books: Tab does not reach these figures. The title on
            // the screen is not live: the status has the words once.
            .child(
                div()
                    .debug_selector(|| "stats-period-said".into())
                    .absolute()
                    .size_0()
                    .a11y(
                        gpui::A11y::new(gpui::Role::Status)
                            .label(view::period_status_spoken(stats))
                            .live(gpui::Live::Polite),
                    ),
            )
    }

    /// The books finished (`.fin`): a grid of covers, two rows at most. `handles` are the
    /// focus handles of Stats, and `place` is the place of the section in the page. A
    /// screen reader hears each tile by its name: the title once, the day with its year,
    /// and the rating in words, then its place ("1 of 3"). The tiles are a group whose name
    /// says their order, and one tab stop that the arrow keys move.
    fn render_finished(
        &self,
        t: &Theme,
        stats: &ReadingStats,
        width: f32,
        (handles, place): (&Entity<StatsFocus>, usize),
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = &t.colors;
        let mut head = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(ui::h3(t, ryn_text::text!("stats-screen-books-finished")));
        let inner = width - 2. * PANE_X - 2.;
        let columns = (((inner + TILE_GAP_X) / (TILE_MIN + TILE_GAP_X)).floor() as usize).max(1);
        // The tiles fill the row: a width in whole pixels left up to 6 px at its end.
        let tile = (inner - TILE_GAP_X * (columns - 1) as f32) / columns as f32;
        let shown = view::finished_shown(stats, columns);
        let more = view::all_finished(stats, columns);
        if stats.finished.is_empty() {
            return pane(t)
                .debug_selector(|| "stats-finished".into())
                .child(head)
                .child(
                    div()
                        .text_color(c(colors.ink_2))
                        .child(view::no_finished_text(stats.range)),
                );
        }
        if more.is_none() {
            head = head.child(ui::sm(t).child(stats.finished_count.to_string()));
        }
        head = head.child(div().flex_1());
        if let Some(label) = more {
            head = head.child(
                ui::button("stats-all-finished", Kind::Normal)
                    .size(Size::Small)
                    .label(label)
                    .build(t)
                    .on_focus_within(self.reveal(place, cx))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.nav(cx, |s| {
                            s.library_with_status(StatusFilter::Is(ReadingStatus::Read))
                        });
                        // The books take the focus, as after a row of a top list.
                        if this.state.screen == Screen::Library {
                            this.desk.book_cursor = None;
                            this.book.focus_books = true;
                        }
                        this.refresh(cx);
                        cx.notify();
                    })),
            );
        }
        let (finished_focus, at) = {
            let focus = handles.read(cx);
            (
                focus.finished.clone(),
                focus.finished_at.min(shown.saturating_sub(1)),
            )
        };
        let to_tile = finished_focus.clone();
        let tiles = handles.clone();
        let mut rows = div()
            .flex()
            .flex_col()
            .gap(px(TILE_GAP_Y))
            .a11y(gpui::A11y::labeled(
                gpui::Role::Group,
                ryn_text::text!("stats-finished-group-spoken"),
            ))
            .on_key_down(cx.listener(move |_, event: &KeyDownEvent, window, cx| {
                let Some(step) = ui::choice_step(event) else {
                    return;
                };
                let last = shown.saturating_sub(1);
                let now = tiles.read(cx).finished_at.min(last);
                let next = (now as isize + step).clamp(0, last as isize) as usize;
                tiles.update(cx, |f, _| f.finished_at = next);
                window.focus(&to_tile);
                cx.stop_propagation();
                cx.notify();
            }));
        // The Menu key on a tile opens "More actions" of its book over Stats, as on a book
        // of the library, without the page of the book.
        let menu_books: Vec<(LibraryId, BookId)> = stats.finished[..shown]
            .iter()
            .map(|b| (b.library.clone(), b.row.id))
            .collect();
        let menu_tiles = handles.clone();
        let menu_focus = finished_focus.clone();
        rows = rows.on_action(
            cx.listener(move |this, _: &crate::menus::BookMenu, window, cx| {
                if !menu_focus.is_focused(window) {
                    cx.propagate();
                    return;
                }
                let at = menu_tiles
                    .read(cx)
                    .finished_at
                    .min(menu_books.len().saturating_sub(1));
                let Some((library, book)) = menu_books.get(at).cloned() else {
                    cx.propagate();
                    return;
                };
                this.open_stats_book_menu(library, book, at, cx);
            }),
        );
        for (r, chunk) in stats.finished[..shown].chunks(columns).enumerate() {
            let mut row = div().flex().gap(px(TILE_GAP_X));
            for (n, book) in chunk.iter().enumerate() {
                let i = r * columns + n;
                let library = book.library.clone();
                let id = book.row.id;
                let author = book.row.authors.first().cloned().unwrap_or_default();
                let spoken =
                    view::finished_spoken(&book.row.title, book.finished, book.pages, book.rating);
                let mut a11y =
                    gpui::A11y::labeled(gpui::Role::Button, spoken).position(i + 1, shown);
                // The first tile says the keys: the arrow keys, Return, and the Menu key.
                let open = ryn_text::text!("stats-finished-open-spoken");
                if i == 0 && shown > 1 {
                    let arrows = ryn_text::text!("stats-finished-keys-spoken");
                    a11y = a11y.description(ryn_text::text!(
                        "stats-finished-tile-keys-spoken",
                        arrows = arrows,
                        open = open
                    ));
                } else if i == 0 {
                    a11y = a11y.description(open);
                }
                // The parts of the tile are hidden from a screen reader: the tile has their
                // words as its name.
                let title: SharedString = book.row.title.clone().into();
                let tip = title.clone();
                let mut tile_div = div()
                    .debug_selector(move || format!("stats-tile {i}"))
                    .id(SharedString::from(format!(
                        "stats-book-{}-{}",
                        book.library, id
                    )))
                    .a11y(a11y)
                    .tooltip(move |_, cx| {
                        gpui::AppContext::new(cx, |_| ui::Tooltip(tip.clone())).into()
                    })
                    .w(px(tile))
                    .flex_none()
                    .flex()
                    .flex_col()
                    .cursor_pointer()
                    .on_focus_within(self.reveal(place, cx))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.open_stats_book(library.clone(), id, i, cx)
                    }))
                    .child(
                        div()
                            .a11y_hidden()
                            .relative()
                            .child(ui::cover_in(
                                t,
                                book.row.thumb_path.as_ref(),
                                tile,
                                false,
                                &self.covers,
                            ))
                            .when(book.row.thumb_path.is_none(), |d| {
                                d.child(ui::blank_cover_words(t, tile, &book.row.title, &author))
                            }),
                    )
                    .child(
                        div()
                            .a11y_hidden()
                            .mt(px(8.))
                            .text_size(px(12.5))
                            .line_height(px(16.))
                            .min_w_0()
                            .font_weight(FontWeight(500.))
                            .child(crate::fit::fit_text(title, 2)),
                    )
                    .child(
                        div()
                            .a11y_hidden()
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_color(c(colors.ink_2))
                            .tnum()
                            .child(view::finished_date(stats.range, book.finished)),
                    );
                if let Some(rating) = book.rating.filter(|r| *r > 0) {
                    tile_div = tile_div.child(
                        div()
                            .a11y_hidden()
                            .text_size(px(12.5))
                            .line_height(px(17.))
                            .text_color(c(colors.star))
                            .child(view::stars_text(rating)),
                    );
                }
                // The Menu key opened "More actions" of this book over Stats: at the right
                // of the cover, or at its left in the last column (`StatsBookMenu.dc.html`).
                let at_left = n + 1 == columns && n > 0;
                row = row.child(self.with_book_menu(
                    t,
                    ui::roving(tile_div, i == at, &finished_focus),
                    id,
                    tile + 8.,
                    0.,
                    at_left,
                    cx,
                ));
            }
            rows = rows.child(row);
        }
        pane(t)
            .debug_selector(|| "stats-finished".into())
            // What the menu of a book over Stats changed: a shelf, a status, a rating.
            .children(self.book_said(Screen::Stats))
            .child(head)
            .child(rows)
    }

    /// The header of the top lists, with the order: one tab stop, which the arrow keys move.
    fn render_top_header(
        &self,
        t: &Theme,
        order_focus: &FocusHandle,
        place: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        let order = self.state.stats.order;
        let by_time = order == TopOrder::ByTime;
        let to_order = order_focus.clone();
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(ui::h2(
                t,
                ryn_text::text!("stats-screen-top-authors-genres-series"),
            ))
            .child(div().flex_1())
            .child(
                ui::seg(t)
                    .a11y(gpui::A11y::labeled(
                        gpui::Role::TabList,
                        ryn_text::text!("stats-screen-order-tabs"),
                    ))
                    .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                        let now = usize::from(this.state.stats.order == TopOrder::ByBooks);
                        let Some(next) = ui::choice_move(event, now, 2) else {
                            return;
                        };
                        this.state.stats.order = if next == 1 {
                            TopOrder::ByBooks
                        } else {
                            TopOrder::ByTime
                        };
                        window.focus(&to_order);
                        cx.stop_propagation();
                        cx.notify();
                    }))
                    .child(ui::roving(
                        ui::tab(
                            t,
                            "stats-by-time",
                            ryn_text::text!("stats-screen-by-time-read"),
                            None,
                            by_time,
                        )
                        .a11y(order_tab(
                            ryn_text::text!("stats-screen-by-time-read"),
                            by_time,
                        ))
                        .on_focus_within(self.reveal(place, cx))
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, _, cx| {
                                this.state.stats.order = TopOrder::ByTime;
                                cx.notify();
                            },
                        )),
                        by_time,
                        order_focus,
                    ))
                    .child(ui::roving(
                        ui::tab(
                            t,
                            "stats-by-books",
                            ryn_text::text!("stats-screen-by-books-finished"),
                            None,
                            !by_time,
                        )
                        .a11y(order_tab(
                            ryn_text::text!("stats-screen-by-books-finished"),
                            !by_time,
                        ))
                        .on_focus_within(self.reveal(place, cx))
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, _, cx| {
                                this.state.stats.order = TopOrder::ByBooks;
                                cx.notify();
                            },
                        )),
                        !by_time,
                        order_focus,
                    )),
            )
    }

    /// The three top lists (`.three`). Each list is a group with its title as its name, and
    /// one tab stop: the Up and Down arrow keys move from row to row, and Tab does not go
    /// through every row of the three lists.
    fn render_tops(
        &self,
        t: &Theme,
        stats: &ReadingStats,
        handles: &Entity<StatsFocus>,
        place: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let focus = handles.read(cx);
        let tops = focus.tops.clone();
        let top_rows = focus.top_rows;
        let lists = [
            (
                ryn_text::text!("stats-screen-top-authors"),
                FacetKind::Author,
                &stats.authors,
            ),
            (
                ryn_text::text!("stats-screen-top-genres"),
                FacetKind::Genre,
                &stats.genres,
            ),
            (
                ryn_text::text!("stats-screen-top-series"),
                FacetKind::Series,
                &stats.series,
            ),
        ];
        let mut row = div()
            .debug_selector(|| "stats-tops".into())
            .flex()
            .gap(px(12.));
        for (n, (title, kind, lists)) in lists.into_iter().enumerate() {
            let entries: Vec<TopEntry> = self.state.stats.top(lists).to_vec();
            let count = entries.len();
            let at = top_rows[n].min(count.saturating_sub(1));
            let to_row = tops[n].clone();
            let rows = handles.clone();
            let mut list = div().flex().flex_col().on_key_down(cx.listener(
                move |_, event: &KeyDownEvent, window, cx| {
                    let Some(step) = row_step(event) else {
                        return;
                    };
                    let now = rows.read(cx).top_rows[n].min(count.saturating_sub(1));
                    let next = (now as isize + step).clamp(0, count.saturating_sub(1) as isize);
                    rows.update(cx, |f, _| f.top_rows[n] = next as usize);
                    window.focus(&to_row);
                    cx.stop_propagation();
                    cx.notify();
                },
            ));
            for (i, entry) in entries.iter().enumerate() {
                let item = self
                    .top_row(t, (n, i), kind, entry, (i, count), window, cx)
                    .on_focus_within(self.reveal(place, cx));
                list = list.child(ui::roving(item, i == at, &tops[n]));
            }
            row = row.child(
                pane(t)
                    .a11y(gpui::A11y::labeled(gpui::Role::Group, title))
                    .flex_1()
                    .flex_basis(px(0.))
                    .child(ui::h3(t, title))
                    .child(list),
            );
        }
        row
    }

    /// A row of a top list (`.tr`): its place, its name, its time and its books. `place` is
    /// the index of the row and the count of the rows of its list.
    #[allow(clippy::too_many_arguments)]
    fn top_row(
        &self,
        t: &Theme,
        id: (usize, usize),
        kind: FacetKind,
        entry: &TopEntry,
        place: (usize, usize),
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = &t.colors;
        let (time, books) = view::top_value(entry);
        let key = entry.key.clone();
        let first = place.0 == 0;
        // A screen reader hears the place, the name, the time read, and what the count of
        // books counts: the books finished. The place in the list ("1 of 5") and, on the
        // first row, the description tell that the arrow keys move in the list.
        let mut a11y = gpui::A11y::labeled(gpui::Role::Button, view::top_spoken(id.1 + 1, entry))
            .position(place.0 + 1, place.1);
        if first && place.1 > 1 {
            a11y = a11y.description(ryn_text::text!("stats-top-keys-spoken"));
        }
        let name: SharedString = entry.name.clone().into();
        let tip = name.clone();
        // The room that the name asks for beside its figures: its whole width, and at least
        // `TOP_NAME_MIN`.
        let body = &crate::theme::ty::BODY;
        let whole = ui::text_width(window, &name, t.text.body.family, body.size, 500.).ceil();
        div()
            .id(SharedString::from(format!("stats-top-{}-{}", id.0, id.1)))
            .a11y(a11y)
            .tooltip(move |_, cx| gpui::AppContext::new(cx, |_| ui::Tooltip(tip.clone())).into())
            .flex()
            .items_center()
            .gap(px(10.))
            .min_h(px(36.))
            .mx(px(-8.))
            .px(px(8.))
            .rounded(px(6.))
            .when(!first, |d| d.border_t_1().border_color(c(colors.line)))
            .cursor_pointer()
            .hover(|s| s.bg(c(colors.hover)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.open_stats_filter(kind, key.clone(), cx)
            }))
            .child(
                div()
                    .a11y_hidden()
                    .w(px(14.))
                    .flex_none()
                    .tnum()
                    .text_size(px(12.))
                    .text_color(c(colors.ink_2))
                    .child((id.1 + 1).to_string()),
            )
            .child(
                // The name and the figures: if the name has less than its whole width or
                // `TOP_NAME_MIN` beside the figures, the figures go to a second line under
                // it. All rows of the three lists keep this rule: a name ends with "…" only
                // if it is wider than its row.
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x(px(10.))
                    .child(
                        // `fit_text` ends a long name with "…"; the tooltip gives the
                        // whole name.
                        div()
                            .debug_selector(move || format!("stats-top-name {}-{}", id.0, id.1))
                            .a11y_hidden()
                            .flex_grow()
                            .flex_shrink()
                            .flex_basis(px(whole.max(TOP_NAME_MIN)))
                            .min_w_0()
                            .font_weight(FontWeight(500.))
                            .child(crate::fit::fit_text(name, 1)),
                    )
                    .child(
                        div()
                            .a11y_hidden()
                            .flex_none()
                            .flex()
                            .whitespace_nowrap()
                            .text_size(px(12.5))
                            .tnum()
                            .text_color(c(colors.ink_2))
                            .child(
                                div()
                                    .font_weight(FontWeight(600.))
                                    .text_color(c(colors.ink))
                                    .child(time),
                            )
                            .child(format!(" · {books}")),
                    ),
            )
    }

    /// The years of year in review. `back` is the focus handle of the button of the year
    /// whose story showed last, and that year: the focus goes back to it when the story
    /// closes.
    fn render_years(
        &self,
        t: &Theme,
        stats: &ReadingStats,
        back: (&FocusHandle, Option<i32>),
        place: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut years = div().flex().flex_wrap().gap(px(8.));
        for year in &stats.review_years {
            let year = *year;
            years = years.child(
                ui::button(("stats-year", year as usize), Kind::Normal)
                    .icon(Icon::Gift)
                    .label(view::year_label(year))
                    .build(t)
                    .when(back.1 == Some(year), |d| d.track_focus(back.0))
                    .on_focus_within(self.reveal(place, cx))
                    .on_click(
                        cx.listener(move |this, _: &ClickEvent, _, cx| this.open_story(year, cx)),
                    ),
            );
        }
        pane(t)
            .debug_selector(|| "stats-years".into())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(ui::h3(t, ryn_text::text!("stats-screen-year-in-review")))
                    .child(
                        ui::sm(t).child(ryn_text::text!("stats-screen-year-books-card-by-card")),
                    ),
            )
            .child(years)
    }
}

fn render_time(t: &Theme, stats: &ReadingStats) -> Div {
    let (values, labels) = view::time_chart(stats);
    let mut head = div()
        .flex()
        .items_baseline()
        .gap(px(10.))
        .child(big(t).child(view::total_time(stats)))
        .child(k(t, ryn_text::text!("stats-screen-read")))
        .child(div().flex_1());
    if let Some(average) = view::average(stats) {
        head = head.child(ui::sm(t).child(average));
    }
    let body = if stats.seconds == 0 {
        let empty = view::empty_chart_text(stats);
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(140.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_b_1()
                    .border_color(c(t.colors.line))
                    .text_color(c(t.colors.ink_2))
                    .child(empty),
            )
            .child(chart_axis(t, &labels))
    } else {
        chart(
            t,
            &values,
            &labels,
            false,
            None,
            stats.range == StatsRange::AllTime,
        )
    };
    let mut p = pane(t)
        .debug_selector(|| "stats-time".into())
        .child(head)
        .child(body);
    if let Some(note) = view::undated_note(stats) {
        p = p.child(ui::sm(t).child(note));
    }
    p
}

fn chart_axis(t: &Theme, labels: &[String]) -> Div {
    div()
        .flex()
        .gap(px(4.))
        .mt(px(6.))
        .children(labels.iter().map(|l| {
            div()
                .flex_1()
                .flex_basis(px(0.))
                .min_w_0()
                .flex()
                .justify_center()
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(px(11.5))
                        .line_height(px(16.))
                        .text_color(c(t.colors.ink_2))
                        .child(l.clone()),
                )
        }))
}

/// The five figures (`.figs`).
fn render_figures(t: &Theme, stats: &ReadingStats) -> Div {
    let colors = &t.colors;
    let mut row = div()
        .debug_selector(|| "stats-figures".into())
        .flex()
        .gap(px(12.));
    for figure in view::figures(stats) {
        let value = if figure.star {
            big(t)
                .flex()
                .child(div().text_color(c(colors.star)).child("★"))
                .child(format!(" {}", figure.value))
        } else {
            big(t).child(figure.value)
        };
        row = row.child(
            div()
                .flex_1()
                .flex_basis(px(0.))
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .py(px(14.))
                .px(px(16.))
                .rounded(px(12.))
                .border_1()
                .border_color(c(colors.line))
                .bg(c(colors.win))
                .child(k(t, figure.label))
                .child(value)
                // A line that wraps keeps each "·" on the line of the word before it
                // ("Longest 23 days · 3–25 Aug").
                .child(ui::sm(t).child(ryn_api::text_units::dots_after_words(&figure.line))),
        );
    }
    row
}

fn render_when(t: &Theme, stats: &ReadingStats) -> Div {
    let half = |title: &'static str,
                caption: Option<String>,
                values: &[u64],
                peak: Option<u8>,
                labels: Vec<String>,
                start: bool| {
        let peak = peak.map(usize::from);
        pane(t)
            .flex_1()
            .flex_basis(px(0.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(ui::h3(t, title))
                    .child(div().flex_1())
                    .children(caption.map(|c| ui::sm(t).child(c))),
            )
            .child(chart(t, values, &labels, true, peak, start))
    };
    div()
        .debug_selector(|| "stats-when".into())
        .flex()
        .gap(px(12.))
        .child(half(
            ryn_text::text!("stats-screen-by-hour-day"),
            view::hour_caption(stats),
            &stats.by_hour,
            stats.busiest_hour,
            view::hour_labels(),
            true,
        ))
        .child(half(
            ryn_text::text!("stats-screen-by-day-week"),
            view::weekday_caption(stats),
            &stats.by_weekday,
            stats.busiest_weekday,
            view::weekday_labels(),
            false,
        ))
}
