//! The book screen before the detail of its book comes. The cover, the title, and the
//! authors of the row that a list of the window already has show at once, in the places of
//! the loaded page (`BookLoading.dc.html`). If the detail takes longer than
//! [`ui::SKELETON_DELAY`], a skeleton stands where the rest of the page will show
//! (`BookLoadingSkeleton.dc.html`, `docs/ui/components.md`, "Skeletons").
//!
//! The parts that the loaded page shares with this one are here too: the cover column, the
//! title, and the arrangement of the columns. So both pages put the cover, the title, and
//! the authors at the same pixels.

use ryn_api::BookRow;
use ryn_text::text;

use super::screen::{BookLayout, book_layout};
use crate::ui::{skeleton, skeleton_rounded};
use crate::window::prelude::*;

/// The margin above the facts line of the skeleton (`margin-top: 10px`), and its size.
const FACTS_TOP: f32 = 10.;
const FACTS_WIDTH: f32 = 300.;
const FACTS_HEIGHT: f32 = 12.;
/// The bars of the actions: their widths, their height, their radius (the radius of a
/// large button), and the gap between them.
const ACTIONS: [f32; 4] = [176., 140., 112., 40.];
const ACTION_HEIGHT: f32 = 40.;
const ACTION_RADIUS: f32 = 10.;
const ACTIONS_TOP: f32 = 30.;
/// The bar of the reading well.
const WELL_TOP: f32 = 24.;
const WELL_HEIGHT: f32 = 118.;
/// The bars of the tabs, over the rule of the row of tabs.
const TABS: [f32; 4] = [64., 72., 52., 52.];
const TABS_TOP: f32 = 28.;
const TAB_HEIGHT: f32 = 12.;
/// The bars of the description: two full lines, then 92 % and 56 % of the column.
const DESCRIPTION: [f32; 4] = [1., 1., 0.92, 0.56];
const DESCRIPTION_TOP: f32 = 28.;
const LINE_HEIGHT: f32 = 14.;
/// The bars of the title and the authors without a row: each in the middle of its line
/// (`ty::BOOK_TITLE` is 48 px high, the authors line 22 px).
const TITLE_BAR: (f32, f32, f32) = (10., 320., 36.);
const AUTHORS_BAR: (f32, f32, f32) = (16., 140., 14.);

impl LibraryWindow {
    /// The body of the book screen while the detail of the selected book has not come: the
    /// cover, the title, and the authors of [`ViewState::opening_row`], and the skeleton
    /// once `BookScreen::skeleton` names the book. Without a
    /// row, the skeleton stands for the title and the authors too, and before it the body
    /// is empty. The focus stays where it is: the first action takes it when the detail
    /// comes (`BookScreen::focus_action`).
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
                    self.cover_cache(row.id, cx),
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
        let can_save = self.state.can_save();
        let main = main_column(layout)
            .children(head_in_main)
            .when(skeleton_shows, |d| {
                d.child(detail_skeleton(t, book, main_width, can_save))
            });
        book_page(layout, side, head_beside, main)
            .debug_selector(|| "book-loading".into())
            .into_any_element()
    }

    /// Holds the skeleton of the book screen back for `delay` in place of
    /// [`ui::SKELETON_DELAY`]: a capture holds the page before the threshold
    /// (`BookLoading.dc.html`).
    pub fn set_skeleton_delay(&mut self, delay: Duration) {
        self.book.skeleton_delay = delay;
    }

    /// A load of the detail of `book` starts: if the detail has not come after
    /// `BookScreen::skeleton_delay` and the book is still selected, its skeleton shows. A
    /// skeleton of `book` that shows already stays, and a new load replaces the wait of an
    /// earlier one.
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

    /// The detail of `book` came: its skeleton goes.
    pub(crate) fn detail_came(&mut self, book: BookId) {
        if self.book.skeleton == Some(book) {
            self.book.skeleton = None;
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

/// The column of the cover, `cover_width` px wide (`flex: 0 1 240px; min-width: 180px`).
/// The loaded page adds the line of a device and the audiobook under the cover.
pub(super) fn cover_column(cover_width: f32) -> Div {
    div()
        .w(px(cover_width))
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(14.))
}

/// The cover of `row`, `cover_width` px wide.
pub(super) fn book_cover(
    t: &Theme,
    row: &BookRow,
    cover_width: f32,
    cache: Entity<gpui::RetainAllImageCache>,
) -> AnyElement {
    let author = ryn_text::join_list(&row.authors);
    let picture = ryn_view::covers::picture(row);
    let cover = div()
        .debug_selector(|| "book-cover".into())
        .relative()
        .child(ui::cover(t, picture, cover_width, false))
        // The words of a blank cover are hidden from a screen reader: the page says the
        // title and the authors. Otherwise flat review reads the title twice and joins
        // the author to the sidebar (`docs/ui/accessibility.md`, "The robots").
        .when(picture.is_none(), |d| {
            d.child(ui::blank_cover_words(t, cover_width, &row.title, &author).a11y_hidden())
        });
    // The cover is cached for this book only, so it goes when the screen shows another
    // book. GPUI's app-wide image cache keeps every image for good. The loading page and the
    // loaded page share the cache: the cover does not load again when the detail comes.
    gpui::image_cache(cache).child(cover).into_any_element()
}

impl LibraryWindow {
    /// The image cache of the cover of `book` (`BookScreen::cover_cache`). The cache of
    /// the cover of another book goes, and its image with it.
    pub(super) fn cover_cache(
        &mut self,
        book: BookId,
        cx: &mut App,
    ) -> Entity<gpui::RetainAllImageCache> {
        match &self.book.cover_cache {
            Some((shown, cache)) if *shown == book => cache.clone(),
            _ => {
                let cache = gpui::RetainAllImageCache::new(cx);
                self.book.cover_cache = Some((book, cache.clone()));
                cache
            }
        }
    }
}

/// The head of the page with the title of `row`. The caller adds the authors, and the
/// loaded page the facts line: beside the cover of a stacked page.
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

/// The column beside the cover, or under it on a stacked page. It has a definite width: a
/// `flex_1` with a `max_w` is measured with its text on one line and then clamped, so the
/// column would be too short for its wrapped text.
pub(super) fn main_column(layout: BookLayout) -> Div {
    div()
        .w(px(layout.columns.1))
        .flex_none()
        .min_w_0()
        .flex()
        .flex_col()
}

/// The page: the cover column `side` beside the column `main`. A stacked page
/// (`BookLarger150.dc.html`) has `head_beside` beside the cover, and the column under them.
pub(super) fn book_page(layout: BookLayout, side: Div, head_beside: Option<Div>, main: Div) -> Div {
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

/// The bars of the title and the authors, for a book that no list of the window has.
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

/// The skeleton of the detail of `book`, under the head (`BookLoadingSkeleton.dc.html`):
/// the actions, the reading well (only where the page has it), the tabs, and the
/// description, in a column `width` px wide. A screen reader hears "Loading…" once.
fn detail_skeleton(t: &Theme, book: BookId, width: f32, can_save: bool) -> Div {
    let actions = div()
        .mt(px(ACTIONS_TOP))
        .flex()
        .items_center()
        .gap(px(8.))
        .children(ACTIONS.map(|w| skeleton_rounded(t, Some(w), ACTION_HEIGHT, ACTION_RADIUS)));
    let well =
        can_save.then(|| skeleton_rounded(t, None, WELL_HEIGHT, t.shape.card).mt(px(WELL_TOP)));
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
