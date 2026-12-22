//! Series in the library: the stack of covers of a tile and of a row of the table
//! (`LibraryGroupSeries.dc.html`, `LibraryGroupSeriesDrawn.dc.html`,
//! `LibraryGroupSeriesList.dc.html`), and the page of a series
//! (`LibrarySeries.dc.html`, `LibrarySeriesStart.dc.html`, `LibrarySeriesDone.dc.html`).

use gpui::{Modifiers, list};
use ryn_api::{BookId, BookRow, SeriesGroup, SeriesPlace};
use ryn_view::series::SeriesPageApplied;

use crate::library::grid::{COLUMN_GAP, ROW_GAP, TILE_MIN, TILE_MIN_LARGE, grid_columns};
use crate::window::prelude::*;

/// The covers of a stack take this share of its width (`.pile .cv`).
const STACK_COVER: f32 = 0.78;
/// The place of the covers from the front, as shares of the stack (`.c1`, `.c2`, `.c3`):
/// the left, then the top. Two covers take the front and the back place.
const FRONT: (f32, f32) = (0., 0.22);
const MIDDLE: (f32, f32) = (0.11, 0.11);
const BACK: (f32, f32) = (0.22, 0.);
/// The covers behind the front cover are darker: `brightness(.93)` and `brightness(.86)`.
const MIDDLE_SHADE: f32 = 0.07;
const BACK_SHADE: f32 = 0.14;
/// The shadow of a cover of a stack (`.pile .cv`), and of a stack in the table.
const STACK_SHADOW: [theme::Shadow; 2] = [
    theme::Shadow::new(-3., 2., 8., 0., 0x0d10_1752),
    theme::Shadow::new(0., 0., 0., 0.5, 0x0d10_1724),
];
const SMALL_STACK_SHADOW: [theme::Shadow; 2] = [
    theme::Shadow::new(-1., 1., 3., 0., 0x0d10_1752),
    theme::Shadow::new(0., 0., 0., 0.5, 0x0d10_1724),
];
const STACK_RADIUS: f32 = 3.;
const SMALL_STACK_RADIUS: f32 = 2.;
/// The number of a book and the mark of a finished book, on the cover (`.no`, `.done`).
const BADGE: f32 = 20.;
const BADGE_INSET: f32 = 6.;
/// The title of a drawn cover starts under the number (`.cover.blank .bt`).
const DRAWN_TITLE_TOP: f32 = 14. + 22.;

/// What the lines of a page of a series were built for. A change measures them again.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SeriesListKey {
    columns: usize,
    /// The tile width, as bits: a new width gives new tile heights.
    tile: u32,
    places: usize,
    version: u64,
    theme: (bool, ryn_api::Accent),
}

impl LibraryWindow {
    /// Turns "Group series" of the Sort menu on or off. The menu stays open.
    pub fn set_group_series(&mut self, on: bool, cx: &mut Context<Self>) {
        let appearance = Appearance {
            group_series: on,
            ..self.state.appearance
        };
        self.set_appearance(appearance, cx);
        self.refresh(cx);
    }

    pub fn open_series(&mut self, name: &str, cx: &mut Context<Self>) {
        self.lists.series_list_key = None;
        self.nav(|s| s.open_series_page(name));
        self.load_series(cx);
        cx.notify();
    }

    /// Loads the page of the series that the state names. A series without books (the
    /// last book left it) goes back to the library.
    pub(crate) fn load_series(&mut self, cx: &mut Context<Self>) {
        let library = self.library();
        let Some(request) = self.state.series.load_request(library) else {
            return;
        };
        let asked = request.clone();
        self.call(
            None,
            cx,
            move |backend| ryn_view::series::actions::load_series(backend, &request),
            move |view, page, cx| {
                // The page of an earlier load, or of another library, changes nothing.
                let SeriesPageApplied::Shown { go } = view.state.apply_series_page(&asked, page)
                else {
                    return;
                };
                view.lists.series_version += 1;
                if let Some(screen) = go {
                    view.go(screen, cx);
                }
                cx.notify();
            },
        );
    }

    pub(crate) fn click_series(
        &mut self,
        row: &BookRow,
        modifiers: Modifiers,
        cx: &mut Context<Self>,
    ) {
        let Some(group) = &row.series_group else {
            return;
        };
        if modifiers.secondary() {
            self.state.toggle_series_selection(row);
            self.desk.menu = None;
            cx.notify();
        } else if modifiers.shift {
            self.click_book(row.id, modifiers, cx);
        } else {
            let name = group.name.clone();
            self.open_series(&name, cx);
        }
    }

    fn open_series_book(&mut self, book: BookId, cx: &mut Context<Self>) {
        match self.state.book_open(book) {
            state::BookOpen::Away => self.book_not_available(book, cx),
            state::BookOpen::Open => {
                self.select_book_by(book, |s| s.open_book_from_series(book), cx);
            }
        }
    }

    fn open_series_next(&mut self, cx: &mut Context<Self>) {
        let Some(next) = self.state.series.next_request() else {
            return;
        };
        self.open_series_book(next.book, cx);
        if self.state.reads_next(next) {
            self.open_reader_as(false, cx);
        }
    }

    /// The stack of a series (`.pile`): the first books in the order of the series, the
    /// first one in front (`SeriesGroup::stack`). Two books show two covers, at the front and
    /// the back place. `width` is the width of a normal cover, and the stack takes its
    /// place. A book without a cover image shows its drawn cover.
    pub(crate) fn series_stack(
        &self,
        t: &Theme,
        group: &SeriesGroup,
        width: f32,
        small: bool,
    ) -> Div {
        let height = (width * 1.5).round();
        let cover = (width * STACK_COVER).round();
        let books = group.stack();
        let places: &[((f32, f32), f32)] = if books.len() < 3 {
            &[(FRONT, 0.), (BACK, BACK_SHADE)]
        } else {
            &[(FRONT, 0.), (MIDDLE, MIDDLE_SHADE), (BACK, BACK_SHADE)]
        };
        let (shadow, radius) = if small {
            (&SMALL_STACK_SHADOW, SMALL_STACK_RADIUS)
        } else {
            (&STACK_SHADOW, STACK_RADIUS)
        };
        let mut stack = div()
            .debug_selector(|| "series-stack".into())
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(height));
        // The back cover first: the front cover lies over it.
        for (row, ((left, top), shade)) in books.iter().zip(places.iter()).rev() {
            let author = row.authors.first().cloned().unwrap_or_default();
            let id = row.id;
            stack = stack.child(
                div()
                    .debug_selector(move || format!("stack-cover {}", id.0))
                    .absolute()
                    .left(px(width * left))
                    .top(px(height * top))
                    .rounded(px(radius))
                    .shadow(theme::shadows(shadow))
                    .child(ui::cover_in_stack(
                        t,
                        row.thumb_path.as_ref(),
                        cover,
                        radius,
                        &self.covers,
                    ))
                    .when(row.thumb_path.is_none(), |d| {
                        // The author of a narrow cover uses the room up to the edge.
                        d.child(ui::blank_cover_words(t, cover, &row.title, &author).pr(px(6.)))
                    })
                    .when(*shade > 0., |d| {
                        d.child(
                            div()
                                .absolute()
                                .inset_0()
                                .rounded(px(radius))
                                .bg(c(u32::from((shade * 255.).round() as u8))),
                        )
                    }),
            );
        }
        stack
    }

    /// The tile of a series (`.tile.stack`): the stack, the name of the series on up to
    /// two lines, and what the tile counts.
    pub(crate) fn render_series_tile(
        &self,
        t: &Theme,
        row: &BookRow,
        group: &SeriesGroup,
        width: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let id = row.id;
        let colors = &t.colors;
        let picked = self.state.row_selected(row);
        let group_name: SharedString = format!("tile-{}", id.0).into();
        let new = self.state.row_is_new(row);
        let clicked = row.clone();
        // The tile is a book of the cursor of the books, as the tile of a book is
        // (`library::cursor`): under the cursor it holds the focus of the books, and it is
        // no tab stop of its own. Otherwise the arrow keys move the cursor onto it, the
        // focus falls to the window, and on it the arrow keys do nothing
        // (`docs/ui/accessibility.md`, "The robots").
        let cursor = self.desk.cursor_shown == Some(id);
        div()
            .id(("tile", id.0 as usize))
            .when(cursor, |d| d.track_focus(&self.focus.books))
            .when(!cursor, |d| d.no_tab())
            .debug_selector(move || format!("series-tile {}", id.0))
            .group(group_name.clone())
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
                this.click_series(&clicked, event.modifiers(), cx)
            }))
            .child(
                self.series_stack(t, group, width, false)
                    .group_hover(group_name, |s| s.top(px(-3.)))
                    // A book of the last add keeps an accent ring (`.tile.new`).
                    .when(new, |d| {
                        d.child(
                            div()
                                .debug_selector(|| "new-tile".into())
                                .absolute()
                                .top(px(-4.))
                                .left(px(-4.))
                                .right(px(-4.))
                                .bottom(px(-4.))
                                .rounded(px(t.shape.cover + 4.))
                                .border_2()
                                .border_color(c(colors.accent)),
                        )
                    }),
            )
            // No strip on a series tile, but the slot of the row of a strip (`.sbar`,
            // 12 px), so that the name aligns with the titles of the row
            // (`docs/features.md`, row 3).
            .when(self.state.appearance.progress_under_covers, |d| {
                d.child(
                    div()
                        .debug_selector(move || format!("series-strip {}", id.0))
                        .mt(px(10.))
                        .h(px(12.)),
                )
            })
            .child(
                div()
                    .debug_selector(move || format!("series-title {}", id.0))
                    .mt(px(10.))
                    .w(px(width))
                    .text_size(px(13.))
                    .line_height(px(17.))
                    .font_weight(FontWeight(500.))
                    .child(crate::fit::fit_text(group.name.clone(), 2)),
            )
            .child(
                div()
                    .debug_selector(move || format!("series-line {}", id.0))
                    .w(px(width))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(c(colors.ink_2))
                    .min_w_0()
                    // A translation can take a second line, after the dot: the count of
                    // the read books shows ("6-இல் 5 · படித்தவை: 2").
                    .child(crate::fit::fit_text(
                        ryn_api::text_units::dots_after_words(
                            &ryn_view::library::series_tile_line(group),
                        ),
                        2,
                    )),
            )
            .when(picked, |d| d.child(crate::library::grid::pick_badge(t)))
            .when(self.state.row_away(row), |d| d.child(ui::away_wash(t)))
    }

    pub(crate) fn render_series(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = self.state.series.name.clone().unwrap_or_default();
        let toolbar = self.render_series_toolbar(t, &name, window, cx);
        let viewport = f32::from(window.viewport_size().width);
        let width = viewport
            - crate::window::sidebar_width(viewport)
            - 2. * crate::library::grid::BODY_PAD_X;
        let page = self.state.series.page.clone();
        let head = page.as_ref().map(|page| {
            let next = page.next.as_ref().map(|next| {
                ui::button("series-next", Kind::Normal)
                    .size(Size::Small)
                    .label(ryn_view::library::series_next_label(next))
                    .build(t)
                    .debug_selector(|| "series-next".into())
                    .flex_none()
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_series_next(cx)))
            });
            div()
                .debug_selector(|| "series-head".into())
                .flex()
                .items_start()
                .gap(px(10.))
                .px(px(crate::library::grid::BODY_PAD_X))
                .pt(px(12.))
                .child(
                    ui::sm(t)
                        .flex_1()
                        .min_w_0()
                        .text_color(c(t.colors.ink_2))
                        .child(ryn_view::library::series_page_line(page)),
                )
                .children(next)
        });
        let books = self.render_series_books(t, width, cx);
        self.page(t)
            .child(toolbar)
            .children(head)
            .child(books)
            .into_any_element()
    }

    fn render_series_toolbar(
        &mut self,
        t: &Theme,
        name: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let focused = self.inputs.search.focus_handle(cx).is_focused(window);
        // The search searches the library: a press in it goes there.
        let search = div()
            .flex_shrink()
            .min_w_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, cx| {
                    this.go(Screen::Library, cx);
                    this.focus_search(window, cx);
                }),
            )
            .child(self.search_box(t, crate::library::grid::SEARCH_WIDTH, focused));
        ui::toolbar(t, false)
            .debug_selector(|| "series-header".into())
            .child(
                ui::button("series-back", Kind::Ghost)
                    .icon(Icon::Back)
                    .icon_px(13.)
                    .build(t)
                    .debug_selector(|| "series-back".into())
                    .ml(px(-10.))
                    .tooltip(|_, cx| {
                        cx.new(|_| ui::Tooltip(ryn_text::text!("series-back").into()))
                            .into()
                    })
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.go(Screen::Library, cx)),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .type_style(&crate::theme::ty::H1)
                    .text_color(c(t.colors.ink))
                    .overflow_hidden()
                    .child(crate::fit::fit_text(name.to_owned(), 1)),
            )
            .child(search)
            // "Add books" with its arrow, as in the library (`LibrarySeries.dc.html`, `.split`).
            .when(self.state.server.connection.can_add_books(), |d| {
                let add = ryn_text::text!("series-add-books");
                d.child(self.add_books_control(t, add, true, cx))
            })
            .children(crate::chrome::bar_controls(
                t,
                self.chrome,
                crate::chrome::Set::All,
            ))
    }

    fn render_series_books(&mut self, t: &Theme, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let places = self
            .state
            .series
            .page
            .as_ref()
            .map_or(0, |page| page.places.len());
        let min = if self.state.appearance.larger_covers {
            TILE_MIN_LARGE
        } else {
            TILE_MIN
        };
        // The tiles keep their fractional width, as the `1fr` columns of the board: the
        // last column ends at the right edge of the head (`LibrarySeries.dc.html`).
        let (columns, tile) = grid_columns(width, min);
        let lines = places.div_ceil(columns);
        let key = SeriesListKey {
            columns,
            tile: tile.to_bits(),
            places,
            version: self.lists.series_version,
            theme: (t.dark, t.accent),
        };
        if self.lists.series_list_key != Some(key) {
            let same_lines = self
                .lists
                .series_list_key
                .is_some_and(|old| old.columns == columns);
            let top = self.lists.series_list.logical_scroll_top();
            self.lists.series_list.reset(lines);
            if same_lines {
                self.lists.series_list.scroll_to(top);
            }
            self.lists.series_list_key = Some(key);
        }
        let view = cx.entity();
        list(self.lists.series_list.clone(), move |line, _, cx| {
            view.update(cx, |this, cx| {
                let t = theme::active(cx);
                let from = line * columns;
                this.render_series_line(t, from, columns, tile, line + 1 == lines, cx)
            })
        })
        .flex_1()
        .min_h_0()
        .pt(px(12.))
        .pb(px(48.))
        .into_any_element()
    }

    fn render_series_line(
        &self,
        t: &Theme,
        from: usize,
        columns: usize,
        tile: f32,
        last: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut tiles = div().flex().items_start().gap(px(COLUMN_GAP));
        if let Some(page) = &self.state.series.page {
            for place in page.places.iter().skip(from).take(columns) {
                tiles = tiles.child(match place {
                    SeriesPlace::Book {
                        number,
                        row,
                        finished,
                    } => self
                        .render_series_book(t, *number, row, *finished, tile, cx)
                        .into_any_element(),
                    SeriesPlace::Missing { from, to } => {
                        render_series_gap(t, *from, *to, tile).into_any_element()
                    }
                });
            }
        }
        div()
            .px(px(crate::library::grid::BODY_PAD_X))
            .when(!last, |d| d.pb(px(ROW_GAP)))
            .child(tiles)
            .into_any_element()
    }

    fn render_series_book(
        &self,
        t: &Theme,
        number: f64,
        row: &BookRow,
        finished: bool,
        width: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let id = row.id;
        let colors = &t.colors;
        let author = row.authors.first().cloned().unwrap_or_default();
        // Under the pointer, the cover rises 3 px and has the ring of `.tile:hover .cover`
        // (`ui::cover_rings`), as a tile of the grid. The rise moves the layout, so it
        // follows the hovered book of the window, not a hover style.
        let hovered = self.desk.hovered_book == Some(id);
        let progress = self.state.appearance.progress_under_covers && row.in_progress();
        div()
            .id(("series-book", id.0 as usize))
            .debug_selector(move || format!("series-book {}", id.0))
            .relative()
            .w(px(width))
            .flex_none()
            .flex()
            .flex_col()
            .min_w_0()
            .cursor_pointer()
            .on_hover(cx.listener(move |this, on: &bool, _, cx| this.hover_book(id, *on, cx)))
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                if !crate::library::book_menu::control_click(event.modifiers()) {
                    this.open_series_book(id, cx)
                }
            }))
            // A right click, or a Control-click on a Mac, opens the menu of the book at the
            // pointer, over the page of the series (`crate::library::book_menu`).
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    this.book_menu_at(id, event.position, cx)
                }),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    if crate::library::book_menu::control_click(event.modifiers) {
                        this.book_menu_at(id, event.position, cx)
                    }
                }),
            )
            .child(
                div()
                    .debug_selector(move || format!("series-book-cover {}", id.0))
                    .relative()
                    .rounded(px(t.shape.cover))
                    .when(hovered, |d| d.top(px(-3.)))
                    .child(ui::cover_in(
                        t,
                        row.thumb_path.as_ref(),
                        width,
                        false,
                        &self.covers,
                    ))
                    .when(row.thumb_path.is_none(), |d| {
                        d.child(
                            ui::blank_cover_words(t, width, &row.title, &author)
                                .pt(px(DRAWN_TITLE_TOP)),
                        )
                    })
                    // After the cover, so that its shadow stays under the rings.
                    .children(
                        hovered
                            .then(|| ui::cover_rings(t, colors.ctrl_line))
                            .into_iter()
                            .flatten(),
                    )
                    .child(number_badge(t, &ryn_view::library::series_number(number)))
                    .when(finished, |d| d.child(finished_mark(t, id))),
            )
            .when(progress, |d| {
                // The bar is the reading progress of the book: it has the title as its name.
                d.child(
                    ui::meter(t, row.percent_read.unwrap_or(0.), 4., row.title.clone()).mt(px(10.)),
                )
            })
            .child(
                div()
                    .mt(px(10.))
                    .w(px(width))
                    .text_size(px(13.))
                    .line_height(px(17.))
                    .font_weight(FontWeight(500.))
                    .child(crate::fit::fit_text(row.title.clone(), 2)),
            )
            .when(self.state.book_away(id), |d| d.child(ui::away_wash(t)))
    }
}

/// The number of a book, or of an empty place, on its cover (`.no`).
fn number_badge(t: &Theme, number: &str) -> Div {
    let shadow = [theme::Shadow::new(0., 1., 2., 0., 0x0d10_1740)];
    div()
        .debug_selector(|| "series-number".into())
        .absolute()
        .left(px(BADGE_INSET))
        .top(px(BADGE_INSET))
        .min_w(px(BADGE))
        .h(px(BADGE))
        .px(px(5.))
        .rounded(px(BADGE / 2.))
        .bg(c(t.colors.panel))
        .shadow(theme::shadows(&shadow))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(11.5))
        .line_height(px(BADGE))
        .font_weight(FontWeight(600.))
        .text_color(c(t.colors.ink))
        .tnum()
        .child(number.to_owned())
}

/// The mark of a finished book (`.done`): a check on a `positive` disc.
fn finished_mark(t: &Theme, book: BookId) -> Div {
    div()
        .debug_selector(move || format!("series-finished {}", book.0))
        .absolute()
        .right(px(BADGE_INSET))
        .top(px(BADGE_INSET))
        .size(px(BADGE))
        .rounded_full()
        .bg(c(t.colors.positive))
        .flex()
        .items_center()
        .justify_center()
        .child(icon(Icon::Check, 12., c(0xffffffff)))
}

/// An empty place (`.gap`): the number, "Not in this library", and "Book 4" under it.
fn render_series_gap(t: &Theme, from: u32, to: u32, width: f32) -> Div {
    let colors = &t.colors;
    let (badge, title) = ryn_view::library::series_gap_labels(from, to);
    div()
        .debug_selector(move || format!("series-gap {from}"))
        .relative()
        .w(px(width))
        .flex_none()
        .flex()
        .flex_col()
        .min_w_0()
        .child(
            div()
                .relative()
                .w(px(width))
                .h(px((width * 1.5).round()))
                .rounded(px(t.shape.cover))
                .border(px(1.5))
                .border_dashed()
                .border_color(c(colors.ctrl_line))
                .flex()
                .items_center()
                .justify_center()
                .p(px(10.))
                // The text wraps inside the dashed box.
                .child(
                    ui::sm(t)
                        .debug_selector(move || format!("series-gap-text {from}"))
                        .max_w_full()
                        .min_w_0()
                        .text_center()
                        .text_color(c(colors.ink_2))
                        .child(ryn_text::text!("series-not-in-library")),
                )
                .child(number_badge(t, &badge)),
        )
        .child(
            div()
                .mt(px(10.))
                .text_size(px(13.))
                .line_height(px(17.))
                .text_color(c(colors.ink_2))
                .child(title),
        )
}
