//! Library health (`HealthDuplicates.dc.html`, `HealthChecks.dc.html`): the toolbar with
//! the two sections and their counts, the duplicate groups with "Not duplicates" and
//! "Combine copies…", and the checks with their findings. The merge sheet
//! (`HealthMerge.dc.html`), the preview of a fix (`HealthFixCase.dc.html`,
//! `HealthOneName.dc.html`), and the review of "Add books" (`ImportDuplicates.dc.html`) are
//! sheets over the window.

use ryn_api::health::{
    AddAction, Check, CheckFix, DetailField, DuplicateBook, DuplicateGroup, Finding, FixRequest,
    MatchStrength,
};
use ryn_view::health::{
    self as view, AddReviewStep, FixSheet, HealthChanged, HealthSheet, HealthTab, MergeSheet,
    TallerCover,
};

use crate::window::prelude::*;

/// The width of the list of checks (`.checks`).
const CHECKS_WIDTH: f32 = 268.0;
/// The least width of the findings beside the list (`flex: 1 1 420px` of the section of
/// `HealthChecks.dc.html`). A narrower room stacks the list over the findings.
const FINDINGS_MIN: f32 = 420.0;
/// The least width of a group of the stacked list, and the gap between the groups
/// (`.checks.stk .gc` of `HealthChecksLarger150.dc.html`).
const GROUP_MIN: f32 = 180.0;
const GROUP_GAP: f32 = 12.0;
/// The narrowest text of a finding row (`.fd .tx` of `HealthChecks.dc.html`). If the text
/// would get less, the actions of the row go under it as one group, at the right. This also
/// occurs without Larger text, in a narrow window.
const FINDING_TEXT_MIN: f32 = 220.0;

/// True if the Checks tab of a layout `width` px wide stacks the list of checks over the
/// findings: the room beside the sidebar has no place for both side by side. Only Larger
/// text makes the layout so narrow: 853 px at 150 % (`HealthChecksLarger150.dc.html`). The
/// stacked list then takes the whole width with its groups side by side, in columns of
/// `GROUP_MIN` (180 px) at least, and the list and the findings scroll together.
pub(crate) fn checks_stacked(width: f32) -> bool {
    let room = width - crate::window::sidebar_width(width) - 1.;
    room < CHECKS_WIDTH + FINDINGS_MIN
}
/// The widest column of the duplicates (`.hb`).
const BODY_MAX: f32 = 1000.0;
const BODY_PAD_X: f32 = 28.0;
/// The cover of a book of a group (`.col .cover`), of the merge sheet (`.keep .cover`).
const GROUP_COVER: f32 = 76.0;
const KEEP_COVER: f32 = 60.0;
const GROUP_RADIUS: f32 = 14.0;
/// The label column of the facts (`.facts`).
const FACT_LABEL: f32 = 78.0;
/// The least width of the values of the facts: the date "12 Mar 2019".
const FACT_VALUE_MIN: f32 = 72.0;
/// The room beside the facts in a column of a group, and in a card of the merge sheet: the
/// padding, the cover, the gap, and the borders.
const GROUP_BESIDE: f32 = 40.0 + GROUP_COVER + 16.0 + 1.0;
const KEEP_BESIDE: f32 = 28.0 + KEEP_COVER + 14.0 + 4.0;
const MERGE_WIDTH: f32 = 720.0;
const MERGE_PAD_X: f32 = 24.0;
const KEEP_GAP: f32 = 12.0;
const SHEET_TOP: f32 = 52.0;
/// The board holds no sheet to the bottom padding of `.scrim`: the merge sheet of
/// `HealthMerge.dc.html` is 743 px high and ends 5 px over the bottom of a window 800 px
/// high. A sheet stops only at the bottom of the window, and its body scrolls there.
const SHEET_BOTTOM: f32 = 0.0;
/// The columns of a change of a preview (`.chg`): the checkbox and the kind.
const CHECK_COLUMN: f32 = 28.0;
const KIND_COLUMN: f32 = 120.0;

/// How many copies of a book stand side by side in `room` px, `gap` px apart, if the facts
/// have `beside` px beside them (`HealthDuplicatesMany.dc.html`, `HealthMergeMany.dc.html`).
fn copies_in_row(room: f32, gap: f32, beside: f32) -> usize {
    let least = beside + FACT_LABEL + 8. + FACT_VALUE_MIN;
    (((room + gap) / (least + gap)) as usize).max(1)
}

/// The rows of `copies`, `in_row` in each. Empty cells fill the last row. Each copy is in a
/// cell without padding: a flex item is never narrower than its own padding, so a copy
/// beside an empty cell would be wider than the copies above it.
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
            cx,
            move |backend| ryn_view::health::actions::load_health(backend, &library),
            move |view, health, cx| {
                // The reply of an earlier load, or of another library, changes nothing.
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
        self.call(
            None,
            cx,
            move |backend| ryn_view::health::actions::check_files(backend, &library),
            move |view, read, cx| {
                if view.state.apply_check_files(&asked, read) {
                    view.load_health(cx);
                }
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
            cx,
            move |backend| ryn_view::health::actions::load_findings(backend, &request),
            move |view, findings, cx| {
                // The findings of an earlier load, or of another library, change nothing.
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
        self.call(
            Some(ryn_text::text!("health-screen-saving")),
            cx,
            move |backend| ryn_view::health::actions::mark_not_duplicates(backend, &request),
            move |view, (), cx| {
                // The toast says so and offers its Undo (`HealthNotDuplicatesUndo.dc.html`).
                view.state.apply_marked_not_duplicates();
                view.message_shown(cx);
                view.state.health.offer_undo(undo, view.desk.message_seq);
                view.load_health(cx)
            },
        );
    }

    /// The Undo of the toast after "Not duplicates": the books of the mark can match again.
    pub fn undo_not_duplicates(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.health.take_undo() else {
            return;
        };
        self.dismiss_message(cx);
        self.call(
            Some(ryn_text::text!("health-screen-saving")),
            cx,
            move |backend| ryn_view::health::actions::undo_not_duplicates(backend, &request),
            |view, (), cx| view.load_health(cx),
        );
    }

    /// The Undo of the toast after "Not duplicates" (`.toast .btn`), while that toast
    /// shows.
    pub(crate) fn health_toast_undo(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        if !self.state.health_undo_offered(self.desk.message_seq) {
            return None;
        }
        Some(
            ui::button("undo-not-duplicates", Kind::Normal)
                .size(Size::Small)
                .label(ryn_text::text!("health-screen-undo"))
                .build(t)
                .debug_selector(|| "undo-not-duplicates".into())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    this.undo_not_duplicates(cx)
                })),
        )
    }

    /// "Show N ignored" and "Hide ignored" under the findings of a check.
    pub fn toggle_ignored_findings(&mut self, cx: &mut Context<Self>) {
        self.state.health.toggle_ignored();
        cx.notify();
    }

    /// Scrolls the findings by the least amount that shows the first ignored finding, for
    /// the screen capture of "Hide ignored" (`HealthChecksIgnored.dc.html`): the findings of
    /// a translation can be taller than in English. If the finding already shows, the
    /// findings stay as they are. Returns true if they scrolled.
    pub fn reveal_ignored_findings(&self) -> bool {
        self.lists
            .first_ignored
            .reveal_in(&self.lists.health_scroll, 16.)
    }

    /// "Show again" of an ignored finding: it shows among the findings of its check again.
    pub fn show_finding_again(&mut self, book: BookId, check: Check, cx: &mut Context<Self>) {
        let Some(library) = self.library() else {
            return;
        };
        self.call(
            None,
            cx,
            move |backend| {
                ryn_view::health::actions::show_finding_again(backend, &library, book, check)
            },
            |view, (), cx| view.load_health(cx),
        );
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

    pub fn apply_merge(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.duplicate_merge_request() else {
            return;
        };
        let (library, title) = (request.library.clone(), request.title.clone());
        self.call_result(
            Some(ryn_text::text!("health-screen-merging")),
            cx,
            move |backend| ryn_view::health::actions::apply_merge(backend, &request),
            move |view, merged, cx| match merged {
                Ok(()) => {
                    let then = view.state.apply_duplicates_merged(&library, &title);
                    view.health_changed(then, cx);
                }
                Err(error) => view.state.apply_change_failed(&library, error),
            },
        );
    }

    pub fn close_health_sheet(&mut self, cx: &mut Context<Self>) {
        self.state.health.sheet = None;
        cx.notify();
    }

    pub fn ignore_finding(&mut self, book: BookId, check: Check, cx: &mut Context<Self>) {
        let Some(library) = self.library() else {
            return;
        };
        self.call(
            None,
            cx,
            move |backend| {
                ryn_view::health::actions::ignore_finding(backend, &library, book, check)
            },
            |view, (), cx| view.load_health(cx),
        );
    }

    pub fn toggle_health_field(&mut self, field: DetailField, cx: &mut Context<Self>) {
        let Some(fields) = self.state.health.toggled_fields(field) else {
            return;
        };
        self.call(
            None,
            cx,
            move |backend| ryn_view::health::actions::toggle_health_field(backend, &fields),
            |view, (), cx| view.load_health(cx),
        );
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
        self.call_result(
            Some(ryn_text::text!("health-screen-saving")),
            cx,
            move |backend| ryn_view::health::actions::apply_fix(backend, &request),
            move |view, fixed, cx| match fixed {
                Ok(()) => {
                    let then = view.state.apply_fixed(&library, count);
                    view.health_changed(then, cx);
                }
                Err(error) => view.state.apply_change_failed(&library, error),
            },
        );
    }

    fn health_changed(&mut self, then: HealthChanged, cx: &mut Context<Self>) {
        if then.load_health {
            self.load_health(cx);
        }
        if then.refresh {
            self.refresh(cx);
        }
    }

    /// "Edit details", "Fetch details", or "Fetch a cover" of a finding. Each opens Edit
    /// details over the panel, for the book of the finding, and the panel stays; "Fetch
    /// details" starts the fetch. "Fetch a cover" asks every source first
    /// (`Backend::fetch_taller_cover`): a taller cover opens Edit details with it; else
    /// the finding is settled, a toast says so, and the findings load again.
    pub fn edit_from_health(
        &mut self,
        book: BookId,
        from: view::EditFrom,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match from {
            view::EditFrom::Plain => self.open_edit_for(book, window, cx, |_, _, _| {}),
            view::EditFrom::FetchMetadata => {
                self.open_edit_for(book, window, cx, |view, window, cx| {
                    view.fetch_into_edit(window, cx)
                })
            }
            view::EditFrom::FetchCover => self.fetch_taller_cover(book, window, cx),
        }
    }

    fn fetch_taller_cover(&mut self, book: BookId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(library) = self.library() else {
            return;
        };
        self.call_in(
            Some(ryn_text::text!("health-screen-fetching-a-cover")),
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
                    view.open_edit_for(book, window, cx, move |view, _, cx| {
                        view.set_cover(Some(image), from, cx)
                    });
                }
                TallerCover::LoadHealth => view.load_health(cx),
                TallerCover::Stale => {}
            },
        );
    }

    /// Opens Edit details for `book` over the panel, once its detail has loaded, then
    /// `then`. The panel stays: the section, the check, and the scroll position do not
    /// change, and the findings load again when the sheet closes
    /// (`HealthEditDetails.dc.html`). The sheet opens with "More details" open: a finding
    /// can name one of its fields (Invalid ISBN, Missing details).
    fn open_edit_for(
        &mut self,
        book: BookId,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let Some(library) = self.library() else {
            return;
        };
        self.call_in(
            None,
            window,
            cx,
            {
                let library = library.clone();
                move |backend| ryn_view::health::actions::open_edit_for(backend, &library, book)
            },
            move |view, detail, window, cx| {
                if !view.state.apply_edit_for(&library, view.edit_open()) {
                    return;
                }
                view.open_edit_of(&detail, window, cx);
                view.show_edit_more(cx);
                then(view, window, cx);
            },
        );
    }

    /// Opens the review of the matches of `report`, the reply of "Add books" in the current
    /// library.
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
        if let Some(library) = self.state.skip_add_review() {
            self.reader_review_done(library, None, cx);
        }
        cx.notify();
    }

    pub fn apply_add_review(&mut self, cx: &mut Context<Self>) {
        let (library, choices) = match self.state.add_review_step() {
            AddReviewStep::Nothing => return,
            AddReviewStep::Skipped { file } => {
                if let Some(library) = file {
                    self.reader_review_done(library, None, cx);
                }
                cx.notify();
                return;
            }
            AddReviewStep::File { library, choices } => {
                let target = library.clone();
                self.call(
                    None,
                    cx,
                    move |backend| {
                        ryn_view::health::actions::apply_file_review(backend, &target, &choices)
                    },
                    move |view, report, cx| match report {
                        Ok(report) => view.reader_review_done(library, Some(&report), cx),
                        Err(message) => view.add_failed(&message, cx),
                    },
                );
                return;
            }
            AddReviewStep::Books { library, choices } => (library, choices),
        };
        let target = library.clone();
        self.add_call(
            &target,
            ryn_text::text!("health-screen-adding-books"),
            cx,
            move |backend| ryn_view::health::actions::apply_add_review(backend, &library, &choices),
            |view, report, cx| {
                let applied = view.state.apply_add_review(&report);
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

    /// The note of the files that are not read yet (`HealthChecksReading.dc.html`,
    /// `HealthChecksNotRead.dc.html`).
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
            // `HealthChecksLarger150.dc.html`: the list takes the whole width, its groups
            // side by side, and the findings come under it. The two scroll together.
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
        // "Show 2 ignored" under the findings, and the ignored findings with "Show again"
        // (`HealthChecksIgnored.dc.html`).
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

    /// An ignored finding under "Show N ignored": the book and what is wrong, and "Show
    /// again" for the level Admin.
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
            .id(("health-ignored-finding", index))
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
            .id(("health-finding", index))
            .debug_selector(move || format!("health-finding {}", book.0));
        if !admin {
            return row;
        }
        let mut actions = finding_actions().child(
            ui::button(("health-ignore", index), Kind::Ghost)
                .size(Size::Small)
                // The struck eye of the board, 14 px in the colour of the text.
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
                let mut pick = div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .border_1()
                    .border_color(c(t.colors.line))
                    .rounded(px(10.))
                    .px(px(14.))
                    .py(px(4.));
                for (n, format) in plan.formats.iter().enumerate() {
                    // A format with a choice: its files follow 2 px under the line
                    // (`padding: 8px 0 2px`).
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
                            pick = pick.child(
                                sheet::option_shell(("merge-file", n * 16 + i))
                                    .debug_selector(move || format!("merge-file {fmt} {}", book.0))
                                    .child(ui::radio(t, chosen == Some(book)))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(sheet.file_source(book))
                                            .child(
                                                ui::sm(t)
                                                    .text_color(c(t.colors.ink_2))
                                                    .child(view::file_line(file.size, file.added)),
                                            ),
                                    )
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
                let rows = view::plan_rows(plan);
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
                // The rows are one list (`dl.facts`, `gap: 2px`), 6 px under the heading.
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
                        .child(ryn_text::text!(
                            "health-screen-status-progress-rating-review-kept"
                        )),
                );
                body = body.child(gets);
            }
        }
        let ready = sheet.plan.is_some() && !self.state.health.sending;
        // `.sh-f` of `HealthMerge.dc.html`: the note, an empty `.grow`, and the buttons. The
        // note shrinks and wraps, so that the buttons keep the 24 px at the right; the empty
        // box of 0 px gives the gap of 10 px of the `.grow`, so that the note wraps where the
        // board wraps it.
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
            // `HealthOneName.dc.html`: the spellings over the changes in `.sh-b`
            // (`padding: 20px 24px`, `gap: 12px`).
            body = body
                .debug_selector(|| "fix-body".into())
                .pt(px(20.))
                .pb(px(20.));
            let mut pick = div()
                .debug_selector(|| "fix-spellings".into())
                .flex()
                .flex_col()
                .gap(px(2.))
                .mb(px(12.))
                .border_1()
                .border_color(c(t.colors.line))
                .rounded(px(10.))
                .px(px(14.))
                .py(px(4.));
            for (i, spelling) in preview.spellings.iter().enumerate() {
                let name = spelling.name.clone();
                let on = preview.keep.as_deref() == Some(spelling.name.as_str());
                pick = pick.child(
                    sheet::option_shell(("spelling", i))
                        .debug_selector(move || format!("spelling {i}"))
                        .child(ui::radio(t, on))
                        .child(
                            div().flex().flex_col().child(spelling.name.clone()).child(
                                ui::sm(t)
                                    .text_color(c(t.colors.ink_2))
                                    .child(view::spelling_count(spelling.books)),
                            ),
                        )
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.choose_spelling(name.clone(), cx)
                        })),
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
                    // `grid-template-columns: 28px 120px 1fr` with a gap of 10 px.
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
                            // The chip (`.new`) is inline on the board: its padding adds
                            // no height to the line of 20 px.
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
                ticked: if self.state.health.sending { 0 } else { ticked },
            },
            cx.listener(|this, _: &ClickEvent, _, cx| this.close_health_sheet(cx)),
            cx.listener(|this, _: &ClickEvent, _, cx| this.apply_fix(cx)),
        );
        (head, body, foot)
    }

    /// The review of "Add books" (`ImportDuplicates.dc.html`).
    pub(crate) fn render_add_review(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let review = self.state.health.review.clone()?;
        let head = sheet::head(t, review.title(), review.line());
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
                    // A title that ends with a full-width mark ("《Persuasion》") has its
                    // own space before "· EPUB": no gap after it.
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
                    .children(
                        // 4 px under the choices, not the gap of 8 px (`.file`).
                        view::add_note(found).map(|note| {
                            ui::sm(t)
                                .debug_selector(move || format!("add-review-note {index}"))
                                .mt(px(-4.))
                                .text_color(c(t.colors.ink_2))
                                .child(note)
                        }),
                    ),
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

/// The row of a finding (`.fd`) without its actions: the cover, the title, the authors, and
/// what is wrong.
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
                    // `fit_text`, not `text_ellipsis`: a text in a flex row keeps the width
                    // of its first layout.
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

/// The actions of a finding row (`.fd .acts`): they stay together, at the right of the
/// row or under its text.
fn finding_actions() -> Div {
    div().flex().items_center().gap(px(14.)).ml_auto()
}

/// The label of a strength (`.str`): in `accent-ink` on `accent-wash`; the weakest in
/// `ink-2` on `seg`.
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

/// The width of a column of labels in the UI face at `size` and `weight`: `least`, or the
/// widest word of the labels if it is wider, up to twice `least`. A translation can have
/// a label word wider than the column of the board (Tamil "ஹைலைட்டுகள்"): the column grows
/// for all its rows, and a label wraps between its words, never inside a word.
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

/// The facts of a book (`.facts`): a grid of a label and a value. On the boards it is a
/// `dl`: `.facts` sets only its top margin, and the browser keeps a margin of 1em
/// (12.5 px) under it (`HealthDuplicates.dc.html`, `HealthMerge.dc.html`).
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

/// A duplicate group (`.grp`): its head with the strength, the reason, and the actions;
/// then its books side by side.
fn duplicate_group(
    t: &Theme,
    window: &Window,
    index: usize,
    group: &DuplicateGroup,
    admin: bool,
    cx: &mut Context<LibraryWindow>,
) -> Div {
    let mut head = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .pl(px(20.))
        .pr(px(16.))
        .py(px(12.))
        .bg(c(t.colors.well))
        // The corners of the card inside its line: the card clips to a rectangle.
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

/// A book to keep in the merge sheet (`.keep`).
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
                        // A long label wraps inside the card.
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

/// A check of the list (`.ck`): its name and `shown`, the count of
/// [`view::HealthState::check_count`]. A check without findings (`count` 0) is in `ink-2`.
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
        // A label of a translation can wrap: the row grows and keeps its padding
        // ("ஒரே ஆசிரியர், இரண்டு எழுத்துக்கூட்டல்கள்"). One line is 32 px high.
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

/// The old value of a change of a fix (`s.old` of `HealthFixCase.dc.html` and
/// `HealthOneName.dc.html`): the text and its line in `ink-2`.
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

/// A sheet (`.sheet`) on its scrim (`.scrim`), at the top of the window: its head, its
/// body that scrolls, and its foot. A click on the scrim closes it.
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
