use std::ops::Range;

use gpui::{AnyElement, ListOffset, StyledText, TextRun, font};
use ryn_api::{BookMatch, MatchContext};

use super::*;

use ryn_view::reader::blocks::Spot;
use ryn_view::reader::find::FindStart;
pub use ryn_view::reader::find::{Find, chunks};
use ryn_view::reader::model::KeptFor;

pub const ROW_CHROME: f32 = 8.0 + CHAPTER_LINE + 2.0 + 8.0;
const CHAPTER_LINE: f32 = 20.0;
pub const SNIPPET_LINE: f32 = 21.0;
const SNIPPET_SIZE: f32 = 14.0;
const LIST_WIDTH: f32 = 460.0;
const LIST_PAD: f32 = 6.0;
const ROW_PAD_X: f32 = 10.0;
const SNIPPET_WIDTH: f32 = LIST_WIDTH - 2.0 * LIST_PAD - 2.0 * ROW_PAD_X;
const FIELD_WIDTH: f32 = 300.0;
const FIELD_MIN: f32 = 120.0;
const LIST_MAX: f32 = 470.0;
/// The window controls of Linux push the find bar off the middle of the window.
fn list_left(bar_middle: Option<f32>, window_width: f32) -> f32 {
    (bar_middle.unwrap_or(window_width / 2.0) - LIST_WIDTH / 2.0)
        .min(window_width - LIST_WIDTH - 8.0)
        .max(8.0)
        .round()
}

const FIND_STATUS_KEY: u64 = 0x7265_6164_6572_6664;
const TYPING_PAUSE: Duration = Duration::from_millis(600);
const LIST_CHROME: f32 = 2.0 * LIST_PAD + 26.0;
const LIST_ROOM: f32 = LIST_MAX - LIST_CHROME;
pub const OVERDRAW: f32 = 200.0;
const BACK_ICON: Icon = Icon::Return;

pub fn row_height(lines: usize) -> f32 {
    ROW_CHROME + lines.clamp(1, 2) as f32 * SNIPPET_LINE
}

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
    /// The field is in no drawn frame yet, so the next render focuses it again (`focus_find`): else
    /// that render finds the focus outside the frame before, and gives it back to the pages.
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

    pub fn find_field_focused(&self, window: &Window, cx: &App) -> bool {
        self.find_ui.find_input.focus_handle(cx).is_focused(window)
    }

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
        if let Some((chapter, offset)) = at {
            if let Some(kept) = self.keep_place(chapter, offset, cx) {
                self.model.say(kept);
            }
            self.go_to(chapter, offset, cx);
        }
    }

    fn name_next_key(&mut self) {
        if let Some(find) = &mut self.model.find {
            find.next_key = crate::keys::label("⌘G");
        }
    }

    pub fn find_done(&self, query: &str) -> bool {
        self.model.find_done(query)
    }

    pub fn close_find(&mut self, cx: &mut Context<Self>) {
        self.model.close_find();
        cx.notify();
    }

    pub(super) fn escape_find(&mut self, cx: &mut Context<Self>) -> bool {
        let handled = self.model.escape_find();
        if handled {
            cx.notify();
        }
        handled
    }

    pub(super) fn find_changed(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.model.find_changed() {
            self.run_find(text, cx);
            // Without the pause, each letter says a new count, and the screen reader falls behind
            // the keys.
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
        let here = self.model.reading_place();
        let request = match self.model.begin_find(text, here) {
            FindStart::Closed => return,
            FindStart::Cleared => {
                cx.notify();
                return;
            }
            FindStart::Search(request) => request,
        };
        let serial = request.serial;
        self.call_result(
            cx,
            move |backend| ryn_view::reader::find::run_find(backend, &request),
            move |view, result, cx| {
                let reply = match result {
                    Ok(reply) => reply,
                    Err(error) => {
                        let latest = view.model.find_failed(serial);
                        if latest {
                            view.show_failure(
                                |reason| text!("reader-search-stopped", reason = reason),
                                error,
                            );
                        }
                        return latest;
                    }
                };
                let applied = view.model.apply_find(reply, serial);
                if let Some(row) = applied.scroll_to {
                    view.reset_find_list(Some(row));
                }
                if let Some((chapter, start)) = applied.show {
                    if let Some(kept) = view.keep_place(chapter, start, cx) {
                        view.model.say(kept);
                    }
                    view.go_to_match(chapter, start, cx);
                }
                true
            },
        );
    }

    pub fn show_match(&mut self, index: usize, cx: &mut Context<Self>) {
        // The live status said this match while the user typed, and it does not change now: say the
        // match again.
        let first = self
            .model
            .find
            .as_ref()
            .is_some_and(|find| !find.shown && find.current == Some(index));
        let Some((chapter, start)) = self.model.show_match(index) else {
            return;
        };
        self.find_ui.list_target = Some(index);
        let kept = self.keep_place(chapter, start, cx);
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

    fn go_to_match(&mut self, chapter: u32, start: u32, cx: &mut Context<Self>) {
        self.go_to(chapter, start, cx);
        self.model.place.a11y_caret = Some((chapter, start));
    }

    pub(super) fn keep_place(
        &mut self,
        chapter: u32,
        offset: u32,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let kept = self.model.keep_place(KeptFor::Look, chapter, offset);
        if let Some(request) = kept.save {
            self.store_position(request, cx);
        }
        let back = kept.back?;
        Some(text!("reader-back-kept", place = back.place.as_str()))
    }

    pub(super) fn jump_to(&mut self, to: Spot, cx: &mut Context<Self>) {
        if let Some(back) = self.model.keep_place_for(KeptFor::Jump, to).back {
            self.model.say(text!(
                "reader-back-offered",
                place = back.place.as_str(),
                shortcut = crate::keys::label("⌘[")
            ));
        }
        self.go_to_spot(to, cx);
    }

    pub fn back_place(&self) -> Option<(u32, u32)> {
        self.model.place.back_to.map(Spot::text_place)
    }

    pub fn go_back(&mut self, cx: &mut Context<Self>) {
        if self.model.place.back_to.is_some() {
            self.leave_pages(cx);
            if let Some(chapter) = self.model.go_back() {
                self.visit_chapter(chapter, cx);
            }
        }
    }

    /// The key of Back is also the key of `BackToReading`, and the binding of Back can win over it.
    pub fn back(&mut self, cx: &mut Context<Self>) {
        if self.model.place.back_to.is_some() {
            self.go_back(cx);
        } else {
            self.close(cx);
        }
    }

    pub fn stay_here(&mut self, cx: &mut Context<Self>) {
        if self.model.place.stay_here() {
            // The page takes the focus in the frame that removes the focused button: else Orca says
            // "Readwyn frame".
            self.model.say(text!("reader-stayed"));
            self.note.focus_pages = true;
            cx.notify();
        }
    }

    pub(super) fn settle_back(&mut self) {
        self.model.settle_back();
    }

    pub(super) fn place_text(&self, chapter: u32, offset: u32, percent: f32) -> String {
        self.model
            .place_text(&self.page_counts(), Spot::text(chapter, offset), percent)
    }

    pub fn step_match(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(next) = self.model.step_match(forward) else {
            if let Some(find) = &mut self.model.find
                && find.say_again()
            {
                cx.notify();
            }
            return;
        };
        self.show_match(next, cx);
    }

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
            self.call_result(
                cx,
                move |backend| ryn_view::reader::find::want_contexts(backend, &request),
                move |view, result, cx| match result {
                    Ok(contexts) => {
                        view.model.apply_contexts(rows, contexts, serial);
                        true
                    }
                    Err(error) => {
                        view.retry_loads_later(cx);
                        let says = view.model.contexts_failed(rows, serial);
                        if says {
                            view.show_failure(
                                |reason| text!("reader-search-stopped", reason = reason),
                                error,
                            );
                        }
                        says
                    }
                },
            );
        }
    }

    fn match_place(&self, m: &BookMatch, percent: f32) -> String {
        self.place_text(m.chapter, m.start, percent)
    }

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

    pub(super) fn render_find_bar(&self, window: &Window, cx: &mut Context<Self>) -> Option<Div> {
        let find = self.model.find.as_ref()?;
        let t = self.theme;
        let focused = self.find_ui.find_input.focus_handle(cx).is_focused(window);
        let position = find.position_text();
        let spoken = find.status_words().map(str::to_owned);
        let said_serial = find.said_serial;
        let list_open = find.list_open;
        let bar_middle = self.find_ui.bar_middle.clone();
        let field = crate::chrome::claim(ui::field(t, focused))
            .debug_selector(|| "find-field".into())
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
                // The key has the serial of the words, so each result is a new node, and a screen
                // reader says a result with the same words again.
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
                    // The window ignores a refresh while it draws, so the next frame asks for it.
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

    pub(super) fn render_find_results(
        &mut self,
        window_width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let find = self.model.find.as_ref()?;
        if !find.shows_list() {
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
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, text!("reader-stay-here"))
                    .description(text!("reader-stay-spoken-tip")),
            )
            .on_click(cx.listener(|view, _, _, cx| view.stay_here(cx)));
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(back)
            .child(stay)
    }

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
            .key_context(super::BAR_CONTEXT)
            .w(px(LIST_WIDTH))
            .p(px(LIST_PAD))
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, _, _, cx| {
                    cx.stop_propagation();
                    view.leave_cards(cx);
                }),
            )
            .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
            .child(head)
            .child(list)
            .into_any_element()
    }

    fn render_find_row(&self, i: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let find = self.model.find.as_ref().expect(
            "the list draws only while the find bar is open, in the frame of `render_find_results`",
        );
        let m = &find.matches[i];
        let context = find.contexts.get(&i);
        let on = find.current == Some(i);
        let wash = t.colors.accent_wash;
        div()
            .id(("find-row", i))
            .debug_selector(move || format!("find-row {i}"))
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
