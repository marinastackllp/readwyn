//! The bookmarks of the page reader (`ComicReaderBookmarks`): the marks of the spread, the
//! ribbon, ⌘D, and the list in a panel over the pages (`docs/reading/reader.md`, "Comics").
//!
//! - The bookmark button is the last control of the top bar, as in a book. ⌘D does what the
//!   button does, with the same tooltips. The button is filled while a page of the spread
//!   has a bookmark. A click on a filled button removes every bookmark of the spread
//!   (`BookmarkToggle`).
//! - A marked page shows the ribbon of a book, at the top of its page, also on the right
//!   page of a comic that reads from right to left. A bookmark on the other page of a spread
//!   (from one page at a time) shows on that page. The ribbon moves with a zoomed page and
//!   keeps its size.
//! - The button "Bookmarks" stands before the bookmark button and opens the list. It has
//!   the glyph of Contents.
//! - The list is a side panel at the left of the window, over the pages. A comic has no
//!   contents, so the panel has no tabs. A page turn keeps the panel open. A click on a row
//!   goes to the spread of the page and closes the list.
//! - A page that can't be shown has the broken-image icon. A bookmark of a page that the
//!   comic does not have (a merge of duplicates, a new file of the book) shows the title of
//!   the comic and an empty picture, and a click goes nowhere. The user can remove the
//!   bookmark.

use std::ops::Range;

use gpui::{UniformListScrollHandle, uniform_list};
use ryn_api::{Bookmark, Timestamp};
use ryn_view::comic::bookmarks::BookmarkToggle;
use ryn_view::reader::bookmarks::RemoveBookmarks;

use super::*;
use crate::fit::fit_text;
use crate::picture::{self, Fit, PictureFile};
use crate::reader::bookmarks::{date_text, mark_button, no_bookmarks, page_ribbon};
use crate::reader::contents::side_panel;
use crate::ui::{Kind, Size};

/// The width of the list (`.side-panel`). The panel of the reader is wider.
pub const PANEL_WIDTH: f32 = 320.0;
/// The box of the picture of a page in a row of the list (`.th`). A page of 2:3 fills it.
const THUMB_WIDTH: f32 = 44.0;
const THUMB_HEIGHT: f32 = 66.0;
const ROW_HEIGHT: f32 = THUMB_HEIGHT + 22.0;
/// The decoded pages that the list keeps: the rows that show, and some rows beside them.
/// The list builds only the rows in view, so only their pages extract and decode. The list
/// removes the decoded pictures when it closes.
const KEEP_THUMBS: usize = 16;

/// What the desktop keeps for the list of bookmarks. `ComicMarks` holds the plain part.
pub(super) struct BookmarkList {
    hover: Option<String>,
    scroll: UniformListScrollHandle,
    thumbs: Entity<RecentImages>,
}

impl BookmarkList {
    pub(super) fn new(cx: &mut App) -> BookmarkList {
        BookmarkList {
            hover: None,
            scroll: UniformListScrollHandle::new(),
            thumbs: RecentImages::with_keep(cx, KEEP_THUMBS),
        }
    }
}

impl ComicView {
    pub fn shown_bookmarks(&self) -> Vec<String> {
        self.state.shown_bookmarks()
    }

    pub fn toggle_bookmark(&mut self, cx: &mut Context<Self>) {
        match self.state.begin_toggle_bookmark() {
            None => {}
            Some(BookmarkToggle::Remove(request)) => self.remove_bookmarks(request, cx),
            Some(BookmarkToggle::Add(request)) => self.call(
                cx,
                move |backend| ryn_view::comic::actions::add_bookmark(backend, &request),
                |view, made, _| view.state.apply_add_bookmark(made),
            ),
        }
    }

    /// Removes one bookmark of the list. The reader can set it again: no question comes.
    pub fn remove_bookmark(&mut self, id: String, cx: &mut Context<Self>) {
        if let Some(request) = self.state.begin_remove_bookmark(id) {
            self.remove_bookmarks(request, cx);
        }
    }

    fn remove_bookmarks(&mut self, request: RemoveBookmarks, cx: &mut Context<Self>) {
        self.call(
            cx,
            move |backend| ryn_view::comic::actions::remove_bookmarks(backend, request),
            |view, removed, _| view.state.apply_remove_bookmarks(removed),
        );
    }

    pub fn open_bookmark(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(page) = self.state.bookmark_target(id) else {
            return;
        };
        self.close_bookmarks(cx);
        self.go_to(page, cx);
    }

    /// The pointer or the focus goes into the row of the bookmark `id` (`on`) or leaves it.
    fn hover_bookmark(&mut self, id: &str, on: bool, cx: &mut Context<Self>) {
        if on {
            self.bookmarks.hover = Some(id.to_owned());
        } else if self.bookmarks.hover.as_deref() == Some(id) {
            self.bookmarks.hover = None;
        }
        cx.notify();
    }

    pub fn show_remove(&mut self, id: &str, cx: &mut Context<Self>) {
        self.bookmarks.hover = Some(id.to_owned());
        cx.notify();
    }

    pub fn bookmarks_open(&self) -> bool {
        self.state.marks.open
    }

    pub fn toggle_bookmarks(&mut self, cx: &mut Context<Self>) {
        if self.state.marks.open {
            self.close_bookmarks(cx);
        } else {
            self.state.marks.open = true;
            cx.notify();
        }
    }

    pub(super) fn close_bookmarks(&mut self, cx: &mut Context<Self>) {
        self.state.marks.open = false;
        self.bookmarks.hover = None;
        self.bookmarks.thumbs = RecentImages::with_keep(cx, KEEP_THUMBS);
        cx.notify();
    }

    pub fn bookmark_pages_ready(&self) -> bool {
        self.state.bookmark_pages_ready()
    }

    pub(super) fn ribbon_of(&self, page: usize) -> Option<AnyElement> {
        self.state
            .page_is_marked(page)
            .then(|| page_ribbon(self.theme, format!("comic-ribbon-{page}")))
    }

    /// The button of the list. Under 1000 px it has no label, as Contents has none; nor
    /// where the label would take the least room of the comic title (`labels`).
    pub(super) fn render_bookmarks_button(
        &self,
        labels: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        bars::bar_button(
            t,
            "comic-bookmarks",
            icon(Icon::Contents, 15., color(t.colors.ink)).into_any_element(),
            labels.then_some(ryn_text::text!("comic-bookmarks")),
            (!labels).then_some(ryn_text::text!("comic-bookmarks")),
            self.state.marks.open,
        )
        .on_click(cx.listener(|view, _, _, cx| view.toggle_bookmarks(cx)))
    }

    pub(super) fn render_bookmark_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let shown = self.state.bookmark_button(&crate::keys::label("⌘D"));
        let button = mark_button(
            self.theme,
            "comic-bookmark",
            shown.marked,
            shown.tip,
            shown.off,
        );
        if shown.off {
            return button;
        }
        button.on_click(cx.listener(|view, _, _, cx| view.toggle_bookmark(cx)))
    }

    /// The panel of the list (`ComicReaderBookmarks`): docked at the left over the pages. The
    /// pages stay where they are, so the spread, its ribbon, and "this page" stay too.
    pub(super) fn render_bookmarks(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.state.marks.open {
            return None;
        }
        let t = self.theme;
        let close = ui::button("comic-bookmarks-close", Kind::Ghost)
            .size(Size::Small)
            .icon(Icon::Close)
            .fitted_icon()
            .tooltip(ryn_text::text!("comic-bookmarks-close"))
            .build(t)
            .debug_selector(|| "comic-bookmarks-close".into())
            .on_click(cx.listener(|view, _, _, cx| view.close_bookmarks(cx)));
        let count = self.state.comic.bookmarks.len();
        let head = div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(4.))
            .pt(px(14.))
            .px(px(14.))
            .pb(px(10.))
            .border_b_1()
            .border_color(color(t.colors.line))
            .child(
                div()
                    .font_weight(gpui::FontWeight(600.))
                    .child(ryn_text::text!("comic-bookmarks-title")),
            )
            .children((count > 0).then(|| {
                div()
                    .text_color(color(t.colors.ink_2))
                    .child(count.to_string())
            }))
            .child(div().flex_1())
            .child(close);
        Some(if count == 0 {
            side_panel(
                t,
                "comic-bookmark-panel",
                PANEL_WIDTH,
                ryn_text::text!("comic-bookmarks-title"),
                None,
                head,
                no_bookmarks(t, self.empty_line()),
            )
        } else {
            side_panel(
                t,
                "comic-bookmark-panel",
                PANEL_WIDTH,
                ryn_text::text!("comic-bookmarks-title"),
                None,
                head,
                self.render_rows(count, cx),
            )
        })
    }

    fn empty_line(&self) -> String {
        self.state.empty_bookmarks_line(&crate::keys::label("⌘D"))
    }

    /// The rows of the list. It builds only the rows in view, so only their pages extract
    /// and decode.
    fn render_rows(&self, count: usize, cx: &mut Context<Self>) -> impl IntoElement {
        uniform_list(
            "comic-bookmark-list",
            count,
            cx.processor(|view, range: Range<usize>, _, cx| {
                let shown = view.shown_bookmarks();
                let now = Timestamp::now();
                range
                    .map(|index| {
                        let bookmark = view.state.comic.bookmarks[index].clone();
                        let here = shown.contains(&bookmark.id);
                        view.bookmark_row(index, &bookmark, here, now, cx)
                            .into_any_element()
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(self.bookmarks.scroll.clone())
        .flex_1()
        .min_h_0()
        // The list counts its top and bottom padding twice.
        .pt(px(4.))
        .px(px(8.))
        .pb(px(4.))
    }

    fn thumbnail(&self, page: Option<usize>) -> Div {
        let t = self.theme;
        let broken = move || {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::BrokenImage, 18., color(t.colors.icon)))
                .into_any_element()
        };
        let body = page.and_then(|page| match self.state.files.get(&page) {
            Some(Ok(path)) if !self.state.comic.pages[page].is_corrupt() => Some(
                // A page has about 30 times the width of its thumbnail: GPUI alone would
                // break its lines into noise, and the cache would keep the whole page.
                img(picture::source(
                    PictureFile::Path(path.clone()),
                    Some(self.bookmarks.thumbs.clone()),
                    |scale| Fit::Contain {
                        width: picture::pixels(THUMB_WIDTH - 2., scale),
                        height: picture::pixels(THUMB_HEIGHT - 2., scale),
                    },
                ))
                .size_full()
                .object_fit(ObjectFit::Contain)
                .with_fallback(broken)
                .into_any_element(),
            ),
            Some(_) => Some(broken()),
            None => None,
        });
        div()
            .flex_none()
            .w(px(THUMB_WIDTH))
            .h(px(THUMB_HEIGHT))
            .overflow_hidden()
            .bg(color(t.colors.well))
            .border_1()
            .border_color(color(t.colors.ctrl_line))
            .children(body)
    }

    /// A row of the list (`.bmk`): the picture of the page, "Page 12", "this page" on the
    /// row of a page that shows, and the date. The row of a page that shows is `accent-wash`.
    /// Each row has its quiet remove button, except in private reading.
    fn bookmark_row(
        &mut self,
        index: usize,
        bookmark: &Bookmark,
        here: bool,
        now: Timestamp,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let page = self.state.comic.marked_page(&bookmark.position);
        if let Some(page) = page {
            self.load_page(page, cx);
        }
        let hover = t.colors.hover;
        let id = bookmark.id.clone();
        let hovered = self.bookmarks.hover.as_deref() == Some(id.as_str());
        let title = self.state.bookmark_title(bookmark);
        let top = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(px(13.))
            .line_height(px(18.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child(icon(Icon::PageMarkRow, 14., color(t.colors.accent_ink)))
            .child(div().flex_1().min_w_0().child(fit_text(title, 1)))
            .children(here.then(|| {
                div()
                    .flex_none()
                    .text_size(px(12.))
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(color(t.colors.ink_2))
                    .child(ryn_text::text!("comic-bookmark-this-page"))
            }));
        let date = div()
            .text_size(px(11.5))
            .line_height(px(16.))
            .text_color(color(t.colors.ink_2))
            .child(date_text(bookmark.created, now));
        // Each row has its quiet × at all times (`.bmk .x`: `icon`); under the pointer it
        // takes `ink`.
        let remove = (!self.state.private).then(|| {
            let id = id.clone();
            let quiet = ui::button(("comic-bookmark-remove", index), Kind::Ghost)
                .size(Size::Small)
                .icon(Icon::Close)
                .fitted_icon()
                .tooltip(ryn_text::text!("comic-bookmark-remove"));
            let quiet = if hovered {
                quiet
            } else {
                quiet.icon_ink(t.colors.icon)
            };
            quiet
                .build(t)
                .debug_selector(move || format!("comic-bookmark-remove {index}"))
                .on_click(cx.listener(move |view, event, _, cx| {
                    cx.stop_propagation();
                    if !ui::repeats(event) {
                        view.remove_bookmark(id.clone(), cx)
                    }
                }))
        });
        let (hover_id, open_id) = (id.clone(), id);
        let row = div()
            .id(("comic-bookmark", index))
            .debug_selector(move || format!("comic-bookmark-row {index}"))
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.))
            .p(px(10.))
            .rounded(px(8.))
            .cursor_pointer()
            .text_color(color(t.colors.ink))
            .when(here, |d| d.bg(color(t.colors.accent_wash)))
            .when(!here && hovered, |d| d.bg(color(hover)))
            .when(!here, |d| d.hover(move |s| s.bg(color(hover))))
            .child(self.thumbnail(page))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(top)
                    .child(date),
            )
            .children(
                remove.map(|button| div().absolute().right(px(6.)).bottom(px(6.)).child(button)),
            )
            // The remove button takes `ink` under the pointer, and while the focus is in the
            // row.
            .on_focus_within(cx.listener({
                let id = hover_id.clone();
                move |view, on: &bool, _, cx| view.hover_bookmark(&id, *on, cx)
            }))
            .on_hover(cx.listener(move |view, over: &bool, _, cx| {
                view.hover_bookmark(&hover_id, *over, cx)
            }))
            .on_click(cx.listener(move |view, _, _, cx| view.open_bookmark(&open_id, cx)));
        div().h(px(ROW_HEIGHT)).child(row)
    }
}
