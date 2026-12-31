use std::collections::HashSet;
use std::path::PathBuf;

use gpui::{AnyElement, Corner, Stateful, anchored, deferred};
use ryn_api::ExportFormat;
use ryn_view::book::BookTarget;
use ryn_view::reader::blocks::Spot;
use ryn_view::reader::contents::{
    ContentsRow, HighlightRow, HighlightsApplied, HighlightsTab, contents_rows, load_highlights,
    page_text, spoken_row,
};
use ryn_view::reader::source::Notice;

use super::bookmarks::ContentsTab;

use super::*;

gpui::actions!(readwyn_reader, [ShowHighlights, OpenInNotebook]);

// Not UI text: a key of `crate::keys`.
pub const SHOW_HIGHLIGHTS_KEY: &str = "cmd-shift-h";

pub struct HighlightsPanel {
    pub tab: HighlightsTab,
    pub(super) focus_row: Option<usize>,
    pub(super) row_focus: gpui::FocusHandle,
    pub export_menu: bool,
    pub(super) last_export: Option<PathBuf>,
}

impl HighlightsPanel {
    pub fn new(cx: &mut App) -> HighlightsPanel {
        HighlightsPanel {
            tab: HighlightsTab::default(),
            focus_row: None,
            row_focus: cx.focus_handle(),
            export_menu: false,
            last_export: None,
        }
    }
}

pub fn panel_spoken(highlights: bool) -> &'static str {
    if highlights {
        text!("reader-contents-panel-highlights-spoken")
    } else {
        text!("reader-contents-panel-spoken")
    }
}

/// The width of the panel less its padding of 14 px, the gap of 8 px, and the close button of 28
/// px.
const TABS_ROOM: f32 = CONTENTS_WIDTH - 2.0 * 14.0 - 8.0 - 28.0;

fn tabs_fit(t: &Theme, window: &Window, tabs: &[(ContentsTab, &str, Option<u32>)]) -> bool {
    let count = tabs.len().max(1) as f32;
    let share = (TABS_ROOM - 4.0 - 2.0 * (count - 1.0)) / count;
    let family = t.text.body.family;
    tabs.iter().all(|(_, label, shown)| {
        let shown = shown.map_or(0.0, |shown| {
            let shown = ryn_view::state::grouped(u64::from(shown));
            ui::tabular_width(window, &shown, family, 12.0, 600.) + 6.0
        });
        ui::text_width(window, label, family, 13.5, 600.) + shown <= share - 4.0
    })
}

const HINT_LINES: usize = 6;

pub(super) fn empty_tab(t: &Theme, glyph: Icon, title: &'static str, line: String) -> Div {
    empty_tab_title(t, glyph, title).child(fit_text(line, HINT_LINES).centres_lines())
}

fn empty_tab_title(t: &Theme, glyph: Icon, title: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.))
        .pt(px(32.))
        .px(px(16.))
        .pb(px(32.))
        .text_size(px(12.5))
        .line_height(px(18.))
        .text_color(color(t.colors.ink_2))
        .child(
            div()
                .mb(px(6.))
                .child(icon(glyph, 24., color(t.colors.icon))),
        )
        .child(
            div()
                .text_size(px(13.5))
                .line_height(px(20.))
                .font_weight(gpui::FontWeight(600.))
                .text_color(color(t.colors.ink))
                .child(fit_text(title, HINT_LINES).centres_lines()),
        )
}

fn no_highlights(t: &Theme, line: &str) -> Div {
    empty_tab(
        t,
        Icon::Highlight,
        text!("reader-highlights-none"),
        line.to_owned(),
    )
    .debug_selector(|| "highlight-none".into())
    .a11y_hidden()
}

fn highlights_not_in_copy(t: &Theme, count: usize) -> Div {
    empty_tab_title(t, Icon::Highlight, not_in_copy(count))
        .debug_selector(|| "highlights-not-in-copy".into())
        .a11y_hidden()
}

fn not_in_copy(count: usize) -> String {
    text!("reader-highlights-not-in-copy", count = count)
}

fn highlights_not_loaded(t: &Theme, reason: &str) -> Div {
    empty_tab(
        t,
        Icon::Highlight,
        text!("reader-highlights-not-loaded"),
        reason.to_owned(),
    )
    .debug_selector(|| "highlights-not-loaded".into())
    .a11y_hidden()
}

pub(crate) fn side_panel(
    t: &Theme,
    id: &'static str,
    width: f32,
    name: &'static str,
    description: Option<&'static str>,
    head: Div,
    list: impl IntoElement,
) -> Stateful<Div> {
    let mut a11y = gpui::A11y::labeled(gpui::Role::Group, name);
    if let Some(description) = description {
        a11y = a11y.description(description);
    }
    div()
        .id(id)
        .debug_selector(move || id.into())
        .key_context(PANEL_CONTEXT)
        .a11y(a11y)
        .occlude()
        .absolute()
        .left_0()
        .top(px(TOOLBAR_HEIGHT))
        .bottom_0()
        .w(px(width))
        .flex()
        .flex_col()
        .rounded_tr(px(12.))
        .rounded_br(px(12.))
        .bg(color(t.colors.panel))
        .shadow(theme::shadows(t.shadow.pop))
        .face(t.text.body.family, 13.5, 400.)
        .text_color(color(t.colors.ink))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(head)
        .child(list)
}

#[derive(Debug, Clone, Copy)]
struct RowAround {
    last: bool,
    previous_branch: bool,
}

fn step_rows(
    event: &gpui::KeyDownEvent,
    last: bool,
    stops: (usize, usize),
    window: &mut Window,
    cx: &mut App,
) {
    if event.keystroke.modifiers.modified() {
        return;
    }
    match event.keystroke.key.as_str() {
        "down" if last => {}
        "down" => (0..stops.0).for_each(|_| window.focus_next()),
        "up" => (0..stops.1).for_each(|_| window.focus_prev()),
        _ => return,
    }
    cx.stop_propagation();
}

impl ReaderView {
    pub(super) fn say_contents_filter(&mut self) {
        let spoken = ryn_view::reader::contents::spoken_filter(
            &self.model.doc.book.toc,
            &self.panels.contents_query,
        );
        if let Some(words) = spoken {
            self.model.say(words);
        }
    }

    pub(super) fn page_of(&self, chapter: u32, offset: u32) -> Option<usize> {
        self.model.page_of(&self.page_counts(), chapter, offset)
    }

    pub fn current_entry(&self) -> Option<usize> {
        self.model.current_entry(self.current_offset())
    }

    pub fn toggle_contents(&mut self, cx: &mut Context<Self>) {
        if self.panels.panel != Some(ReaderPanel::Contents) {
            let open = self.model.opening_branches();
            self.panels.contents_open.extend(open);
        }
        self.panels.highlights.export_menu = false;
        self.toggle_panel(ReaderPanel::Contents, cx);
        if self.panels.panel == Some(ReaderPanel::Contents) {
            if self.panels.contents_tab == ContentsTab::Highlights
                && !self.model.has_highlights_tab()
            {
                self.panels.contents_tab = ContentsTab::Contents;
            }
            self.load_highlights(cx);
        }
    }

    pub(super) fn highlights_changed(&mut self, chapter: u32, cx: &mut Context<Self>) {
        self.refresh_chapter(chapter, cx);
        if self.panels.panel == Some(ReaderPanel::Contents) {
            self.load_highlights(cx);
        }
    }

    /// The reader that made the change closed before the store ended, and this one can have read
    /// its chapters before it.
    pub(crate) fn highlight_stored_after_close(
        &mut self,
        target: &BookTarget,
        cx: &mut Context<Self>,
    ) {
        if self.model.pages.closed || self.model.highlight_target().as_ref() != Some(target) {
            return;
        }
        let pages = &self.model.pages;
        let read = pages.chapters.keys().chain(&pages.loading);
        let read: HashSet<u32> = read.copied().collect();
        for chapter in read {
            self.refresh_chapter(chapter, cx);
        }
        if self.panels.panel == Some(ReaderPanel::Contents) {
            self.load_highlights(cx);
        }
    }

    pub fn follow(&mut self, seen: &ryn_view::server::SeenVersion, cx: &mut Context<Self>) {
        if self.model.pages.closed {
            return;
        }
        let Some(request) = self.model.begin_follow(seen) else {
            return;
        };
        let asked = request.clone();
        self.call_result(
            cx,
            move |backend| ryn_view::reader::follow::read_followed(backend, &request),
            move |view, reply, cx| {
                let Some(followed) = view.model.apply_follow(&asked, reply) else {
                    return false;
                };
                for chapter in followed.chapters_behind {
                    view.follow_chapter(chapter, cx);
                }
                let tab = &mut view.panels.highlights.tab;
                if view.panels.panel == Some(ReaderPanel::Contents)
                    && let Some(detail) = followed.detail
                    && let Some(request) = tab.request(Some(asked.target))
                {
                    tab.apply(&request, Ok(detail));
                }
                true
            },
        );
    }

    pub fn toggle_highlights(&mut self, cx: &mut Context<Self>) {
        if !self.model.has_highlights_tab() {
            return;
        }
        if self.panels.panel == Some(ReaderPanel::Contents)
            && self.panels.contents_tab == ContentsTab::Highlights
        {
            self.panels.panel = None;
            self.panels.highlights.export_menu = false;
            self.note.focus_pages = true;
            cx.notify();
            return;
        }
        if self.panels.panel == Some(ReaderPanel::Contents) {
            self.leave_popovers(cx);
            self.show_contents_tab(ContentsTab::Highlights, cx);
        } else {
            self.panels.contents_tab = ContentsTab::Highlights;
            self.toggle_contents(cx);
        }
        self.panels.highlights.focus_row = None;
        self.panels.focus_contents = true;
        self.note.focus_pages = false;
        cx.notify();
    }

    pub(super) fn load_highlights(&mut self, cx: &mut Context<Self>) {
        if !self.model.has_highlights_tab() {
            return;
        }
        let target = self.model.highlight_target();
        let Some(request) = self.panels.highlights.tab.request(target) else {
            return;
        };
        let asked = request.clone();
        self.call_result(
            cx,
            move |backend| load_highlights(backend, &request),
            move |view, reply, _| {
                if let HighlightsApplied::Failed(error) =
                    view.panels.highlights.tab.apply(&asked, reply)
                    && view.panels.highlights.tab.not_loaded().is_none()
                {
                    view.show_failure(
                        |reason| text!("reader-highlights-not-loaded-spoken", reason = reason),
                        error,
                    );
                }
                true
            },
        );
    }

    pub fn highlight_rows(&self) -> Vec<HighlightRow> {
        self.model
            .highlight_rows(self.panels.highlights.tab.annotations())
    }

    pub(super) fn focus_contents_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.panels.contents_tab {
            ContentsTab::Contents => window.focus(&self.panels.contents_input.focus_handle(cx)),
            ContentsTab::Bookmarks => window.focus(&self.panels.contents_tabs),
            ContentsTab::Highlights => {
                if self.panels.highlights.tab.waits() {
                    self.panels.focus_contents = true;
                    return;
                }
                let rows = self.highlight_rows();
                match self.model.highlight_row_here(&rows) {
                    Some(row) => {
                        self.panels.highlights.focus_row = Some(row);
                        window.focus(&self.panels.highlights.row_focus);
                    }
                    None => window.focus(&self.panels.contents_tabs),
                }
                cx.notify();
            }
        }
    }

    /// The pressed button goes: without a new focus, it falls to the window.
    fn retry_highlights(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.panels.contents_tabs);
        self.panels.focus_contents = true;
        self.load_highlights(cx);
        cx.notify();
    }

    pub fn show_highlight(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(row) = self.highlight_rows().into_iter().find(|row| row.id == id) else {
            return;
        };
        self.panels.panel = None;
        self.panels.highlights.export_menu = false;
        self.jump_to(Spot::text(row.chapter_index, row.offset), cx);
        self.model.await_highlight(row.chapter_index, row.id);
        let opened = match &row.placed {
            Some(placed) => {
                self.open_highlight(placed, cx);
                self.model.marks.popover.is_some()
            }
            None => false,
        };
        if opened {
            self.note.focus_popover = true;
        } else {
            self.note.focus_pages = true;
        }
        cx.notify();
    }

    pub fn export_highlights(&mut self, format: ExportFormat, cx: &mut Context<Self>) {
        self.panels.highlights.export_menu = false;
        cx.notify();
        let Some(target) = self.model.highlight_target() else {
            return;
        };
        let request = ryn_view::notebook::state::ExportRequest {
            pages: ryn_view::book::highlights::reader_layout_pages(&target.library, target.book),
            library: target.library,
            book: target.book,
            format,
        };
        self.call(
            |reason| text!("notebook-not-exported", reason = reason),
            cx,
            move |backend| ryn_view::notebook::actions::export_notebook_book(backend, &request),
            |view, export, cx| {
                let last = view.panels.highlights.last_export.clone();
                let opens = |view: &mut Self, folder: &std::path::Path, _: &mut Context<Self>| {
                    view.model
                        .say(crate::notebook::export::chooser_opens(folder));
                };
                crate::notebook::export::save_export(export, last, cx, opens, |view, saved, cx| {
                    match saved {
                        Ok(saved) => {
                            view.panels.highlights.last_export = saved.folder;
                            view.model
                                .doc
                                .notices
                                .show(Notice::info(text!("notebook-exported")));
                            view.model.say(saved.said);
                        }
                        Err(message) => {
                            view.model.doc.notices.show(Notice::failure(message));
                        }
                    }
                    cx.notify();
                });
            },
        );
    }

    pub fn open_entry(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some((chapter, offset)) = self.model.entry_place(index) else {
            return;
        };
        self.panels.panel = None;
        self.note.focus_pages = true;
        self.jump_to(Spot::text(chapter, offset), cx);
    }

    pub fn toggle_branch(&mut self, index: usize, cx: &mut Context<Self>) {
        if !self.panels.contents_open.remove(&index) {
            self.panels.contents_open.insert(index);
        }
        cx.notify();
    }

    pub(super) fn render_contents(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.panels.panel != Some(ReaderPanel::Contents) {
            return None;
        }
        let t = self.theme;
        let has_highlights = self.model.has_highlights_tab();
        let tab = match self.panels.contents_tab {
            ContentsTab::Highlights if !has_highlights => ContentsTab::Contents,
            tab => tab,
        };
        let on_contents = tab == ContentsTab::Contents;
        let highlight_rows = (has_highlights && self.panels.highlights.tab.detail.is_some())
            .then(|| self.highlight_rows());
        let current = self.current_entry();
        let rows = contents_rows(
            &self.model.doc.book.toc,
            current,
            &self.panels.contents_open,
            &self.panels.contents_query,
        );
        let close = ui::button("contents-close", Kind::Ghost)
            .size(Size::Small)
            .icon(Icon::Close)
            .fitted_icon()
            .tooltip(text!("reader-contents-close"))
            .build(t)
            .a11y(gpui::A11y::labeled(
                gpui::Role::Button,
                text!("reader-contents-close-spoken"),
            ))
            .on_click(cx.listener(|view, _, _, cx| {
                view.panels.panel = None;
                cx.notify();
            }));
        let head = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(10.))
            .pt(px(14.))
            .px(px(14.))
            .pb(px(10.))
            .border_b_1()
            .border_color(color(t.colors.line))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(self.render_contents_tabs(
                        window,
                        tab,
                        has_highlights.then(|| highlight_rows.as_ref().map(Vec::len)),
                        cx,
                    ))
                    .child(close),
            )
            .when(on_contents, |head| {
                let has_rows = !rows.is_empty();
                head.child(
                    crate::chrome::claim(ui::field(t, false))
                        .on_key_down(move |event: &gpui::KeyDownEvent, window, cx| {
                            if has_rows
                                && !event.keystroke.modifiers.modified()
                                && event.keystroke.key == "down"
                            {
                                window.focus_next();
                                cx.stop_propagation();
                            }
                        })
                        .h(px(30.))
                        .text_size(px(12.5))
                        .child(icon(Icon::Search, 14., color(t.colors.icon)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(self.panels.contents_input.clone()),
                        ),
                )
            });
        let mut tree = div()
            .id("contents-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(8.))
            .flex()
            .flex_col()
            .gap(px(1.));
        if rows.is_empty() {
            tree = tree.child(
                div()
                    .px(px(10.))
                    .py(px(6.))
                    .text_size(px(12.5))
                    .text_color(color(t.colors.ink_2))
                    .child(text!("reader-contents-no-match")),
            );
        }
        let count = rows.len();
        for (position, row) in rows.iter().enumerate() {
            let around = RowAround {
                last: position + 1 == count,
                previous_branch: position
                    .checked_sub(1)
                    .and_then(|p| rows.get(p))
                    .is_some_and(|before| before.branch.is_some()),
            };
            tree = tree.child(self.contents_row(*row, around, cx));
        }
        let list = match tab {
            ContentsTab::Contents => tree.into_any_element(),
            ContentsTab::Bookmarks => self.render_bookmark_list(cx).into_any_element(),
            ContentsTab::Highlights => {
                self.render_highlight_list(highlight_rows.unwrap_or_default(), cx)
            }
        };
        let name = if has_highlights {
            text!("reader-contents-panel-highlights")
        } else {
            text!("reader-contents-panel")
        };
        let panel = side_panel(
            t,
            "reader-panel",
            CONTENTS_WIDTH,
            name,
            Some(panel_spoken(has_highlights)),
            head,
            list,
        );
        Some(Self::closes_cards(panel, cx).into_any_element())
    }

    /// `highlights` is `None` without the tab Highlights, else the count once the highlights
    /// loaded.
    fn render_contents_tabs(
        &self,
        window: &Window,
        shown: ContentsTab,
        highlights: Option<Option<usize>>,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let count = self.model.doc.book.bookmarks.len() as u32;
        let mut tabs = vec![
            (ContentsTab::Contents, text!("reader-contents-tab"), None),
            (
                ContentsTab::Bookmarks,
                text!("reader-bookmarks-tab"),
                (count > 0).then_some(count),
            ),
        ];
        if let Some(loaded) = highlights {
            let marks = loaded
                .filter(|count| *count > 0)
                .and_then(|count| u32::try_from(count).ok());
            tabs.push((
                ContentsTab::Highlights,
                text!("reader-highlights-tab"),
                marks,
            ));
        }
        let order: Vec<ContentsTab> = tabs.iter().map(|(tab, _, _)| *tab).collect();
        let name = if highlights.is_some() {
            text!("reader-contents-tabs-highlights")
        } else {
            text!("reader-contents-tabs")
        };
        let fit = tabs_fit(t, window, &tabs);
        let mut seg = ui::seg(t)
            .key_context(TABS_CONTEXT)
            .flex_1()
            .min_w_0()
            .when(fit, |d| d.flex_nowrap())
            .a11y(gpui::A11y::labeled(gpui::Role::TabList, name))
            .on_key_down(
                cx.listener(move |view, event: &gpui::KeyDownEvent, window, cx| {
                    let at = order
                        .iter()
                        .position(|tab| *tab == view.panels.contents_tab)
                        .unwrap_or(0);
                    let Some(next) = ui::choice_move(event, at, order.len()) else {
                        return;
                    };
                    view.show_contents_tab(order[next], cx);
                    window.focus(&view.panels.contents_tabs);
                    cx.stop_propagation();
                }),
            );
        let empty = |tab: ContentsTab| match tab {
            ContentsTab::Bookmarks if count == 0 => Some(text!(
                "reader-bookmarks-none-spoken",
                line = self
                    .model
                    .empty_bookmarks_line(&crate::keys::label("⌘D"))
                    .as_str()
            )),
            ContentsTab::Highlights if highlights == Some(Some(0)) => {
                Some(match self.panels.highlights.tab.annotations().len() {
                    0 => text!(
                        "reader-highlights-none-spoken",
                        line = self.model.empty_highlights_line()
                    ),
                    all => not_in_copy(all),
                })
            }
            ContentsTab::Highlights => self
                .panels
                .highlights
                .tab
                .not_loaded()
                .map(|reason| text!("reader-highlights-not-loaded-spoken", reason = reason)),
            _ => None,
        };
        let tip = text!(
            "reader-highlights-tab-tip",
            shortcut = crate::keys::label("⇧⌘H").as_str()
        );
        for (index, (tab, label, count)) in tabs.into_iter().enumerate() {
            let on = tab == shown;
            let mut item = ui::tab(t, ("contents-tab", index), label, count, on);
            if on && let Some(empty) = empty(tab) {
                item = item.a11y(
                    gpui::A11y::labeled(gpui::Role::Tab, label)
                        .selected(true)
                        .description(empty),
                );
            }
            if tab == ContentsTab::Highlights {
                let tip = tip.clone();
                item =
                    item.tooltip(move |_, cx| cx.new(|_| ui::Tooltip(tip.clone().into())).into());
            }
            seg = seg.child(ui::roving(
                item.debug_selector(move || format!("contents-tab {index}"))
                    .flex_1()
                    .when(fit, |d| d.min_w_0())
                    .px(px(8.))
                    .justify_center()
                    .on_click(cx.listener(move |view, _, _, cx| view.show_contents_tab(tab, cx))),
                on,
                &self.panels.contents_tabs,
            ));
        }
        seg
    }

    fn render_highlight_list(&self, rows: Vec<HighlightRow>, cx: &mut Context<Self>) -> AnyElement {
        let t = self.theme;
        if self.panels.highlights.tab.waits() {
            return div()
                .flex_1()
                .px(px(16.))
                .py(px(12.))
                .text_size(px(12.5))
                .text_color(color(t.colors.ink_2))
                .child(text!("reader-loading"))
                .into_any_element();
        }
        if let Some(reason) = self.panels.highlights.tab.not_loaded() {
            return div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .items_center()
                .child(highlights_not_loaded(t, reason).pb(px(14.)))
                .child(
                    ui::button("highlights-try-again", Kind::Normal)
                        .size(Size::Small)
                        .label(text!("reader-highlights-try-again"))
                        .build(t)
                        .debug_selector(|| "reader-highlights-try-again".into())
                        .on_click(
                            cx.listener(|view, _, window, cx| view.retry_highlights(window, cx)),
                        ),
                )
                .into_any_element();
        }
        // Export writes also the highlights that have no row.
        let all = self.panels.highlights.tab.annotations().len();
        if rows.is_empty() && all > 0 {
            return div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .child(highlights_not_in_copy(t, all)),
                )
                .child(self.render_highlights_foot(all, cx))
                .into_any_element();
        }
        if rows.is_empty() {
            return div()
                .flex_1()
                .min_h_0()
                .child(no_highlights(t, self.model.empty_highlights_line()))
                .into_any_element();
        }
        let count = rows.len();
        let mut list = div()
            .id("highlight-list")
            .debug_selector(|| "highlight-list".into())
            .a11y(gpui::A11y::labeled(
                gpui::Role::Group,
                text!("reader-highlights-list"),
            ))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(8.))
            .flex()
            .flex_col()
            .gap(px(2.));
        for (index, row) in rows.into_iter().enumerate() {
            list = list.child(self.highlight_row(index, count, row, cx));
        }
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(list)
            .child(self.render_highlights_foot(all, cx))
            .into_any_element()
    }

    fn highlight_row(
        &self,
        index: usize,
        count: usize,
        row: HighlightRow,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let hover = t.colors.hover;
        let target = self.panels.highlights.focus_row == Some(index);
        let keys = (index == 0 || target).then(|| {
            if self.model.doc.private {
                text!("reader-highlight-row-keys-private")
            } else {
                text!("reader-highlight-row-keys")
            }
        });
        let mut a11y = gpui::A11y::labeled(gpui::Role::Button, row.spoken.clone());
        if let Some(keys) = keys {
            a11y = a11y.description(keys);
        }
        let top = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(px(13.))
            .line_height(px(18.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child(
                div()
                    .flex_none()
                    .size(px(9.))
                    .rounded_full()
                    .bg(color(t.colors.swatch(row.color))),
            )
            .child(div().flex_1().min_w_0().child(fit_text(row.chapter, 1)))
            .children(row.page.map(|page| {
                div()
                    .flex_none()
                    .text_size(px(12.))
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(color(t.colors.ink_2))
                    .tnum()
                    .child(page)
            }));
        let text = div()
            .min_w_0()
            .font_family(t.reader_family())
            .text_size(px(13.5))
            .line_height(px(20.))
            .text_color(color(t.colors.ink_2))
            .child(fit_text(row.text, 2));
        let note = row.note.map(|note| {
            div()
                .flex()
                .items_start()
                .gap(px(6.))
                .text_size(px(11.5))
                .line_height(px(16.))
                .text_color(color(t.colors.ink_2))
                .child(div().flex_none().mt(px(2.)).child(icon(
                    Icon::Note,
                    12.,
                    color(t.colors.icon),
                )))
                .child(div().flex_1().min_w_0().child(fit_text(note, 2)))
        });
        let last = index + 1 == count;
        let id = row.id;
        crate::chrome::claim(div())
            .id(("highlight-row", index))
            .debug_selector(move || format!("highlight-row {index}"))
            .flex()
            .flex_none()
            .flex_col()
            .gap(px(3.))
            .p(px(10.))
            .rounded(px(8.))
            .cursor_pointer()
            .text_color(color(t.colors.ink))
            .hover(move |s| s.bg(color(hover)))
            .a11y(a11y)
            .when(target, |d| d.track_focus(&self.panels.highlights.row_focus))
            .child(
                div()
                    .a11y_hidden()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(top)
                    .child(text)
                    .children(note),
            )
            .on_key_down(move |event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "down" if !last => window.focus_next(),
                    "up" if index > 0 => window.focus_prev(),
                    "down" | "up" => {}
                    _ => return,
                }
                cx.stop_propagation();
            })
            .on_click(cx.listener(move |view, _, _, cx| view.show_highlight(&id, cx)))
    }

    fn render_highlights_foot(&self, count: usize, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let open = self.panels.highlights.export_menu;
        let export = ui::button("highlights-export", Kind::Normal)
            .size(Size::Small)
            .label(text!("reader-highlights-export"))
            .caret()
            .pressed(open)
            .menu_open(open)
            .build(t)
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Button,
                    ryn_view::book::highlights::export_heading(count),
                )
                .expanded(open),
            )
            .debug_selector(|| "reader-highlights-export".into())
            .on_click(cx.listener(|view, _, _, cx| {
                view.panels.highlights.export_menu = !view.panels.highlights.export_menu;
                cx.notify();
            }));
        let mut anchor = div().relative().flex_none().child(export);
        if open {
            let menu = self.render_export_menu(count, cx);
            anchor = anchor.child(
                div().absolute().top(px(-6.)).left_0().size_0().child(
                    deferred(
                        anchored()
                            .anchor(Corner::BottomLeft)
                            .snap_to_window_with_margin(px(8.))
                            .child(menu),
                    )
                    .with_priority(2),
                ),
            );
        }
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.))
            .pt(px(10.))
            .px(px(14.))
            .pb(px(14.))
            .border_t_1()
            .border_color(color(t.colors.line))
            .child(anchor)
            .child(
                ui::button("highlights-open-in-notebook", Kind::Normal)
                    .size(Size::Small)
                    .label(text!("reader-highlights-open-in-notebook"))
                    .build(t)
                    .debug_selector(|| "reader-highlights-open-in-notebook".into())
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(OpenInNotebook), cx)),
            )
    }

    fn render_export_menu(&self, count: usize, cx: &mut Context<Self>) -> AnyElement {
        let t = self.theme;
        let heading = ryn_view::book::highlights::export_heading(count);
        let detail = self.panels.highlights.tab.detail.as_ref();
        let mut menu = ui::menu(t, "reader-highlights-export-menu")
            .a11y(gpui::A11y::labeled(gpui::Role::Menu, heading.clone()))
            .debug_selector(|| "reader-highlights-export-menu".into())
            .min_w(px(260.))
            .on_action(cx.listener(|view, _: &ui::CloseMenu, _, cx| {
                view.panels.highlights.export_menu = false;
                cx.stop_propagation();
                cx.notify();
            }))
            .child(ui::menu_heading(t, &heading));
        for (at, format) in ExportFormat::ALL.into_iter().enumerate() {
            let mut item = ui::menu_action(
                ("reader-highlights-export-format", at),
                Icon::File,
                ryn_view::book::highlights::export_item(format),
            );
            if let Some(detail) = detail {
                item =
                    item.second_line(ryn_view::book::highlights::export_file_name(detail, format));
            }
            menu =
                menu.child(item.build(t).on_click(
                    cx.listener(move |view, _, _, cx| view.export_highlights(format, cx)),
                ));
        }
        menu.into_any_element()
    }

    fn contents_row(
        &self,
        row: ContentsRow,
        around: RowAround,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let entry = &self.model.doc.book.toc[row.entry];
        let page_number = self.page_of(entry.chapter, entry.offset);
        let page = page_text(page_number, row.current);
        let spoken = spoken_row(&entry.title, page_number, row.current);
        let parts = text!("reader-contents-parts", title = entry.title.as_str());
        let (ink, ink_2) = if row.current {
            (t.colors.accent_ink, t.colors.accent_ink)
        } else {
            (t.colors.ink, t.colors.ink_2)
        };
        let hover = t.colors.hover;
        let index = row.entry;
        let deep = row.depth > 0;
        let indent = if deep {
            30.0 + (row.depth - 1) as f32 * 16.0
        } else {
            10.0
        };
        let twisty = (!deep || row.branch.is_some()).then(|| {
            let glyph = match row.branch {
                Some(true) => Some(Icon::TwistyOpen),
                Some(false) => Some(Icon::ChevronRight),
                None => None,
            };
            div()
                .id(("contents-twisty", index))
                .flex_none()
                .w(px(12.))
                .h(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .children(glyph.map(|g| icon(g, 12., color(t.colors.icon))))
                .when_some(row.branch, |d, open| {
                    d.a11y(gpui::A11y::labeled(gpui::Role::Button, parts).expanded(open))
                })
                .when(row.branch.is_some(), |d| {
                    d.cursor_pointer()
                        .on_click(cx.listener(move |view, _, _, cx| {
                            cx.stop_propagation();
                            view.toggle_branch(index, cx)
                        }))
                        .on_key_down(move |event: &gpui::KeyDownEvent, window, cx| {
                            step_rows(event, around.last, (1, 1), window, cx)
                        })
                })
        });
        let branch = row.branch;
        let stops = (
            1 + usize::from(branch.is_some()),
            1 + usize::from(around.previous_branch),
        );
        let pl = if twisty.is_some() && deep {
            indent - 22.0
        } else {
            indent
        };
        crate::chrome::claim(div())
            .id(("toc", index))
            .debug_selector(move || format!("contents-row {index}"))
            .a11y(gpui::A11y::labeled(gpui::Role::Button, spoken))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .min_h(px(32.))
            .pl(px(pl.max(4.0)))
            .pr(px(10.))
            .py(px(4.))
            .rounded(px(7.))
            .cursor_pointer()
            .text_color(color(ink))
            .when(deep, |d| d.text_size(px(13.)))
            .when(row.current, |d| {
                d.bg(color(t.colors.accent_wash))
                    .font_weight(gpui::FontWeight(600.))
            })
            .when(!row.current, |d| d.hover(move |s| s.bg(color(hover))))
            .children(twisty)
            // The name of the row says these texts: if they are not hidden, Orca reads them as
            // loose text of the panel, and not the description of the panel.
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .a11y_hidden()
                    .child(fit_text(entry.title.clone(), 1)),
            )
            .children(page.map(|page| {
                div()
                    .a11y_hidden()
                    .flex_none()
                    .text_size(px(12.))
                    .text_color(color(ink_2))
                    .tnum()
                    .child(page)
            }))
            .on_click(cx.listener(move |view, _, _, cx| view.open_entry(index, cx)))
            .on_key_down(
                cx.listener(move |view, event: &gpui::KeyDownEvent, window, cx| {
                    let key = event.keystroke.key.as_str();
                    let unmodified = !event.keystroke.modifiers.modified();
                    match (key, branch) {
                        ("right", Some(false)) | ("left", Some(true)) if unmodified => {
                            view.toggle_branch(index, cx);
                            cx.stop_propagation();
                        }
                        _ => step_rows(event, around.last, stops, window, cx),
                    }
                }),
            )
    }
}
