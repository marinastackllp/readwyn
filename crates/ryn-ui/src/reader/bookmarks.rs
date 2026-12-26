use gpui::{AnyElement, Stateful};
use ryn_api::{ApiResult, Timestamp};
use ryn_view::reader::bookmarks::{
    BookmarkRow, BookmarkToggle, RemoveBookmarks, column_ribbon_right,
};
pub use ryn_view::reader::bookmarks::{RIBBON_HEIGHT, RIBBON_RIGHT, RIBBON_WIDTH};

use super::*;

const PASSAGE_QUOTE: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContentsTab {
    #[default]
    Contents,
    Bookmarks,
    Highlights,
}

pub fn date_text(created: Timestamp, now: Timestamp) -> String {
    ryn_view::state::short_date(Some(created), now)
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

pub(crate) fn not_stored<T>(result: ApiResult<T>) -> Option<Change> {
    Some(Change::BookmarkNotStored(result.err()?.message))
}

pub(crate) fn no_bookmarks(t: &Theme, line: String) -> Div {
    super::contents::empty_tab(t, Icon::PageMarkThin, text!("reader-bookmarks-none"), line)
        .debug_selector(|| "bookmark-none".into())
}

impl ReaderView {
    pub(super) fn page_is_marked(&self, chapter: u32, number: usize) -> bool {
        self.model.page_is_marked(chapter, number)
    }

    pub fn shown_bookmarks(&self) -> Vec<String> {
        self.model.shown_bookmarks()
    }

    pub fn toggle_bookmark(&mut self, cx: &mut Context<Self>) {
        self.panels.bookmark_removed = false;
        match self.model.begin_toggle_bookmark() {
            None => {}
            Some(BookmarkToggle::Remove(request)) => self.remove_bookmarks(request, None, cx),
            Some(BookmarkToggle::Add(request)) => self.call_past_close(
                cx,
                self.touched_mark(),
                move |backend| ryn_view::reader::bookmarks::add_bookmark(backend, &request),
                |view, made, cx| {
                    view.model.apply_add_bookmark(made);
                    cx.notify();
                },
                not_stored,
            ),
        }
    }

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

    fn remove_bookmarks(
        &mut self,
        request: RemoveBookmarks,
        row: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        self.call_past_close(
            cx,
            self.touched_mark(),
            move |backend| ryn_view::reader::bookmarks::remove_bookmarks(backend, request),
            move |view, removed, cx| {
                let gone = removed.gone.is_ok();
                view.model.apply_remove_bookmarks(removed);
                if gone && row.is_none() {
                    view.model.say(text!("reader-bookmark-removed"));
                }
                if gone && let Some(row) = row {
                    let left = view.model.bookmark_rows().len();
                    view.panels.bookmark_row_focus = (left > 0).then(|| row.min(left - 1));
                    view.panels.focus_bookmark = true;
                    view.panels.bookmark_removed = true;
                }
                cx.notify();
            },
            |removed| not_stored(removed.gone),
        );
    }

    pub fn open_bookmark(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some((chapter, offset)) = self.model.bookmark_place(id) else {
            return;
        };
        self.panels.panel = None;
        self.note.focus_pages = true;
        self.panels.bookmark_removed = false;
        self.jump_to(chapter, offset, cx);
    }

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

    pub(super) fn render_bookmark_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let shown = self.model.bookmark_button(&crate::keys::label("⌘D"));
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

    pub(super) fn column_ribbon(&self, top: f32, geometry: Geometry) -> AnyElement {
        div()
            .absolute()
            .top(px(top))
            .right(px(column_ribbon_right(geometry.margin_x)))
            .child(ribbon(self.theme, "reader-ribbon".to_owned()))
            .into_any_element()
    }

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

    fn render_no_bookmarks(&self) -> Div {
        let line = self.model.empty_bookmarks_line(&crate::keys::label("⌘D"));
        no_bookmarks(self.theme, line)
    }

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
        // The name and the description of the row say these texts: if they are not hidden, Orca
        // reads them as loose labels of the panel before the focused row.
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
        crate::chrome::claim(div())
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
            .when(removable, |d| {
                d.on_action(cx.listener(|_, _: &crate::menus::BookMenu, window, cx| {
                    window.focus_next();
                    cx.stop_propagation();
                }))
            })
            .when(self.panels.bookmark_row_focus == Some(index), |d| {
                d.track_focus(&self.panels.bookmark_focus)
            })
            .child(top)
            .children(text)
            .child(date)
            .children(
                remove.map(|button| div().absolute().right(px(6.)).bottom(px(6.)).child(button)),
            )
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
