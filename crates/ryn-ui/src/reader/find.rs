//! Find in the book (`ReaderFind.dc.html`): the find bar in the top line, the result list under the
//! field, and the marks of the matches on the page. The backend finds the matches in
//! the text that it holds for the open book; this module draws them and moves between
//! them. The backend gives the places of all matches at once, and the context of the
//! rows of the list in chunks, as the list shows them.
//!
//! A search never loses the user's place (`BackToReading`): the first move to a match
//! keeps the place the user was reading, and the bottom line offers the way back to it
//! until the user goes back or stays. A link and a jump from the contents panel offer the
//! same way back.

use std::ops::Range;

use gpui::{AnyElement, ListOffset, StyledText, TextRun, font};
use ryn_api::{BookMatch, MatchContext};

use super::*;

use ryn_view::reader::find::FindStart;
pub use ryn_view::reader::find::{Find, chunks};
use ryn_view::reader::model::KeptFor;

/// The height of a row of the result list (`.frw`) without its lines of context: its
/// padding of 8 px, the chapter line, and the 2 px under it.
pub const ROW_CHROME: f32 = 8.0 + CHAPTER_LINE + 2.0 + 8.0;
/// The chapter line of a row (`.frw .m`): 12 px text in the line of 20 px of `.rd-win`.
const CHAPTER_LINE: f32 = 20.0;
/// One line of the context of a row (`.frw .c`).
pub const SNIPPET_LINE: f32 = 21.0;
const SNIPPET_SIZE: f32 = 14.0;
/// The width of the result list (`.fl-list`) and of the field.
const LIST_WIDTH: f32 = 460.0;
/// The padding of the result list (`.fl-list`) and the side padding of a row (`.frw`).
const LIST_PAD: f32 = 6.0;
const ROW_PAD_X: f32 = 10.0;
/// The width of the context of a row.
const SNIPPET_WIDTH: f32 = LIST_WIDTH - 2.0 * LIST_PAD - 2.0 * ROW_PAD_X;
const FIELD_WIDTH: f32 = 300.0;
const FIELD_MIN: f32 = 120.0;
/// The tallest the result list gets (`.fl-list`).
const LIST_MAX: f32 = 470.0;
/// The left edge of the result list in a window `window_width` wide: its middle is
/// `bar_middle`, the middle of the find bar. The window controls of Linux push the find bar
/// off the middle of the window. The list stays 8 px inside the window. Before the first
/// layout of the find bar, the list takes the middle of the window.
fn list_left(bar_middle: Option<f32>, window_width: f32) -> f32 {
    (bar_middle.unwrap_or(window_width / 2.0) - LIST_WIDTH / 2.0)
        .min(window_width - LIST_WIDTH - 8.0)
        .max(8.0)
        .round()
}

/// The key of the node of the live result of the find bar (`gpui::A11y::key`), with the
/// serial of its words (`Find::said_serial`).
const FIND_STATUS_KEY: u64 = 0x7265_6164_6572_6664;
/// The pause in the typing of a query after which the live status says the result.
const TYPING_PAUSE: Duration = Duration::from_millis(600);
/// The padding of the result list (6 px at the top and at the bottom) and its count line.
const LIST_CHROME: f32 = 2.0 * LIST_PAD + 26.0;
/// The room of the rows of the result list.
const LIST_ROOM: f32 = LIST_MAX - LIST_CHROME;
/// How far under the rows that show the result list measures rows (`ListState`).
pub const OVERDRAW: f32 = 200.0;
/// The icon of "Back to p. 196": the return arrow of `ReaderFind.dc.html`. The chevron
/// `Icon::Back` is the way back to the library.
const BACK_ICON: Icon = Icon::Return;

/// The height of a row of the result list with `lines` lines of context: one or two
/// (`ReaderFind.dc.html`: `.frw` fits its text). A row whose context has not come yet
/// has one empty line.
pub fn row_height(lines: usize) -> f32 {
    ROW_CHROME + lines.clamp(1, 2) as f32 * SNIPPET_LINE
}

/// The height of the rows of the result list: whole rows only, from its top row, as many
/// as fit in [`LIST_MAX`], and at least one. `heights` gives the height of each row from
/// the top row. The list ends after its last row and its padding, and opens without a
/// row cut in half (`ReaderFind.dc.html`); the other rows scroll.
pub fn rows_height(heights: impl IntoIterator<Item = f32>) -> f32 {
    let mut total = 0.0;
    for height in heights {
        if total > 0.0 && total + height > LIST_ROOM {
            break;
        }
        total += height;
    }
    total
}

/// The top row of a result list of `n` rows that opens on row `current`, whose rows have
/// the heights that `height` gives. The current row stands in the middle of the whole rows
/// that show, as far as the rows above it and under it allow: at the start of the list,
/// the first row is at the top, and at its end, the last row is at the bottom.
pub fn top_row(n: usize, current: usize, height: impl Fn(usize) -> f32) -> usize {
    if n == 0 {
        return 0;
    }
    let current = current.min(n - 1);
    let half = (LIST_ROOM - height(current)) / 2.0;
    let (mut top, mut above) = (current, 0.0);
    while top > 0 && above + height(top - 1) <= half {
        top -= 1;
        above += height(top);
    }
    // Near the end of the list, the rows from `top` leave room: the rows above fill it.
    let mut shown = 0.0;
    for row in top..n {
        shown += height(row);
        if shown > LIST_ROOM {
            break;
        }
    }
    while top > 0 && shown + height(top - 1) <= LIST_ROOM {
        top -= 1;
        shown += height(top);
    }
    top
}

impl ReaderView {
    /// Opens the find bar with the focus in its field. An open bar keeps its query, all
    /// selected: the next typing takes its place, as in a browser. A new bar whose field
    /// still holds the query of the bar before searches it again, with the result list:
    /// Return and the step buttons then go to its matches.
    ///
    /// The field is in no drawn frame yet when the bar opens. So the next render focuses
    /// it again (`focus_find`): else that render finds the focus outside the frame before,
    /// and gives it back to the pages.
    pub fn open_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_popovers(cx);
        self.close_text_panel();
        if self.model.open_find() {
            self.name_next_key();
            self.reset_find_list(None);
            let query = self.find_ui.find_input.read(cx).text();
            if !query.trim().is_empty() && self.model.find_changed() {
                self.run_find(&query, cx);
            }
        }
        self.find_ui
            .find_input
            .update(cx, |input, cx| input.select_all_text(cx));
        window.focus(&self.find_ui.find_input.focus_handle(cx));
        self.find_ui.focus_find = true;
        cx.notify();
    }

    /// Whether the field of the find bar has the focus.
    pub fn find_field_focused(&self, window: &Window, cx: &App) -> bool {
        self.find_ui.find_input.focus_handle(cx).is_focused(window)
    }

    /// Opens the find bar on `query`. `at` (a chapter and an offset) names the match
    /// to show first; with `list`, the result list opens.
    pub fn start_find(
        &mut self,
        query: &str,
        at: Option<(u32, u32)>,
        list: bool,
        cx: &mut Context<Self>,
    ) {
        self.reset_find_list(None);
        self.model.start_find(at, list);
        self.name_next_key();
        self.find_ui
            .find_input
            .update(cx, |input, cx| input.set_text(query, cx));
        self.find_ui.focus_find = list;
        self.run_find(query, cx);
        // Until the answer comes, the reader opens at the match.
        if let Some((chapter, offset)) = at {
            if let Some(kept) = self.keep_place(chapter, offset) {
                self.model.say(kept);
            }
            self.go_to(chapter, offset, cx);
        }
    }

    /// Gives the find bar the key of the next match, which a match that the page does not
    /// show yet names for a screen reader (`Find::spoken_position`).
    fn name_next_key(&mut self) {
        if let Some(find) = &mut self.model.find {
            find.next_key = crate::keys::label("⌘G");
        }
    }

    pub fn find_done(&self, query: &str) -> bool {
        self.model.find_done(query)
    }

    /// Closes the find bar and removes the marks. The pages take the keyboard focus
    /// again at the next frame.
    pub fn close_find(&mut self, cx: &mut Context<Self>) {
        self.model.close_find();
        cx.notify();
    }

    /// Escape: the result list closes first, then the bar.
    pub(super) fn escape_find(&mut self, cx: &mut Context<Self>) -> bool {
        let handled = self.model.escape_find();
        if handled {
            cx.notify();
        }
        handled
    }

    /// The query changed: the search runs at once. An answer for an older query is
    /// dropped.
    pub(super) fn find_changed(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.model.find_changed() {
            self.run_find(text, cx);
            // The live status waits for a pause in the typing: otherwise each letter says a
            // new count, and the screen reader falls behind the keys.
            self.find_ui.typing = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(TYPING_PAUSE).await;
                this.update(cx, |view, cx| {
                    view.find_ui.typing = None;
                    cx.notify();
                })
                .ok();
            }));
        }
    }

    fn run_find(&mut self, text: &str, cx: &mut Context<Self>) {
        let here = (
            self.model.place.spread.chapter,
            self.current_offset().unwrap_or(0),
        );
        let request = match self.model.begin_find(text, here) {
            FindStart::Closed => return,
            FindStart::Cleared => {
                cx.notify();
                return;
            }
            FindStart::Search(request) => request,
        };
        let serial = request.serial;
        self.call(
            cx,
            move |backend| ryn_view::reader::find::run_find(backend, &request),
            move |view, reply, cx| {
                let applied = view.model.apply_find(reply, serial);
                if let Some(row) = applied.scroll_to {
                    view.reset_find_list(Some(row));
                }
                if let Some((chapter, start)) = applied.show {
                    if let Some(kept) = view.keep_place(chapter, start) {
                        view.model.say(kept);
                    }
                    view.go_to_match(chapter, start, cx);
                }
            },
        );
    }

    pub fn show_match(&mut self, index: usize, cx: &mut Context<Self>) {
        // The first Return shows the current match, which the live status said while the
        // user typed: the status does not change, so a screen reader hears the match again
        // here.
        let first = self
            .model
            .find
            .as_ref()
            .is_some_and(|find| !find.shown && find.current == Some(index));
        let Some((chapter, start)) = self.model.show_match(index) else {
            return;
        };
        self.find_ui.list_target = Some(index);
        let kept = self.keep_place(chapter, start);
        let shown = first
            .then(|| self.model.find.as_ref().and_then(|f| f.spoken_current()))
            .flatten();
        match (shown, kept) {
            (Some(shown), Some(kept)) => self.model.say(format!("{shown}. {kept}")),
            (Some(words), None) | (None, Some(words)) => self.model.say(words),
            (None, None) => {}
        }
        self.go_to_match(chapter, start, cx);
    }

    /// Shows the spread of a match at `start` of `chapter`, with the caret of the screen
    /// reader on the match: when the page takes the focus again, Orca reads the line of the
    /// match, and Shift with an arrow key selects from it.
    fn go_to_match(&mut self, chapter: u32, start: u32, cx: &mut Context<Self>) {
        self.go_to(chapter, start, cx);
        self.model.place.a11y_caret = Some((chapter, start));
    }

    /// Keeps the place the user is reading before a search or a link inside the book moves
    /// the page to `offset` of `chapter` (`ReaderModel::keep_place`). It gives what a screen
    /// reader hears of a place that is newly kept: that the search keeps the reading place,
    /// and the keys that reach the way back and the stay (the two buttons of the footer).
    pub(super) fn keep_place(&mut self, chapter: u32, offset: u32) -> Option<String> {
        let back = self.model.keep_place(KeptFor::Look, chapter, offset)?;
        Some(text!("reader-back-kept", place = back.place.as_str()))
    }

    /// A jump from the contents, to a bookmark, or to a highlight: keeps the place, then
    /// shows `offset` of `chapter` (`ReaderBackAfterJump.dc.html`). A screen reader hears
    /// the place before, and the key that goes back. The page has the focus after the jump,
    /// where Escape closes the book: the words do not name the way through the footer.
    pub(super) fn jump_to(&mut self, chapter: u32, offset: u32, cx: &mut Context<Self>) {
        if let Some(back) = self.model.keep_place(KeptFor::Jump, chapter, offset) {
            self.model.say(text!(
                "reader-back-offered",
                place = back.place.as_str(),
                shortcut = crate::keys::label("⌘[")
            ));
        }
        self.go_to(chapter, offset, cx);
    }

    /// The place the user was reading before a search or a jump moved the page: a chapter
    /// and an offset.
    pub fn back_place(&self) -> Option<(u32, u32)> {
        self.model.place.back_to
    }

    /// "Back to p. 196" and ⌘[: shows the spread of the kept place, and ends it.
    pub fn go_back(&mut self, cx: &mut Context<Self>) {
        if let Some((chapter, offset)) = self.model.place.back_to.take() {
            self.go_to(chapter, offset, cx);
        }
    }

    /// Back (Go › Back, ⌘[, Alt+← on Linux). While "Back to …" shows, Back goes to the
    /// kept place, as the key that the button names. Else Back closes what is open, then
    /// the book. The key of Back is also the key of `BackToReading`, and the binding of
    /// Back can win over it.
    pub fn back(&mut self, cx: &mut Context<Self>) {
        if self.model.place.back_to.is_some() {
            self.go_back(cx);
        } else {
            self.close_by_back(cx);
        }
    }

    /// "Stay here": the page stays; it becomes the reading position at the next frame.
    pub fn stay_here(&mut self, cx: &mut Context<Self>) {
        if self.model.place.stay_here() {
            // The buttons go: a screen reader hears that the place is kept here. The page
            // takes the focus in the frame that removes the focused button: else the focus
            // falls to the window first, and Orca says "Readwyn frame".
            self.model.say(text!("reader-stayed"));
            self.note.focus_pages = true;
            cx.notify();
        }
    }

    /// Ends the kept place once the current spread shows it: the user read back to it.
    pub(super) fn settle_back(&mut self) {
        self.model.settle_back();
    }

    /// The place of `offset` in `chapter`: its page in the book, exact or estimated, else
    /// `percent` (`ReaderModel::place_text`).
    pub(super) fn place_text(&self, chapter: u32, offset: u32, percent: f32) -> String {
        self.model
            .place_text(&self.page_counts(), chapter, offset, percent)
    }

    /// Return, ⌘G, and "Next match" (`forward`); ⇧⌘G and "Previous match". The first
    /// step shows the current match; the next ones move. After the last match comes the
    /// first.
    pub fn step_match(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(next) = self
            .model
            .find
            .as_ref()
            .and_then(|find| find.next_match(forward))
        else {
            // No match to go to: the live status says its result again ("No matches"), also
            // for ⌘G and Return after "No matches".
            if let Some(find) = &mut self.model.find
                && find.say_again()
            {
                cx.notify();
            }
            return;
        };
        self.show_match(next, cx);
    }

    /// The marks of the matches on `page` of `chapter`: the `find` fill, and for
    /// the current match the theme's current fill and a 2 px line under it.
    pub(super) fn find_marks(
        &self,
        chapter: u32,
        page: &layout::Page,
        measure: &dyn Measure,
    ) -> Vec<(Rect, Hsla)> {
        let Some(find) = &self.model.find else {
            return Vec::new();
        };
        let t = self.theme;
        let mut marks = Vec::new();
        for (i, m) in find.in_range(chapter, page.start, page.end) {
            let current = find.current == Some(i);
            let fill = if current {
                t.find.current_fill
            } else {
                t.colors.find
            };
            for rect in layout::text_rects(page, m.start..m.end, measure) {
                let rect = Rect {
                    x: rect.x - 1.0,
                    width: rect.width + 2.0,
                    ..rect
                };
                marks.push((rect, color(fill)));
                if current {
                    marks.push((
                        Rect {
                            y: rect.y + rect.height - 2.0,
                            height: 2.0,
                            ..rect
                        },
                        color(t.find.current_line),
                    ));
                }
            }
        }
        marks
    }

    fn want_contexts(&mut self, rows: Range<usize>, cx: &mut Context<Self>) {
        for request in self.model.want_contexts(rows) {
            let (rows, serial) = (request.rows.clone(), request.serial);
            self.call(
                cx,
                move |backend| ryn_view::reader::find::want_contexts(backend, &request),
                move |view, contexts: Vec<MatchContext>, _| {
                    view.model.apply_contexts(rows, contexts, serial);
                },
            );
        }
    }

    fn match_place(&self, m: &BookMatch, percent: f32) -> String {
        self.place_text(m.chapter, m.start, percent)
    }

    /// A new result list: its rows are measured again, and the next frame scrolls it to
    /// `target`, or shows its first row.
    fn reset_find_list(&mut self, target: Option<usize>) {
        let n = self
            .model
            .find
            .as_ref()
            .map_or(0, |find| find.matches.len());
        self.find_ui.list.reset(n);
        self.find_ui.list_top = 0;
        self.find_ui.list_target = target;
    }

    /// The height of row `i` of the result list: its context in one or two lines, as the
    /// row wraps it, or one line while the context has not come.
    fn find_row_height(&self, i: usize, window: &Window) -> f32 {
        let Some(context) = self.model.find.as_ref().and_then(|f| f.contexts.get(&i)) else {
            return row_height(1);
        };
        let (text, runs) = snippet_runs(self.theme, context);
        let lines = window
            .text_system()
            .shape_text(
                text.into(),
                px(SNIPPET_SIZE),
                &runs,
                Some(px(SNIPPET_WIDTH)),
                Some(2),
            )
            .map_or(1, |lines| {
                lines
                    .iter()
                    .map(|line| line.wrap_boundaries().len() + 1)
                    .sum()
            });
        row_height(lines)
    }

    /// Readies the result list for this frame: one row for each match, and the scroll to
    /// the row that it opens on. Gives the height of its rows: the whole rows from its top
    /// row that fit.
    fn settle_find_list(&mut self, window: &Window) -> f32 {
        let n = self
            .model
            .find
            .as_ref()
            .map_or(0, |find| find.matches.len());
        if self.find_ui.list.item_count() != n {
            self.find_ui.list.reset(n);
            self.find_ui.list_top = 0;
        }
        if let Some(target) = self.find_ui.list_target.take() {
            let top = top_row(n, target, |i| self.find_row_height(i, window));
            self.find_ui.list.scroll_to(ListOffset {
                item_ix: top,
                offset_in_item: px(0.),
            });
            self.find_ui.list_top = top;
        }
        let top = self.find_ui.list_top.min(n);
        rows_height((top..n).map(|i| self.find_row_height(i, window)))
    }

    /// The find bar (`ReaderFind`) in the middle of the top bar: the field on
    /// `reader-page` with the position ("2 of 41"), "Previous match", "Next match", and
    /// "Done".
    pub(super) fn render_find_bar(&self, window: &Window, cx: &mut Context<Self>) -> Option<Div> {
        let find = self.model.find.as_ref()?;
        let t = self.theme;
        let focused = self.find_ui.find_input.focus_handle(cx).is_focused(window);
        let position = find.position_text();
        let spoken = find.status_words().map(str::to_owned);
        let said_serial = find.said_serial;
        let list_open = find.list_open;
        let bar_middle = self.find_ui.bar_middle.clone();
        let field = ui::field(t, focused)
            .debug_selector(|| "find-field".into())
            // The field gets narrower in a narrow top bar (200 %, `docs/ui/accessibility.md`).
            .flex_shrink()
            .min_w(px(FIELD_MIN))
            .w(px(FIELD_WIDTH))
            .bg(color(t.colors.reader_page))
            .text_color(color(t.colors.ink))
            .child(icon(Icon::Search, 14., color(t.colors.ink_2)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(self.find_ui.find_input.clone()),
            )
            .children(position.map(|text| {
                // A screen reader hears the result of each search and each step as a live
                // status: the match with the text around it, or the count. Each result is a
                // new node (its key has the serial of the words), so a result with the same
                // words is said again: a second query without a match, and ⌘G without a
                // match. The status says the position in its words, so the text of the
                // position is hidden from it.
                let status = spoken.map(|spoken| {
                    gpui::A11y::new(gpui::Role::Status)
                        .label(spoken)
                        .live(gpui::Live::Polite)
                        .key(FIND_STATUS_KEY ^ said_serial)
                });
                let position = div()
                    .debug_selector(|| "find-position".into())
                    .flex_none()
                    .text_size(px(12.5))
                    .line_height(px(17.))
                    .text_color(color(t.colors.ink_2));
                match status {
                    Some(status) => position.a11y(status).child(div().a11y_hidden().child(text)),
                    None => position.child(text),
                }
            }));
        let step = |id: &'static str, glyph: Icon, label: String| {
            ui::button(id, Kind::Ghost)
                .icon(glyph)
                .icon_px(14.)
                .tooltip(label)
                .build(t)
                .debug_selector(move || id.into())
        };
        Some(
            div()
                .debug_selector(|| "find-bar".into())
                .on_children_prepainted(move |parts, window, _| {
                    let Some((first, last)) = parts.first().zip(parts.last()) else {
                        return;
                    };
                    let middle = f32::from(first.left() + last.right()) / 2.0;
                    // The window ignores a refresh while it draws, so the next frame asks
                    // for it.
                    if bar_middle.replace(Some(middle)) != Some(middle) && list_open {
                        window.on_next_frame(|window, _| window.refresh());
                    }
                })
                .flex()
                .flex_shrink()
                .min_w_0()
                .items_center()
                .gap(px(6.))
                .child(field)
                .child(
                    step(
                        "find-previous",
                        Icon::CaretUp,
                        text!(
                            "reader-find-previous-tip",
                            shortcut = crate::keys::label("⇧⌘G")
                        ),
                    )
                    .on_click(cx.listener(|view, _, _, cx| view.step_match(false, cx))),
                )
                .child(
                    step(
                        "find-next",
                        Icon::Caret,
                        text!("reader-find-next-tip", shortcut = crate::keys::label("⌘G")),
                    )
                    .on_click(cx.listener(|view, _, _, cx| view.step_match(true, cx))),
                )
                .child(
                    ui::button("find-done", Kind::Normal)
                        .size(Size::Small)
                        .label(text!("reader-find-done"))
                        .build(t)
                        .debug_selector(|| "find-done".into())
                        .on_click(cx.listener(|view, _, _, cx| view.close_find(cx))),
                ),
        )
    }

    /// The result list under the middle of the find bar, 4 px into the top of the sheet
    /// (`.fl-list`).
    pub(super) fn render_find_results(
        &mut self,
        window_width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let find = self.model.find.as_ref()?;
        if !find.list_open || find.matches.is_empty() {
            return None;
        }
        let rows = self.settle_find_list(window);
        Some(
            div()
                .absolute()
                .top(px(TOOLBAR_HEIGHT - 4.0))
                .left(px(list_left(self.find_ui.bar_middle.get(), window_width)))
                .child(self.render_find_list(rows, cx))
                .into_any_element(),
        )
    }

    /// The start of the footer line while a place is kept (`BackToReading`): "Back to
    /// p. 196" with ⌘[ as a small button, then "Stay here" as a small plain button.
    pub(super) fn render_back(&self, label: String, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let back = ui::button("reader-back", Kind::Normal)
            .size(Size::Small)
            .icon(BACK_ICON)
            .label(label.clone())
            .tooltip(text!(
                "reader-back-tip",
                shortcut = crate::keys::label("⌘[")
            ))
            .build(t)
            .debug_selector(|| "reader-back".into())
            // A screen reader hears the place and what the button does, without the key:
            // the name does not hold the glyph of the key ("Alt+←").
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, label)
                    .description(text!("reader-back-spoken-tip")),
            )
            .child(
                div()
                    .a11y_hidden()
                    .text_size(px(11.5))
                    .line_height(px(16.))
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(color(t.colors.ink_2))
                    .child(crate::keys::label("⌘[")),
            )
            .on_click(cx.listener(|view, _, _, cx| view.go_back(cx)));
        let stay = ui::button("reader-stay", Kind::Ghost)
            .size(Size::Small)
            .label(text!("reader-stay-here"))
            .build(t)
            .debug_selector(|| "reader-stay".into())
            // A screen reader hears what the button does: alone, "Stay here" does not say
            // that the page becomes the reading place.
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, text!("reader-stay-here"))
                    .description(text!("reader-stay-spoken-tip")),
            )
            .on_click(cx.listener(|view, _, _, cx| view.stay_here(cx)));
        div()
            .flex_none()
            .flex()
            .items_center()
            // The gap of the footer line (`.rfoot .ln`).
            .gap(px(12.))
            .child(back)
            .child(stay)
    }

    /// The result list (`.fl-list`): its count, then one row for each match, `rows` high.
    /// Each row is as high as its lines.
    fn render_find_list(&self, rows: f32, cx: &mut Context<Self>) -> AnyElement {
        let t = self.theme;
        let find = self.model.find.as_ref().expect(
            "the list draws only while the find bar is open, in the frame of `render_find_results`",
        );
        let head = div()
            .debug_selector(|| "find-count".into())
            .pt(px(6.))
            .px(px(10.))
            .pb(px(4.))
            .text_size(px(11.5))
            .line_height(px(16.))
            .font_weight(gpui::FontWeight(600.))
            .text_color(ui::c(t.colors.ink_2))
            .child(find.count_text());
        let view = cx.entity();
        let list = gpui::list(self.find_ui.list.clone(), move |i, _, cx| {
            view.update(cx, |view, cx| {
                view.want_contexts(i..i + 1, cx);
                view.render_find_row(i, cx).into_any_element()
            })
        })
        .h(px(rows));
        ui::menu_list(t, "find-list")
            .debug_selector(|| "find-list".into())
            .w(px(LIST_WIDTH))
            .p(px(LIST_PAD))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
            .child(head)
            .child(list)
            .into_any_element()
    }

    /// One row of the result list (`.frw`): the chapter and the page, then the match
    /// with its context in the reader face, at most two lines. The current match and the
    /// row under the pointer are `accent-wash`.
    fn render_find_row(&self, i: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let find = self.model.find.as_ref().expect(
            "the list draws only while the find bar is open, in the frame of `render_find_results`",
        );
        let m = &find.matches[i];
        // Until its context comes, a row keeps its place and shows nothing.
        let context = find.contexts.get(&i);
        let on = find.current == Some(i);
        let wash = t.colors.accent_wash;
        div()
            .id(("find-row", i))
            .debug_selector(move || format!("find-row {i}"))
            // The row fills the list: a row of one short line of context took the width of
            // its text, and its place stood beside the chapter, not at the right edge.
            .w_full()
            .flex()
            .flex_col()
            .gap(px(2.))
            .px(px(ROW_PAD_X))
            .py(px(8.))
            .rounded(px(8.))
            .cursor_pointer()
            .when(on, |d| d.bg(ui::c(wash)))
            .when(!on, |d| d.hover(move |s| s.bg(ui::c(wash))))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .h(px(CHAPTER_LINE))
                    .text_size(px(12.))
                    .line_height(px(CHAPTER_LINE))
                    .text_color(ui::c(t.colors.ink_2))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .children(context.and_then(|c| c.chapter_title.clone())),
                    )
                    .children(context.map(|c| {
                        div()
                            .debug_selector(move || format!("find-place {i}"))
                            .flex_none()
                            .tnum()
                            .child(self.match_place(m, c.percent))
                    })),
            )
            // One or two lines (`find_row_height`); one empty line until the context comes.
            .child(
                div()
                    .min_h(px(SNIPPET_LINE))
                    .text_size(px(SNIPPET_SIZE))
                    .line_height(px(SNIPPET_LINE))
                    .line_clamp(2)
                    .children(context.map(|c| snippet_text(t, c))),
            )
            .on_click(cx.listener(move |view, _, _, cx| view.show_match(i, cx)))
    }
}

fn snippet_text(t: &Theme, c: &MatchContext) -> StyledText {
    let (text, runs) = snippet_runs(t, c);
    StyledText::new(text).with_runs(runs)
}

/// The text of the context of a row, and its runs: the match is marked.
fn snippet_runs(t: &Theme, c: &MatchContext) -> (String, Vec<TextRun>) {
    let text = format!("{}{}{}", c.before, c.text, c.after);
    let family = t.reader_family();
    let plain = TextRun {
        len: 0,
        font: font(family),
        color: ui::c(t.colors.ink_2),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let mut marked = plain.clone();
    marked.color = ui::c(t.colors.ink);
    marked.background_color = Some(ui::c(t.colors.find));
    let runs: Vec<TextRun> = [
        (c.before.len(), &plain),
        (c.text.len(), &marked),
        (c.after.len(), &plain),
    ]
    .into_iter()
    .filter(|(len, _)| *len > 0)
    .map(|(len, run)| TextRun { len, ..run.clone() })
    .collect();
    (text, runs)
}

#[cfg(test)]
#[path = "find_tests.rs"]
mod tests;
