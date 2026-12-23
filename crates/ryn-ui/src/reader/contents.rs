//! The contents panel of the reader (`ReaderContents`): a panel docked at the left of the
//! window, with the tabs Contents, Bookmarks, and, for a book of a library, Highlights. The
//! tab Contents has the table of contents as a tree and a field that finds a chapter;
//! `bookmarks.rs` draws the tab Bookmarks. The tab Highlights (`ReaderHighlights.dc.html`)
//! lists the highlights of the book, and Export and Open in Notebook under them. While the
//! panel is open, the spread moves right and shows one page.

use std::path::PathBuf;

use gpui::{AnyElement, Corner, Stateful, anchored, deferred};
use ryn_api::ExportFormat;
use ryn_view::reader::contents::{
    ContentsRow, HighlightRow, HighlightsApplied, HighlightsTab, contents_rows, load_highlights,
    page_text, spoken_row,
};
use ryn_view::reader::source::Notice;

use super::bookmarks::ContentsTab;

use super::*;

gpui::actions!(
    readwyn_reader,
    [
        /// ⇧⌘H and "Show Highlights" of the Book menu: the contents panel opens on the tab
        /// Highlights, or closes if it shows that tab.
        ShowHighlights,
        /// "Open in Notebook" of the tab Highlights: the library window closes the book and
        /// shows its highlights in the Notebook (`LibraryWindow::notebook_from_reader`).
        OpenInNotebook
    ]
);

/// The key of "Show Highlights", as the menus write it.
// Not UI text: a key of `crate::keys`.
pub const SHOW_HIGHLIGHTS_KEY: &str = "cmd-shift-h";

/// The state of the tab Highlights that only the desktop has: its highlights, the row that
/// takes the focus when the tab opens, and the Export menu.
pub struct HighlightsPanel {
    pub tab: HighlightsTab,
    /// The row that holds `row_focus`: the row of the reading place when the tab opens.
    pub(super) focus_row: Option<usize>,
    pub(super) row_focus: gpui::FocusHandle,
    /// The Export menu of the foot is open.
    pub export_menu: bool,
    /// The folder of the last export: the chooser of the next one opens there.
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

/// The description of the panel and of its field "Find a chapter": the tabs at its top,
/// with Highlights for a book of a library (`ReaderModel::has_highlights_tab`).
pub fn panel_spoken(highlights: bool) -> &'static str {
    if highlights {
        text!("reader-contents-panel-highlights-spoken")
    } else {
        text!("reader-contents-panel-spoken")
    }
}

/// The room of the tabs of the contents panel: the panel less its padding of 14 px, the gap
/// of 8 px, and the close button of 28 px.
const TABS_ROOM: f32 = CONTENTS_WIDTH - 2.0 * 14.0 - 8.0 - 28.0;

/// True if the label and the count of each tab of the contents panel (`tabs`) fit an even
/// share of [`TABS_ROOM`] in the type of the chosen tab, 4 px narrower: the share of a
/// tab can take some of its padding, as the English labels do.
fn tabs_fit(t: &Theme, window: &Window, tabs: &[(ContentsTab, &str, Option<u32>)]) -> bool {
    let count = tabs.len().max(1) as f32;
    // The edge and the padding of the control (1 px each), and the gaps of 2 px.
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

/// The most lines of the hint of an empty tab: more than any translation takes.
const HINT_LINES: usize = 6;

/// An empty tab of the contents panel (`.none` of `ReaderBookmarksEmpty.dc.html` and
/// `ReaderHighlightsEmpty.dc.html`): its icon, its title, and `line`, which says how to add
/// the first entry.
pub(super) fn empty_tab(t: &Theme, glyph: Icon, title: &'static str, line: String) -> Div {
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
                .child(title),
        )
        // A hint that wraps (a translation) centres each line, as `.none` of the boards.
        .child(fit_text(line, HINT_LINES).centres_lines())
}

/// The tab without a highlight (`ReaderHighlightsEmpty.dc.html`), with `line` under its
/// title. The tab itself says both to a screen reader.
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

/// `ReaderHighlightsFailed.dc.html`. The tab itself says both texts to a screen reader.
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

/// A panel docked at the left of the window (`.side-panel`), under the top bar: `head`, then
/// `list`. The contents panel of the reader and the list of bookmarks of a comic are these.
/// For a screen reader it is a group with the name `name` and the description
/// `description`: Orca says them when the focus goes into the panel. `width` is 320 px
/// (`.side-panel`) or, for the panel of the reader, [`CONTENTS_WIDTH`].
pub(crate) fn side_panel(
    t: &Theme,
    id: &'static str,
    width: f32,
    name: &'static str,
    description: Option<&'static str>,
    head: Div,
    list: impl IntoElement,
) -> AnyElement {
    let mut a11y = gpui::A11y::labeled(gpui::Role::Group, name);
    if let Some(description) = description {
        a11y = a11y.description(description);
    }
    div()
        .id(id)
        .debug_selector(move || id.into())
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
        .into_any_element()
}

/// Where a row of the contents stands among the rows, for the arrow keys: the last row,
/// and whether the row before it has a twisty, which is a stop of Tab after that row.
#[derive(Debug, Clone, Copy)]
struct RowAround {
    last: bool,
    previous_branch: bool,
}

/// What ↓ and ↑ do on a row of the contents or on its twisty: the focus goes to the next or
/// the row before, over the stops between them (`stops` for ↓ and for ↑). ↓ on the last row
/// stays. Other keys go on.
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
    /// Says the chapters that the filter of the contents finds (`contents::spoken_filter`),
    /// so that a screen reader hears the result while the user types in "Find a chapter".
    pub(super) fn say_contents_filter(&mut self) {
        let spoken = ryn_view::reader::contents::spoken_filter(
            &self.model.doc.book.toc,
            &self.panels.contents_query,
        );
        if let Some(words) = spoken {
            self.model.say(words);
        }
    }

    /// The page in the book of `offset` of `chapter`: exact if the chapter is laid out,
    /// else estimated from the page counts.
    pub(super) fn page_of(&self, chapter: u32, offset: u32) -> Option<usize> {
        self.model.page_of(&self.page_counts(), chapter, offset)
    }

    pub fn current_entry(&self) -> Option<usize> {
        self.model.current_entry(self.current_offset())
    }

    /// Opens or closes the contents panel. It opens with the branches of the current
    /// entry open, so that its row shows, on the tab that it showed last. It loads the
    /// highlights again: the tab Highlights says their count.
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

    /// The highlights of `chapter` changed in the library: the page reads the chapter again,
    /// and an open contents panel loads its highlights and their count again.
    pub(super) fn highlights_changed(&mut self, chapter: u32, cx: &mut Context<Self>) {
        self.refresh_chapter(chapter, cx);
        if self.panels.panel == Some(ReaderPanel::Contents) {
            self.load_highlights(cx);
        }
    }

    /// ⇧⌘H (Ctrl+Shift+H on Linux and Windows) and "Show Highlights" of the Book menu
    /// (`ReaderHighlights.dc.html`): the panel opens on the tab Highlights, with the focus on
    /// the row of the first highlight at or after the reading place; or it closes if it
    /// shows that tab, and the page takes the focus. A book without the tab does nothing.
    /// This is the way from the reader to the highlights of the book.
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
            // The keyboard goes to the panel: the bar over the page closes, as it does when
            // the panel opens (`toggle_panel`).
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

    /// Loads the highlights of the book for the tab Highlights. A book without the tab
    /// loads nothing.
    pub(super) fn load_highlights(&mut self, cx: &mut Context<Self>) {
        if !self.model.has_highlights_tab() {
            return;
        }
        let target = self.model.highlight_target();
        let Some(request) = self.panels.highlights.tab.request(target) else {
            return;
        };
        let asked = request.clone();
        self.call(
            cx,
            move |backend| load_highlights(backend, &request),
            move |view, reply, _| {
                if let HighlightsApplied::Failed(error) =
                    view.panels.highlights.tab.apply(&asked, reply)
                {
                    view.model.doc.notices.show(Notice::failure(error));
                }
            },
        );
    }

    /// The rows of the tab Highlights, in reading order.
    pub fn highlight_rows(&self) -> Vec<HighlightRow> {
        self.model
            .highlight_rows(self.panels.highlights.tab.annotations())
    }

    /// Gives the keyboard focus to the contents panel that the keyboard just opened: its
    /// field "Find a chapter" on the tab Contents, its tabs on the tab Bookmarks, and on the
    /// tab Highlights the row of the first highlight at or after the reading place, or the
    /// tabs when the tab has no highlight. While the highlights load, the panel waits: it
    /// asks again at the next frame.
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

    /// Shows the highlight `id` of the tab Highlights, as a click on its row does:
    /// the panel closes, the reader shows the page of the highlight, and the popover of the
    /// highlight opens under it with the focus on its colour, so that the colours, the note,
    /// Copy, and Delete are a key away (`ReaderHighlights.dc.html`). Private reading changes
    /// no highlight: the page takes the focus.
    pub fn show_highlight(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(row) = self.highlight_rows().into_iter().find(|row| row.id == id) else {
            return;
        };
        self.panels.panel = None;
        self.panels.highlights.export_menu = false;
        self.jump_to(row.chapter_index, row.offset, cx);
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

    /// Exports the highlights of the book in `format`, as the Export of the Notebook does:
    /// the chooser of the system, then the file, the toast "Exported.", and the name of the
    /// file and its folder for a screen reader.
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
            cx,
            move |backend| ryn_view::notebook::actions::export_notebook_book(backend, &request),
            |view, export, cx| {
                let folder = crate::start_folder::chooser_start_folder(
                    crate::start_folder::Chooser::Export,
                    view.panels.highlights.last_export.as_deref(),
                );
                view.model
                    .say(crate::notebook::export::chooser_opens(&folder));
                crate::notebook::export::save_export(export, &folder, cx, |view, saved, cx| {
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

    /// Shows entry `index` of the table of contents, as a click on its row does: the
    /// contents panel closes, and the page takes the focus in the same frame. If the focus
    /// stayed a frame on the row that went, the footer would say the new place as news, and
    /// the page would say it again.
    pub fn open_entry(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some((chapter, offset)) = self.model.entry_place(index) else {
            return;
        };
        self.panels.panel = None;
        self.note.focus_pages = true;
        self.jump_to(chapter, offset, cx);
    }

    pub fn toggle_branch(&mut self, index: usize, cx: &mut Context<Self>) {
        if !self.panels.contents_open.remove(&index) {
            self.panels.contents_open.insert(index);
        }
        cx.notify();
    }

    /// The contents panel (`.side-panel`): docked at the left under the top bar, the
    /// head with the tabs, the close button, and on the tab Contents "Find a chapter",
    /// then the tree or the list of bookmarks.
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
        // The rows of the tab Highlights, for the list and for the count of the tab. `None`
        // for a book without the tab, and without a load that worked.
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
            // The tooltip stays "Close"; a screen reader hears what the button closes, because
            // on Windows the window has its own Close button.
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
                // ↓ in "Find a chapter" goes to the first row, as Tab does.
                let has_rows = !rows.is_empty();
                head.child(
                    ui::field(t, false)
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
        // The rows take the arrow keys, and the page under the panel does not turn or move
        // its caret (`PANEL_CONTEXT`).
        let mut tree = div()
            .id("contents-list")
            .key_context(PANEL_CONTEXT)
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
        // The panel opens with the focus in its field, after the tabs: its description says
        // where the tabs are. Orca says no description of a panel, so the field says it too
        // (`ReaderPanels::contents_input`).
        let name = if has_highlights {
            text!("reader-contents-panel-highlights")
        } else {
            text!("reader-contents-panel")
        };
        Some(side_panel(
            t,
            "reader-panel",
            CONTENTS_WIDTH,
            name,
            Some(panel_spoken(has_highlights)),
            head,
            list,
        ))
    }

    /// The tabs of the panel: Contents, Bookmarks, and Highlights for a book of a library.
    /// `shown` is the tab that shows. `highlights` is `None` without the tab Highlights, and
    /// else the count of the highlights once they loaded.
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
        // The tabs are one tab stop. The arrow keys choose the tab beside, and do not turn
        // the page under the panel: the key context keeps the page keys out, so the arrow
        // keys reach the listener.
        let name = if highlights.is_some() {
            text!("reader-contents-tabs-highlights")
        } else {
            text!("reader-contents-tabs")
        };
        // The tabs share the row evenly. If the labels do not fit their shares (a
        // translation), a tab is never narrower than its label, and the last tab wraps to a
        // second row.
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
        // The chosen tab Bookmarks without a bookmark says so, and how to set one: the text
        // of the empty list is no tab stop. The tab Highlights without a highlight says so
        // too.
        let empty = |tab: ContentsTab| match tab {
            ContentsTab::Bookmarks if count == 0 => Some(text!(
                "reader-bookmarks-none-spoken",
                line = self
                    .model
                    .empty_bookmarks_line(&crate::keys::label("⌘D"))
                    .as_str()
            )),
            ContentsTab::Highlights if highlights == Some(Some(0)) => Some(text!(
                "reader-highlights-none-spoken",
                line = self.model.empty_highlights_line()
            )),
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

    /// The list of the tab Highlights (`ReaderHighlights.dc.html`): a row for each highlight
    /// in reading order, then Export and Open in Notebook. Without a highlight, the empty
    /// tab (`ReaderHighlightsEmpty.dc.html`).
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
            // The rows take the arrow keys: the page under the panel does not move.
            .key_context(PANEL_CONTEXT)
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
            // Export writes also the highlights that have no row.
            .child(self.render_highlights_foot(self.panels.highlights.tab.annotations().len(), cx))
            .into_any_element()
    }

    /// A row of the tab Highlights (`.bmk`): the dot of its colour, its chapter, and its
    /// page; its text in the reader face; its note. The row says all of it as its name, and
    /// the drawn texts are hidden. The first row, and the row that takes the focus when the
    /// tab opens, also say the keys of the list.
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
        div()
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
            // ↓ and ↑ go to the next row and the row before. ↓ on the last row and ↑ on the
            // first stay.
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

    /// The foot of the tab Highlights (`.hl-foot`): Export, with its menu over it, and Open
    /// in Notebook.
    fn render_highlights_foot(&self, count: usize, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let open = self.panels.highlights.export_menu;
        // The button says its count, as its menu does ("Export 14 highlights"), and whether
        // its menu is open.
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
            // The menu opens over the button: the foot is at the bottom of the window.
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

    /// The Export menu of the tab Highlights: its heading and name "Export 14 highlights",
    /// then each format with the name of its file (`BookHighlightsExport.dc.html`). Escape
    /// closes it, and the focus goes back to Export.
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

    /// A row of the contents panel (`.toc`): the twisty of a branch, the title, and the
    /// page. The row of the reading place is `accent-wash` in `accent-ink`.
    ///
    /// ↓ and ↑ go to the next row and the row before, and → and ← open and close a branch,
    /// as in a tree. The twisty of a branch is a stop of Tab after its row: the arrow keys
    /// go over it.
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
        // Entries under a top-level entry are 13 px; a leaf has no twisty, so its text
        // lines up with the text of the top level.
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
                // A screen reader hears the twisty as the button that shows the entries under
                // the row, with its state. A row without them has no twisty to press.
                .when_some(row.branch, |d, open| {
                    d.a11y(gpui::A11y::labeled(gpui::Role::Button, parts).expanded(open))
                })
                .when(row.branch.is_some(), |d| {
                    d.cursor_pointer()
                        .on_click(cx.listener(move |view, _, _, cx| {
                            cx.stop_propagation();
                            view.toggle_branch(index, cx)
                        }))
                        // From the twisty, ↓ goes to the next row and ↑ to its own row.
                        .on_key_down(move |event: &gpui::KeyDownEvent, window, cx| {
                            step_rows(event, around.last, (1, 1), window, cx)
                        })
                })
        });
        let branch = row.branch;
        // ↓ goes over the twisty of this row, and ↑ over the twisty of the row before.
        let stops = (
            1 + usize::from(branch.is_some()),
            1 + usize::from(around.previous_branch),
        );
        let pl = if twisty.is_some() && deep {
            indent - 22.0
        } else {
            indent
        };
        div()
            .id(("toc", index))
            .debug_selector(move || format!("contents-row {index}"))
            // A screen reader says the title and "page 12": the page column alone is a bare
            // number.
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
            // The row says its title and its page as its name: the drawn texts are hidden.
            // Otherwise Orca reads them as loose text of the panel, and not the description
            // of the panel that says where its tabs are.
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
