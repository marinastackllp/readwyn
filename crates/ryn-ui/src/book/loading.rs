use ryn_api::{BookRow, GuestSees};
use ryn_text::text;

use super::screen::{BookLayout, book_layout};
use crate::images::RecentImages;
use crate::ui::{skeleton, skeleton_rounded};
use crate::window::prelude::*;

const FACTS_TOP: f32 = 10.;
const FACTS_WIDTH: f32 = 300.;
const FACTS_HEIGHT: f32 = 12.;
const ACTIONS: [f32; 4] = [176., 140., 112., 40.];
const ACTION_HEIGHT: f32 = 40.;
const ACTION_RADIUS: f32 = 10.;
const ACTIONS_TOP: f32 = 30.;
const WELL_TOP: f32 = 24.;
const WELL_HEIGHT: f32 = 118.;
const TABS: [f32; 4] = [64., 72., 52., 52.];
const TABS_TOP: f32 = 28.;
const TAB_HEIGHT: f32 = 12.;
const DESCRIPTION: [f32; 4] = [1., 1., 0.92, 0.56];
const DESCRIPTION_TOP: f32 = 28.;
const LINE_HEIGHT: f32 = 14.;
const TITLE_BAR: (f32, f32, f32) = (10., 320., 36.);
const AUTHORS_BAR: (f32, f32, f32) = (16., 140., 14.);

impl LibraryWindow {
    pub(crate) fn render_book_loading(
        &mut self,
        t: &Theme,
        width: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let loading = || div().debug_selector(|| "book-loading".into());
        let Some(book) = self.state.book.selected else {
            return loading().into_any_element();
        };
        let skeleton_shows = self.book.skeleton == Some(book);
        let layout = book_layout(width, crate::a11y::larger_text(cx).is_on());
        let (cover_width, main_width) = layout.columns;
        let row = self.state.opening_row().cloned();
        let (side, head) = match row {
            Some(row) => (
                cover_column(cover_width).child(book_cover(
                    t,
                    &row,
                    cover_width,
                    &self.cover_cache(row.id, cx),
                )),
                book_head(t, &row).child(self.render_authors(t, &row, cx)),
            ),
            None if skeleton_shows => (
                cover_column(cover_width).child(skeleton_rounded(
                    t,
                    Some(cover_width),
                    (cover_width * 1.5).round(),
                    t.shape.cover,
                )),
                head_skeleton(t),
            ),
            None => return loading().into_any_element(),
        };
        let head = head.when(skeleton_shows, |d| {
            d.child(
                skeleton(t, Some(FACTS_WIDTH), FACTS_HEIGHT)
                    .max_w_full()
                    .mt(px(FACTS_TOP)),
            )
        });
        let (head_beside, head_in_main) = if layout.stacked {
            (Some(head), None)
        } else {
            (None, Some(head))
        };
        let well = self.state.can_save() || self.state.sees() != GuestSees::default();
        let main = main_column(layout)
            .children(head_in_main)
            .when(skeleton_shows, |d| {
                d.child(detail_skeleton(t, book, main_width, well))
            });
        book_page(layout, side, head_beside, main)
            .debug_selector(|| "book-loading".into())
            .into_any_element()
    }

    pub fn set_skeleton_delay(&mut self, delay: Duration) {
        self.book.skeleton_delay = delay;
    }

    pub(crate) fn wait_for_detail(&mut self, book: BookId, cx: &mut Context<Self>) {
        if self.book.skeleton == Some(book) {
            return;
        }
        self.book.skeleton = None;
        let delay = self.book.skeleton_delay;
        self.book.skeleton_timer = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let _ = this.update(cx, |view, cx| {
                if view.state.book.selected == Some(book) && !view.detail_is_in(book) {
                    view.book.skeleton = Some(book);
                    cx.notify();
                }
            });
        });
    }

    pub(crate) fn detail_came(&mut self, book: BookId) {
        if self.book.skeleton == Some(book) {
            self.book.skeleton = None;
        }
    }

    pub(crate) fn detail_failed(&mut self, cx: &mut Context<Self>) {
        self.book.skeleton = None;
        self.book.skeleton_timer = Task::ready(());
        if self.state.screen == Screen::Book {
            self.leave_book_page(cx);
        }
    }

    fn detail_is_in(&self, book: BookId) -> bool {
        self.state
            .book
            .detail
            .as_ref()
            .is_some_and(|detail| detail.row.id == book)
    }
}

pub(crate) fn cover_column(cover_width: f32) -> Div {
    div()
        .w(px(cover_width))
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(14.))
}

pub(super) fn book_cover(
    t: &Theme,
    row: &BookRow,
    cover_width: f32,
    cache: &Entity<RecentImages>,
) -> AnyElement {
    let author = ryn_text::join_list(&row.authors);
    let picture = ryn_view::covers::picture(row);
    page_cover(t, picture, (&row.title, &author), cover_width, cache).into_any_element()
}

pub(crate) fn page_cover(
    t: &Theme,
    picture: Option<&PathBuf>,
    (title, author): (&str, &str),
    cover_width: f32,
    cache: &Entity<RecentImages>,
) -> Div {
    div()
        .debug_selector(|| "book-cover".into())
        .relative()
        .child(ui::cover_in(t, picture, cover_width, false, cache))
        .when(picture.is_none(), |d| {
            d.child(ui::blank_cover_words(t, cover_width, title, author).a11y_hidden())
        })
}

impl LibraryWindow {
    pub(super) fn cover_cache(&mut self, book: BookId, cx: &mut App) -> Entity<RecentImages> {
        match &self.book.cover_cache {
            Some((shown, cache)) if *shown == book => cache.clone(),
            _ => {
                let cache = RecentImages::with_keep(cx, 1);
                self.book.cover_cache = Some((book, cache.clone()));
                cache
            }
        }
    }
}

pub(super) fn book_head(t: &Theme, row: &BookRow) -> Div {
    div().min_w_0().flex().flex_col().child(
        div()
            .debug_selector(|| "book-title".into())
            .mt(px(4.))
            .type_style(&crate::theme::ty::BOOK_TITLE)
            .text_color(c(t.colors.ink))
            .child(row.title.clone()),
    )
}

/// A definite width: a `flex_1` with a `max_w` is measured with its text on one line and then
/// clamped, so the column would be too short for its wrapped text.
pub(crate) fn main_column(layout: BookLayout) -> Div {
    div()
        .w(px(layout.columns.1))
        .flex_none()
        .min_w_0()
        .flex()
        .flex_col()
}

pub(crate) fn book_page(layout: BookLayout, side: Div, head_beside: Option<Div>, main: Div) -> Div {
    if let Some(head) = head_beside {
        return div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(layout.gap))
                    .child(side)
                    .child(head.flex_1()),
            )
            .child(main);
    }
    div()
        .flex()
        .items_start()
        .gap(px(layout.gap))
        .child(side)
        .child(main)
}

fn head_skeleton(t: &Theme) -> Div {
    let (title_top, title_width, title_height) = TITLE_BAR;
    let (authors_top, authors_width, authors_height) = AUTHORS_BAR;
    div()
        .debug_selector(|| "book-skeleton-head".into())
        .min_w_0()
        .flex()
        .flex_col()
        .child(
            skeleton(t, Some(title_width), title_height)
                .max_w_full()
                .mt(px(title_top)),
        )
        .child(skeleton(t, Some(authors_width), authors_height).mt(px(authors_top)))
}

fn detail_skeleton(t: &Theme, book: BookId, width: f32, well: bool) -> Div {
    let actions = div()
        .mt(px(ACTIONS_TOP))
        .flex()
        .items_center()
        .gap(px(8.))
        .children(ACTIONS.map(|w| skeleton_rounded(t, Some(w), ACTION_HEIGHT, ACTION_RADIUS)));
    let well = well.then(|| skeleton_rounded(t, None, WELL_HEIGHT, t.shape.card).mt(px(WELL_TOP)));
    let tabs = div()
        .mt(px(TABS_TOP))
        .flex()
        .gap(px(24.))
        .pt(px(14.))
        .pb(px(13.))
        .border_b_1()
        .border_color(c(t.colors.line))
        .children(TABS.map(|w| skeleton(t, Some(w), TAB_HEIGHT)));
    let description = div()
        .mt(px(DESCRIPTION_TOP))
        .flex()
        .flex_col()
        .gap(px(14.))
        .children(DESCRIPTION.map(|part| skeleton(t, Some((width * part).floor()), LINE_HEIGHT)));
    let status = div()
        .id(("book-loading", book.0 as usize))
        .absolute()
        .size_0()
        .a11y(
            gpui::A11y::new(gpui::Role::Status)
                .label(text!("book-loading"))
                .live(gpui::Live::Polite),
        );
    div()
        .debug_selector(|| "book-skeleton".into())
        .w_full()
        .flex()
        .flex_col()
        .child(status)
        .child(actions)
        .children(well)
        .child(tabs)
        .child(description)
}
