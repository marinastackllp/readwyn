//! The review sheet of a sync with a reading service (`SyncServiceReview.dc.html`,
//! `SyncServiceReviewFrom.dc.html`, `SyncServiceReviewFetching.dc.html`,
//! `SyncServiceReviewNone.dc.html`, `SyncServiceReviewNoneLeftOut.dc.html`): the two
//! directions as tabs, every change by book with its tick and the tick of the book, the
//! progress that the sync does not send, and "Left out".
//! Nothing goes to the service until "Sync". Then the sheet shows that the sync runs
//! (`SyncServiceSyncing.dc.html`), and what it did (`SyncServiceDone.dc.html`).
//! "Import from Goodreads" shows in the same sheet (`goodreads_import.rs`): one direction
//! without tabs, and "Import" in place of "Sync".

use ryn_api::{ChangeKind, ServiceChange, Timestamp};
use ryn_view::sync::service_review::{BookTick, LinkPlace, ServicePhase, ServiceSummary};
use ryn_view::sync::{ServiceReview, ServiceTab};

use super::goodreads_import::{self, not_imported_group, same_group};
use super::kind_column;
use super::review::{content_element, left_out_group};
use crate::window::prelude::*;

const SHEET_WIDTH: f32 = 720.0;
/// The width of the sheet that says "Nothing to import" (`ImportGoodreadsNothing.dc.html`).
const NOTHING_TO_IMPORT_WIDTH: f32 = 600.0;
/// The space over the sheet (`.scrim` at the top) and under it.
const SHEET_TOP: f32 = 52.0;
const SHEET_BOTTOM: f32 = 24.0;
/// The column of the tick of a change (`.chg`), and the indent of a change. The column of
/// its kind is `kind_column::width`.
const CHECK_COLUMN: f32 = 28.0;
const CHANGE_INDENT: f32 = 38.0;
/// The indent of a change of a book that the summary left out (`.chg.lo`).
const LEFT_OUT_INDENT: f32 = 24.0;
/// The column of the title of a book under "Left out".
const LEFT_OUT_COLUMN: f32 = 166.0;

/// The width that the sheet has in the phase of `review`.
fn sheet_width(review: &ServiceReview) -> f32 {
    match review.phase {
        ServicePhase::Choosing => goodreads_import::START_WIDTH,
        ServicePhase::Reviewing if review.is_import() && review.has_nothing() => {
            NOTHING_TO_IMPORT_WIDTH
        }
        _ => SHEET_WIDTH,
    }
}

impl LibraryWindow {
    pub(crate) fn render_service_review(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let review = self.state.sync.service_review.as_ref()?;
        let mut heading = div().flex().items_start().gap(px(12.)).child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(sheet::title(review.title()))
                .child(ui::sm(t).child(review.head_line())),
        );
        let reviewing = review.phase == ServicePhase::Reviewing;
        if reviewing && !review.is_import() && !review.is_fetching() && !review.has_nothing() {
            let mut tabs = ui::seg(t);
            for (id, tab) in [
                ("service-review-to", ServiceTab::ToService),
                ("service-review-from", ServiceTab::FromService),
            ] {
                let count = review.tab_count(tab) as u32;
                tabs = tabs.child(
                    ui::tab(
                        t,
                        id,
                        &review.tab_title(tab),
                        Some(count),
                        tab == review.tab,
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            if let Some(review) = &mut this.state.sync.service_review {
                                review.tab = tab;
                                cx.notify();
                            }
                        },
                    )),
                );
            }
            heading = heading.child(tabs);
        }
        let head = sheet::head_shell(t).gap(px(14.)).child(heading);
        let library = review
            .import
            .as_ref()
            .map_or(String::new(), |i| i.library_name.clone());
        let body = match &review.phase {
            ServicePhase::Choosing => goodreads_import::start_body(t, review).into_any_element(),
            // While the import runs, the review stays.
            ServicePhase::Syncing if review.is_import() => self
                .review_changes(t, review, window, cx)
                .into_any_element(),
            ServicePhase::Syncing => {
                message_body(t, review.syncing_line(), review.syncing_note()).into_any_element()
            }
            ServicePhase::Done(summary) => self
                .summary_body(t, review, summary, window)
                .into_any_element(),
            ServicePhase::Reviewing if review.is_fetching() && review.is_import() => message_body(
                t,
                ryn_text::text!("import-goodreads-reading").to_owned(),
                ryn_text::text!("import-goodreads-reading-note", library = library.as_str()),
            )
            .into_any_element(),
            ServicePhase::Reviewing if review.is_fetching() => message_body(
                t,
                ryn_text::text!(
                    "sync-service-review-fetching",
                    service = review.name.as_str()
                ),
                ryn_text::text!(
                    "sync-service-review-fetching-note",
                    service = review.name.as_str()
                ),
            )
            .into_any_element(),
            ServicePhase::Reviewing if review.has_nothing() => {
                // `SyncServiceReviewNoneLeftOut.dc.html`: a book that the review left out
                // (its ISBN search met a fault) shows with its reason under the message
                // (`ServiceReview::nothing_note`).
                let left_out = left_out_rows(review);
                let message = message_body(
                    t,
                    if review.is_import() {
                        ryn_text::text!("import-goodreads-nothing")
                    } else {
                        ryn_text::text!("sync-service-review-nothing")
                    }
                    .to_owned(),
                    review.nothing_note(),
                );
                let import = review.is_import();
                let message = if import {
                    message.gap(px(2.)).pt(px(20.)).pb(px(16.))
                } else {
                    message
                };
                // `ImportGoodreadsNothing.dc.html`: the books that are not imported.
                let not_imported = not_imported_group(t, review, false);
                if left_out.is_empty() && review.progress().is_empty() && not_imported.is_none() {
                    message.into_any_element()
                } else {
                    // The list of left-out books scrolls, as the other bodies of the sheet do:
                    // a connection that drops leaves out each book that needs an ISBN search,
                    // and the foot with Done stays in view.
                    sheet::review_body("service-review-nothing-body")
                        .track_scroll(&self.lists.review_scroll)
                        .pt(px(0.))
                        .px(px(0.))
                        .pb(px(if import { 14. } else { 16. }))
                        .child(message)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .px(px(24.))
                                // `SyncServiceReviewNoneProgress.dc.html`.
                                .when(!review.progress().is_empty(), |d| {
                                    d.child(progress_group(t, review, Timestamp::now(), false))
                                })
                                .when(!left_out.is_empty(), |d| {
                                    d.child(left_out_group(t, &left_out, false))
                                })
                                .children(not_imported),
                        )
                        .into_any_element()
                }
            }
            ServicePhase::Reviewing => self
                .review_changes(t, review, window, cx)
                .into_any_element(),
        };
        let foot = if review.phase == ServicePhase::Choosing {
            sheet::foot(t)
                .child(div().flex_1())
                .child(
                    ui::button("goodreads-import-cancel", Kind::Normal)
                        .label(ryn_text::text!("import-cancel"))
                        .build(t)
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.close_service_review(window, cx)
                        })),
                )
                .child(
                    ui::button("goodreads-import-choose", Kind::Primary)
                        .label(ryn_text::text!("import-goodreads-choose"))
                        .build(t)
                        .debug_selector(|| "goodreads-import-choose".into())
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.choose_goodreads_export(cx)
                        })),
                )
        } else if review.is_syncing() {
            sheet::foot(t)
                .child(ui::sm(t).tnum().flex_1().child(review.ticked_summary()))
                .child(
                    ui::button("service-review-syncing", Kind::Primary)
                        .label(if review.is_import() {
                            ryn_text::text!("import-goodreads-importing")
                        } else {
                            ryn_text::text!("sync-service-syncing-button")
                        })
                        .disabled(true)
                        .build(t),
                )
        } else if review.has_nothing() || !reviewing {
            sheet::foot(t).child(div().flex_1()).child(
                ui::button("service-review-done", Kind::Primary)
                    .label(ryn_text::text!("sync-service-review-done"))
                    .build(t)
                    .debug_selector(|| "service-review-done".into())
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.close_service_review(window, cx)
                    })),
            )
        } else {
            let ticked = review.ticked_count();
            sheet::tick_foot(
                t,
                sheet::TickFoot {
                    cancel: "service-review-cancel",
                    apply: "service-review-sync",
                    summary: if review.is_fetching() {
                        String::new()
                    } else {
                        review.ticked_summary()
                    },
                    apply_label: if review.is_fetching() && review.is_import() {
                        ryn_text::text!("import-goodreads-import").to_owned()
                    } else if review.is_fetching() {
                        ryn_text::text!("sync-service-review-sync-plain").to_owned()
                    } else {
                        review.sync_label()
                    },
                    ticked,
                },
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.close_service_review(window, cx)
                }),
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    let import = this
                        .state
                        .sync
                        .service_review
                        .as_ref()
                        .is_some_and(|r| r.is_import());
                    if import {
                        this.import_goodreads_review(cx)
                    } else {
                        this.sync_service_review(window, cx)
                    }
                }),
            )
        };
        let width = sheet::width(window, sheet_width(review));
        let height = sheet::height(window, SHEET_TOP, SHEET_BOTTOM);
        let dialog_box = sheet::panel(t, "service-review", || "service-review-sheet".into(), width)
            .max_h(px(height))
            .key_context(SYNC_CONTEXT)
            .track_focus(&self.focus.sync_focus)
            .on_action(cx.listener(|this, _: &CloseDialog, window, cx| {
                this.close_service_review(window, cx)
            }))
            .child(head)
            .child(body)
            .child(foot);
        Some(
            sheet::backdrop(t, "service-review-backdrop", SHEET_TOP)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseDownEvent, window, cx| {
                        this.close_service_review(window, cx)
                    }),
                )
                .child(dialog_box)
                .into_any_element(),
        )
    }

    /// The books of the open tab, "Left out", and the note of the date of a review.
    fn review_changes(
        &self,
        t: &Theme,
        review: &ServiceReview,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        // The sheet of a device sync and this sheet never show at the same time: they share
        // the scroll handle.
        let mut body =
            sheet::review_body("service-review-body").track_scroll(&self.lists.review_scroll);
        let now = Timestamp::now();
        let changes = review.tab_changes();
        let kinds = changes.iter().flat_map(|change| {
            review
                .change_rows(change, review.tab, true)
                .into_iter()
                .map(|row| ryn_view::sync::change_label(row.kind, row.field))
        });
        let kind_column = kind_column::width(window, t, kinds);
        for (index, change) in changes.iter().enumerate() {
            let book = change.book;
            let check = match review.book_tick(book) {
                BookTick::All => ui::Check::On,
                BookTick::Some => ui::Check::Mixed,
                BookTick::None => ui::Check::Off,
            };
            let head = group_head(
                t,
                review,
                index,
                change,
                ui::check(t, check),
                review.group_summary(change, now),
            )
            .cursor_pointer()
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(review) = &mut this.state.sync.service_review {
                    review.toggle_book(book);
                    cx.notify();
                }
            }));
            body = body.child(self.ticked_rows(
                t,
                sheet::group(t, index > 0).child(head),
                review,
                (change, kind_column),
                cx,
            ));
        }
        if review.tab == ServiceTab::ToService && !review.progress().is_empty() {
            body = body.child(progress_group(t, review, now, changes.is_empty()));
        }
        let left_out = left_out_rows(review);
        if !left_out.is_empty() {
            body = body.child(left_out_group(t, &left_out, changes.is_empty()));
        }
        body = body
            .children(not_imported_group(t, review, changes.is_empty()))
            .children(same_group(t, review, false));
        if let Some(note) = review.review_date_note()
            && review.tab == ServiceTab::ToService
        {
            body = body.child(
                ui::sm(t)
                    .pt(px(10.))
                    .pb(px(4.))
                    .border_t_1()
                    .border_color(c(t.colors.line))
                    .child(note),
            );
        }
        body
    }

    /// The summary of the sync (`SyncServiceDone.dc.html`): the books that it sent, the books
    /// that it took, each with its changes, and the books that it left out with the reason.
    fn summary_body(
        &self,
        t: &Theme,
        review: &ServiceReview,
        summary: &ServiceSummary,
        window: &Window,
    ) -> Stateful<Div> {
        let mut body =
            sheet::review_body("service-summary-body").track_scroll(&self.lists.review_scroll);
        // The changes that the sync made, and the changes that it left out.
        let made = [
            (ServiceTab::ToService, &summary.sent),
            (ServiceTab::FromService, &summary.received),
        ]
        .into_iter()
        .flat_map(|(tab, changes)| changes.iter().map(move |change| (tab, change)));
        let left = summary
            .left_out
            .iter()
            .filter_map(|left| left.change.as_ref());
        let left = left.flat_map(|change| {
            [ServiceTab::ToService, ServiceTab::FromService].map(|tab| (tab, change))
        });
        let kinds = made.chain(left).flat_map(|(tab, change)| {
            review
                .change_rows(change, tab, false)
                .into_iter()
                .map(|row| ryn_view::sync::change_label(row.kind, row.field))
        });
        let kind_column = kind_column::width(window, t, kinds);
        let mut first = true;
        let mut index = 0;
        for (tab, changes) in [
            (ServiceTab::ToService, &summary.sent),
            (ServiceTab::FromService, &summary.received),
        ] {
            if changes.is_empty() {
                continue;
            }
            // The summary of an import has one direction, and no heading
            // (`ImportGoodreadsDone.dc.html`).
            if !review.is_import() {
                body = body.child(section_heading(
                    t,
                    !first,
                    review.summary_heading(tab),
                    ryn_text::text!("sync-service-done-books", count = changes.len()),
                ));
            }
            first = false;
            for (n, change) in changes.iter().enumerate() {
                let head = group_head(
                    t,
                    review,
                    index,
                    change,
                    div()
                        .flex_none()
                        .child(icon(Icon::Check, 16., c(t.colors.positive))),
                    review.summary_group_line(change, tab),
                );
                index += 1;
                // The first book stands 4 px under its heading.
                let group = sheet::group(t, n > 0)
                    .when(n == 0 && !review.is_import(), |d| d.pt(px(4.)))
                    .child(head);
                body = body.child(change_rows(
                    t,
                    review,
                    group,
                    (change, kind_column),
                    tab,
                    false,
                ));
            }
        }
        if !summary.left_out.is_empty() {
            let colors = &t.colors;
            let mut group = section_heading(
                t,
                !first,
                ryn_text::text!("sync-review-left-out").to_owned(),
                if review.is_import() {
                    ryn_text::text!("import-goodreads-done-didnt-come")
                } else {
                    ryn_text::text!("sync-service-done-didnt-sync")
                }
                .to_owned(),
            )
            .debug_selector(|| "service-summary-left-out".into());
            for left in &summary.left_out {
                group = group.child(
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
                                .text_color(c(if left.failed {
                                    colors.negative
                                } else {
                                    colors.ink_2
                                }))
                                .child(left.title.clone()),
                        )
                        .child(ui::sm(t).flex_1().min_w_0().child(left.reason.clone())),
                );
                // The changes that stayed out (`.chg.lo`).
                if let Some(change) = &left.change {
                    for tab in [ServiceTab::ToService, ServiceTab::FromService] {
                        group = change_rows(t, review, group, (change, kind_column), tab, true);
                    }
                }
            }
            body = body.child(group);
        }
        body.children(not_imported_group(t, review, first))
    }

    /// Opens the review of a sync with `service`, and asks for its preview.
    pub(crate) fn open_service_review(
        &mut self,
        library: LibraryId,
        service: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let request = self.state.sync.open_service_review(library, service);
        self.desk.menu = None;
        window.focus(&self.focus.sync_focus);
        cx.notify();
        self.call(
            None,
            cx,
            move |backend| ryn_view::sync::actions::preview_service_sync(backend, &request),
            |view, reply, _| view.state.apply_service_preview(reply),
        );
    }

    pub fn close_service_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.sync.close_service_review() {
            window.focus(&self.focus.main);
            cx.notify();
        }
    }

    /// "Sync": the ticked changes go to the backend. The sheet says that the sync runs, then
    /// shows what it did.
    pub fn sync_service_review(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(request) = self.state.sync.service_sync_request() else {
            return;
        };
        cx.notify();
        self.call(
            None,
            cx,
            move |backend| ryn_view::sync::actions::sync_service(backend, &request),
            |view, outcome, cx| match outcome {
                Ok(report) => {
                    if view.state.apply_service_sync(report).refresh {
                        view.refresh(cx);
                    }
                }
                Err(message) => view.state.apply_service_sync_failed(message),
            },
        );
    }
}

/// The rows of the books that the review left out: the title and the reason.
fn left_out_rows(review: &ServiceReview) -> Vec<(String, String)> {
    review
        .left_out()
        .iter()
        .map(|l| (l.title.clone(), l.reason.clone()))
        .collect()
}

/// The body of the sheet while it reads the shelves, and when nothing changes: a line in
/// the weight 600 and a note under it.
fn message_body(t: &Theme, line: String, note: String) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .pt(px(28.))
        .pb(px(32.))
        .px(px(24.))
        .child(div().font_weight(FontWeight(600.)).child(line))
        .child(ui::sm(t).child(note))
}

/// The head of a book (`.gh`): its lead (a tick, or the check of the summary), its cover,
/// its title, and its line.
fn group_head(
    t: &Theme,
    review: &ServiceReview,
    index: usize,
    change: &ServiceChange,
    lead: Div,
    line: String,
) -> Stateful<Div> {
    let book = change.book;
    div()
        .id(("service-group", index))
        .debug_selector(move || format!("service-group {}", book.0))
        .flex()
        .items_center()
        .gap(px(12.))
        .pb(px(4.))
        .child(lead)
        .child(ui::cover(t, review.covers.get(&book), 24., true))
        // The title keeps its width and ends with "…" only if the row has no room for it;
        // the line takes the rest and wraps. `text_ellipsis` kept the width of the first
        // layout and cut the title without "…" ("Persua") beside a translated line.
        .child(
            div()
                .min_w_0()
                .font_weight(FontWeight(600.))
                .child(crate::fit::fit_text(change.title.clone(), 1)),
        )
        .child(ui::sm(t).flex_1().min_w(px(GROUP_LINE_LEAST)).child(line))
}

/// The least width of the line after the title of a book in its group: a long title ends
/// with "…" before the line gets narrower.
const GROUP_LINE_LEAST: f32 = 160.;

/// The changes of a book in one direction (`.chg`), under `group`, without ticks: the summary.
/// With `left_out`, the changes of a book that the sync left out (`.chg.lo`). The kind
/// column is `kind_column` wide.
fn change_rows(
    t: &Theme,
    review: &ServiceReview,
    mut group: Div,
    (change, kind_column): (&ServiceChange, f32),
    tab: ServiceTab,
    left_out: bool,
) -> Div {
    let book = change.book;
    for (row_index, row) in review
        .change_rows(change, tab, false)
        .into_iter()
        .enumerate()
    {
        let colors = &t.colors;
        let kind_colour = match row.kind {
            ChangeKind::Add => colors.positive,
            ChangeKind::Update => colors.accent_ink,
            ChangeKind::Delete => colors.negative,
            ChangeKind::Keep => colors.ink_2,
        };
        let id = (book.0 as u32)
            .wrapping_mul(16)
            .wrapping_add(row_index as u32);
        let first_line = if matches!(
            row.content,
            ryn_view::sync::RowContent::Review { .. }
                | ryn_view::sync::RowContent::WholeReview { .. }
        ) {
            23.
        } else {
            20.
        };
        group = group.child(
            div()
                .flex()
                .items_start()
                .gap(px(10.))
                // `.chg.lo` sits close under the line of its book.
                .pt(px(if left_out { 2. } else { 6. }))
                .pb(px(6.))
                .pl(px(if left_out {
                    LEFT_OUT_INDENT
                } else {
                    CHANGE_INDENT
                }))
                .child(
                    div()
                        .w(px(kind_column))
                        .flex_none()
                        .pt(px((first_line - 17.) / 2.))
                        .text_size(px(12.))
                        .line_height(px(17.))
                        .font_weight(FontWeight(600.))
                        .text_color(c(kind_colour))
                        .child(ryn_view::sync::change_label(row.kind, row.field)),
                )
                .child(div().flex_1().min_w_0().child(content_element(
                    t,
                    id,
                    row.content,
                    kind_column,
                ))),
        );
    }
    group
}

/// A heading of the summary: "Sent to Goodreads · 2 books". With `rule`, a line separates it
/// from the part above.
fn section_heading(t: &Theme, rule: bool, heading: String, tail: String) -> Div {
    sheet::group(t, rule).child(
        ui::sm(t)
            .flex()
            .py(px(4.))
            .child(
                div()
                    .font_weight(FontWeight(600.))
                    .text_color(c(t.colors.ink))
                    .child(heading),
            )
            .child(tail),
    )
}

impl LibraryWindow {
    /// The changes of a book in the open tab of the review (`.chg`), each with its tick. The
    /// changes of a link share the tick of the first of them: a line joins the others to
    /// it, and a note under the last says that the service changes them together. The kind
    /// column is `kind_column` wide.
    fn ticked_rows(
        &self,
        t: &Theme,
        mut group: Div,
        review: &ServiceReview,
        (change, kind_column): (&ServiceChange, f32),
        cx: &mut Context<Self>,
    ) -> Div {
        let book = change.book;
        let direction = review.tab.direction();
        let colors = &t.colors;
        for (row_index, row) in review
            .change_rows(change, review.tab, true)
            .into_iter()
            .enumerate()
        {
            let kind_colour = match row.kind {
                ChangeKind::Add => colors.positive,
                ChangeKind::Update => colors.accent_ink,
                ChangeKind::Delete => colors.negative,
                ChangeKind::Keep => colors.ink_2,
            };
            let id = (book.0 as u32)
                .wrapping_mul(16)
                .wrapping_add(row_index as u32);
            let first_line = if matches!(
                row.content,
                ryn_view::sync::RowContent::Review { .. }
                    | ryn_view::sync::RowContent::WholeReview { .. }
            ) {
                23.
            } else {
                20.
            };
            let on = review.is_change_ticked(book, direction, &row.key);
            let tick = match row.link {
                LinkPlace::Alone | LinkPlace::First => div()
                    .w(px(CHECK_COLUMN))
                    .flex_none()
                    .pt(px(2.))
                    .child(ui::check(
                        t,
                        if on { ui::Check::On } else { ui::Check::Off },
                    )),
                LinkPlace::Next | LinkPlace::Last => link_line(t, false),
            };
            let key = row.key.clone();
            group = group.child(
                div()
                    .id(("service-row", id as usize))
                    .debug_selector(move || format!("service-row {id}"))
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .py(px(6.))
                    .pl(px(CHANGE_INDENT))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(review) = &mut this.state.sync.service_review {
                            review.toggle_change(book, &key);
                            cx.notify();
                        }
                    }))
                    .child(tick)
                    .child(
                        div()
                            .w(px(kind_column))
                            .flex_none()
                            .pt(px((first_line - 17.) / 2.))
                            .text_size(px(12.))
                            .line_height(px(17.))
                            .font_weight(FontWeight(600.))
                            .text_color(c(kind_colour))
                            .child(ryn_view::sync::change_label(row.kind, row.field)),
                    )
                    .child(div().flex_1().min_w_0().child(content_element(
                        t,
                        id,
                        row.content,
                        kind_column,
                    ))),
            );
            if row.link == LinkPlace::Last {
                // `.chg.lnote`: the note of the link, under its last change.
                group = group.child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(10.))
                        .pb(px(6.))
                        .pl(px(CHANGE_INDENT))
                        .child(link_line(t, true))
                        .child(ui::sm(t).flex_1().min_w_0().child(review.link_note())),
                );
            }
        }
        group
    }
}

/// The line of a link in the column of the ticks (`.ln`): it joins a change to the tick of
/// the first change of its link. The line under the last change ends with the note.
fn link_line(t: &Theme, end: bool) -> Div {
    let mut column = div().w(px(CHECK_COLUMN)).flex_none().flex();
    column.style().align_self = Some(gpui::AlignItems::Stretch);
    column.child(
        div()
            .w(px(2.))
            .ml(px(7.))
            .mt(px(-6.))
            .when(!end, |d| d.mb(px(-6.)))
            .rounded(px(1.))
            .bg(c(t.colors.line)),
    )
}

/// The group "Progress" of the review: each book whose progress differs from the last
/// progress sent, and the note that the sync does not send it.
fn progress_group(t: &Theme, review: &ServiceReview, now: Timestamp, first: bool) -> Div {
    let colors = &t.colors;
    let mut group = sheet::group(t, !first)
        .debug_selector(|| "service-progress".into())
        .child(
            ui::sm(t)
                .flex()
                .py(px(4.))
                .child(
                    div()
                        .font_weight(FontWeight(600.))
                        .text_color(c(colors.ink))
                        .child(ryn_text::text!("sync-service-review-progress")),
                )
                .child(review.progress_tail()),
        );
    for note in review.progress() {
        group = group.child(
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
                        .child(note.title.clone()),
                )
                .child(
                    ui::sm(t)
                        .tnum()
                        .flex_1()
                        .min_w_0()
                        .child(review.progress_line(note, now)),
                ),
        );
    }
    group.child(
        ui::sm(t)
            .pt(px(4.))
            .pb(px(2.))
            .child(review.progress_note()),
    )
}
