use gpui::{Pixels, Point, point};
use ryn_api::BookEntry;
use ryn_text::text;
use ryn_view::book_sources::{EntryMenuItem, NoticeAction};

use super::tile::action_icon;
use crate::window::prelude::*;

const GENRE_MENU_WIDTH: f32 = 240.;
/// The room of the window over and under the menu of the genres.
const GENRE_MENU_ROOM: f32 = 160.;
const BOOK_MENU_WIDTH: f32 = 220.;

impl LibraryWindow {
    pub(super) fn render_genre_menu(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let sources = &self.state.book_sources;
        let genres = sources.list.iter().flat_map(|list| &list.genres);
        let chosen = sources.genre.as_deref();
        let height = f32::from(window.viewport_size().height) - GENRE_MENU_ROOM;
        let item = |n: usize, genre: Option<&str>, count: usize, cx: &mut Context<Self>| {
            let name = genre.map(str::to_owned);
            let label = genre.unwrap_or(text!("book-sources-genre-all"));
            let count = ryn_view::format::grouped(count as u64);
            ui::menu_item_counted(t, ("source-genre-item", n), label, count, genre == chosen)
                .debug_selector(move || format!("source-genre-item {n}"))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.choose_source_genre(name.clone(), cx)
                }))
        };
        let mut menu = ui::menu(t, "source-genre-menu")
            .a11y(gpui::A11y::labeled(
                gpui::Role::Menu,
                text!("book-sources-genre-menu-spoken"),
            ))
            .debug_selector(|| "source-genre-menu".into())
            .w(px(GENRE_MENU_WIDTH))
            .max_h(px(height.max(0.)))
            .overflow_y_scroll()
            .child(item(0, None, sources.entries().len(), cx))
            .child(ui::menu_rule(t));
        for (n, (genre, count)) in genres.enumerate() {
            menu = menu.child(item(n + 1, Some(genre), *count, cx));
        }
        menu.into_any_element()
    }

    pub(super) fn source_menu_at(&mut self, id: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        let spot = SourceMenuSpot::Pointer(
            f32::from(at.x).round() as i32,
            f32::from(at.y).round() as i32,
        );
        self.open_source_menu(id, spot, cx);
    }

    pub fn open_source_menu(&mut self, id: &str, spot: SourceMenuSpot, cx: &mut Context<Self>) {
        self.sources.hovered = None;
        self.sources.cursor = Some(id.to_owned());
        self.sources.menu_book = Some(id.to_owned());
        self.desk.menu = Some(Menu::SourceBook(spot));
        cx.notify();
    }

    /// The menu key on the grid.
    pub(crate) fn source_menu_of_cursor(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.focus.books.is_focused(window)
            && let Some(id) = self.sources.cursor_shown.clone()
        {
            self.open_source_menu(&id, SourceMenuSpot::Tile, cx);
        }
    }

    pub(super) fn source_menu_beside(&self, id: &str) -> bool {
        self.desk.menu == Some(Menu::SourceBook(SourceMenuSpot::Tile))
            && self.sources.menu_book.as_deref() == Some(id)
    }

    /// The menu at the pointer.
    pub(crate) fn render_source_menu(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let Some(Menu::SourceBook(SourceMenuSpot::Pointer(x, y))) = self.desk.menu else {
            return None;
        };
        if self.state.screen != Screen::BookSources {
            return None;
        }
        let id = self.sources.menu_book.as_deref()?;
        let entry = self.state.book_sources.entry(id)?;
        Some(
            deferred(
                anchored()
                    .position(point(px(x as f32), px(y as f32)))
                    .snap_to_window_with_margin(px(8.))
                    .child(self.source_book_menu(t, entry, cx)),
            )
            .with_priority(2)
            .into_any_element(),
        )
    }

    /// `room`: from the right edge of the tile to the edge of the window.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn with_source_menu(
        &self,
        t: &Theme,
        tile: Stateful<Div>,
        entry: &BookEntry,
        width: f32,
        room: f32,
        after_another: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self.source_menu_beside(&entry.id) {
            return tile.into_any_element();
        }
        let at_left = room < BOOK_MENU_WIDTH && after_another;
        let heading = ui::menu_heading(t, ryn_view::book::short_title(&entry.title));
        let menu = self.source_book_menu(t, entry, cx);
        // The name of the menu says the title.
        let menu = menu.heading(heading.a11y_hidden());
        crate::book::screen::menu_beside(tile, menu, width + 8., 12., at_left)
    }

    fn source_book_menu(
        &self,
        t: &Theme,
        entry: &BookEntry,
        cx: &mut Context<Self>,
    ) -> SourceBookMenu {
        let items = self.state.entry_menu(&entry.id).into_iter();
        let items = items.enumerate().map(|(n, item)| {
            let id = entry.id.clone();
            let glyph = match item {
                EntryMenuItem::Open => Icon::Book,
                EntryMenuItem::Act(action) => action_icon(action).unwrap_or(Icon::Close),
                EntryMenuItem::Stop => Icon::Stop,
                EntryMenuItem::Continue => Icon::Play,
                EntryMenuItem::Select => Icon::Select,
                EntryMenuItem::Deselect => Icon::Deselect,
            };
            let row = ui::menu_action(("source-menu-item", n), glyph, item.label()).build(t);
            let row = match item.spoken() {
                Some(spoken) => row.a11y(gpui::A11y::labeled(gpui::Role::MenuItem, spoken)),
                None => row,
            };
            row.debug_selector(move || format!("source-menu-item {n}"))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.choose_source_menu(&id, item, cx)
                }))
        });
        let mut items: Vec<_> = items.collect();
        let select = items.pop();
        let title = ryn_view::book::short_title(&entry.title);
        SourceBookMenu {
            frame: ui::menu(t, "source-book-menu")
                .a11y(gpui::A11y::labeled(
                    gpui::Role::Menu,
                    text!("book-sources-menu-spoken", title = title),
                ))
                .debug_selector(|| "source-book-menu".into())
                .min_w(px(BOOK_MENU_WIDTH)),
            heading: None,
            items,
            rule: ui::menu_rule(t),
            select,
        }
    }

    fn choose_source_menu(&mut self, id: &str, item: EntryMenuItem, cx: &mut Context<Self>) {
        self.focus_source_book(id, cx);
        match item {
            EntryMenuItem::Open => self.open_source_entry(id, cx),
            EntryMenuItem::Act(action) => self.act_on_entry(id, action, cx),
            EntryMenuItem::Stop => self.notice_action(NoticeAction::Stop, cx),
            EntryMenuItem::Continue => self.notice_action(NoticeAction::Continue, cx),
            EntryMenuItem::Select | EntryMenuItem::Deselect => self.toggle_source_book(id, cx),
        }
    }
}

/// The menu of one book. Only the menu of the keyboard has a heading.
#[derive(IntoElement)]
struct SourceBookMenu {
    frame: Stateful<Div>,
    heading: Option<Div>,
    items: Vec<Stateful<Div>>,
    rule: Div,
    select: Option<Stateful<Div>>,
}

impl SourceBookMenu {
    fn heading(mut self, heading: Div) -> SourceBookMenu {
        self.heading = Some(heading);
        self
    }
}

impl gpui::RenderOnce for SourceBookMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        // The last item acts on the selection, not on the book.
        self.frame
            .children(self.heading)
            .children(self.items)
            .child(self.rule)
            .children(self.select)
    }
}
