//! "Find better covers" on a selection of books: the button of the selection bar
//! (`CoversSelection.dc.html`), the notice of the library while the run goes on and once
//! it found covers (`CoversFindBetterRunning.dc.html`, `CoversFindBetterDone.dc.html`),
//! and the review sheet (`CoversFindBetter.dc.html`). Nothing changes until "Replace".

use ryn_api::{FoundCovers, Job};
use ryn_view::covers::CoversJobEnd;
use ryn_view::covers::{self as view, FindCovers};

use crate::window::prelude::*;

pub const COVERS_CONTEXT: &str = "CoversReview";

const SHEET_WIDTH: f32 = 640.0;
const SHEET_TOP: f32 = 52.0;
const SHEET_BOTTOM: f32 = 24.0;
/// The width of a cover of the review (`.cv .th`).
const THUMB: f32 = 44.0;
/// The label column of "Left as they are" (`.lo`).
const KEPT_COLUMN: f32 = 166.0;

impl LibraryWindow {
    pub(crate) fn start_find_covers(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.state.find_covers_target() else {
            return;
        };
        self.desk.menu = None;
        self.call(
            Some(ryn_text::text!("covers-starting")),
            cx,
            move |backend| ryn_view::covers::actions::start_find_covers(backend, &target),
            |view, job: Job, cx| {
                view.state
                    .find_covers
                    .apply_started(job, &mut view.state.library.extras.jobs);
                view.watches._jobs_watch = view.watch_jobs(cx);
            },
        );
    }

    pub(crate) fn covers_jobs_finished(&mut self, finished: Vec<Job>, cx: &mut Context<Self>) {
        for job in finished {
            let id = match self
                .state
                .find_covers
                .apply_finished_job(job, &mut self.state.notices)
            {
                CoversJobEnd::Other => continue,
                CoversJobEnd::Failed(id) => {
                    self.message_shown(cx);
                    self.call_result(
                        None,
                        cx,
                        move |backend| ryn_view::covers::actions::covers_jobs_finished(backend, id),
                        move |view, reply, cx| {
                            let then = view.state.find_covers.apply_found_of_failed(id, reply);
                            if then.load_health {
                                view.load_health(cx);
                            }
                        },
                    );
                    continue;
                }
                CoversJobEnd::Ended(id) => id,
            };
            self.call(
                None,
                cx,
                move |backend| ryn_view::covers::actions::covers_jobs_finished(backend, id),
                move |view, found: FoundCovers, cx| {
                    let then = view.state.find_covers.apply_found(id, found);
                    if then.load_health {
                        view.load_health(cx);
                    }
                    if let Some(message) = then.toast {
                        view.info(message, cx);
                    }
                },
            );
        }
    }

    pub(crate) fn render_covers_notice(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let current = self.state.library.current.as_ref();
        if let Some(job) = self
            .state
            .find_covers
            .running_in(&self.state.library.extras.jobs, current)
        {
            return Some(self.covers_running_notice(t, job, cx));
        }
        if !self.state.find_covers.shows_found(current) {
            return None;
        }
        let found = self.state.find_covers.found.as_ref()?;
        Some(
            job_notice::found(
                t,
                job_notice::Found {
                    glyph: Icon::Image,
                    headline: view::found_headline(found),
                    detail: view::found_detail(found),
                    review: ("covers-review", ryn_text::text!("covers-review")),
                    dismiss: "covers-dismiss",
                },
                cx.listener(|this, _: &ClickEvent, window, cx| this.open_covers_review(window, cx)),
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.state.find_covers = FindCovers::default();
                    cx.notify();
                }),
            )
            .debug_selector(|| "covers-found-notice".into()),
        )
    }

    fn covers_running_notice(&self, t: &Theme, job: &Job, cx: &mut Context<Self>) -> Div {
        let id = job.id;
        job_notice::running(
            t,
            job_notice::Running {
                glyph: Icon::Image,
                headline: view::running_headline(job),
                now: view::running_now(job),
                percent: job.percent.into(),
                note: view::running_note().into(),
                stop: ("covers-stop", ryn_text::text!("covers-stop")),
            },
            self.state
                .is_admin()
                .then(|| cx.listener(move |this, _: &ClickEvent, _, cx| this.stop_job(id, cx))),
        )
        .debug_selector(|| "covers-running-notice".into())
    }

    /// Shows `run`: its notice, and its review if `run.reviewing`. The capture screens use
    /// it.
    pub fn set_find_covers(
        &mut self,
        run: FindCovers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let reviewing = run.reviewing;
        self.state.find_covers = run;
        if reviewing {
            window.focus(&self.focus.find_covers_focus);
        }
        cx.notify();
    }

    fn open_covers_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.find_covers.reviewing = true;
        window.focus(&self.focus.find_covers_focus);
        cx.notify();
    }

    fn close_covers_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.find_covers.reviewing = false;
        window.focus(&self.focus.main);
        cx.notify();
    }

    fn apply_covers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(request) = self.state.find_covers.apply_covers_request() else {
            return;
        };
        let ticked = request.books.len();
        window.focus(&self.focus.main);
        self.call(
            Some(ryn_text::text!("covers-replacing")),
            cx,
            move |backend| ryn_view::covers::actions::apply_covers(backend, &request),
            move |view, replaced: u32, cx| {
                let then = view.state.find_covers.apply_replaced(replaced, ticked);
                view.review_saved(then, cx);
            },
        );
    }

    pub(crate) fn render_covers_review(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.state.find_covers.reviewing {
            return None;
        }
        let found = self.state.find_covers.found.as_ref()?;
        let head = sheet::head(
            t,
            ryn_text::text!("covers-review-title"),
            view::review_subtitle(found),
        );
        let mut body = sheet::review_body("covers-body");
        for (index, change) in found.changes.iter().enumerate() {
            body = body.child(self.cover_change_row(t, index, change, cx));
        }
        if !found.kept.is_empty() {
            let rows = found
                .kept
                .iter()
                .map(|item| (item.title.clone(), view::kept_reason(&item.reason)));
            body = body.child(sheet::kept_group(t, KEPT_COLUMN, rows));
        }
        let ticked = self.state.find_covers.ticked().len();
        let foot = sheet::tick_foot(
            t,
            sheet::TickFoot {
                cancel: "covers-cancel",
                apply: "covers-apply",
                summary: view::ticked_summary(ticked, found.changes.len()),
                apply_label: view::apply_label(ticked),
                ticked,
            },
            cx.listener(|this, _: &ClickEvent, window, cx| this.close_covers_review(window, cx)),
            cx.listener(|this, _: &ClickEvent, window, cx| this.apply_covers(window, cx)),
        );
        let width = sheet::width(window, SHEET_WIDTH);
        let height = sheet::height(window, SHEET_TOP, SHEET_BOTTOM);
        let dialog =
            sheet::panel(t, "covers-dialog", || "covers-sheet".into(), width)
                .max_h(px(height))
                .key_context(COVERS_CONTEXT)
                .track_focus(&self.focus.find_covers_focus)
                .on_action(cx.listener(|this, _: &CloseDialog, window, cx| {
                    this.close_covers_review(window, cx)
                }))
                .child(head)
                .child(body)
                .child(foot);
        Some(
            sheet::backdrop(t, "covers-backdrop", SHEET_TOP)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseDownEvent, window, cx| {
                        this.close_covers_review(window, cx)
                    }),
                )
                .child(dialog)
                .into_any_element(),
        )
    }

    /// One change of the review (`.cv`): the checkbox, the current cover, the arrow, the
    /// found cover, the title, the authors, and the sizes with the source.
    fn cover_change_row(
        &self,
        t: &Theme,
        index: usize,
        change: &ryn_api::CoverChange,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = &t.colors;
        let book = change.book;
        let check = if self.state.find_covers.is_ticked(book) {
            ui::Check::On
        } else {
            ui::Check::Off
        };
        let current = match &change.current {
            Some(path) => ui::cover(t, Some(path), THUMB, true),
            // No cover now: an empty frame (`.th.blank`).
            None => sheet::blank_thumb(t, THUMB),
        };
        let (size, rest) = view::change_sizes(change);
        let authors = ryn_view::book::join_and(&change.authors);
        div()
            .id(("covers-change", index))
            .debug_selector(move || format!("covers-change {}", book.0))
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(12.))
            .when(index > 0, |d| d.border_t_1().border_color(c(colors.line)))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.state.find_covers.toggle(book);
                cx.notify();
            }))
            .child(ui::check(t, check))
            .child(current)
            .child(
                div()
                    .flex_none()
                    .child(icon(Icon::FlowArrow, 20., c(colors.icon))),
            )
            .child(ui::cover(t, Some(&change.found), THUMB, true))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .ml(px(6.))
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .min_w_0()
                            .font_weight(FontWeight(600.))
                            .child(crate::fit::fit_text(change.title.clone(), 1)),
                    )
                    .child(ui::sm(t).child(authors))
                    .child(ui::sm(t).tnum().text_color(c(colors.ink)).child(
                        gpui::StyledText::new(format!("{size}{rest}")).with_highlights([
                            (
                                0..size.len(),
                                gpui::HighlightStyle {
                                    font_weight: Some(FontWeight(600.)),
                                    ..Default::default()
                                },
                            ),
                            (
                                size.len()..size.len() + rest.len(),
                                gpui::HighlightStyle {
                                    color: Some(c(colors.ink_2)),
                                    ..Default::default()
                                },
                            ),
                        ]),
                    )),
            )
    }
}
