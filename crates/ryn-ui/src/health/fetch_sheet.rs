use ryn_api::Job;
use ryn_api::health::{Check, DetailField, FoundDetails, FoundValue};
use ryn_view::health::ReviewSaved;
use ryn_view::health::fetch::{self as view, FetchDetails};
use ryn_view::health::fetch::{BulkStart, DetailsJob, FoundApplied};

use crate::window::prelude::*;

pub const DETAILS_CONTEXT: &str = "DetailsReview";

const SHEET_WIDTH: f32 = 680.0;
const SHEET_TOP: f32 = 52.0;
const SHEET_BOTTOM: f32 = 24.0;
const THUMB: f32 = 30.0;
const FOUND_THUMB: f32 = 24.0;
const CHECK_COLUMN: f32 = 28.0;
const LABEL_COLUMN: f32 = 110.0;
const LABEL_GAP: f32 = 10.0;
const KEPT_COLUMN: f32 = 166.0;

impl LibraryWindow {
    pub fn start_health_fetch(
        &mut self,
        check: Check,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(library) = self.library() {
            self.start_bulk(BulkStart::Check(library, check), window, cx);
        }
    }

    pub fn start_selection_fetch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.state.fetch_details_target() else {
            return;
        };
        self.desk.menu = None;
        self.start_bulk(BulkStart::Details(target), window, cx);
    }

    pub(crate) fn start_bulk(
        &mut self,
        start: BulkStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.state.begin_bulk(start) {
            Some(start) => self.run_bulk(start, cx),
            None => {
                window.focus(&self.focus.replace_found);
                cx.notify();
            }
        }
    }

    fn replace_found(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus.main);
        if let Some(start) = self.state.confirm_replace_found() {
            self.run_bulk(start, cx);
        }
        cx.notify();
    }

    fn cancel_replace_found(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.replace_found = None;
        window.focus(&self.focus.main);
        cx.notify();
    }

    pub(crate) fn render_replace_found(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let asked = self.state.replace_found.as_ref()?;
        let search = sheet::alert_button(
            t,
            "health-fetch-replace-search",
            Kind::Danger,
            ryn_text::text!("health-fetch-replace-search"),
        )
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.replace_found(window, cx)));
        let cancel = sheet::alert_button(
            t,
            "health-fetch-replace-cancel",
            Kind::Normal,
            ryn_text::text!("health-fetch-replace-cancel"),
        )
        .on_click(
            cx.listener(|this, _: &ClickEvent, window, cx| this.cancel_replace_found(window, cx)),
        );
        Some(
            sheet::focused_alert(
                t,
                sheet::AlertText {
                    scrim: "health-fetch-replace-scrim",
                    id: "health-fetch-replace-alert",
                    title: &asked.title(),
                    text: &asked.text(),
                    buttons: vec![search.into_any_element(), cancel.into_any_element()],
                },
                &self.focus.replace_found,
            )
            .on_action(cx.listener(|this, _: &CloseDialog, window, cx| {
                this.cancel_replace_found(window, cx)
            }))
            .into_any_element(),
        )
    }

    fn run_bulk(&mut self, start: BulkStart, cx: &mut Context<Self>) {
        self.call(
            Some(Step::of(
                start.busy(),
                self.state.place_of(start.library()),
                start.target(),
            )),
            |reason| ryn_text::text!("health-search-not-started", reason = reason),
            cx,
            move |backend| ryn_view::health::actions::start_bulk(backend, &start),
            |view, job: Job, cx| {
                view.state.apply_fetch_started(job);
                view.watches._jobs_watch = view.watch_jobs(cx);
            },
        );
    }

    pub(crate) fn selection_fetch_item(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let blocked = self.state.fetch_details_target().is_none();
        let line = self
            .state
            .bulk_blocked_tip()
            .unwrap_or_else(|| view::selection_line().to_owned());
        ui::menu_action(
            "selection-fetch-details",
            Icon::Fetch,
            ryn_text::text!("health-fetch-fetch-missing-details"),
        )
        .second_line(line)
        .disabled(blocked)
        .build(t)
        .debug_selector(|| "selection-fetch-details".into())
        .on_click(
            cx.listener(|this, _: &ClickEvent, window, cx| this.start_selection_fetch(window, cx)),
        )
    }

    pub(crate) fn details_jobs_finished(&mut self, finished: Vec<Job>, cx: &mut Context<Self>) {
        for job in finished {
            let id = job.id;
            let library = job.library.clone();
            match self.state.details_of(&library).job_finished(job) {
                DetailsJob::Other => {}
                DetailsJob::Failed(message) => {
                    self.state.notices.error(message);
                    self.message_shown(cx);
                    self.call_result(
                        None,
                        cx,
                        move |backend| {
                            ryn_view::health::actions::details_jobs_finished(backend, id)
                        },
                        move |view, reply, _| {
                            view.state
                                .details_of(&library)
                                .apply_found_of_failed(reply, id)
                        },
                    );
                }
                DetailsJob::Finished => self.call(
                    None,
                    |reason| ryn_text::text!("health-fetch-not-loaded", reason = reason),
                    cx,
                    move |backend| ryn_view::health::actions::details_jobs_finished(backend, id),
                    move |view, found: FoundDetails, cx| match view
                        .state
                        .details_of(&library)
                        .apply_found(found, id)
                    {
                        FoundApplied::Stale => {}
                        FoundApplied::Shown => cx.notify(),
                    },
                ),
            }
        }
    }

    pub fn set_fetch_details(
        &mut self,
        run: FetchDetails,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(library) = run.library.clone() else {
            return;
        };
        let reviewing = run.reviewing;
        self.state.fetch_details.insert(library, run);
        if reviewing {
            window.focus(&self.focus.fetch_details_focus);
        }
        cx.notify();
    }

    fn open_details_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(run) = self.state.details_here_mut() {
            run.reviewing = true;
        }
        window.focus(&self.focus.fetch_details_focus);
        cx.notify();
    }

    fn close_details_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(run) = self.state.details_here_mut() {
            run.reviewing = false;
        }
        window.focus(&self.focus.main);
        cx.notify();
    }

    pub fn apply_details(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(library) = self.library() else {
            return;
        };
        let Some(request) = self.state.details_of(&library).begin_save() else {
            return;
        };
        let job = request.job;
        window.focus(&self.focus.main);
        let stores = open_stores(cx);
        let store = ryn_view::health::actions::begin_save_details(&stores, &library, request);
        self.store_result_before_quit(
            Step::of(
                ryn_text::text!("health-fetch-saving-the-details"),
                self.state.place_of(&library),
                job,
            ),
            cx,
            store,
            move |view, reply, cx| match view
                .state
                .details_of(&library)
                .apply_saved_details(job, reply)
            {
                Ok(then) => view.review_saved(then, cx),
                Err(error) => view.state.notices.error(error.message),
            },
        );
    }

    pub(crate) fn review_saved(&mut self, then: ReviewSaved, cx: &mut Context<Self>) {
        self.info(then.toast, cx);
        if then.refresh {
            self.refresh(cx);
        }
        if then.load_health {
            self.load_health(cx);
        }
    }

    pub(crate) fn bulk_button(
        &self,
        t: &Theme,
        check: Check,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let label = view::bulk_label(check)?;
        let running = view::bulk_blocked(&self.state.library.extras.jobs);
        let id = match check {
            Check::SmallCover => "health-fetch-covers",
            _ => "health-fetch-details",
        };
        let mut button = ui::button(id, Kind::Normal)
            .icon(Icon::Fetch)
            .label(label)
            .disabled(running);
        if let Some(tip) = self.state.bulk_blocked_tip() {
            button = button.tooltip(tip);
        }
        Some(
            button
                .build(t)
                .debug_selector(move || id.into())
                .when(!running, |b| {
                    b.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.start_health_fetch(check, window, cx)
                    }))
                }),
        )
    }

    pub(crate) fn render_health_notices(&self, t: &Theme, cx: &mut Context<Self>) -> Vec<Div> {
        let mut notices = Vec::new();
        notices.extend(self.render_covers_notice(t, cx));
        notices.extend(self.render_details_notice(t, cx));
        notices
    }

    pub(crate) fn render_details_notice(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let current = self.state.library.current.as_ref();
        let run = self.state.details_here()?;
        if let Some(job) = run.running_in(&self.state.library.extras.jobs, current) {
            return Some(self.details_running_notice(t, job, cx));
        }
        if !run.shows_found(current) {
            return None;
        }
        let found = run.found.as_ref()?;
        if run.found_nothing() {
            return Some(
                job_notice::ended(
                    t,
                    job_notice::Ended {
                        glyph: Icon::Fetch,
                        headline: view::none_message(found),
                        detail: view::none_detail(found),
                        dismiss: "details-dismiss",
                    },
                    cx.listener(|this, _: &ClickEvent, _, cx| this.dismiss_details(cx)),
                )
                .debug_selector(|| "details-none-notice".into()),
            );
        }
        Some(
            job_notice::found(
                t,
                job_notice::Found {
                    glyph: Icon::Fetch,
                    headline: view::found_headline(found),
                    detail: view::found_detail(found),
                    review: (
                        "details-review",
                        ryn_text::text!("health-fetch-review-details"),
                    ),
                    dismiss: "details-dismiss",
                },
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.open_details_review(window, cx)
                }),
                cx.listener(|this, _: &ClickEvent, _, cx| this.dismiss_details(cx)),
            )
            .debug_selector(|| "details-found-notice".into()),
        )
    }

    fn dismiss_details(&mut self, cx: &mut Context<Self>) {
        if let Some(run) = self.state.details_here_mut() {
            *run = FetchDetails::default();
        }
        cx.notify();
    }

    fn details_running_notice(&self, t: &Theme, job: &Job, cx: &mut Context<Self>) -> Div {
        let id = job.id;
        job_notice::running(
            t,
            job_notice::Running {
                glyph: Icon::Fetch,
                headline: view::running_headline(job),
                now: view::running_now(job),
                percent: job.percent.into(),
                note: view::running_note().into(),
                stop: ("details-stop", ryn_text::text!("health-fetch-stop")),
            },
            self.state
                .is_admin()
                .then(|| cx.listener(move |this, _: &ClickEvent, _, cx| this.stop_job(id, cx))),
        )
        .debug_selector(|| "details-running-notice".into())
    }

    pub(crate) fn render_details_review(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let run = self.state.details_here().filter(|run| run.reviewing)?;
        let found = run.found.clone()?;
        let ticked = run.ticked().len();
        let head = sheet::head(
            t,
            ryn_text::text!("health-fetch-review-the-missing-details"),
            view::review_subtitle(&found),
        );
        let mut body = sheet::review_body("details-body");
        let labels: Vec<&str> = found
            .changes
            .iter()
            .flat_map(|change| change.fields.iter())
            .map(|field| view::field_label(field.field))
            .collect();
        let label_width = crate::health::screen::label_column(
            t,
            window,
            &labels,
            12.,
            600.,
            LABEL_COLUMN - LABEL_GAP,
        ) + LABEL_GAP;
        for (index, change) in found.changes.iter().enumerate() {
            body = body.child(self.details_change(t, index, change, run, label_width, cx));
        }
        if !found.kept.is_empty() {
            let rows = found
                .kept
                .iter()
                .map(|item| (item.title.clone(), view::kept_reason(&item.reason)));
            body = body.child(sheet::kept_group(t, KEPT_COLUMN, rows));
        }
        let foot = sheet::tick_foot(
            t,
            sheet::TickFoot {
                cancel: "details-cancel",
                apply: "details-apply",
                summary: view::ticked_summary(ticked, found.field_count()),
                apply_label: view::apply_label(ticked),
                enabled: ticked > 0,
            },
            cx.listener(|this, _: &ClickEvent, window, cx| this.close_details_review(window, cx)),
            cx.listener(|this, _: &ClickEvent, window, cx| this.apply_details(window, cx)),
        );
        let width = sheet::width(window, SHEET_WIDTH);
        let height = sheet::height(window, SHEET_TOP, SHEET_BOTTOM);
        let dialog = sheet::panel(t, "details-dialog", || "details-sheet".into(), width)
            .max_h(px(height))
            .key_context(DETAILS_CONTEXT)
            .track_focus(&self.focus.fetch_details_focus)
            .on_action(cx.listener(|this, _: &CloseDialog, window, cx| {
                this.close_details_review(window, cx)
            }))
            .child(head)
            .child(body)
            .child(foot);
        Some(
            sheet::backdrop(t, "details-backdrop", SHEET_TOP)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseDownEvent, window, cx| {
                        this.close_details_review(window, cx)
                    }),
                )
                .child(dialog)
                .into_any_element(),
        )
    }

    fn details_change(
        &self,
        t: &Theme,
        index: usize,
        change: &ryn_api::health::DetailsChange,
        run: &FetchDetails,
        label_width: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = &t.colors;
        let book = change.book;
        let current = match &change.thumb {
            Some(path) => ui::cover(t, Some(path), THUMB, true),
            None => sheet::blank_thumb(t, THUMB),
        };
        let mut fields = div().flex().flex_col().gap(px(6.)).pl(px(THUMB + 12.));
        for (n, field) in change.fields.iter().enumerate() {
            let pick = view::pick(change, field);
            let check = if run.is_ticked(pick) {
                ui::Check::On
            } else {
                ui::Check::Off
            };
            let kind = field.field;
            let value = match &field.value {
                FoundValue::Cover { file, .. } => div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .child(ui::cover(t, Some(file), FOUND_THUMB, true))
                    .child(
                        div()
                            .debug_selector(move || format!("details-cover-size {}", book.0))
                            .tnum()
                            .px(px(5.))
                            .py(px(1.))
                            .rounded(px(4.))
                            .bg(c(colors.accent_wash))
                            .child(view::value_text(&field.value)),
                    ),
                value => div()
                    .min_w_0()
                    .px(px(5.))
                    .py(px(1.))
                    .rounded(px(4.))
                    .bg(c(colors.accent_wash))
                    .child(
                        crate::fit::fit_text(
                            view::value_text(value),
                            if kind == DetailField::Description {
                                2
                            } else {
                                1
                            },
                        )
                        .fills_when_wrapped(),
                    ),
            };
            fields = fields.child(
                div()
                    .id(("details-field", index * 16 + n))
                    .debug_selector(move || format!("details-field {} {}", book.0, kind.missing()))
                    .flex()
                    .items_start()
                    .py(px(5.))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(run) = this.state.details_here_mut() {
                            run.toggle(pick);
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .w(px(CHECK_COLUMN))
                            .flex_none()
                            .pt(px(2.))
                            .child(ui::check(t, check)),
                    )
                    .child(
                        div()
                            .w(px(label_width))
                            .flex_none()
                            .pr(px(LABEL_GAP))
                            .text_size(px(12.))
                            .line_height(px(20.))
                            .font_weight(FontWeight(600.))
                            .text_color(c(colors.accent_ink))
                            .child(view::field_label(kind)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(2.))
                            .child(value.debug_selector(move || {
                                format!("details-value {} {}", book.0, kind.missing())
                            }))
                            .child(
                                ui::sm(t)
                                    .text_color(c(colors.ink_2))
                                    .child(field.source_name.clone()),
                            )
                            .when_some(view::small_cover_warning(&field.value), |d, warning| {
                                d.child(ui::sm(t).text_color(c(colors.warn)).child(warning))
                            }),
                    ),
            );
        }
        div()
            .debug_selector(move || format!("details-change {}", book.0))
            .flex()
            .flex_col()
            .gap(px(6.))
            .py(px(12.))
            .when(index > 0, |d| d.border_t_1().border_color(c(colors.line)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(current)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .min_w_0()
                                    .font_weight(FontWeight(600.))
                                    .child(crate::fit::fit_text(change.title.clone(), 1)),
                            )
                            .child(ui::sm(t).child(ryn_view::book::join_and(&change.authors))),
                    ),
            )
            .child(fields)
    }
}
