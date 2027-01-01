use std::rc::Rc;

use gpui::ElementId;
use ryn_api::health::{
    AddAction, AddChoice, Check, CheckFix, DetailField, DuplicateBook, DuplicateGroup, Finding,
    FixRequest, MatchStrength, ProgressChoice,
};
use ryn_view::health::{
    self as view, AddReviewStep, FieldsSaved, FixSheet, HealthChanged, HealthSheet, HealthTab,
    MergeSheet, SaveFieldsRequest, TallerCover,
};

use crate::window::late::AskedAt;
use ryn_view::book::BookTarget;
use ryn_view::health::actions;
use ryn_view::opened::RunningAdd;
use ryn_view::opened::actions::AddedFile;

use crate::window::prelude::*;

const CHECKS_WIDTH: f32 = 268.0;
const FINDINGS_MIN: f32 = 420.0;
const GROUP_MIN: f32 = 180.0;
const GROUP_GAP: f32 = 12.0;
const FINDING_TEXT_MIN: f32 = 220.0;

pub(crate) fn checks_stacked(width: f32) -> bool {
    let room = width - crate::window::sidebar_width(width) - 1.;
    room < CHECKS_WIDTH + FINDINGS_MIN
}
const BODY_MAX: f32 = 1000.0;
const BODY_PAD_X: f32 = 28.0;
const GROUP_COVER: f32 = 76.0;
const KEEP_COVER: f32 = 60.0;
const GROUP_RADIUS: f32 = 14.0;
const FACT_LABEL: f32 = 78.0;
/// Fits the date "12 Mar 2019".
const FACT_VALUE_MIN: f32 = 72.0;
const GROUP_BESIDE: f32 = 40.0 + GROUP_COVER + 16.0 + 1.0;
const KEEP_BESIDE: f32 = 28.0 + KEEP_COVER + 14.0 + 4.0;
const MERGE_WIDTH: f32 = 720.0;
const MERGE_PAD_X: f32 = 24.0;
const KEEP_GAP: f32 = 12.0;
const SHEET_TOP: f32 = 52.0;
/// The merge sheet of the board is 743 px high and ends 5 px over the bottom of a window 800 px
/// high.
const SHEET_BOTTOM: f32 = 0.0;
const CHECK_COLUMN: f32 = 28.0;
const KIND_COLUMN: f32 = 120.0;

fn copies_in_row(room: f32, gap: f32, beside: f32) -> usize {
    let least = beside + FACT_LABEL + 8. + FACT_VALUE_MIN;
    (((room + gap) / (least + gap)) as usize).max(1)
}

/// The cell has no padding: a flex item is never narrower than its own padding, so a copy beside an
/// empty cell would be wider than the copies above it.
fn copy_rows<E: IntoElement>(copies: Vec<E>, in_row: usize, gap: f32) -> Vec<Div> {
    let in_row = in_row.min(copies.len()).max(1);
    let mut rows = Vec::new();
    let mut copies = copies.into_iter().peekable();
    while copies.peek().is_some() {
        let cell = || div().flex_1().min_w_0().flex();
        let cells: Vec<Div> = copies
            .by_ref()
            .take(in_row)
            .map(|copy| cell().child(copy))
            .collect();
        let empty = in_row - cells.len();
        rows.push(
            div()
                .flex()
                .gap(px(gap))
                .children(cells)
                .children((0..empty).map(|_| cell())),
        );
    }
    rows
}

impl LibraryWindow {
    pub(crate) fn load_health(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.health_load_request() else {
            return;
        };
        let library = request.library.clone();
        self.call(
            None,
            |reason| ryn_text::text!("health-not-loaded", reason = reason),
            cx,
            move |backend| ryn_view::health::actions::load_health(backend, &library),
            move |view, health, cx| {
                let Some(read_files) = view.state.apply_health(&request, health) else {
                    return;
                };
                view.load_findings(cx);
                if read_files {
                    view.check_files(cx);
                }
                cx.notify();
            },
        );
    }

    fn check_files(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.library() else {
            return;
        };
        self.state.health.begin_check_files();
        let asked = library.clone();
        self.call_result(
            None,
            cx,
            move |backend| ryn_view::health::actions::check_files(backend, &library),
            move |view, reply, cx| match reply {
                Ok(read) => {
                    if view.state.apply_check_files(&asked, read) {
                        view.load_health(cx);
                    }
                }
                Err(error) => view.state.apply_check_files_failed(&asked, error),
            },
        );
    }

    fn load_findings(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.findings_request() else {
            return;
        };
        let asked = request.clone();
        self.call(
            None,
            |reason| ryn_text::text!("health-not-loaded", reason = reason),
            cx,
            move |backend| ryn_view::health::actions::load_findings(backend, &request),
            move |view, findings, cx| {
                if view.state.apply_findings(&asked, findings) {
                    cx.notify();
                }
            },
        );
    }

    pub fn set_health_tab(&mut self, tab: HealthTab, cx: &mut Context<Self>) {
        self.state.health.tab = tab;
        cx.notify();
    }

    pub fn select_check(&mut self, check: Check, cx: &mut Context<Self>) {
        if self.state.health.select_check(check) {
            self.load_findings(cx);
        }
        cx.notify();
    }

    pub fn mark_not_duplicates(&mut self, group: usize, cx: &mut Context<Self>) {
        let Some(request) = self.state.not_duplicates_request(group) else {
            return;
        };
        let undo = request.clone();
        let store = actions::begin_not_duplicates(&open_stores(cx), request);
        self.store_before_quit(
            Step::of(ryn_text::text!("health-screen-saving"), &undo),
            |reason| ryn_text::text!("health-mark-not-changed", reason = reason),
            cx,
            store,
            move |view, (), cx| {
                view.state.apply_marked_not_duplicates();
                view.message_shown(cx);
                view.state.undos.offer(undo, view.desk.message_seq);
                view.load_health(cx)
            },
        );
    }

    pub fn undo_not_duplicates(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.undos.take_not_duplicates() else {
            return;
        };
        self.drop_message_for_undo(cx);
        let store = actions::begin_undo_not_duplicates(&open_stores(cx), request.clone());
        self.store_result_before_quit(
            Step::of(ryn_text::text!("health-screen-saving"), ("undo", &request)),
            cx,
            store,
            move |view, result, cx| match result {
                Ok(()) => {
                    view.load_health(cx);
                    view.show_waiting_undo(cx);
                }
                Err(error) => view.show_undo(request.into(), Some(error.message), cx),
            },
        );
    }

    pub(crate) fn health_toast_undo(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        ui::button("undo-not-duplicates", Kind::Normal)
            .size(Size::Small)
            .label(ryn_text::text!("health-screen-undo"))
            .build(t)
            .debug_selector(|| "undo-not-duplicates".into())
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                cx.stop_propagation();
                this.leave_toast(None, window, cx);
                this.undo_not_duplicates(cx)
            }))
    }

    pub fn toggle_ignored_findings(&mut self, cx: &mut Context<Self>) {
        self.state.health.toggle_ignored();
        cx.notify();
    }

    pub fn reveal_ignored_findings(&self) -> bool {
        self.lists
            .first_ignored
            .reveal_in(&self.lists.health_scroll, 16.)
    }

    pub fn show_finding_again(&mut self, book: BookId, check: Check, cx: &mut Context<Self>) {
        self.set_finding_ignored(book, check, false, cx);
    }

    pub fn open_duplicate_merge(&mut self, group: usize, cx: &mut Context<Self>) {
        if self.state.health.open_duplicate_merge(group) {
            self.load_merge_plan(cx);
        }
    }

    fn load_merge_plan(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.merge_plan_request() else {
            return;
        };
        let asked = request.clone();
        self.call(
            None,
            |reason| ryn_text::text!("health-preview-not-loaded", reason = reason),
            cx,
            move |backend| ryn_view::health::actions::load_merge_plan(backend, &request),
            move |view, plan, cx| {
                if view.state.apply_merge_plan(&asked, plan) {
                    cx.notify();
                }
            },
        );
    }

    pub fn merge_keep(&mut self, book: BookId, cx: &mut Context<Self>) {
        if self.state.health.choose_keep(book) {
            self.load_merge_plan(cx);
        }
        cx.notify();
    }

    pub fn merge_file(&mut self, format: ryn_api::Format, book: BookId, cx: &mut Context<Self>) {
        if self.state.health.choose_merge_file(format, book) {
            cx.notify();
        }
    }

    pub fn merge_progress(&mut self, book: BookId, cx: &mut Context<Self>) {
        if self.state.health.choose_merge_progress(book) {
            cx.notify();
        }
    }

    pub fn apply_merge(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.duplicate_merge_request() else {
            return;
        };
        let (library, title) = (request.library.clone(), request.title.clone());
        let step = Step::of(
            ryn_text::text!("health-screen-merging"),
            (&library, request.books()),
        );
        let store = actions::begin_merge(&open_stores(cx), request);
        self.store_result_before_quit(step, cx, store, move |view, merged, cx| match merged {
            Ok(()) => {
                let then = view.state.apply_duplicates_merged(&library, &title);
                view.health_changed(then, cx);
            }
            Err(error) => view.state.apply_change_failed(&library, error),
        });
    }

    pub fn close_health_sheet(&mut self, cx: &mut Context<Self>) {
        self.state.health.sheet = None;
        cx.notify();
    }

    pub fn ignore_finding(&mut self, book: BookId, check: Check, cx: &mut Context<Self>) {
        self.set_finding_ignored(book, check, true, cx);
    }

    fn set_finding_ignored(
        &mut self,
        book: BookId,
        check: Check,
        ignored: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(library) = self.library() else {
            return;
        };
        let step = Step::quiet("finding", (&library, book, check));
        let store = actions::begin_ignore_finding(&open_stores(cx), library, book, check, ignored);
        self.store_before_quit(
            step,
            |reason| ryn_text::text!("health-finding-not-changed", reason = reason),
            cx,
            store,
            |view, (), cx| view.load_health(cx),
        );
    }

    pub fn toggle_health_field(&mut self, field: DetailField, cx: &mut Context<Self>) {
        if let Some(request) = self.state.toggle_health_field(&open_stores(cx), field) {
            self.save_health_fields(request, cx);
        }
        cx.notify();
    }

    fn save_health_fields(&mut self, request: SaveFieldsRequest, cx: &mut Context<Self>) {
        let store = request.store.clone();
        self.store_try_before_quit(cx, store, move |view, reply, cx| {
            match view.state.apply_health_fields_saved(&request, reply) {
                FieldsSaved::Save(next) => view.save_health_fields(next, cx),
                FieldsSaved::LoadHealth => view.load_health(cx),
                FieldsSaved::Stale => {}
            }
        });
    }

    pub fn open_fix(&mut self, request: FixRequest, cx: &mut Context<Self>) {
        self.state.health.open_fix(request);
        self.load_fix_preview(cx);
    }

    fn load_fix_preview(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.fix_preview_request() else {
            return;
        };
        let asked = request.clone();
        self.call(
            None,
            |reason| ryn_text::text!("health-preview-not-loaded", reason = reason),
            cx,
            move |backend| ryn_view::health::actions::load_fix_preview(backend, &request),
            move |view, preview, cx| {
                if view.state.apply_fix_preview(&asked, preview) {
                    cx.notify();
                }
            },
        );
    }

    pub fn choose_spelling(&mut self, name: String, cx: &mut Context<Self>) {
        if self.state.health.choose_spelling(name) {
            self.load_fix_preview(cx);
        }
        cx.notify();
    }

    pub fn toggle_fix_change(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.state.health.toggle_fix_change(index) {
            cx.notify();
        }
    }

    pub fn apply_fix(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.apply_fix_request() else {
            return;
        };
        let (library, count) = (request.library.clone(), request.changes.len());
        let step = Step::of(
            ryn_text::text!("health-screen-saving"),
            (&library, &request.target),
        );
        let store = actions::begin_fix(&open_stores(cx), request);
        self.store_result_before_quit(step, cx, store, move |view, fixed, cx| match fixed {
            Ok(()) => {
                let then = view.state.apply_fixed(&library, count);
                view.health_changed(then, cx);
            }
            Err(error) => view.state.apply_change_failed(&library, error),
        });
    }

    fn health_changed(&mut self, then: HealthChanged, cx: &mut Context<Self>) {
        if then.load_health {
            self.load_health(cx);
        }
        if then.refresh {
            self.refresh(cx);
        }
    }

    pub fn edit_from_health(
        &mut self,
        book: BookId,
        from: view::EditFrom,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let at = self.ask_late_edit(window, cx);
        match from {
            view::EditFrom::Plain => self.open_edit_for(book, at, window, cx, |_, _, _| {}),
            view::EditFrom::FetchMetadata => {
                self.open_edit_for(book, at, window, cx, |view, window, cx| {
                    view.fetch_into_edit(window, cx)
                })
            }
            view::EditFrom::FetchCover => self.fetch_taller_cover(book, at, window, cx),
        }
    }

    fn fetch_taller_cover(
        &mut self,
        book: BookId,
        at: Rc<AskedAt>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(library) = self.library() else {
            return;
        };
        self.call_in(
            Some(Step::of(
                ryn_text::text!("health-screen-fetching-a-cover"),
                (&library, book),
            )),
            |reason| ryn_text::text!("health-cover-not-fetched", reason = reason),
            window,
            cx,
            {
                let library = library.clone();
                move |backend| {
                    ryn_view::health::actions::fetch_taller_cover(backend, &library, book)
                }
            },
            move |view, image, window, cx| match view.state.apply_taller_cover(&library, image) {
                TallerCover::Edit { image, from } => {
                    view.open_edit_for(book, at, window, cx, move |view, _, cx| {
                        view.set_cover(Some(image), from, cx)
                    });
                }
                TallerCover::LoadHealth => view.load_health(cx),
                TallerCover::Stale => {}
            },
        );
    }

    fn open_edit_for(
        &mut self,
        book: BookId,
        at: Rc<AskedAt>,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let Some(library) = self.library() else {
            return;
        };
        let asked = self.state.book.detail_writes.ask();
        self.load_edit_for(BookTarget { library, book }, (asked, at), window, cx, then);
    }

    fn load_edit_for(
        &mut self,
        of: BookTarget,
        (asked, at): (u64, Rc<AskedAt>),
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        self.after_the_writes(vec![of.book], window, cx, move |view, window, cx| {
            let writes = view.state.book.detail_writes.clone();
            let began = writes.now();
            let to_load = of.clone();
            view.call_in(
                None,
                |reason| ryn_text::text!("book-details-not-loaded", reason = reason),
                window,
                cx,
                move |backend| {
                    let BookTarget { library, book } = to_load;
                    let detail = ryn_view::health::actions::open_edit_for(backend, &library, book)?;
                    Ok((detail, ryn_view::edit::writes::why_only_a_copy(backend)))
                },
                move |view, (detail, only_a_copy), _, cx| {
                    if !view.state.apply_edit_for(&of.library, view.edit_open()) {
                        return;
                    }
                    let loaded = view
                        .state
                        .time_of_details(&of, began, only_a_copy.is_some());
                    let request = (asked, at.clone());
                    let open =
                        move |view: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
                            if writes.is_old(of.book, loaded, asked) {
                                match only_a_copy {
                                    Some(why) => view.error(why, cx),
                                    None => view.load_edit_for(of, request, window, cx, then),
                                }
                                return;
                            }
                            view.open_edit_of(&detail, window, cx);
                            view.show_edit_more(cx);
                            then(view, window, cx);
                        };
                    view.open_late_edit(&at, open, cx);
                },
            );
        });
    }

    pub fn open_add_review(&mut self, report: &ryn_api::AddReport, cx: &mut Context<Self>) {
        let Some(library) = self.state.library.current.clone() else {
            return;
        };
        if self.state.health.open_add_review(report, library, false) {
            cx.notify();
        }
    }

    pub fn choose_add_action(&mut self, index: usize, action: AddAction, cx: &mut Context<Self>) {
        if self.state.health.choose_add_action(index, action) {
            cx.notify();
        }
    }

    pub fn skip_all(&mut self, cx: &mut Context<Self>) {
        if let Some(library) = self.state.skip_add_review()
            && let Some(file) = self.shown_file(cx)
        {
            self.reader_review_done(file, library, None, cx);
        }
        cx.notify();
    }

    fn apply_file_review(
        &mut self,
        library: LibraryId,
        choices: Vec<AddChoice>,
        cx: &mut Context<Self>,
    ) {
        let Some(RunningAdd { file, place, .. }) = self.begin_file_add(cx) else {
            return;
        };
        let (file, target) = (file.id, library.clone());
        let stores = open_stores(cx);
        self.call(
            None,
            |reason| ryn_text::text!("opened-add-failed", reason = reason),
            cx,
            move |backend| {
                ryn_view::health::actions::apply_file_review(
                    backend, &target, &choices, &stores, &place,
                )
            },
            move |view, added, cx| match added {
                Ok(AddedFile { report, place }) => {
                    view.reader_review_done(file, library, Some(&report), cx);
                    view.say_place_not_stored(place, cx);
                }
                Err(message) => view.add_failed(file, &message, cx),
            },
        );
    }

    pub fn apply_add_review(&mut self, cx: &mut Context<Self>) {
        let (library, choices) = match self.state.add_review_step() {
            AddReviewStep::Nothing => return,
            AddReviewStep::Skipped { file } => {
                if let Some(library) = file
                    && let Some(file) = self.shown_file(cx)
                {
                    self.reader_review_done(file, library, None, cx);
                }
                cx.notify();
                return;
            }
            AddReviewStep::File { library, choices } => {
                self.apply_file_review(library, choices, cx);
                return;
            }
            AddReviewStep::Books { library, choices } => (library, choices),
        };
        let target = library.clone();
        let asked = library.clone();
        let files: Vec<_> = choices.iter().map(|choice| &choice.path).collect();
        let step = Step::of(
            ryn_text::text!("health-screen-adding-books"),
            (&library, files),
        );
        self.add_call(
            &target,
            step,
            cx,
            move |backend| ryn_view::health::actions::apply_add_review(backend, &library, &choices),
            move |view, report, cx| {
                let applied = view.state.apply_add_review(&report, &asked);
                if applied.clear_search {
                    view.inputs
                        .search
                        .update(cx, |input, cx| input.set_text("", cx));
                }
                if applied.refresh {
                    view.refresh(cx);
                }
            },
        );
    }

    pub(crate) fn render_health(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tab = self.state.health.tab;
        let health = self.state.health.health.clone();
        let duplicates = health.as_ref().map(|h| h.duplicate_count);
        let checks = self.state.health.check_total();
        let seg = ui::seg(t)
            .ml(px(8.))
            .child(
                ui::tab(
                    t,
                    "health-duplicates",
                    ryn_text::text!("health-screen-duplicates"),
                    duplicates,
                    tab == HealthTab::Duplicates,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.set_health_tab(HealthTab::Duplicates, cx)
                })),
            )
            .child(
                ui::tab(
                    t,
                    "health-checks",
                    ryn_text::text!("health-screen-checks"),
                    checks,
                    tab == HealthTab::Checks,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.set_health_tab(HealthTab::Checks, cx)
                })),
            );
        let toolbar = ui::toolbar(t, true)
            .debug_selector(|| "health-header".into())
            .child(ui::h1(t, ryn_text::text!("health-screen-library-health")))
            .child(seg)
            .child(div().flex_1())
            .children(crate::chrome::bar_controls(
                t,
                self.chrome,
                crate::chrome::Set::All,
            ));
        let body = match tab {
            HealthTab::Duplicates => self.render_duplicates(t, window, cx),
            HealthTab::Checks => self.render_checks(t, window, cx),
        };
        self.page(t).child(toolbar).child(body).into_any_element()
    }

    fn files_note(&self, t: &Theme) -> Option<Div> {
        let note = self.state.files_note()?;
        Some(ui::sm(t).text_color(c(t.colors.ink_2)).child(note))
    }

    fn render_duplicates(
        &mut self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut column = div()
            .debug_selector(|| "health-duplicates-column".into())
            .w_full()
            .max_w(px(BODY_MAX))
            .pt(px(20.))
            .px(px(BODY_PAD_X))
            .pb(px(40.))
            .flex()
            .flex_col()
            .gap(px(16.));
        let Some(health) = self.state.health.health.clone() else {
            return self
                .health_scroll("health-duplicates-body")
                .child(column.child(ui::sm(t).child(ryn_text::text!("health-screen-loading"))))
                .into_any_element();
        };
        column = column
            .child(
                ui::sm(t)
                    .text_color(c(t.colors.ink_2))
                    .child(view::duplicates_intro(&health)),
            )
            .children(self.files_note(t));
        let admin = self.state.is_admin();
        for (index, group) in health.duplicates.iter().enumerate() {
            column = column.child(duplicate_group(t, window, index, group, admin, cx));
        }
        self.health_scroll("health-duplicates-body")
            .child(column)
            .into_any_element()
    }

    fn health_scroll(&self, id: &'static str) -> Stateful<Div> {
        div()
            .id(id)
            .debug_selector(move || id.into())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
    }

    fn render_checks(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shown = self.state.health.shown_check();
        let health = self.state.health.health.clone();
        let stacked = checks_stacked(f32::from(window.viewport_size().width));
        let note = self.files_note(t).map(|note| {
            note.debug_selector(|| "health-reading-note".into())
                .px(px(8.))
                .pt(px(4.))
                .pb(px(6.))
        });
        let noted = note.is_some();
        let mut groups = Vec::new();
        for (n, (group, checks)) in view::check_groups().into_iter().enumerate() {
            let top = if stacked {
                10.
            } else if n > 0 {
                14.
            } else if noted {
                8.
            } else {
                4.
            };
            let mut column = div().flex().flex_col().gap(px(2.)).child(
                div()
                    .px(px(8.))
                    .pt(px(top))
                    .pb(px(4.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .font_weight(FontWeight(600.))
                    .text_color(c(t.colors.ink_2))
                    .child(group.label()),
            );
            for check in checks {
                let count = health.as_ref().map_or(0, |h| h.count(check));
                let shown_count = self.state.health.check_count(check);
                column = column.child(
                    check_item(t, check, count, shown_count, check == shown).on_click(
                        cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.select_check(check, cx)
                        }),
                    ),
                );
            }
            groups.push(if stacked {
                column
                    .flex_1()
                    .flex_basis(px(GROUP_MIN))
                    .min_w(px(GROUP_MIN))
            } else {
                column
            });
        }
        let section = self.render_findings(t, shown, cx);
        if stacked {
            let list = div()
                .id("health-check-list")
                .debug_selector(|| "health-check-list".into())
                .w_full()
                .border_b_1()
                .border_color(c(t.colors.line))
                .pt(px(4.))
                .px(px(12.))
                .pb(px(12.))
                .flex()
                .flex_col()
                .children(note)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_x(px(GROUP_GAP))
                        .children(groups),
                );
            return div()
                .id("health-findings")
                .debug_selector(|| "health-findings".into())
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&self.lists.health_scroll)
                .child(list)
                .child(div().pt(px(24.)).px(px(32.)).pb(px(40.)).child(section))
                .into_any_element();
        }
        let list = div()
            .id("health-check-list")
            .debug_selector(|| "health-check-list".into())
            .w(px(CHECKS_WIDTH))
            .flex_none()
            .h_full()
            .overflow_y_scroll()
            .border_r_1()
            .border_color(c(t.colors.line))
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .children(note)
            .children(groups);
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(list)
            .child(
                div()
                    .id("health-findings")
                    .debug_selector(|| "health-findings".into())
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.lists.health_scroll)
                    .pt(px(24.))
                    .px(px(32.))
                    .pb(px(40.))
                    .child(section),
            )
            .into_any_element()
    }

    fn render_findings(&mut self, t: &Theme, check: Check, cx: &mut Context<Self>) -> Div {
        let admin = self.state.is_admin();
        let findings_head = self.state.findings_head(check);
        let mut head = div().flex().items_center().gap(px(10.)).child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_size(px(20.))
                        .line_height(px(28.))
                        .font_weight(FontWeight(600.))
                        .child(check.label()),
                )
                .child(
                    ui::sm(t)
                        .text_color(c(t.colors.ink_2))
                        .child(findings_head.subtitle),
                ),
        );
        if let Some((label, request)) = findings_head.fix_all {
            head = head.child(
                ui::button("health-fix-all", Kind::Primary)
                    .label(label)
                    .build(t)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.open_fix(request.clone(), cx)
                    })),
            );
        }
        if findings_head.bulk
            && let Some(button) = self.bulk_button(t, check, cx)
        {
            head = head.child(button);
        }
        let mut column = div()
            .debug_selector(|| "health-findings-column".into())
            .flex()
            .flex_col()
            .gap(px(14.))
            .children(self.render_health_notices(t, cx))
            .child(head);
        if check == Check::MissingDetails
            && let Some(health) = &self.state.health.health
        {
            let mut chips = div().flex().flex_wrap().gap(px(8.));
            for (index, field) in DetailField::ALL.into_iter().enumerate() {
                let on = health.fields.contains(&field);
                let chip = ui::round_chip(
                    t,
                    ("health-field", index),
                    view::field_label(field),
                    None,
                    on,
                );
                chips = chips.child(if admin {
                    chip.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.toggle_health_field(field, cx)
                    }))
                } else {
                    chip.cursor_default()
                });
            }
            column = column.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        ui::sm(t)
                            .text_color(c(t.colors.ink_2))
                            .child(ryn_text::text!("health-screen-fields-that-count")),
                    )
                    .child(chips),
            );
        }
        let Some(findings) = self.state.health.findings_of(check).cloned() else {
            return column.child(ui::sm(t).child(ryn_text::text!("health-screen-loading")));
        };
        let mut rows = div().flex().flex_col();
        for (index, finding) in findings.findings.iter().enumerate() {
            rows = rows.child(self.finding_row(t, check, index, finding, admin, cx));
        }
        let column = column.child(rows);
        let Some(label) = self.state.ignored_toggle(check) else {
            return column;
        };
        let open = self.state.health.show_ignored;
        let toggle = ui::button("health-show-ignored", Kind::Ghost)
            .size(Size::Small)
            .icon(if open {
                Icon::DisclosureOpen
            } else {
                Icon::DisclosureClosed
            })
            .icon_px(14.)
            .label(label)
            .build(t)
            .debug_selector(|| "health-show-ignored".into())
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_ignored_findings(cx)));
        let mut ignored = div()
            .debug_selector(|| "health-ignored".into())
            .flex()
            .flex_col();
        for (index, finding) in self.state.shown_ignored(check).iter().enumerate() {
            let row = self.ignored_row(t, check, index, finding, admin, cx);
            ignored = ignored.child(if index == 0 {
                let drawn = &self.lists.first_ignored;
                row.relative()
                    .child(drawn.recorder(&self.lists.health_scroll))
            } else {
                row
            });
        }
        column.child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(div().flex().child(toggle))
                .child(ignored),
        )
    }

    fn ignored_row(
        &self,
        t: &Theme,
        check: Check,
        index: usize,
        finding: &Finding,
        admin: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let book = finding.row.id;
        let row = finding_text(t, finding)
            .id(("health-ignored-finding", book.0))
            .debug_selector(move || format!("health-ignored-finding {}", book.0));
        if !admin {
            return row;
        }
        row.child(
            finding_actions().child(
                ui::button(("health-show-again", index), Kind::Normal)
                    .size(Size::Small)
                    .label(ryn_text::text!("health-screen-show-again"))
                    .build(t)
                    .debug_selector(|| "health-show-again".into())
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.show_finding_again(book, check, cx)
                    })),
            ),
        )
    }

    fn finding_row(
        &self,
        t: &Theme,
        check: Check,
        index: usize,
        finding: &Finding,
        admin: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let book = finding.row.id;
        let row = finding_text(t, finding)
            .id(("health-finding", book.0))
            .debug_selector(move || format!("health-finding {}", book.0));
        if !admin {
            return row;
        }
        let mut actions = finding_actions().child(
            ui::button(("health-ignore", index), Kind::Ghost)
                .size(Size::Small)
                .icon(Icon::Ignore)
                .icon_px(14.)
                .label(ryn_text::text!("health-screen-ignore-for-this-book"))
                .build(t)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.ignore_finding(book, check, cx)
                })),
        );
        match check.fix() {
            Some(CheckFix::EditDetails) => {
                for (n, (from, label)) in view::finding_edits(check).into_iter().enumerate() {
                    let kind = if from == view::EditFrom::Plain {
                        "health-edit"
                    } else {
                        "health-fetch"
                    };
                    actions = actions.child(
                        ui::button((kind, index * 4 + n), Kind::Normal)
                            .size(Size::Small)
                            .label(label)
                            .build(t)
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                this.edit_from_health(book, from, window, cx)
                            })),
                    );
                }
            }
            Some(fix) => {
                if let Some(label) = view::fix_label(fix)
                    && let Some(request) = FixRequest::of(check, Some(book))
                {
                    actions = actions.child(
                        ui::button(("health-fix", index), Kind::Normal)
                            .size(Size::Small)
                            .label(label)
                            .build(t)
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.open_fix(request.clone(), cx)
                            })),
                    );
                }
            }
            None => {}
        }
        row.child(actions)
    }

    pub(crate) fn render_health_sheet(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.state.screen != Screen::Health {
            return None;
        }
        let sheet = self.state.health.sheet.clone()?;
        let (width, head, body, foot) = match &sheet {
            HealthSheet::Merge(merge) => {
                let (head, body, foot) = self.merge_parts(t, window, merge, cx);
                (MERGE_WIDTH, head, body, foot)
            }
            HealthSheet::Fix(fix) => {
                let (head, body, foot) = self.fix_parts(t, fix, cx);
                (640., head, body, foot)
            }
        };
        Some(sheet_frame(
            t,
            window,
            "health-sheet",
            width,
            head,
            body,
            foot,
            cx.listener(|this, _: &MouseDownEvent, _, cx| this.close_health_sheet(cx)),
        ))
    }

    fn merge_parts(
        &self,
        t: &Theme,
        window: &Window,
        sheet: &MergeSheet,
        cx: &mut Context<Self>,
    ) -> (Div, Div, Div) {
        let head = sheet::head(t, sheet.title(), sheet.line());
        let mut keeps = Vec::new();
        for (index, book) in sheet.group.books.iter().enumerate() {
            let id = book.row.id;
            keeps.push(
                keep_card(t, window, index, book, id == sheet.keep).on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.merge_keep(id, cx)),
                ),
            );
        }
        let room = sheet::width(window, MERGE_WIDTH) - 2. * MERGE_PAD_X;
        let in_row = copies_in_row(room, KEEP_GAP, KEEP_BESIDE);
        let keeps = div()
            .flex()
            .flex_col()
            .gap(px(KEEP_GAP))
            .children(copy_rows(keeps, in_row, KEEP_GAP));
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .pt(px(20.))
            .px(px(MERGE_PAD_X))
            .pb(px(20.))
            .child(keeps);
        match &sheet.plan {
            None => body = body.child(ui::sm(t).child(ryn_text::text!("health-screen-loading"))),
            Some(plan) => {
                let progress = sheet.chosen_progress();
                if let Some(choice) = &plan.progress {
                    body = body.child(progress_pick(t, sheet, choice, progress, cx));
                }
                let mut pick = pick_box(t);
                for (n, format) in plan.formats.iter().enumerate() {
                    let choice = format.files.len() > 1;
                    let name = format.format;
                    let line = div()
                        .debug_selector(move || format!("merge-format {name}"))
                        .text_size(px(12.5))
                        .line_height(px(17.))
                        .pt(px(8.))
                        .pb(px(if choice { 2. } else { 8. }))
                        .when(n > 0, |d| d.border_t_1().border_color(c(t.colors.line)))
                        .flex()
                        .gap(px(4.))
                        .child(
                            div()
                                .font_weight(FontWeight(600.))
                                .child(format.format.to_string()),
                        );
                    if format.files.len() > 1 {
                        pick =
                            pick.child(line.child(ui::sm(t).text_color(c(t.colors.ink_2)).child(
                                ryn_text::text!("health-screen-both-books-have-one-choose"),
                            )));
                        let chosen = sheet.chosen(format.format);
                        for (i, file) in format.files.iter().enumerate() {
                            let (fmt, book) = (format.format, file.book);
                            let id = SharedString::from(format!("merge-file-{n}-{i}"));
                            let line = view::file_line(file.size, file.added);
                            let on = chosen == Some(book);
                            pick = pick.child(
                                pick_option(t, id, ui::radio(t, on), sheet.book_source(book), line)
                                    .debug_selector(move || format!("merge-file {fmt} {}", book.0))
                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        this.merge_file(fmt, book, cx)
                                    })),
                            );
                        }
                    } else if let Some(file) = format.files.first() {
                        let from = sheet.single_file_note(file.book);
                        pick = pick
                            .child(line.child(ui::sm(t).text_color(c(t.colors.ink_2)).child(from)));
                    }
                }
                body = body.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(ui::h3(t, ryn_text::text!("health-screen-files")))
                        .child(pick),
                );
                let rows = view::plan_rows(plan, progress);
                let mut gets = div().flex().flex_col().gap(px(6.)).child(ui::h3(
                    t,
                    ryn_text::text!("health-screen-the-kept-book-gets"),
                ));
                if rows.is_empty() {
                    gets = gets.child(
                        ui::sm(t)
                            .text_color(c(t.colors.ink_2))
                            .child(ryn_text::text!("health-screen-no-reading-data-other-books")),
                    );
                }
                let has_rows = !rows.is_empty();
                let labels: Vec<&str> = rows.iter().map(|(label, _)| *label).collect();
                let width = label_column(t, window, &labels, 13., 400., 110.);
                let mut list = div().flex().flex_col().gap(px(2.));
                for (n, (label, value)) in rows.into_iter().enumerate() {
                    list = list.child(
                        div()
                            .debug_selector(move || format!("merge-gets {n}"))
                            .flex()
                            .gap(px(8.))
                            .text_size(px(13.))
                            .line_height(px(20.))
                            .child(
                                div()
                                    .w(px(width))
                                    .flex_none()
                                    .text_color(c(t.colors.ink_2))
                                    .child(label),
                            )
                            .child(div().flex_1().min_w_0().child(value)),
                    );
                }
                gets = gets.when(has_rows, |d| d.child(list));
                gets = gets.child(
                    ui::sm(t)
                        .text_color(c(t.colors.ink_2))
                        .child(view::stay_line(plan, progress)),
                );
                body = body.child(gets);
            }
        }
        let ready = sheet.plan.is_some() && !self.state.health.sending;
        // The empty box of 0 px gives the gap of 10 px of the `.grow`, so that the note wraps where
        // the board wraps it.
        let foot = sheet::foot(t)
            .child(
                ui::sm(t)
                    .debug_selector(|| "merge-note".into())
                    .flex_1()
                    .min_w_0()
                    .text_color(c(t.colors.ink_2))
                    .child(ryn_text::text!(
                        "health-screen-compaction-frees-files-removed-book"
                    )),
            )
            .child(div().flex_none().w(px(0.)))
            .child(
                ui::button("merge-cancel", Kind::Normal)
                    .label(ryn_text::text!("health-screen-cancel"))
                    .build(t)
                    .debug_selector(|| "merge-cancel".into())
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.close_health_sheet(cx)),
                    ),
            )
            .child(
                ui::button("merge-apply", Kind::Primary)
                    .label(ryn_text::text!("health-screen-merge"))
                    .disabled(!ready)
                    .build(t)
                    .debug_selector(|| "merge-apply".into())
                    .when(ready, |b| {
                        b.on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.apply_merge(cx)))
                    }),
            );
        (head, body, foot)
    }

    fn fix_parts(&self, t: &Theme, sheet: &FixSheet, cx: &mut Context<Self>) -> (Div, Div, Div) {
        let (title, line) = view::fix_heading(&sheet.request);
        let head = sheet::head(t, title, line);
        let mut body = div().flex().flex_col().pt(px(8.)).px(px(24.)).pb(px(12.));
        let Some(preview) = &sheet.preview else {
            return (
                head,
                body.child(
                    ui::sm(t)
                        .py(px(12.))
                        .child(ryn_text::text!("health-screen-loading")),
                ),
                sheet::foot(t),
            );
        };
        if !preview.spellings.is_empty() {
            body = body
                .debug_selector(|| "fix-body".into())
                .pt(px(20.))
                .pb(px(20.));
            let mut pick = pick_box(t)
                .debug_selector(|| "fix-spellings".into())
                .mb(px(12.));
            for (i, spelling) in preview.spellings.iter().enumerate() {
                let name = spelling.name.clone();
                let on = preview.keep.as_deref() == Some(spelling.name.as_str());
                let books = view::spelling_count(spelling.books);
                pick = pick.child(
                    pick_option(
                        t,
                        ("spelling", i),
                        ui::radio(t, on),
                        spelling.name.clone(),
                        books,
                    )
                    .debug_selector(move || format!("spelling {i}"))
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| this.choose_spelling(name.clone(), cx),
                    )),
                );
            }
            body = body.child(pick);
        }
        if preview.changes.is_empty() {
            body = body.child(
                ui::sm(t)
                    .py(px(12.))
                    .child(ryn_text::text!("health-screen-nothing-to-change")),
            );
        }
        for (index, change) in preview.changes.iter().enumerate() {
            let on = !sheet.unticked.contains(&index);
            body = body.child(
                div()
                    .id(("fix-change", index))
                    .debug_selector(move || format!("fix-change {index}"))
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .py(px(8.))
                    .when(index > 0, |d| d.border_t_1().border_color(c(t.colors.line)))
                    .cursor_pointer()
                    .child(
                        div()
                            .w(px(CHECK_COLUMN))
                            .flex_none()
                            .pt(px(2.))
                            .child(ui::check(
                                t,
                                if on { ui::Check::On } else { ui::Check::Off },
                            )),
                    )
                    .child(
                        div()
                            .debug_selector(move || format!("fix-kind {index}"))
                            .w(px(KIND_COLUMN))
                            .flex_none()
                            .text_size(px(12.))
                            .line_height(px(20.))
                            .font_weight(FontWeight(600.))
                            .text_color(c(t.colors.accent_ink))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(view::change_kind(&sheet.request, change)),
                    )
                    .child(
                        div()
                            .debug_selector(move || format!("fix-value {index}"))
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(6.))
                            .when(!change.before.is_empty(), |d| {
                                d.child(old_value(t, &change.before)).child("→")
                            })
                            .child(
                                div()
                                    .px(px(5.))
                                    .py(px(1.))
                                    .line_height(px(18.))
                                    .rounded(px(4.))
                                    .bg(c(t.colors.accent_wash))
                                    .child(change.after.clone()),
                            ),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.toggle_fix_change(index, cx)
                    })),
            );
        }
        let ticked = sheet.ticked().len();
        let foot = sheet::tick_foot(
            t,
            sheet::TickFoot {
                cancel: "fix-cancel",
                apply: "fix-apply",
                summary: ryn_view::sync::ticked_summary(ticked, sheet.count()),
                apply_label: view::save_label(ticked),
                enabled: ticked > 0 && !self.state.health.sending,
            },
            cx.listener(|this, _: &ClickEvent, _, cx| this.close_health_sheet(cx)),
            cx.listener(|this, _: &ClickEvent, _, cx| this.apply_fix(cx)),
        );
        (head, body, foot)
    }

    pub(crate) fn render_add_review(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let review = self.state.health.review.clone()?;
        let head = sheet::head(t, review.title(), self.state.add_review_line(&review));
        let mut body = div().flex().flex_col().pt(px(4.)).px(px(24.)).pb(px(8.));
        for (index, found) in review.matches.iter().enumerate() {
            let chosen = review.actions[index];
            let mut choices = div().flex().flex_wrap().gap(px(18.));
            for (n, (action, label)) in view::add_actions(found).into_iter().enumerate() {
                choices = choices.child(
                    div()
                        .id(("add-choice", index * 4 + n))
                        .debug_selector(move || format!("add-choice {index} {n}"))
                        .flex()
                        .items_start()
                        .gap(px(10.))
                        .py(px(2.))
                        .cursor_pointer()
                        .child(ui::radio(t, action == chosen))
                        .child(div().text_size(px(12.5)).line_height(px(20.)).child(label))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.choose_add_action(index, action, cx)
                        })),
                );
            }
            body = body.child(
                div()
                    .debug_selector(move || format!("add-review {index}"))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .py(px(14.))
                    .when(index > 0, |d| d.border_t_1().border_color(c(t.colors.line)))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_y(px(4.))
                            .gap_x(px(if view::match_title_ends_with_its_space(found) {
                                0.
                            } else {
                                4.
                            }))
                            .child(
                                div()
                                    .debug_selector(move || format!("add-review-title {index}"))
                                    .font_weight(FontWeight(600.))
                                    .child(view::match_title(found)),
                            )
                            .child(
                                ui::sm(t)
                                    .debug_selector(move || format!("add-review-format {index}"))
                                    .text_color(c(t.colors.ink_2))
                                    .child(view::match_format(found)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .px(px(12.))
                            .py(px(10.))
                            .rounded(px(10.))
                            .bg(c(t.colors.well))
                            .child(ui::cover(t, found.book.thumb_path.as_ref(), 24., true))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_wrap()
                                            .gap(px(4.))
                                            .child(found.book.title.clone())
                                            .child(
                                                div()
                                                    .text_color(c(t.colors.ink_2))
                                                    .child(view::match_authors(found)),
                                            ),
                                    )
                                    .child(
                                        ui::sm(t)
                                            .text_color(c(t.colors.ink_2))
                                            .child(view::match_line(found)),
                                    ),
                            )
                            .child(strength_chip(t, found.strength)),
                    )
                    .child(choices)
                    .children(view::add_note(found).map(|note| {
                        ui::sm(t)
                            .debug_selector(move || format!("add-review-note {index}"))
                            .mt(px(-4.))
                            .text_color(c(t.colors.ink_2))
                            .child(note)
                    })),
            );
        }
        let foot = sheet::foot(t)
            .child(
                ui::sm(t)
                    .flex_1()
                    .text_color(c(t.colors.ink_2))
                    .child(review.summary()),
            )
            .child(
                ui::button("add-review-skip", Kind::Normal)
                    .label(ryn_text::text!("health-screen-skip-all"))
                    .build(t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.skip_all(cx))),
            )
            .child(
                ui::button("add-review-apply", Kind::Primary)
                    .label(review.apply_label())
                    .build(t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.apply_add_review(cx))),
            );
        Some(sheet_frame(
            t,
            window,
            "add-review",
            640.,
            head,
            body,
            foot,
            cx.listener(|this, _: &MouseDownEvent, _, cx| this.skip_all(cx)),
        ))
    }
}

fn finding_text(t: &Theme, finding: &Finding) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(14.))
        .gap_y(px(8.))
        .py(px(10.))
        .border_t_1()
        .border_color(c(t.colors.line))
        .child(ui::cover(t, finding.row.thumb_path.as_ref(), 30., true))
        .child(
            div()
                .flex_grow()
                .flex_shrink()
                .flex_basis(px(FINDING_TEXT_MIN))
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    // `fit_text`, not `text_ellipsis`: a text in a flex row keeps the width of its
                    // first layout.
                    div()
                        .font_weight(FontWeight(600.))
                        .min_w_0()
                        .child(crate::fit::fit_text(finding.row.title.clone(), 1)),
                )
                .child(
                    ui::sm(t)
                        .text_color(c(t.colors.ink_2))
                        .child(view::authors_text(&finding.row.authors)),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .line_height(px(18.))
                        .text_color(c(t.colors.ink_2))
                        .child(finding.detail.clone()),
                ),
        )
}

fn pick_box(t: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .border_1()
        .border_color(c(t.colors.line))
        .rounded(px(10.))
        .px(px(14.))
        .py(px(4.))
}

fn pick_option(
    t: &Theme,
    id: impl Into<ElementId>,
    radio: Div,
    name: String,
    line: String,
) -> Stateful<Div> {
    let line = ui::sm(t).text_color(c(t.colors.ink_2)).child(line);
    let words = div().flex().flex_col().child(name).child(line);
    sheet::option_shell(id).child(radio).child(words)
}

fn progress_pick(
    t: &Theme,
    sheet: &MergeSheet,
    choice: &ProgressChoice,
    chosen: Option<BookId>,
    cx: &mut Context<LibraryWindow>,
) -> Div {
    let title = ryn_text::text!("health-screen-progress");
    let own = choice.books.first().map_or(0., |of| of.percent);
    let reason = view::progress_line(own);
    let count = choice.books.len();
    let mut pick = pick_box(t).child(
        ui::sm(t)
            .debug_selector(|| "merge-progress-line".into())
            .a11y_hidden()
            .pt(px(8.))
            .pb(px(2.))
            .text_color(c(t.colors.ink_2))
            .child(reason.clone()),
    );
    for (i, of) in choice.books.iter().enumerate() {
        let book = of.book;
        let on = chosen == Some(book);
        let radio = ui::radio(t, on).a11y_hidden();
        let name = view::progress_name(of.percent);
        let spoken = gpui::A11y::new(gpui::Role::RadioButton)
            .toggled(on)
            .position(i + 1, count)
            .description(crate::settings::radio_place(i, count, Some(&reason)));
        pick = pick.child(
            pick_option(
                t,
                ("merge-progress", i),
                radio,
                name,
                sheet.book_source(book),
            )
            .a11y(spoken)
            .debug_selector(move || format!("merge-progress {}", book.0))
            .on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| this.merge_progress(book, cx)),
            ),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .a11y(gpui::A11y::labeled(gpui::Role::Group, title))
        .child(ui::h3(t, title))
        .child(pick)
}

fn finding_actions() -> Div {
    div().flex().items_center().gap(px(14.)).ml_auto()
}

fn strength_chip(t: &Theme, strength: MatchStrength) -> Div {
    let weak = strength == MatchStrength::OtherEdition;
    div()
        .flex_none()
        .px(px(6.))
        .py(px(1.))
        .rounded(px(4.))
        .text_size(px(12.))
        .line_height(px(17.))
        .font_weight(FontWeight(600.))
        .text_color(c(if weak {
            t.colors.ink_2
        } else {
            t.colors.accent_ink
        }))
        .bg(c(if weak {
            t.colors.seg
        } else {
            t.colors.accent_wash
        }))
        .child(strength.label())
}

pub(crate) fn label_column(
    t: &Theme,
    window: &Window,
    labels: &[&str],
    size: f32,
    weight: f32,
    least: f32,
) -> f32 {
    labels
        .iter()
        .map(|label| ui::widest_word_width(window, label, t.text.body.family, size, weight).ceil())
        .fold(least, f32::max)
        .min(least * 2.)
}

fn facts(t: &Theme, window: &Window, rows: Vec<(&'static str, String)>) -> Div {
    let labels: Vec<&str> = rows.iter().map(|(label, _)| *label).collect();
    let width = label_column(t, window, &labels, 12.5, 400., FACT_LABEL);
    let mut d = div().flex().flex_col().gap(px(2.)).mt(px(8.)).mb(px(12.5));
    for (label, value) in rows {
        d = d.child(
            div()
                .flex()
                .gap(px(8.))
                .text_size(px(12.5))
                .line_height(px(18.))
                .child(
                    div()
                        .w(px(width))
                        .flex_none()
                        .text_color(c(t.colors.ink_2))
                        .child(label),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(crate::fit::fit_text(value, 1)),
                ),
        );
    }
    d
}

fn book_title(t: &Theme, title: &str) -> Div {
    div()
        .font_family(t.text.reader.family)
        .font_weight(FontWeight(500.))
        .text_size(px(16.))
        .line_height(px(21.))
        .child(title.to_owned())
}

fn duplicate_group(
    t: &Theme,
    window: &Window,
    index: usize,
    group: &DuplicateGroup,
    admin: bool,
    cx: &mut Context<LibraryWindow>,
) -> Div {
    let books: Vec<u64> = group.books.iter().map(|book| book.row.id.0).collect();
    let mut head = div()
        // The books, not the place: else "Not duplicates" keeps the focus, and the next Return
        // answers for the group that moved up.
        .id(gpui::SharedString::from(format!(
            "duplicate-head-{books:?}"
        )))
        .flex()
        .items_center()
        .gap(px(10.))
        .pl(px(20.))
        .pr(px(16.))
        .py(px(12.))
        .bg(c(t.colors.well))
        // The head rounds its own corners: the card clips to a rectangle.
        .rounded_t(px(GROUP_RADIUS - 1.))
        .debug_selector(move || format!("duplicate-head {index}"))
        .border_b_1()
        .border_color(c(t.colors.line))
        .child(strength_chip(t, group.strength))
        .child(
            ui::sm(t)
                .text_color(c(t.colors.ink_2))
                .child(group.reason.clone()),
        )
        .child(div().flex_1());
    if admin {
        head = head
            .child(
                ui::button(("not-duplicates", index), Kind::Normal)
                    .size(Size::Small)
                    .label(ryn_text::text!("health-screen-not-duplicates"))
                    .build(t)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.mark_not_duplicates(index, cx)
                    })),
            )
            .child(
                ui::button(("merge", index), Kind::Normal)
                    .size(Size::Small)
                    .label(ryn_text::text!("health-screen-merge-2"))
                    .build(t)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.open_duplicate_merge(index, cx)
                    })),
            );
    }
    let viewport = f32::from(window.viewport_size().width);
    let main = viewport - crate::window::sidebar_width(viewport) - 1.;
    let room = main.min(BODY_MAX) - 2. * BODY_PAD_X - 2.;
    let in_row = copies_in_row(room, 0., GROUP_BESIDE);
    let mut cols = Vec::new();
    for (n, book) in group.books.iter().enumerate() {
        cols.push(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .gap(px(16.))
                .px(px(20.))
                .py(px(18.))
                .border_color(c(t.colors.line))
                .when(!n.is_multiple_of(in_row), |d| d.border_l_1())
                .child(ui::cover(
                    t,
                    book.row.thumb_path.as_ref(),
                    GROUP_COVER,
                    false,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(book_title(t, &book.row.title))
                        .child(
                            ui::sm(t)
                                .text_color(c(t.colors.ink_2))
                                .child(view::authors_text(&book.row.authors)),
                        )
                        .child(
                            facts(t, window, view::book_facts(book))
                                .debug_selector(move || format!("health-facts {index} {n}")),
                        ),
                ),
        );
    }
    div()
        .debug_selector(move || format!("health-group {index}"))
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(GROUP_RADIUS))
        .border_1()
        .border_color(c(t.colors.line))
        .bg(c(t.colors.win))
        .child(head)
        .children(
            copy_rows(cols, in_row, 0.)
                .into_iter()
                .enumerate()
                .map(|(n, row)| row.when(n > 0, |d| d.border_t_1().border_color(c(t.colors.line)))),
        )
}

fn keep_card(
    t: &Theme,
    window: &Window,
    index: usize,
    book: &DuplicateBook,
    on: bool,
) -> Stateful<Div> {
    div()
        .id(("merge-keep", index))
        .debug_selector(move || format!("merge-keep {index}"))
        .flex_1()
        .min_w_0()
        .flex()
        .gap(px(14.))
        .p(px(14.))
        .rounded(px(12.))
        .border_1()
        .border_color(c(if on { t.colors.accent } else { t.colors.line }))
        .when(on, |d| d.border_2())
        .cursor_pointer()
        .child(ui::cover(
            t,
            book.row.thumb_path.as_ref(),
            KEEP_COVER,
            false,
        ))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(ui::radio(t, on).mt(px(0.)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .font_weight(FontWeight(600.))
                                .child(ryn_text::text!("health-screen-keep-this-book")),
                        ),
                )
                .child(book_title(t, &book.row.title).mt(px(6.)))
                .child(
                    ui::sm(t)
                        .text_color(c(t.colors.ink_2))
                        .child(view::authors_text(&book.row.authors)),
                )
                .child(facts(t, window, view::keep_facts(book))),
        )
}

fn check_item(t: &Theme, check: Check, count: u32, shown: String, on: bool) -> Stateful<Div> {
    let hover = t.colors.hover;
    let ink = if on {
        t.colors.accent_ink
    } else if count == 0 {
        t.colors.ink_2
    } else {
        t.colors.ink
    };
    div()
        .id(("health-check", check as usize))
        .debug_selector(move || format!("health-check {}", check.id()))
        .flex()
        .items_center()
        .gap(px(10.))
        .min_h(px(32.))
        .py(px(6.))
        .px(px(10.))
        .rounded(px(8.))
        .cursor_pointer()
        .text_color(c(ink))
        .font_weight(FontWeight(if on { 600. } else { 500. }))
        .when(on, |d| d.bg(c(t.colors.accent_wash)))
        .when(!on, move |d| d.hover(move |s| s.bg(c(hover))))
        .child(
            div()
                .debug_selector(move || format!("health-check-label {}", check.id()))
                .flex_1()
                .min_w_0()
                .child(check.label()),
        )
        .child(
            div()
                .tnum()
                .text_size(px(12.))
                .font_weight(FontWeight(500.))
                .text_color(c(if on {
                    t.colors.accent_ink
                } else {
                    t.colors.ink_2
                }))
                .child(shown),
        )
}

fn old_value(t: &Theme, text: &str) -> Div {
    let ink_2 = c(t.colors.ink_2);
    let mut old = ui::struck(t, text).text_color(ink_2);
    if let Some(strike) = old
        .text_style()
        .as_mut()
        .and_then(|style| style.strikethrough.as_mut())
    {
        strike.color = Some(ink_2);
    }
    old
}

#[allow(clippy::too_many_arguments)]
fn sheet_frame(
    t: &Theme,
    window: &Window,
    id: &'static str,
    width: f32,
    head: Div,
    body: Div,
    foot: Div,
    close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let width = sheet::width(window, width);
    let height = sheet::height(window, SHEET_TOP, SHEET_BOTTOM);
    let dialog = sheet::panel(t, id, move || format!("{id}-sheet"), width)
        .max_h(px(height))
        .child(head)
        .child(
            div()
                .id((id, 1usize))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(body),
        )
        .child(foot);
    sheet::backdrop(t, (id, 2usize), SHEET_TOP)
        .on_mouse_down(MouseButton::Left, close)
        .child(dialog)
        .into_any_element()
}

#[cfg(test)]
#[path = "screen_tests.rs"]
mod tests;
