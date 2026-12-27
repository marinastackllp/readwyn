use gpui::{KeyDownEvent, ListOffset, list};
use ryn_text::text;
use ryn_view::book_sources::ListPlace;

use super::SourceFocus;
use crate::library::grid::{
    BODY_PAD_X, COLUMN_GAP, ROW_GAP, TILE_MIN, TILE_MIN_LARGE, grid_columns,
};
use crate::many::bar::BOOKS_BOTTOM;
use crate::window::prelude::*;

const HEAD_GAP: f32 = 20.;
/// The part of a gap that belongs to the line under it. The ring, the circle, and the ground of a
/// tile go over the cover, and the list cuts all that is not in the line.
const TILE_ROOM: f32 = 12.;
const HEAD_TEXT: f32 = 300.;
const PLACE_LINE: f32 = 380.;
const GENRE_MENU_TOP: f32 = 38.;
const GENRE_LABEL_MAX: f32 = 220.;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ListKey {
    columns: usize,
    tile: u32,
    count: usize,
    version: u64,
    theme: (bool, ryn_api::Accent),
}

impl LibraryWindow {
    pub(crate) fn render_book_source(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.sources.drawn.clear();
        // After the draw, which gives the tiles.
        let view = cx.entity();
        cx.defer(move |cx| view.update(cx, |this, cx| this.load_source_covers(cx)));
        if let Some(entry) = self.state.book_sources.open.clone() {
            return self.render_source_book(t, &entry, window, cx);
        }
        let asked = self.take_source_focus(window);
        let bar = self.render_source_bar(t, cx);
        let toolbar = self.render_source_toolbar(t, cx);
        let body = match self.state.book_sources.place() {
            ListPlace::Books => self.render_source_books(t, asked, window, cx),
            place => self.render_source_without_books(t, place, window, cx),
        };
        self.page(t)
            .debug_selector(|| "book-source".into())
            .child(toolbar)
            .child(body)
            .children(bar)
            .into_any_element()
    }

    fn source_columns(&self, window: &Window) -> (usize, f32) {
        let viewport = f32::from(window.viewport_size().width);
        let width = viewport - crate::window::sidebar_width(viewport) - 2. * BODY_PAD_X;
        let min = if self.state.appearance.larger_covers {
            TILE_MIN_LARGE
        } else {
            TILE_MIN
        };
        grid_columns(width, min)
    }

    fn take_source_focus(&mut self, window: &mut Window) -> bool {
        let books = self.source_books_show();
        let loading = self.state.book_sources.place() == ListPlace::Loading;
        let notice = self.source_notice_has_button();
        let download = books && self.state.download_shown_label().is_some();
        let bar = self.state.source_selection_bar();
        let bar_download = bar.as_ref().is_some_and(|bar| bar.download.is_some());
        let handles = &self.sources.handles;
        let focused = |handle: &FocusHandle| handle.is_focused(window);
        // The control with the focus went away: without this, the focus falls to the window.
        let gone = (!notice && focused(&handles.notice))
            || (!download && focused(&handles.download))
            || (!books && focused(&handles.genre))
            || focused(&handles.page_action)
            || (!bar_download && focused(&self.many.bar_focus))
            || (bar.is_none() && focused(&self.many.clear_focus));
        let back = focused(&handles.back);
        let wanted = match self.sources.focus.take() {
            Some(focus) => focus,
            None if gone => SourceFocus::Books,
            None if books && self.sources.waits_for_books => {
                self.sources.waits_for_books = false;
                if !back {
                    return false;
                }
                SourceFocus::Books
            }
            None => return false,
        };
        let handle = match wanted {
            SourceFocus::Notice if notice => &handles.notice,
            SourceFocus::Genre if books => &handles.genre,
            SourceFocus::Download if download => &handles.download,
            _ if books => {
                window.focus(&self.focus.books);
                return true;
            }
            _ => {
                self.sources.waits_for_books = loading;
                &handles.back
            }
        };
        window.focus(handle);
        false
    }

    fn render_source_toolbar(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        ui::toolbar(t, false)
            .debug_selector(|| "source-header".into())
            .child(
                ui::button("source-back", Kind::Ghost)
                    .icon(Icon::Back)
                    .icon_px(13.)
                    .tooltip(text!("book-sources-back"))
                    .build(t)
                    .debug_selector(|| "source-back".into())
                    .track_focus(&self.sources.handles.back)
                    .ml(px(-10.))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.back_from_source(cx))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .type_style(&theme::ty::H1)
                    .text_color(c(t.colors.ink))
                    .overflow_hidden()
                    .child(crate::fit::fit_text(
                        self.state.book_sources.source_name().to_owned(),
                        1,
                    )),
            )
            .children(crate::chrome::bar_controls(
                t,
                self.chrome,
                crate::chrome::Set::All,
            ))
    }

    fn render_source_head(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let (words, free) = ryn_view::book_sources::about();
        let grey = words.rfind(&free).map(|at| {
            let style = gpui::HighlightStyle {
                color: Some(c(t.colors.ink_2)),
                ..Default::default()
            };
            (at..at + free.len(), style)
        });
        let count = self.state.source_count_line();
        let loading = self.state.book_sources.place() == ListPlace::Loading;
        let text = div()
            .flex_grow()
            .flex_shrink()
            .flex_basis(px(HEAD_TEXT))
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(div().child(gpui::StyledText::new(words).with_highlights(grey)))
            .children(count.map(|count| {
                ui::sm(t)
                    .debug_selector(|| "source-count".into())
                    .text_color(c(t.colors.ink_2))
                    .tnum()
                    .child(count)
            }))
            .when(loading && self.sources.skeleton, |d| {
                d.child(
                    ui::skeleton(t, Some(180.), 12.)
                        .max_w_full()
                        .mt(px(3.))
                        .mb(px(2.)),
                )
            });
        let under = self.sources.controls_under.clone();
        let menu_open = self.desk.menu == Some(Menu::SourceGenre);
        let controls = self.source_books_show().then(|| {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.))
                .child(self.render_genre_button(t, window, cx))
                .children(self.render_download_shown(t, cx))
        });
        div()
            .debug_selector(|| "source-head".into())
            // An item of a list has the width of its content.
            .w_full()
            .px(px(BODY_PAD_X))
            .pt(px(12.))
            .pb(px(HEAD_GAP))
            .flex()
            .flex_col()
            .gap(px(HEAD_GAP))
            .children(self.render_source_notice(t, cx))
            .child(
                div()
                    .on_children_prepainted(move |parts, window, _| {
                        let [words, controls] = parts[..] else {
                            return;
                        };
                        let now = controls.top() >= words.bottom();
                        // The window ignores a refresh while it draws.
                        if under.replace(now) != now && menu_open {
                            window.on_next_frame(|window, _| window.refresh());
                        }
                    })
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x(px(16.))
                    .gap_y(px(12.))
                    .child(text)
                    .children(controls),
            )
    }

    fn render_genre_button(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let sources = &self.state.book_sources;
        let open = self.desk.menu == Some(Menu::SourceGenre);
        let button = ui::button("source-genre", Kind::Normal)
            .label(sources.genre_label())
            .spoken(sources.genre_label())
            .label_max(GENRE_LABEL_MAX)
            .caret()
            .on(sources.genre.is_some())
            .pressed(open)
            .menu_open(open)
            .build(t)
            .debug_selector(|| "source-genre".into())
            .track_focus(&self.sources.handles.genre)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let stroke = &event.keystroke;
                if stroke.key == "down" && !stroke.modifiers.modified() && this.desk.menu.is_none()
                {
                    cx.stop_propagation();
                    this.toggle_menu(Menu::SourceGenre, cx);
                }
            }))
            .on_click(
                cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::SourceGenre, cx)),
            );
        let menu = open.then(|| self.render_genre_menu(t, window, cx));
        // At the left edge of the page the menu has no room to its left.
        let right = !self.sources.controls_under.get();
        self.anchor(button, menu, GENRE_MENU_TOP, right)
    }

    fn render_download_shown(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let label = self.state.download_shown_label()?;
        Some(
            ui::button("source-download", Kind::Normal)
                .icon(Icon::Download)
                .label(label)
                .build(t)
                .debug_selector(|| "source-download".into())
                .track_focus(&self.sources.handles.download)
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.ask_download_shown(window, cx)
                })),
        )
    }

    fn render_source_without_books(
        &mut self,
        t: &Theme,
        place: ListPlace,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let section = match place {
            ListPlace::Loading => self
                .sources
                .skeleton
                .then(|| self.render_source_skeleton(t, window)),
            ListPlace::Books => None,
            ListPlace::Empty => Some(place_words(
                t,
                text!("book-sources-empty"),
                text!("book-sources-empty-line"),
            )),
            ListPlace::Missing {
                title,
                line,
                trying,
            } => {
                let again =
                    ui::button("source-try-again", Kind::Normal)
                        .size(Size::Small)
                        .label(text!("book-sources-list-try-again"))
                        .disabled(trying)
                        .build(t)
                        .debug_selector(|| "source-try-again".into())
                        .track_focus(&self.sources.handles.notice)
                        // It keeps the focus while the list loads.
                        .tab_control()
                        .mt(px(8.))
                        .when(!trying, |d| {
                            d.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.try_source_list_again(cx)
                            }))
                        });
                Some(place_words(t, title, line).child(again))
            }
        };
        div()
            .id("source-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(self.render_source_head(t, window, cx))
            .children(section)
            .into_any_element()
    }

    fn render_source_skeleton(&self, t: &Theme, window: &Window) -> Div {
        let (columns, tile) = self.source_columns(window);
        let one = || {
            div()
                .w(px(tile))
                .flex_none()
                .flex()
                .flex_col()
                .child(ui::skeleton_rounded(t, None, tile * 1.5, t.shape.cover))
                .child(ui::skeleton(t, Some(tile * 0.8), 11.).mt(px(27.)))
                .child(
                    ui::skeleton(t, Some(tile * 0.56), 10.)
                        .mt(px(7.))
                        .mb(px(19.)),
                )
        };
        let line = || {
            div()
                .flex()
                .gap(px(COLUMN_GAP))
                .children((0..columns).map(|_| one()))
        };
        div()
            .debug_selector(|| "source-skeleton".into())
            .relative()
            .px(px(BODY_PAD_X))
            .flex()
            .flex_col()
            .gap(px(ROW_GAP))
            .child(
                div().id("source-loading").absolute().size_0().a11y(
                    gpui::A11y::new(gpui::Role::Status)
                        .label(text!("book-sources-loading"))
                        .live(gpui::Live::Polite),
                ),
            )
            .children((0..3).map(|_| line()))
    }

    fn render_source_books(
        &mut self,
        t: &Theme,
        asked: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (columns, tile) = self.source_columns(window);
        let count = self.state.book_sources.shown_count();
        let items = count.div_ceil(columns) + 1;
        let key = ListKey {
            columns,
            tile: tile.to_bits(),
            count,
            version: self.sources.version,
            theme: (t.dark, t.accent),
        };
        let measured = self.sources.list_key == Some(key);
        if !measured {
            let top = self.sources.list.logical_scroll_top();
            self.sources.list.reset(items);
            if let Some(old) = self.sources.list_key {
                let line = match top.item_ix.checked_sub(1) {
                    Some(line) => line * old.columns / columns + 1,
                    None => 0,
                };
                self.sources.list.scroll_to(ListOffset {
                    item_ix: line,
                    offset_in_item: if old.columns == columns {
                        top.offset_in_item
                    } else {
                        px(0.)
                    },
                });
            }
            self.sources.list_key = Some(key);
        }
        self.sources.columns = columns;
        self.follow_source_cursor();
        if asked {
            self.reveal_source_cursor();
        } else if measured && !self.focus.books.is_focused(window) {
            self.source_cursor_to_drawn_book();
        }
        self.sources.said_selected = self.said_source_selection(window);
        let view = cx.entity();
        let books = list(self.sources.list.clone(), move |item, window, cx| {
            view.update(cx, |this, cx| {
                let t = theme::active(cx);
                match item.checked_sub(1) {
                    None => this
                        .render_source_head(t, window, cx)
                        .pb(px(HEAD_GAP - TILE_ROOM))
                        .into_any_element(),
                    Some(line) => {
                        let last = item + 1 == items;
                        this.render_source_line(t, line * columns, tile, last, window, cx)
                    }
                }
            })
        })
        .flex_1()
        .min_h_0()
        .pb(px(self.source_books_bottom()));
        div()
            .debug_selector(|| "source-books".into())
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .on_key_down(cx.listener(Self::source_books_key))
            .child(books)
            .into_any_element()
    }

    fn render_source_line(
        &mut self,
        t: &Theme,
        from: usize,
        tile: f32,
        last: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let columns = self.sources.columns;
        let total = self.state.book_sources.shown_count();
        let mut tiles = div().flex().gap(px(COLUMN_GAP));
        for at in from..(from + columns).min(total) {
            let Some(entry) = self.state.book_sources.shown_at(at).cloned() else {
                continue;
            };
            if self.state.book_sources.covers.shown(&entry).is_none() {
                self.sources.drawn.push(entry.id.clone());
            }
            let drawn = self.render_source_tile(t, &entry, (at + 1, total), tile, window, cx);
            let room = (from + columns - at - 1) as f32 * (tile + COLUMN_GAP) + BODY_PAD_X - 8.;
            tiles = tiles.child(self.with_source_menu(t, drawn, &entry, tile, room, at > from, cx));
        }
        div()
            .px(px(BODY_PAD_X))
            .pt(px(TILE_ROOM))
            .when(!last, |d| d.pb(px(ROW_GAP - TILE_ROOM)))
            .child(tiles)
            .into_any_element()
    }

    fn follow_source_cursor(&mut self) {
        let sources = &self.state.book_sources;
        let wanted = self.sources.cursor.as_deref();
        let shown = wanted
            .filter(|id| sources.shown_place(id).is_some())
            .map(str::to_owned)
            .or_else(|| sources.shown_at(0).map(|entry| entry.id.clone()));
        self.sources.cursor_shown = shown;
    }

    fn source_cursor_item(&self) -> Option<usize> {
        let id = self.sources.cursor_shown.as_deref()?;
        let place = self.state.book_sources.shown_place(id)?;
        Some(place / self.sources.columns.max(1) + 1)
    }

    fn source_books_bottom(&self) -> f32 {
        if self.state.book_sources.selection.is_empty() {
            BOOKS_BOTTOM
        } else {
            self.many.bar.books_bottom()
        }
    }

    /// As `reveal_books_line`: a line far from the view has no height yet.
    fn reveal_source_cursor(&self) {
        let Some(item) = self.source_cursor_item() else {
            return;
        };
        let list = &self.sources.list;
        let view = list.viewport_bounds();
        // The bar of a selection covers the end of the view.
        let bottom = view.bottom() - px(self.source_books_bottom());
        match list.bounds_for_item(item) {
            Some(bounds) if bounds.top() >= view.top() && bounds.bottom() <= bottom => {}
            // The top of a line that is higher than the room stays in the view.
            Some(bounds) if bounds.top() > view.top() => {
                list.scroll_by((bounds.bottom() - bottom).min(bounds.top() - view.top()))
            }
            Some(_) => list.scroll_to_reveal_item(item),
            None => list.scroll_to(ListOffset {
                item_ix: if item == 1 { 0 } else { item },
                offset_in_item: px(0.),
            }),
        }
    }

    /// As `cursor_to_drawn_book` of the library.
    fn source_cursor_to_drawn_book(&mut self) {
        let Some(item) = self.source_cursor_item() else {
            return;
        };
        let list = &self.sources.list;
        let view = list.viewport_bounds();
        let drawn = list
            .bounds_for_item(item)
            .is_some_and(|bounds| bounds.bottom() > view.top() && bounds.top() < view.bottom());
        if drawn {
            return;
        }
        let line = list.logical_scroll_top().item_ix.saturating_sub(1);
        let first = self
            .state
            .book_sources
            .shown_at(line * self.sources.columns)
            .map(|entry| entry.id.clone());
        if first.is_some() {
            self.sources.cursor = first.clone();
            self.sources.cursor_shown = first;
        }
    }

    /// As `said_selection` of the library.
    fn said_source_selection(&self, window: &Window) -> Option<(String, bool)> {
        let book = self.sources.cursor_shown.clone()?;
        if !self.focus.books.is_focused(window) {
            return None;
        }
        match &self.sources.said_selected {
            Some((said, then)) if *said == book => Some((said.clone(), *then)),
            _ => {
                let selected = self.state.book_sources.selection.contains(book.clone());
                Some((book, selected))
            }
        }
    }

    fn source_books_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.focus.books.is_focused(window) {
            return;
        }
        // The controls over the grid are no tab stops while they are out of the view.
        let hidden_head = self.sources.list.logical_scroll_top().item_ix > 0;
        if crate::sheet::is_tab_or_shift_tab(event)
            && event.keystroke.modifiers.shift
            && hidden_head
        {
            self.sources.list.scroll_to(ListOffset::default());
            let download = self.state.download_shown_label().is_some();
            self.sources.focus = Some(if download {
                SourceFocus::Download
            } else {
                SourceFocus::Genre
            });
            window.set_focus_visible(true);
            cx.stop_propagation();
            cx.notify();
            return;
        }
        if event.keystroke.modifiers.modified() {
            return;
        }
        let sources = &self.state.book_sources;
        let shown = self.sources.cursor_shown.as_deref();
        let at = shown.and_then(|id| sources.shown_place(id)).unwrap_or(0);
        let Some(next) = ryn_view::library::cursor::cursor_step(
            at,
            sources.shown_count(),
            self.sources.columns,
            true,
            event.keystroke.key.as_str(),
        ) else {
            return;
        };
        cx.stop_propagation();
        self.sources.cursor = sources.shown_at(next).map(|entry| entry.id.clone());
        self.follow_source_cursor();
        self.reveal_source_cursor();
        window.set_focus_visible(true);
        cx.notify();
    }
}

fn place_words(t: &Theme, title: &str, line: &str) -> Div {
    div()
        .debug_selector(|| "source-place".into())
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .gap(px(6.))
        .px(px(32.))
        .pt(px(52. - HEAD_GAP))
        .pb(px(40.))
        .child(
            div()
                .text_size(px(16.))
                .line_height(px(21.))
                .font_weight(FontWeight(600.))
                .child(title.to_owned()),
        )
        .child(
            div()
                .max_w(px(PLACE_LINE))
                .text_color(c(t.colors.ink_2))
                .child(line.to_owned()),
        )
}
