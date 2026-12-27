use gpui::A11y;
use ryn_api::BookEntry;
use ryn_text::text;
use ryn_view::book_sources::{EntryAction, EntryState};

use crate::library::book_menu::control_click;
use crate::library::grid::{corner_badge, cover_badge, pick_badge};
use crate::window::prelude::*;

pub(super) fn action_icon(action: EntryAction) -> Option<Icon> {
    match action {
        EntryAction::Download => Some(Icon::Download),
        EntryAction::Read(_) => Some(Icon::Play),
        EntryAction::TryAgain => Some(Icon::Fetch),
        EntryAction::Skip => None,
    }
}

impl LibraryWindow {
    pub(super) fn render_source_tile(
        &self,
        t: &Theme,
        entry: &BookEntry,
        place: (usize, usize),
        width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let id: SharedString = entry.id.clone().into();
        let authors = ryn_view::book_sources::entry_authors(entry);
        let state = self.state.entry_state(&entry.id);
        let sources = &self.state.book_sources;
        let picked = sources.selection.contains(entry.id.clone());
        let hovered = self.sources.hovered.as_deref() == Some(entry.id.as_str());
        let cursor = self.sources.cursor_shown.as_deref() == Some(entry.id.as_str());
        let focused = cursor && window.focus_visible() && self.focus.books.is_focused(window);
        // The menu has the focus then, and its book keeps the ring.
        let focused = focused || self.source_menu_beside(&entry.id);
        let active = hovered || focused;
        let ring = (hovered && !focused).then_some(t.colors.ctrl_line);
        let cover = sources.covers.shown(entry).map(|cover| &cover.path);
        div()
            .id(SharedString::from(format!("source-tile-{id}")))
            .a11y(self.source_tile_a11y(entry, &authors, picked, place))
            .when(cursor, |d| d.track_focus(&self.focus.books))
            .when(!cursor, |d| d.no_tab())
            .focus_visible(|s| s)
            .debug_selector({
                let id = id.clone();
                move || format!("source-tile {id}")
            })
            .relative()
            .w(px(width))
            .flex_none()
            .flex()
            .flex_col()
            .min_w_0()
            .cursor_pointer()
            .on_hover(cx.listener({
                let id = id.clone();
                move |this, on: &bool, _, cx| this.hover_source_book(&id, *on, cx)
            }))
            .when(picked, |d| {
                d.child(
                    div()
                        .absolute()
                        .inset(px(-8.))
                        .rounded(px(12.))
                        .bg(c(t.colors.sel)),
                )
            })
            .on_click(cx.listener({
                let id = id.clone();
                move |this, event: &ClickEvent, _, cx| {
                    if !control_click(event.modifiers()) {
                        this.click_source_tile(&id, event.modifiers(), cx)
                    }
                }
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener({
                    let id = id.clone();
                    move |this, event: &MouseDownEvent, _, cx| {
                        this.source_menu_at(&id, event.position, cx)
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener({
                    let id = id.clone();
                    move |this, event: &MouseDownEvent, _, cx| {
                        if control_click(event.modifiers) {
                            this.source_menu_at(&id, event.position, cx)
                        }
                    }
                }),
            )
            .child(
                div()
                    .debug_selector({
                        let id = id.clone();
                        move || format!("source-cover {id}")
                    })
                    .relative()
                    .rounded(px(t.shape.cover))
                    .when(active, |d| d.top(px(-3.)))
                    .child(ui::cover_in_titled(
                        t,
                        cover,
                        width,
                        &self.covers,
                        &entry.title,
                        &authors,
                    ))
                    .when(cover.is_none(), |d| {
                        d.child(ui::blank_cover_words(t, width, &entry.title, &authors))
                    })
                    .children(ring.into_iter().flat_map(|color| ui::cover_rings(t, color)))
                    .children(self.source_badge(t, &id, state).filter(|_| !active))
                    .children(
                        // The bar of a selection acts on a selected book.
                        (active && !picked)
                            .then(|| self.source_tile_button(t, entry, state, cx))
                            .flatten(),
                    )
                    .when(focused, |d| d.child(ui::focus_ring(t, t.shape.cover))),
            )
            .child(source_bar(t, &id, state))
            .child(
                div()
                    .debug_selector({
                        let id = id.clone();
                        move || format!("source-title {id}")
                    })
                    .mt(px(10.))
                    .w(px(width))
                    .text_size(px(13.))
                    .line_height(px(17.))
                    .font_weight(FontWeight(500.))
                    .child(crate::fit::fit_text(entry.title.clone(), 2)),
            )
            .child(small_lines(width, t.colors.ink_2, authors, 1))
            .when(matches!(state, EntryState::Failed(_)), |d| {
                let words = text!("book-sources-not-downloaded").to_owned();
                let id = id.clone();
                d.child(
                    small_lines(width, t.colors.ink_2, words, 2)
                        .debug_selector(move || format!("source-failed {id}")),
                )
            })
            .when(picked || active, |d| {
                d.child(self.source_corner(t, &id, picked, cx))
            })
    }

    fn source_tile_a11y(
        &self,
        entry: &BookEntry,
        authors: &str,
        picked: bool,
        place: (usize, usize),
    ) -> A11y {
        let spoken = match authors.is_empty() {
            true => entry.title.clone(),
            false => ryn_view::format::book_spoken(&entry.title, &entry.authors, None, None),
        };
        let said = match &self.sources.said_selected {
            Some((book, then)) if *book == entry.id => *then,
            _ => picked,
        };
        A11y::labeled(gpui::Role::Button, spoken)
            .selected(picked)
            .position(place.0, place.1)
            .description(self.state.entry_item_description(&entry.id, said, place))
    }

    fn source_badge(
        &self,
        t: &Theme,
        id: &SharedString,
        state: EntryState,
    ) -> Option<Stateful<Div>> {
        let badge = SharedString::from(format!("source-badge-{id}"));
        let (glyph, ink, words) = match state {
            EntryState::Owned(_) => (
                Icon::Library,
                t.colors.positive,
                self.state.in_library_words(),
            ),
            EntryState::Failed(_) => (
                Icon::Alert,
                t.colors.negative,
                text!("book-sources-not-downloaded").to_owned(),
            ),
            _ => return None,
        };
        // The description of the tile says it.
        let shown = cover_badge(t, badge, glyph, ink, &words).a11y_hidden();
        let id = id.clone();
        Some(shown.debug_selector(move || format!("source-badge {id}")))
    }

    fn source_tile_button(
        &self,
        t: &Theme,
        entry: &BookEntry,
        state: EntryState,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let action = state.action()?;
        let kind = match action {
            EntryAction::Skip => Kind::Normal,
            _ => Kind::Primary,
        };
        let mut button = ui::button("source-tile-act", kind).size(Size::Small);
        if let Some(glyph) = action_icon(action) {
            button = button.icon(glyph).icon_px(14.);
        }
        let id = entry.id.clone();
        let button = button
            .label(action.label())
            .spoken(action.spoken(&entry.title))
            .full_width()
            .build(t)
            .debug_selector(|| "source-tile-act".into())
            // The menu of the book has the action for the keyboard.
            .no_tab()
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.focus_source_book(&id, cx);
                this.act_on_entry(&id, action, cx);
            }));
        Some(
            div()
                .absolute()
                .left(px(8.))
                .right(px(8.))
                .bottom(px(8.))
                .flex()
                .child(button),
        )
    }

    fn source_corner(
        &self,
        t: &Theme,
        id: &SharedString,
        picked: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let mark = if picked {
            pick_badge(t)
        } else {
            corner_badge(t).child(
                div()
                    .size(px(22.))
                    .rounded_full()
                    .bg(c(t.colors.panel))
                    .border(px(1.5))
                    .border_color(c(t.colors.ctrl_line)),
            )
        };
        let id = id.clone();
        mark.id("source-pick")
            .debug_selector(|| "source-pick".into())
            .no_tab()
            .a11y_hidden()
            .cursor_pointer()
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.toggle_source_book(&id, cx);
            }))
    }

    fn hover_source_book(&mut self, id: &str, on: bool, cx: &mut Context<Self>) {
        let now = self.sources.hovered.as_deref();
        if on && now != Some(id) {
            self.sources.hovered = Some(id.to_owned());
            cx.notify();
        } else if !on && now == Some(id) {
            self.sources.hovered = None;
            cx.notify();
        }
    }
}

/// Its place is always free, so that no tile moves.
fn source_bar(t: &Theme, id: &SharedString, state: EntryState) -> Div {
    let bar = match state {
        EntryState::Present { share } => ui::meter_hidden(t, share * 100., 4.),
        _ => div().h(px(4.)),
    };
    let id = id.clone();
    bar.mt(px(10.))
        .debug_selector(move || format!("source-bar {id}"))
}

fn small_lines(width: f32, ink: theme::Rgba, words: String, most: usize) -> Div {
    div()
        .w(px(width))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(c(ink))
        .min_w_0()
        .child(crate::fit::fit_text(words, most))
}
