//! The bookmarks of the reader (`ReaderBookmarks`): the marks of the pages that show, the
//! ribbon, ⌘D, and the list in the contents panel (`docs/reading/reader.md`, "Bookmarks").

use gpui::{AnyElement, Stateful};
use ryn_api::Timestamp;
use ryn_view::reader::bookmarks::{
    BookmarkRow, BookmarkToggle, RemoveBookmarks, column_ribbon_right,
};
pub use ryn_view::reader::bookmarks::{RIBBON_HEIGHT, RIBBON_RIGHT, RIBBON_WIDTH};
use ryn_view::reader::layout::Page;

use super::*;

/// The longest passage of a row of the bookmarks that a screen reader hears.
const PASSAGE_QUOTE: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContentsTab {
    #[default]
    Contents,
    Bookmarks,
    /// The highlights of a book of a library (`ReaderHighlights.dc.html`, `contents.rs`).
    Highlights,
}

/// The date of a row: "Today", "Yesterday", "2 Oct", in the time zone of this Mac (`shared::local_offset`).
pub fn date_text(created: Timestamp, now: Timestamp) -> String {
    date_text_at(created, now, crate::shared::local_offset())
}

/// [`date_text`] at a UTC offset of `offset` seconds.
fn date_text_at(created: Timestamp, now: Timestamp, offset: i64) -> String {
    let shift = |t: Timestamp| Timestamp(t.0.saturating_add(offset.saturating_mul(1000)));
    ryn_view::state::short_date(Some(shift(created)), shift(now))
}

fn ribbon(t: &Theme, selector: String) -> gpui::Svg {
    gpui::svg()
        .path(Icon::Ribbon.path())
        .debug_selector(move || selector)
        .w(px(RIBBON_WIDTH))
        .h(px(RIBBON_HEIGHT))
        .text_color(color(t.colors.accent))
}

pub(crate) fn page_ribbon(t: &Theme, selector: String) -> AnyElement {
    div()
        .absolute()
        .top_0()
        .right(px(RIBBON_RIGHT))
        .child(ribbon(t, selector))
        .into_any_element()
}

/// The bookmark button of a top bar. A filled button says that the pages that show have a
/// bookmark. A button that is `off` is dimmed and takes no click; a site adds the click to
/// a button that is on.
pub(crate) fn mark_button(
    t: &Theme,
    id: &'static str,
    marked: bool,
    tip: String,
    off: bool,
) -> Stateful<Div> {
    let (mark, ink) = if marked {
        (Icon::PageMarkFilled, t.colors.accent_ink)
    } else {
        (Icon::PageMark, t.colors.ink)
    };
    let button = bars::bar_button(
        t,
        id,
        icon(mark, 15., color(ink)).into_any_element(),
        None,
        Some(tip),
        false,
    );
    if off {
        button.opacity(0.42).cursor_default()
    } else {
        button
    }
}

/// The list without a bookmark (`ReaderBookmarksEmpty`), with `line` under its title.
pub(crate) fn no_bookmarks(t: &Theme, line: String) -> Div {
    super::contents::empty_tab(t, Icon::PageMarkThin, text!("reader-bookmarks-none"), line)
        .debug_selector(|| "bookmark-none".into())
}

impl ReaderView {
    pub(super) fn ribbon_tops(&self, chapter: u32, number: usize, page: &Page) -> Vec<f32> {
        self.model.ribbon_tops(chapter, number, page)
    }

    pub(super) fn page_is_marked(&self, chapter: u32, number: usize) -> bool {
        self.model.page_is_marked(chapter, number)
    }

    /// The bookmarks that show now: a ribbon of the view Scroll that is in the view, or a
    /// bookmark on a page of the spread. The button is filled in `accent-ink` while this has
    /// a bookmark, and its rows read "this page" on `accent-wash`.
    pub fn shown_bookmarks(&self) -> Vec<String> {
        self.model.shown_bookmarks()
    }

    /// ⌘D and the button: removes the bookmarks that show, or marks the place. The button
    /// never stays filled after a click. Private reading changes nothing, and a change
    /// waits for the answer of the one before it.
    pub fn toggle_bookmark(&mut self, cx: &mut Context<Self>) {
        self.panels.bookmark_removed = false;
        match self.model.begin_toggle_bookmark() {
            None => {}
            Some(BookmarkToggle::Remove(request)) => self.remove_bookmarks(request, None, cx),
            Some(BookmarkToggle::Add(request)) => self.call(
                cx,
                move |backend| ryn_view::reader::bookmarks::add_bookmark(backend, &request),
                |view, made, _| view.model.apply_add_bookmark(made),
            ),
        }
    }

    /// Removes one bookmark of the list. The reader can set it again: no question comes.
    pub fn remove_bookmark(&mut self, id: String, cx: &mut Context<Self>) {
        let row = self
            .model
            .bookmark_rows()
            .iter()
            .position(|row| row.id == id);
        if let Some(request) = self.model.begin_remove_bookmark(id) {
            self.remove_bookmarks(request, row, cx);
        }
    }

    /// Removes the bookmarks of `request`. If `row` (a row of the list) went, the focus
    /// goes to the bookmark after it, or to the last one, or to the tabs when none is left,
    /// and a live status says that the bookmark went: the focus does not fall to the
    /// window, and the removal is confirmed.
    fn remove_bookmarks(
        &mut self,
        request: RemoveBookmarks,
        row: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        self.call(
            cx,
            move |backend| ryn_view::reader::bookmarks::remove_bookmarks(backend, request),
            move |view, removed, _| {
                let gone = removed.gone.is_ok();
                view.model.apply_remove_bookmarks(removed);
                // The button of the top bar and ⌘D: a screen reader hears that the bookmark
                // went, not only the new name of the button.
                if gone && row.is_none() {
                    view.model.say(text!("reader-bookmark-removed"));
                }
                if gone && let Some(row) = row {
                    let left = view.model.bookmark_rows().len();
                    view.panels.bookmark_row_focus = (left > 0).then(|| row.min(left - 1));
                    view.panels.focus_bookmark = true;
                    view.panels.bookmark_removed = true;
                }
            },
        );
    }

    /// Shows bookmark `id`, as a click on a row of Contents shows its entry: the panel
    /// closes, and the page takes the focus in the same frame (`ReaderView::open_entry`). A
    /// bookmark in a chapter that the book does not have goes nowhere.
    pub fn open_bookmark(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some((chapter, offset)) = self.model.bookmark_place(id) else {
            return;
        };
        self.panels.panel = None;
        self.note.focus_pages = true;
        self.panels.bookmark_removed = false;
        self.jump_to(chapter, offset, cx);
    }

    /// Shows `tab` of the contents panel. The tab Highlights loads the highlights again: a
    /// change in the popover of a highlight shows there the next time the tab shows. A book
    /// without the tab Highlights shows Contents in its place.
    pub fn show_contents_tab(&mut self, tab: ContentsTab, cx: &mut Context<Self>) {
        let tab = if tab == ContentsTab::Highlights && !self.model.has_highlights_tab() {
            ContentsTab::Contents
        } else {
            tab
        };
        self.panels.contents_tab = tab;
        self.panels.bookmark_hover = None;
        self.panels.bookmark_removed = false;
        self.panels.highlights.export_menu = false;
        if tab == ContentsTab::Highlights {
            self.load_highlights(cx);
        }
        cx.notify();
    }

    /// The bookmark button of the top bar: the last control of the bar. In private
    /// reading it is off, and a marked page still shows it filled (`ReaderPrivateBookmarks`).
    pub(super) fn render_bookmark_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let shown = self.model.bookmark_button(&crate::keys::label("⌘D"));
        // The button that adds a bookmark says the page that it marks: on a spread, the
        // name alone does not say which page.
        let target = self.model.spoken_bookmark_target().map(|page| {
            gpui::A11y::labeled(gpui::Role::Button, bars::spoken_tip(&shown.tip)).description(page)
        });
        let button = mark_button(
            self.theme,
            "reader-bookmark",
            shown.marked,
            shown.tip,
            shown.off,
        );
        let button = match target {
            Some(a11y) => button.a11y(a11y),
            None => button,
        };
        if shown.off {
            return button;
        }
        button.on_click(cx.listener(|view, _, _, cx| view.toggle_bookmark(cx)))
    }

    /// The pointer or the focus goes into the row of the bookmark `id` (`on`) or leaves it.
    fn hover_bookmark(&mut self, id: &str, on: bool, cx: &mut Context<Self>) {
        if on {
            self.panels.bookmark_hover = Some(id.to_owned());
        } else if self.panels.bookmark_hover.as_deref() == Some(id) {
            self.panels.bookmark_hover = None;
        }
        cx.notify();
    }

    pub(super) fn page_ribbon(&self) -> AnyElement {
        page_ribbon(self.theme, "reader-ribbon".to_owned())
    }

    /// A ribbon of the column, `top` under the top of the view: it stands in the padding
    /// and moves with its line.
    pub(super) fn column_ribbon(&self, top: f32, geometry: Geometry) -> AnyElement {
        div()
            .absolute()
            .top(px(top))
            .right(px(column_ribbon_right(geometry.margin_x)))
            .child(ribbon(self.theme, "reader-ribbon".to_owned()))
            .into_any_element()
    }

    /// The list of the tab Bookmarks (`.bmk`).
    pub(super) fn render_bookmark_list(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let rows = self.model.bookmark_rows();
        let now = Timestamp::now();
        let mut list = div()
            .id("bookmark-list")
            .debug_selector(|| "bookmark-list".into())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(8.))
            .flex()
            .flex_col()
            .gap(px(2.));
        // After a removal from the list, a live status says that the bookmark went. It
        // draws nothing. After the last one, the tab Bookmarks takes the focus and says
        // that the list is empty: the status says it no more, so that "No bookmarks yet" is
        // not said twice.
        let removed = self.panels.bookmark_removed.then(|| {
            div().a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(text!("reader-bookmark-removed"))
                    .live(gpui::Live::Polite),
            )
        });
        list = list.children(removed);
        if rows.is_empty() {
            return list.child(self.render_no_bookmarks());
        }
        for (index, row) in rows.into_iter().enumerate() {
            list = list.child(self.bookmark_row(index, row, now, cx));
        }
        list
    }

    /// The tab without a bookmark (`ReaderBookmarksEmpty`).
    fn render_no_bookmarks(&self) -> Div {
        let line = self.model.empty_bookmarks_line(&crate::keys::label("⌘D"));
        no_bookmarks(self.theme, line)
    }

    /// A row of the list: the chapter and the page, two lines of text, and the date. The
    /// row of the page that shows is `accent-wash`. Each row has its quiet remove button,
    /// except in private reading.
    fn bookmark_row(
        &self,
        index: usize,
        row: BookmarkRow,
        now: Timestamp,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let BookmarkRow {
            id,
            title,
            page,
            text,
            created,
            here,
        } = row;
        let hover = t.colors.hover;
        let hovered = self.panels.bookmark_hover.as_deref() == Some(id.as_str());
        let date_words = date_text(created, now);
        // The remove button names its bookmark: with several bookmarks, "Remove bookmark"
        // does not say which one it removes.
        let remove_spoken = match &page {
            Some(page) => text!(
                "reader-bookmark-remove-spoken",
                title = title.as_str(),
                page = page.as_str()
            ),
            None => text!(
                "reader-bookmark-remove-spoken-no-page",
                title = title.as_str()
            ),
        };
        // A screen reader hears the title, the page, and the date, apart, and the passage
        // after them: the passage does not run into the date.
        let spoken = match &page {
            Some(page) => text!(
                "reader-bookmark-row-spoken",
                title = title.as_str(),
                page = page.as_str(),
                date = date_words.as_str()
            ),
            None => text!(
                "reader-bookmark-row-spoken-no-page",
                title = title.as_str(),
                date = date_words.as_str()
            ),
        };
        let a11y = gpui::A11y::labeled(gpui::Role::Button, spoken);
        // The passage is the description, cut after about 80 characters: the whole passage
        // is a long speech at each focus. A row with a remove button ends it with the keys
        // that reach the button: nothing else says that Remove comes after the row.
        let removable = !self.model.doc.private;
        let hint = removable.then(|| {
            text!(
                "reader-bookmark-row-remove-hint",
                menu = crate::keys::label("⇧F10").as_str()
            )
        });
        let passage =
            (!text.is_empty()).then(|| ryn_view::reader::selection::quote(&text, PASSAGE_QUOTE));
        let description =
            ryn_view::reader::bookmarks::row_description(passage.as_deref(), hint.as_deref());
        let a11y = match description {
            Some(description) => a11y.description(description),
            None => a11y,
        };
        // The row says its title, its page, its date, and its passage as its name and its
        // description: the drawn texts are hidden, so that Orca does not read them as loose
        // labels of the panel before the focused row.
        let top = div()
            .a11y_hidden()
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(px(13.))
            .line_height(px(18.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child(icon(Icon::PageMarkRow, 14., color(t.colors.accent_ink)))
            .child(div().flex_1().min_w_0().child(fit_text(title, 1)))
            .children(page.map(|page| {
                div()
                    .flex_none()
                    .text_size(px(12.))
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(color(t.colors.ink_2))
                    .tnum()
                    .child(page)
            }));
        let text = (!text.is_empty()).then(|| {
            div()
                .a11y_hidden()
                .min_w_0()
                .font_family(t.reader_family())
                .text_size(px(13.5))
                .line_height(px(20.))
                .text_color(color(t.colors.ink_2))
                .child(fit_text(text, 2))
        });
        let date = div()
            .a11y_hidden()
            .text_size(px(11.5))
            .line_height(px(16.))
            .text_color(color(t.colors.ink_2))
            .child(date_words);
        // Each row has its quiet × at all times (`.bmk .x`: `icon`); under the pointer or
        // the focus it takes `ink`.
        let remove = removable.then(|| {
            let id = id.clone();
            let quiet = ui::button(("bookmark-remove", index), Kind::Ghost)
                .size(Size::Small)
                .icon(Icon::Close)
                .fitted_icon()
                .tooltip(text!("reader-bookmark-remove-tip"));
            let quiet = if hovered {
                quiet
            } else {
                quiet.icon_ink(t.colors.icon)
            };
            quiet
                .build(t)
                .debug_selector(move || format!("bookmark-remove {index}"))
                .a11y(gpui::A11y::labeled(gpui::Role::Button, remove_spoken))
                .on_click(cx.listener(move |view, event, _, cx| {
                    cx.stop_propagation();
                    if !ui::repeats(event) {
                        view.remove_bookmark(id.clone(), cx)
                    }
                }))
        });
        let (hover_id, open_id) = (id.clone(), id);
        div()
            .id(("bookmark", index))
            .debug_selector(move || format!("bookmark-row {index}"))
            .relative()
            .flex()
            .flex_none()
            .flex_col()
            .gap(px(3.))
            .p(px(10.))
            .rounded(px(8.))
            .cursor_pointer()
            .text_color(color(t.colors.ink))
            .when(here, |d| d.bg(color(t.colors.accent_wash)))
            .when(!here && hovered, |d| d.bg(color(hover)))
            .when(!here, |d| d.hover(move |s| s.bg(color(hover))))
            .a11y(a11y)
            // The menu key on a row goes to its remove button, the action of the row, as in
            // the other lists of rows with actions.
            .when(removable, |d| {
                d.on_action(cx.listener(|_, _: &crate::menus::BookMenu, window, cx| {
                    window.focus_next();
                    cx.stop_propagation();
                }))
            })
            // After a removal, the row of the next bookmark takes the focus.
            .when(self.panels.bookmark_row_focus == Some(index), |d| {
                d.track_focus(&self.panels.bookmark_focus)
            })
            .child(top)
            .children(text)
            .child(date)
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
            .on_click(cx.listener(move |view, _, _, cx| view.open_bookmark(&open_id, cx)))
    }
}
#[cfg(test)]
#[path = "bookmarks_panic_tests.rs"]
mod panic_tests;
