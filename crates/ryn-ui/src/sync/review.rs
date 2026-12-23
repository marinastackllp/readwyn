//! The review sheet of a sync (`SyncReview.dc.html`, `SyncReviewTo.dc.html`): the two
//! directions as tabs, the merge option and "Keep finished books", every change by
//! book with its checkbox, and "Left out". Nothing changes until "Apply".

use ryn_api::{SyncRow, Timestamp};
use ryn_view::state::{ChangeKind, GroupCheck, SyncDialog};
use ryn_view::sync::{self as view, RowContent, RowHint};

use crate::window::prelude::*;

const SHEET_WIDTH: f32 = 720.0;
/// The space over the sheet (`.scrim` at the top) and under it.
const SHEET_TOP: f32 = 52.0;
const SHEET_BOTTOM: f32 = 24.0;
/// The columns of a change (`.chg`): the checkbox and the kind.
const CHECK_COLUMN: f32 = 28.0;
const CHANGE_INDENT: f32 = 38.0;
const LEFT_OUT_COLUMN: f32 = 166.0;
/// The time between the turn of the tabs to a kept review and its lines: the screen reader
/// names the focused tab first.
pub(crate) const TURN_PAUSE: Duration = Duration::from_millis(500);

impl LibraryWindow {
    pub(crate) fn render_review(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let dialog = self.state.sync.dialog.as_ref()?;
        let direction = dialog.preview.direction;
        if dialog.turning_to_kept().is_some() {
            // The task runs `TURN_PAUSE` after the draw of this frame, whose tree went to
            // the screen reader with the move of the focus and without the new lines.
            // Without the pause, Orca 46 names the tab only after the events of the 245
            // lines of the next frame, or not at all.
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(TURN_PAUSE).await;
                let _ = this.update_in(cx, |this, _, cx| {
                    if this.state.sync.finish_turn() {
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        let maker = self.state.sync.dialog_maker();
        let head = self.review_head(t, dialog, &maker, cx);
        let mut body = sheet::review_body("sync-body").track_scroll(&self.lists.review_scroll);
        if let Some(notice) = dialog.notice() {
            body = body.child(crate::sync::notice::sync_notice(t, notice));
        }
        let groups = dialog.groups();
        if groups.is_empty() {
            body = body.child(ui::sm(t).py(px(16.)).child(ryn_text::text!(
                "sync-review-nothing-change-device-app-agree"
            )));
        }
        let now = Timestamp::now();
        if !groups.is_empty() {
            // The books and their changes are one Tab stop, as a list: the line under the
            // cursor holds the focus, ↑ and ↓ move the cursor, and Space ticks the line.
            // Tab then goes on to Cancel and Apply (`docs/ui/accessibility.md`, "The robots").
            // The lines of each direction are other nodes: a turn of the tabs replaces the
            // list. If the turn changes the lines of the other direction in place, each of
            // about 250 lines sends its new state, and Orca says the Tabs after the turn
            // seconds later, or not at all.
            let lines_id = match direction {
                SyncDirection::FromDevice => ("sync-lines", 0_usize),
                SyncDirection::ToDevice => ("sync-lines", 1_usize),
            };
            let mut list = div()
                .id(lines_id)
                .flex()
                .flex_col()
                .a11y(gpui::A11y::labeled(
                    gpui::Role::List,
                    ryn_text::text!("sync-review-lines"),
                ))
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    this.review_lines_key(event, window, cx)
                }));
            let kinds = groups.iter().flat_map(|(_, rows)| {
                rows.iter().map(|row| {
                    let (kind, field) = row.change(dialog.merge);
                    view::change_label(kind, field)
                })
            });
            let mut spot = LineSpot {
                first: 0,
                count: dialog.lines().len(),
                cursor: dialog.cursor_line(),
                kind_column: super::kind_column::width(window, t, kinds),
            };
            for (index, (title, rows)) in groups.into_iter().enumerate() {
                list = list.child(
                    self.review_group(t, dialog, index, title, &rows, &maker, now, spot, cx),
                );
                spot.first += 1 + rows.len();
            }
            body = body.child(list);
        }
        let left_out = view::left_out(&dialog.preview);
        if !left_out.is_empty() {
            body = body.child(left_out_group(t, &left_out, dialog.preview.rows.is_empty()));
        }
        let checked = dialog.selected_count();
        let foot = sheet::tick_foot(
            t,
            sheet::TickFoot {
                cancel: "sync-cancel",
                apply: "sync-apply",
                summary: view::ticked_summary(checked, dialog.change_count()),
                apply_label: state::apply_label(checked),
                ticked: checked,
            },
            cx.listener(|this, _: &ClickEvent, window, cx| this.close_sync(window, cx)),
            cx.listener(|this, _: &ClickEvent, window, cx| this.apply_sync(window, cx)),
        );
        let width = sheet::width(window, SHEET_WIDTH);
        let height = sheet::height(window, SHEET_TOP, SHEET_BOTTOM);
        // The sheet is a dialog with its title as its name and its line with the device as
        // its description. The focus of the sheet is on the chosen direction (the tabs).
        let dialog_box = sheet::panel(t, "sync-dialog", || "sync-sheet".into(), width)
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Dialog,
                    ryn_text::text!("sync-review-review-the-sync"),
                )
                .modal()
                .description(view::review_subtitle(&dialog.preview.device_name)),
            )
            .max_h(px(height))
            .key_context(SYNC_CONTEXT)
            // A key while the tabs turn to a kept review shows its lines first: otherwise a
            // fast Tab goes into the lines of the direction before, and the focus falls
            // back to the tab when the lines change.
            .capture_key_down(cx.listener(|this, _: &gpui::KeyDownEvent, _, cx| {
                if this.state.sync.finish_turn() {
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &CloseDialog, window, cx| this.close_sync(window, cx)))
            .child(head)
            .child(body)
            .child(foot);
        Some(
            sheet::backdrop(t, "sync-backdrop", SHEET_TOP)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseDownEvent, window, cx| this.close_sync(window, cx)),
                )
                .child(dialog_box)
                .into_any_element(),
        )
    }

    /// The head of the review: the title with its chip, the line of the device, the two
    /// directions as tabs, and the options of the direction.
    fn review_head(
        &self,
        t: &Theme,
        dialog: &SyncDialog,
        maker: &str,
        cx: &mut Context<Self>,
    ) -> Div {
        let direction = dialog.preview.direction;
        // The tabs can show the kept review that they turn to while the lines still show
        // the review before: the lines follow after this frame (`review_direction`).
        let tab_direction = dialog.tab_direction();
        let mount = dialog.device.clone();
        let counts = mount.as_deref().and_then(|m| self.state.sync.counts_of(m));
        // The two directions are one Tab stop: the chosen direction holds the focus of the
        // sheet, and the arrow keys choose the other direction (`ui::roving`). The sheet
        // opens with the focus there.
        let mut tabs =
            ui::seg(t).on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if ui::choice_step(event).is_none() {
                    return;
                }
                let Some(shown) = this.state.sync.dialog.as_ref() else {
                    return;
                };
                let next = view::other(shown.tab_direction());
                this.review_direction(next, window, cx);
                cx.stop_propagation();
            }));
        for (id, tab) in [
            ("review-from-device", SyncDirection::FromDevice),
            ("review-to-device", SyncDirection::ToDevice),
        ] {
            let count = counts.map(|c| c.of(tab).changes);
            let on = tab == tab_direction;
            // A tab says the kinds of the changes of its review as its description, if its
            // review shows or is kept. With only its count, the reader goes through the
            // books one by one to learn whether the sync brings words.
            let reviewed = if dialog.preview.direction == tab {
                Some(dialog)
            } else if dialog.kept_of(tab) {
                dialog.kept.as_deref()
            } else {
                None
            };
            let kinds = reviewed
                .map(|d| view::review_kinds_spoken(&d.preview.rows, d.merge))
                .filter(|kinds| !kinds.is_empty());
            let a11y = gpui::A11y::labeled(gpui::Role::Tab, view::direction_tab_spoken(tab, count))
                .selected(on);
            let a11y = match kinds {
                Some(kinds) => a11y.description(kinds),
                None => a11y,
            };
            tabs = tabs.child(ui::roving(
                ui::tab(t, id, view::direction_title(tab), count, on)
                    .a11y(a11y)
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.review_direction(tab, window, cx)
                    })),
                on,
                &self.focus.sync_focus,
            ));
        }
        let mut options = div().flex().flex_wrap().gap(px(20.)).child(
            // The option says what On and Off do in this direction (`view::merge_spoken`).
            option(
                t,
                "sync-merge",
                ryn_text::text!("sync-review-merge-highlights-notes-words-instead"),
                &view::merge_spoken(Some(direction), maker),
                dialog.merge,
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_sync_merge(cx))),
        );
        if direction == SyncDirection::FromDevice {
            // The option says what On and Off do (`view::keep_finished_spoken`): its drawn
            // hint says only what it leaves out.
            options = options.child(
                option(
                    t,
                    "sync-keep-finished",
                    ryn_text::text!("sync-review-keep-finished-books"),
                    &view::keep_finished_spoken(maker),
                    dialog.keep_finished,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.toggle_review_keep_finished(window, cx)
                })),
            );
        }
        sheet::head_shell(t)
            .gap(px(14.))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            // The sync with an e-reader is experimental in the beta
                            // (`SyncReview.dc.html`). Without room beside the title, the
                            // chip goes under it.
                            .child(
                                div()
                                    .debug_selector(|| "sync-review-title".into())
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x(px(8.))
                                    .gap_y(px(4.))
                                    .child(sheet::title(ryn_text::text!(
                                        "sync-review-review-the-sync"
                                    )))
                                    .child(ui::experimental_tag(t)),
                            )
                            .child(
                                ui::sm(t).child(view::review_subtitle(&dialog.preview.device_name)),
                            ),
                    )
                    .child(tabs),
            )
            .child(options)
    }

    /// A book of the review (`.grp`): its checkbox, its cover, its title, its count, then
    /// its changes.
    #[allow(clippy::too_many_arguments)]
    fn review_group(
        &self,
        t: &Theme,
        dialog: &SyncDialog,
        index: usize,
        title: &str,
        rows: &[&SyncRow],
        maker: &str,
        now: Timestamp,
        spot: LineSpot,
        cx: &mut Context<Self>,
    ) -> Div {
        let book = rows[0].book;
        let (on, all) = dialog.group_counts(book);
        let kept = dialog.group_kept(book);
        let check = match dialog.group_check(book) {
            GroupCheck::On => ui::Check::On,
            GroupCheck::Mixed => ui::Check::Mixed,
            GroupCheck::Off => ui::Check::Off,
        };
        let summary = view::group_summary(on, all, kept);
        let at = spot.first;
        let head = div()
            .id(("sync-group", index))
            .flex()
            .items_center()
            .gap(px(12.))
            .pb(px(4.))
            .when(all > 0, |d| d.cursor_pointer())
            .child(if all > 0 {
                ui::check(t, check).a11y_hidden()
            } else {
                div().w(px(16.)).flex_none()
            })
            // The line says the title and the summary as its name: the drawn texts are
            // hidden. Otherwise Orca sorts each text of the review by its place at each
            // move of the focus in the review, about 600 texts in 1 to 2.5 seconds, and
            // says the focused line or tab too late.
            .child(ui::cover(t, dialog.covers.get(&book), 24., true).a11y_hidden())
            .child(
                div()
                    .a11y_hidden()
                    .min_w_0()
                    .font_weight(FontWeight(600.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(title.to_owned()),
            )
            .child(ui::sm(t).a11y_hidden().flex_none().child(summary.clone()));
        // The line says the kinds of its changes after its count.
        let kinds = view::group_kinds_spoken(rows, dialog.merge);
        let head = self.review_line(
            head,
            (all > 0).then_some(check),
            view::review_book_line_spoken(title, &summary, &kinds),
            None,
            at,
            spot,
            cx,
        );
        // A line parts the first book from the notice over it (`SyncKindleCollections.dc.html`).
        let rule = index > 0 || dialog.notice().is_some();
        let mut d = sheet::group(t, rule).child(head);
        for (i, row) in rows.iter().enumerate() {
            d = d.child(self.change_row(t, dialog, row, maker, now, at + 1 + i, spot, cx));
        }
        d
    }

    /// A line of the review, the head of a book or a change: a check box with its state if
    /// it has one, else an item of the list, `at` of the lines. Only the line under the
    /// cursor is a tab stop (`ui::roving`). A click or Space ticks it and puts the cursor
    /// on it. `description`, if any, is read after the name and the state.
    #[allow(clippy::too_many_arguments)]
    fn review_line(
        &self,
        line: Stateful<Div>,
        check: Option<ui::Check>,
        name: String,
        description: Option<String>,
        at: usize,
        spot: LineSpot,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let a11y = match check {
            Some(ui::Check::On) => gpui::A11y::labeled(gpui::Role::CheckBox, name).toggled(true),
            Some(ui::Check::Off) => gpui::A11y::labeled(gpui::Role::CheckBox, name).toggled(false),
            Some(ui::Check::Mixed) => gpui::A11y::labeled(gpui::Role::CheckBox, name).mixed(),
            None => gpui::A11y::labeled(gpui::Role::ListItem, name),
        };
        let a11y = match description {
            Some(description) => a11y.description(description),
            None => a11y,
        };
        let line = line.a11y(a11y.position(at + 1, spot.count)).on_click(
            cx.listener(move |this, _: &ClickEvent, _, cx| this.press_review_line(at, cx)),
        );
        ui::roving(line, spot.cursor == Some(at), &self.focus.sync_lines)
    }

    /// A change (`.chg`): its checkbox, its kind and field, then its content and hint.
    #[allow(clippy::too_many_arguments)]
    fn change_row(
        &self,
        t: &Theme,
        dialog: &SyncDialog,
        row: &SyncRow,
        maker: &str,
        now: Timestamp,
        at: usize,
        spot: LineSpot,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = &t.colors;
        let direction = dialog.preview.direction;
        let (kind, field) = row.change(dialog.merge);
        let content = view::row_content(row, dialog.merge, direction, maker);
        let hint = view::row_hint(row, dialog.merge, direction, maker, now);
        let checkable = dialog.checkable(row);
        let checked = checkable && dialog.is_checked(row.id);
        let spoken = view::review_change_spoken(kind, field, &content, hint.as_ref());
        let kind_colour = match kind {
            ChangeKind::Add => colors.positive,
            ChangeKind::Update => colors.accent_ink,
            ChangeKind::Delete => colors.negative,
            ChangeKind::Keep => colors.ink_2,
        };
        let id = row.id;
        // The kind sits on the baseline of the first line of the content.
        let first_line = match content {
            RowContent::Quote { .. } => 23.,
            _ => 20.,
        };
        let mut column = div()
            .debug_selector(move || format!("sync-content {id}"))
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col();
        let mut first = content_element(t, id, content, spot.kind_column);
        if let Some(RowHint::After(text)) = &hint {
            first = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.))
                .child(first)
                .child(ui::sm(t).child(text.clone()));
        }
        column = column.child(first);
        match hint {
            Some(RowHint::Warn(text)) => {
                column = column.child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(6.))
                        .mt(px(4.))
                        .text_size(px(12.))
                        .line_height(px(17.))
                        .text_color(c(colors.warn))
                        .child(
                            div()
                                .pt(px(2.))
                                .child(icon(Icon::Alert, 12., c(colors.warn))),
                        )
                        .child(div().flex_1().min_w_0().child(text)),
                );
            }
            Some(RowHint::Under(text)) => {
                column = column.child(ui::sm(t).mt(px(4.)).child(text));
            }
            _ => {}
        }
        let check = if checked {
            ui::Check::On
        } else {
            ui::Check::Off
        };
        let line = div()
            .id(("sync-row", id as usize))
            .debug_selector(move || format!("sync-row {id}"))
            .flex()
            .items_start()
            .gap(px(10.))
            .py(px(6.))
            .pl(px(CHANGE_INDENT))
            .when(checkable, |d| d.cursor_pointer())
            .child(
                div()
                    .w(px(CHECK_COLUMN))
                    .flex_none()
                    .pt(px(2.))
                    .when(checkable, |d| d.child(ui::check(t, check).a11y_hidden())),
            )
            // The line says its kind, its content, and its hint as its name: the drawn texts
            // are hidden, as on the line of a book.
            .child(
                div()
                    .debug_selector(move || format!("sync-kind {id}"))
                    .a11y_hidden()
                    .w(px(spot.kind_column))
                    .flex_none()
                    .pt(px((first_line - 17.) / 2.))
                    .text_size(px(12.))
                    .line_height(px(17.))
                    .font_weight(FontWeight(600.))
                    .text_color(c(kind_colour))
                    .child(view::change_label(kind, field)),
            )
            .child(column.a11y_hidden());
        // A change says its book after its state: otherwise a change is heard without the
        // book that it belongs to, once the head of the book is behind the cursor. The
        // change under the cursor leaves its book out if the cursor came from a line of the
        // same book: otherwise a book with one change is heard twice, once on its head and
        // again on its change. Only the line under the cursor says its book: if the line
        // that the cursor left takes its book back in the frame of the move, Orca says the
        // title between two lines.
        let says_book = spot.cursor == Some(at) && !dialog.cursor_within_its_book();
        let book = says_book.then(|| row.book_title.clone());
        self.review_line(line, checkable.then_some(check), spoken, book, at, spot, cx)
    }

    fn review_direction(
        &mut self,
        direction: SyncDirection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A direction that showed already shows again at once: otherwise each arrow key
        // reads the device again (`docs/ui/accessibility.md`, "The robots"). The tabs turn in
        // one frame and the lines follow in the next (`render_review`): when the focus
        // moved to the tab in the same update of the tree as 245 new lines, Orca named the
        // tab 3.6 seconds after the key.
        if self.state.sync.turn_to_kept(direction) {
            cx.notify();
            return;
        }
        let library = self.library();
        if let Some(request) = self
            .state
            .sync
            .direction_preview_request(library, direction)
        {
            // A direction that never showed: the tab takes the focus at once, and the toast
            // "Reading the device…" says nothing while the tabs wait for the read
            // (`render_toast`). Otherwise Orca says only the toast, and not the tab.
            self.state.sync.turn_before_read(direction);
            self.open_preview(request, window, cx);
        }
    }

    fn toggle_review_keep_finished(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let library = self.library();
        if let Some(request) = self.state.sync.keep_finished_preview_request(library) {
            self.open_preview(request, window, cx);
        }
    }

    /// ↑, ↓, Home, and End on the lines of the review move the cursor. The focus stays on
    /// the focus handle of the lines, which the line under the cursor carries.
    fn review_lines_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.focus.sync_lines.is_focused(window) || event.keystroke.modifiers.modified() {
            return;
        }
        let Some(dialog) = &mut self.state.sync.dialog else {
            return;
        };
        if dialog.cursor_key(event.keystroke.key.as_str()) {
            cx.stop_propagation();
            window.set_focus_visible(true);
            cx.notify();
        }
    }

    /// A click, Space, or Return on line `at` of the review: it ticks or unticks the line,
    /// and puts the cursor on it.
    fn press_review_line(&mut self, at: usize, cx: &mut Context<Self>) {
        if let Some(dialog) = &mut self.state.sync.dialog {
            dialog.press_line(at);
            cx.notify();
        }
    }
}

/// Where the lines of a book are among the lines of the review: its first line, the count
/// of all lines, and the line under the cursor; and the width of the kind column of all
/// lines.
#[derive(Debug, Clone, Copy)]
struct LineSpot {
    first: usize,
    count: usize,
    cursor: Option<usize>,
    /// The width of the kind column of every change of the list (`kind_column::width`).
    kind_column: f32,
}

/// An option of the review (`.opt`): a check box with its label as its name and `hint` as
/// its description, as the same option of the Sync screen says it.
fn option(t: &Theme, id: &'static str, label: &str, hint: &str, on: bool) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .a11y(
            gpui::A11y::labeled(gpui::Role::CheckBox, label.to_owned())
                .toggled(on)
                .description(hint.to_owned()),
        )
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .child(ui::check(t, if on { ui::Check::On } else { ui::Check::Off }).a11y_hidden())
        .child(
            div()
                .text_size(px(12.5))
                .line_height(px(17.))
                .child(label.to_owned()),
        )
}

/// The content of a change of a review, beside a kind column `kind_column` wide.
pub(crate) fn content_element(t: &Theme, id: u32, content: RowContent, kind_column: f32) -> Div {
    let colors = &t.colors;
    let review_lines = super::kind_column::review_lines(kind_column);
    let reader = |size: f32, line: f32| {
        div()
            .font_family(t.text.reader.family)
            .text_size(px(size))
            .line_height(px(line))
    };
    match content {
        RowContent::Values { old, new, stars } => {
            let old_part = if stars {
                star_run(t, &old, true)
            } else {
                div()
                    .text_color(c(colors.ink_2))
                    .line_through()
                    .text_decoration_color(c(colors.ink_2))
                    .child(old)
            };
            let new_part = if stars {
                star_run(t, &new, false)
            } else {
                div().child(new)
            };
            div()
                .debug_selector(move || format!("sync-values {id}"))
                .tnum()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.))
                .text_size(px(13.5))
                .line_height(px(20.))
                .child(
                    div()
                        .debug_selector(move || format!("sync-old {id}"))
                        .min_w_0()
                        .child(old_part),
                )
                .child(div().flex_none().child("→"))
                .child(
                    div()
                        .debug_selector(move || format!("sync-new {id}"))
                        .min_w_0()
                        // The box is as high as the line: the 1 px of `.new` above and
                        // below an inline text does not make its line higher.
                        .px(px(5.))
                        .rounded(px(4.))
                        .bg(c(colors.accent_wash))
                        .child(new_part),
                )
        }
        RowContent::Quote {
            text,
            color,
            note,
            quiet,
        } => {
            let bar = colors.swatch(color);
            div()
                .flex()
                .gap(px(10.))
                .child(div().w(px(3.)).flex_none().rounded(px(2.)).bg(c(bar)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            reader(14.5, 23.)
                                .text_color(c(if quiet { colors.ink_2 } else { colors.ink }))
                                .child(crate::fit::fit_text(text, 2)),
                        )
                        .when_some(note, |d, note| {
                            d.child(
                                div()
                                    .text_size(px(13.))
                                    .line_height(px(19.))
                                    .text_color(c(colors.ink_2))
                                    .child(view::quote_note_line(&note)),
                            )
                        }),
                )
        }
        RowContent::Note(note) => div().line_height(px(20.)).child(note),
        // `serif` at the body size (`SyncReview.dc.html`).
        RowContent::Word { word, struck } => reader(13.5, 20.)
            .when(struck, |d| {
                d.text_color(c(colors.ink_2))
                    .line_through()
                    .text_decoration_color(c(colors.ink_2))
            })
            .child(word),
        RowContent::Shelf { name, tail } => div()
            .flex()
            .flex_wrap()
            .items_baseline()
            .gap(px(4.))
            .line_height(px(20.))
            .child(name)
            .child(ui::sm(t).child(format!("· {tail}"))),
        // `serif muted` at the body size (`SyncReviewTo.dc.html`).
        RowContent::Kept(text) => reader(13.5, 20.).text_color(c(colors.ink_2)).child(text),
        RowContent::KeptNote(text) => div()
            .line_height(px(20.))
            .text_color(c(colors.ink_2))
            .child(text),
        RowContent::Value {
            text,
            stars,
            struck,
        } => {
            let value = if stars {
                star_run(t, &text, struck)
            } else if struck {
                div()
                    .text_color(c(colors.ink_2))
                    .line_through()
                    .text_decoration_color(c(colors.ink_2))
                    .child(text)
            } else {
                div().child(text)
            };
            div()
                .debug_selector(move || format!("sync-values {id}"))
                .tnum()
                .flex()
                .text_size(px(13.5))
                .line_height(px(20.))
                .child(
                    div()
                        .min_w_0()
                        .when(!struck, |d| {
                            d.px(px(5.)).rounded(px(4.)).bg(c(colors.accent_wash))
                        })
                        .child(value),
                )
        }
        RowContent::Review { old, new } => div()
            .debug_selector(move || format!("sync-review-text {id}"))
            .flex()
            .flex_col()
            .gap(px(4.))
            .when_some(old, |d, old| {
                d.child(
                    reader(14.5, 23.)
                        .text_color(c(colors.ink_2))
                        .line_through()
                        .text_decoration_color(c(colors.ink_2))
                        .child(crate::fit::fit_text(old, review_lines)),
                )
            })
            .when_some(new, |d, new| {
                d.child(
                    reader(14.5, 23.)
                        .text_color(c(colors.ink))
                        .child(crate::fit::fit_text(new, review_lines)),
                )
            }),
        RowContent::WholeReview { text, note } => div()
            .debug_selector(move || format!("sync-review-text {id}"))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                reader(14.5, 23.)
                    .text_color(c(colors.ink))
                    .child(crate::fit::fit_text(text, review_lines)),
            )
            .child(ui::sm(t).child(note)),
    }
}

/// Rating stars from a value such as "★★★☆☆" or "★★★¾☆": the filled stars in `star`, a
/// star in part as the Review tab draws it, the empty ones in `ctrl-line`. An old value is
/// struck through.
fn star_run(t: &Theme, value: &str, old: bool) -> Div {
    let (filled, part, empty) = view::stars(value);
    if filled + empty == 0 && part == 0 {
        return div()
            .text_color(c(t.colors.ink_2))
            .when(old, |d| d.line_through())
            .child(value.to_owned());
    }
    let mut run = div()
        .flex()
        .text_color(c(t.colors.star))
        .when(old, |d| d.line_through());
    // The line is `ink-2` and the stars keep `star` (`s.old`). `text_decoration_color` of
    // GPUI colours an underline, not the line through: set the colour of the line itself.
    if let Some(strike) = run
        .text_style()
        .as_mut()
        .and_then(|style| style.strikethrough.as_mut())
    {
        strike.color = Some(c(t.colors.ink_2));
    }
    run.child("★".repeat(filled))
        .when(part > 0, |d| {
            d.child(
                div()
                    .relative()
                    .text_color(c(t.colors.ctrl_line))
                    .child("★")
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .h_full()
                            .w(gpui::relative(
                                f32::from(part) / f32::from(ryn_api::rating::QUARTERS),
                            ))
                            .overflow_hidden()
                            .text_color(c(t.colors.star))
                            .child("★"),
                    ),
            )
        })
        .when(!old && empty > 0, |d| {
            d.child(
                div()
                    .text_color(c(t.colors.ctrl_line))
                    .child("★".repeat(empty)),
            )
        })
}

pub(crate) fn left_out_group(t: &Theme, rows: &[(String, String)], first: bool) -> Div {
    let colors = &t.colors;
    let mut d = sheet::group(t, !first)
        .debug_selector(|| "sync-left-out".into())
        .child(
            ui::sm(t)
                .flex()
                .py(px(4.))
                .child(
                    div()
                        .font_weight(FontWeight(600.))
                        .text_color(c(colors.ink))
                        .child(ryn_text::text!("sync-review-left-out")),
                )
                .child(ryn_text::text!("sync-review-dont-sync")),
        );
    for (label, reason) in rows {
        d = d.child(
            div()
                .flex()
                .items_start()
                .gap(px(10.))
                .py(px(6.))
                .child(
                    div()
                        .w(px(LEFT_OUT_COLUMN))
                        .flex_none()
                        .text_size(px(12.))
                        .line_height(px(17.))
                        .font_weight(FontWeight(600.))
                        .text_color(c(colors.ink_2))
                        .child(label.clone()),
                )
                .child(ui::sm(t).flex_1().min_w_0().child(reason.clone())),
        );
    }
    d
}

#[cfg(test)]
#[path = "review_tests.rs"]
mod tests;
