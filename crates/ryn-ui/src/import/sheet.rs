use std::ops::Range;

use gpui::{ElementId, ScrollStrategy, UniformListScrollHandle, uniform_list};
use ryn_api::{ApiResult, BookId, ImportInto, Job, JobId, LibraryId};
use ryn_view::import::{CompareRequest, ImportForm, ImportRow, JobsFound, ScanApplied};
use ryn_view::library;

use crate::window::prelude::*;

pub const IMPORT_CONTEXT: &str = "ImportSheet";

const SHEET_WIDTH: f32 = 600.0;
const SHEET_TOP: f32 = 52.0;
const IMPORT_SAID_FOR: std::time::Duration = std::time::Duration::from_secs(5);
const BOOK_ROW_HEIGHT: f32 = 50.0;
const BOOK_ROWS_SHOWN: usize = 7;

fn keep_list(new_ids: bool) -> [&'static str; 7] {
    [
        ryn_text::text!("import-keep-details"),
        ryn_text::text!("import-keep-files"),
        if new_ids {
            ryn_text::text!("import-keep-identifiers")
        } else {
            ryn_text::text!("import-keep-ids")
        },
        ryn_text::text!("import-keep-ratings"),
        ryn_text::text!("import-keep-kobo"),
        ryn_text::text!("import-keep-goodreads"),
        ryn_text::text!("import-keep-converted"),
    ]
}

pub(crate) struct ImportSheet {
    form: ImportForm,
    name: Entity<TextInput>,
    focus: FocusHandle,
    /// A focus on the name field inside the choice makes Orca say "Import into panel. selected"
    /// without the choice.
    focus_now: bool,
    choice_focus: FocusHandle,
    renamed: Option<String>,
    books: UniformListScrollHandle,
}

enum BookItem {
    Book(ImportRow),
    Have { library: String, count: usize },
}

fn book_items(form: &ImportForm) -> Vec<BookItem> {
    let rows = form.rows();
    let have = rows.iter().filter(|r| r.have).count();
    let library = form.into_name().unwrap_or_default().to_owned();
    let mut items = Vec::with_capacity(rows.len() + 1);
    let mut heading = Some(BookItem::Have {
        library,
        count: have,
    });
    for row in rows {
        if row.have
            && let Some(heading) = heading.take()
        {
            items.push(heading);
        }
        items.push(BookItem::Book(row));
    }
    items
}

impl LibraryWindow {
    pub(crate) fn open_import(&mut self, source: Option<PathBuf>, cx: &mut Context<Self>) {
        if !self.state.is_admin() {
            return;
        }
        self.desk.menu = None;
        if self.imports.books.as_ref().is_some_and(|s| s.form.starting) {
            cx.notify();
            return;
        }
        let mut form = ryn_view::import::actions::import_form(self.backend.as_ref());
        let proposed = form.propose_name(
            ImportForm::default_library_name(),
            &self.state.library.libraries,
        );
        let name = cx.new(|cx| {
            let mut input = TextInput::new(ryn_text::text!("import-name-placeholder"), cx).bare();
            input.set_text(&proposed, cx);
            input
        });
        cx.subscribe(&name, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Submitted(_) => this.start_import(cx),
            InputEvent::Changed(_) => cx.notify(),
        })
        .detach();
        let scan_now = form.scans_at_open(source.as_deref());
        self.imports.books = Some(ImportSheet {
            form,
            name,
            focus: cx.focus_handle(),
            focus_now: true,
            choice_focus: cx.focus_handle(),
            renamed: None,
            books: UniformListScrollHandle::new(),
        });
        if scan_now {
            self.scan_import(source, cx);
        }
        self.count_import_libraries(cx);
        cx.notify();
    }

    fn scan_import(&mut self, source: Option<PathBuf>, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.imports.books else {
            return;
        };
        sheet.form.begin_scan(source.clone());
        let asked = source.clone();
        self.call(
            None,
            |reason| ryn_text::text!("import-library-not-read", reason = reason),
            cx,
            move |backend| ryn_view::import::actions::scan_import(backend, source),
            move |view, scan, cx| {
                let Some(sheet) = &mut view.imports.books else {
                    return;
                };
                match sheet.form.apply_scan(scan, asked.as_deref()) {
                    ScanApplied::Stale => return,
                    ScanApplied::Found { library_name } => {
                        sheet.renamed = sheet.form.name_after_scan(
                            &sheet.name.read(cx).text(),
                            &library_name,
                            &view.state.library.libraries,
                        );
                        if let Some(name) = &sheet.renamed {
                            sheet.name.update(cx, |input, cx| input.set_text(name, cx));
                        }
                        view.compare_import_books(cx);
                    }
                    ScanApplied::Failed => {}
                }
                cx.notify();
            },
        );
    }

    fn count_import_libraries(&mut self, cx: &mut Context<Self>) {
        let libraries = self.state.import_libraries_request();
        self.call(
            None,
            |reason| ryn_text::text!("library-libraries-not-loaded", reason = reason),
            cx,
            move |backend| ryn_view::import::actions::count_libraries(backend, libraries),
            |view, libraries, cx| {
                if let Some(sheet) = &mut view.imports.books {
                    sheet.form.apply_libraries(libraries);
                    view.compare_import_books(cx);
                    cx.notify();
                }
            },
        );
    }

    fn compare_import_books(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.imports.books else {
            return;
        };
        if let Some(request) = sheet.form.compare_request() {
            self.send_import_compare(request, cx);
        }
    }

    fn send_import_compare(&mut self, request: CompareRequest, cx: &mut Context<Self>) {
        let asked = request.asked;
        self.call(
            None,
            |reason| ryn_text::text!("import-not-compared", reason = reason),
            cx,
            move |backend| ryn_view::import::actions::compare_books(backend, request),
            move |view, reply, cx| {
                if let Some(sheet) = &mut view.imports.books
                    && sheet.form.apply_compare(asked, reply)
                {
                    sheet.books.scroll_to_item(0, ScrollStrategy::Top);
                    cx.notify();
                }
            },
        );
    }

    pub(crate) fn choose_import_folder(&mut self, cx: &mut Context<Self>) {
        if let Some(sheet) = &mut self.imports.books {
            sheet.form.left_for_chooser = true;
            cx.notify();
        }
        let backend = self.backend.clone();
        let default = move || {
            vec![ryn_view::import::actions::default_calibre_library(
                backend.as_ref(),
            )]
        };
        crate::start_folder::in_first_folder(default, cx, Self::choose_import_folder_in);
    }

    fn choose_import_folder_in(&mut self, default: Option<PathBuf>, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(ryn_text::text!("import-choose-prompt").into()),
            directory: default,
        });
        self.when_chosen(paths, cx, |view, mut folders, cx| {
            let Some(folder) = folders.pop() else { return };
            let remember = folder.clone();
            view.store_change(
                Step::quiet("import-folder", Place::App, &remember),
                |reason| ryn_text::text!("sync-folder-access-not-saved", reason = reason),
                cx,
                Touched::folder_access(),
                move |backend| ryn_view::import::actions::choose_import_folder(backend, &remember),
                |_, (), _| {},
            );
            if view.imports.books.is_some() {
                view.scan_import(Some(folder), cx);
            } else {
                view.open_import(Some(folder), cx);
            }
        });
    }

    pub(crate) fn close_import(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = self.imports.books.take() else {
            return;
        };
        if sheet.form.starting {
            let starting = ryn_text::text!("import-starting");
            self.state
                .notices
                .busy
                .take_if(|busy| busy.as_str() == starting);
        }
        self.focus.focus_window = true;
        cx.notify();
    }

    fn set_import_into(&mut self, into: Option<LibraryId>, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.imports.books else {
            return;
        };
        if sheet.form.into == into && sheet.form.compare_error.is_none() {
            return;
        }
        if let Some(request) = sheet.form.choose_library(into) {
            self.send_import_compare(request, cx);
        }
        cx.notify();
    }

    fn toggle_import_book(&mut self, book: BookId, cx: &mut Context<Self>) {
        if let Some(sheet) = &mut self.imports.books {
            sheet.form.toggle(book);
            cx.notify();
        }
    }

    fn start_import(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &self.imports.books else {
            return;
        };
        let typed = sheet.name.read(cx).text();
        if !sheet.form.can_start(&typed, &self.state.library.libraries) {
            return;
        }
        let Some(request) = sheet.form.start_request(&typed) else {
            return;
        };
        let stays = matches!(&request.into, ImportInto::Library(library)
            if !self.state.is_other_library(library));
        if !stays && self.asks_before_switch(cx) {
            return;
        }
        let Some(sheet) = &mut self.imports.books else {
            return;
        };
        sheet.form.starting = true;
        let started = sheet.name.entity_id();
        let target = self.state.server.connection.target.clone();
        let held = match &request.into {
            ImportInto::Library(library) => self.held_before_add(library, cx),
            _ => Default::default(),
        };
        self.call_result(
            Some(Step::of(
                ryn_text::text!("import-starting"),
                self.state.place_of_computer(),
                started.as_u64(),
            )),
            cx,
            move |backend| {
                held.run_then(backend, |backend| {
                    ryn_view::import::actions::start_import(backend, request)
                })
            },
            move |view, reply: ApiResult<Job>, cx| {
                let sheet = view.imports.books.as_mut();
                let Some(sheet) = sheet.filter(|s| s.name.entity_id() == started) else {
                    // The ID of the job can be the ID of another job on another device.
                    if let Ok(job) = reply
                        && view.state.server.connection.target == target
                    {
                        view.stop_cancelled_import(job, cx);
                    }
                    return;
                };
                let job = match reply {
                    Ok(job) => job,
                    Err(error) => {
                        sheet.form.starting = false;
                        view.state.notices.failure(error, |reason| {
                            ryn_text::text!("import-not-started", reason = reason)
                        });
                        return;
                    }
                };
                view.imports.books = None;
                view.focus.focus_window = true;
                // The import can start over a sheet of the library that shows. Over the new
                // library, "Delete shelf" or "Save" of that sheet would act on the wrong library.
                if view.library().as_ref() != Some(&job.library) {
                    view.close_library_sheets(cx);
                }
                let mut switched = None;
                view.nav(cx, |s| switched = s.apply_import_started(job));
                view.follow_search(cx);
                if let Some(words) = switched {
                    view.say_import_library(words, cx);
                }
                view.reload_libraries(cx);
                view.watches._jobs_watch = view.watch_jobs(cx);
            },
        );
    }

    fn stop_cancelled_import(&mut self, job: Job, cx: &mut Context<Self>) {
        let id = job.id;
        self.state.list_import(job);
        self.stop_job(id, cx);
        self.reload_libraries(cx);
        self.watches._jobs_watch = self.watch_jobs(cx);
    }

    /// The status goes after the pause, so that a screen reader says the same words again at a
    /// later import.
    fn say_import_library(&mut self, words: &'static str, cx: &mut Context<Self>) {
        self.desk.announcement = Some(words);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(IMPORT_SAID_FOR).await;
            let _ = this.update(cx, |view, cx| {
                if view.desk.announcement == Some(words) {
                    view.desk.announcement = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn stop_job(&mut self, job: JobId, cx: &mut Context<Self>) {
        self.call(
            None,
            |reason| ryn_text::text!("import-not-stopped", reason = reason),
            cx,
            move |backend| ryn_view::import::actions::stop_job(backend, job),
            |_, (), _| {},
        );
    }

    pub(crate) fn watch_jobs(&self, cx: &mut Context<Self>) -> Task<()> {
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let mut tick: u32 = 0;
            loop {
                crate::presence::shown(cx).await;
                let Ok(request) = this.update(cx, |view, _| view.state.jobs_request()) else {
                    break;
                };
                let backend = backend.clone();
                let found: JobsFound = cx
                    .background_executor()
                    .spawn(async move {
                        ryn_view::import::actions::poll_jobs(backend.as_ref(), request)
                    })
                    .await;
                let refresh = ryn_view::import::jobs_refresh_at(tick);
                let Ok(running) = this.update(cx, |view, cx| view.jobs_found(found, refresh, cx))
                else {
                    break;
                };
                tick = tick.wrapping_add(1);
                let wait = ryn_view::import::jobs_wait(running);
                cx.background_executor().timer(wait).await;
            }
        })
    }

    pub(crate) fn jobs_found(
        &mut self,
        found: JobsFound,
        refresh: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let applied = self.state.apply_jobs_found(found, refresh);
        if applied.toast {
            self.message_shown(cx);
        }
        if applied.reload_libraries {
            self.reload_libraries(cx);
        } else if applied.refresh {
            self.refresh(cx);
        }
        if !applied.imports_seen.is_empty() {
            crate::background::run(
                &self.backend,
                cx,
                move |backend| {
                    ryn_view::import::actions::note_seen_imports(backend, &applied.imports_seen)
                },
                |_, _, _| {},
            )
            .detach();
        }
        self.covers_jobs_finished(applied.covers_finished, cx);
        self.details_jobs_finished(applied.details_finished, cx);
        if applied.changed {
            cx.notify();
        }
        applied.running
    }

    pub(crate) fn render_import(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if let Some(sheet) = &mut self.imports.books
            && sheet.focus_now
            && sheet.form.takes_first_focus()
        {
            sheet.focus_now = false;
            if sheet.form.waits_for_folder() {
                window.focus(&sheet.focus);
            } else if sheet.form.offers_a_choice() {
                window.focus(&sheet.choice_focus);
            } else {
                window.focus(&sheet.name.focus_handle(cx));
            }
        }
        let sheet = self.imports.books.as_ref()?;
        let colors = &t.colors;
        // The dialog says the title and the subtitle. If the head is not hidden, Orca reads the
        // whole sheet as one run when it opens.
        let head = sheet::head(
            t,
            ryn_text::text!("import-title"),
            ryn_text::text!("import-subtitle"),
        )
        .a11y_hidden();
        let source = self.import_source(t, sheet, cx);
        let into = self.import_into(t, sheet, window, cx);
        let books = sheet
            .form
            .lists_books()
            .then(|| self.import_books(t, sheet, cx));
        let list = keep_list(sheet.form.lists_books());
        let (taken, seconds) = sheet.form.taken();
        let (title, text) = match &sheet.form.scan {
            Some(scan) if scan.books > 0 && taken > 0 => (
                library::estimate_line(seconds),
                ryn_text::text!("import-keep-using"),
            ),
            _ => (
                ryn_text::text!("import-time-after-choose").to_owned(),
                ryn_text::text!("import-keep-using"),
            ),
        };
        // Orca reads the loose texts of a dialog as one run without a pause, so these texts are one
        // label in sentences.
        let spoken = ryn_text::text!(
            "import-sheet-spoken",
            keeps = ryn_view::import::keeps_spoken(&list),
            time = title.as_str(),
            using = text
        );
        // After the folder chooser, Orca presents the dialog again and would say the whole list
        // before the focused control.
        let keeps_a11y = if sheet.form.left_for_chooser {
            gpui::A11y::hidden()
        } else {
            gpui::A11y::labeled(gpui::Role::Label, spoken).plain()
        };
        let mut keeps = div().a11y(keeps_a11y).flex().flex_col().gap(px(6.));
        for (row, pair) in list.chunks(2).enumerate() {
            let mut line = div().a11y_hidden().flex().gap(px(20.));
            for (column, keep) in pair.iter().enumerate() {
                let at = row * 2 + column;
                line = line.child(
                    div()
                        .debug_selector(move || format!("import-keep {at}"))
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .text_size(px(13.))
                        .child(icon(Icon::Check, 13., c(colors.positive)))
                        .child(div().flex_1().min_w_0().child(*keep)),
                );
            }
            if pair.len() == 1 {
                line = line.child(div().flex_1().min_w_0());
            }
            keeps = keeps.child(line);
        }
        let notice = div()
            .a11y_hidden()
            .flex()
            .items_start()
            .gap(px(12.))
            .px(px(14.))
            .py(px(12.))
            .rounded(px(12.))
            .bg(c(colors.well))
            .border_1()
            .border_color(c(colors.line))
            .child(
                div()
                    .mt(px(1.))
                    .child(icon(Icon::Info, 16., c(colors.icon))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(title)
                    .child(ui::sm(t).child(text)),
            );
        let body = div()
            .id("import-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(20.))
            .py(px(20.))
            .px(px(24.))
            .child(field(t, ryn_text::text!("import-field-source"), false).child(source))
            .child(field(t, ryn_text::text!("import-field-into"), true).child(into))
            .children(books)
            .child(field(t, ryn_text::text!("import-field-keeps"), true).child(keeps))
            .child(notice);
        let typed = sheet.name.read(cx).text();
        let ready = sheet.form.can_start(&typed, &self.state.library.libraries);
        let foot = sheet::foot(t)
            .child(div().flex_1())
            .child(
                ui::button("import-cancel", Kind::Normal)
                    .label(ryn_text::text!("import-cancel"))
                    .build(t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_import(cx))),
            )
            .child(
                ui::button("import-start", Kind::Primary)
                    .label(sheet.form.start_label())
                    .disabled(!ready)
                    .build(t)
                    .debug_selector(|| "import-start".into())
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.start_import(cx))),
            );
        let viewport = window.viewport_size();
        let width = sheet::width(window, SHEET_WIDTH);
        let height = f32::from(viewport.height) - SHEET_TOP - 24.;
        // Until the first focus, the dialog is no tab trap: the trap would focus the name field in
        // the first frame, and Orca would say the dialog without the time.
        let dialog = if sheet.focus_now {
            sheet::waiting_panel(t, "import-sheet", || "import-sheet".into(), width)
        } else {
            sheet::panel(t, "import-sheet", || "import-sheet".into(), width)
        };
        let dialog = dialog
            .a11y(
                gpui::A11y::labeled(gpui::Role::Dialog, ryn_text::text!("import-title"))
                    .description(ryn_text::text!("import-subtitle"))
                    .modal(),
            )
            .max_h(px(height))
            .key_context(IMPORT_CONTEXT)
            .track_focus(&sheet.focus)
            .on_action(cx.listener(|this, _: &CloseDialog, _, cx| this.close_import(cx)))
            .type_style(&crate::theme::ty::BODY)
            .child(head)
            .child(body)
            .child(foot);
        Some(
            sheet::backdrop(t, "import-backdrop", SHEET_TOP)
                .child(dialog)
                .into_any_element(),
        )
    }

    fn import_source(&self, t: &Theme, sheet: &ImportSheet, cx: &mut Context<Self>) -> Div {
        let colors = &t.colors;
        if sheet.form.waits_for_folder() {
            let home = std::env::var_os("HOME").map(PathBuf::from);
            let default = ryn_api::text_units::unbroken(&home_relative(
                &sheet.form.default_source,
                home.as_deref(),
            ));
            return div()
                .flex()
                .items_center()
                .gap(px(14.))
                .px(px(16.))
                .py(px(14.))
                .rounded(px(12.))
                .bg(c(colors.well))
                .border_1()
                .border_dashed()
                .border_color(c(colors.ctrl_line))
                .child(icon(Icon::FolderThin, 22., c(colors.icon)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(ryn_text::text!("import-sandbox-choose"))
                        .child(ui::sm(t).child(ryn_text::text!(
                            "import-sandbox-note",
                            default = default.as_str()
                        ))),
                )
                .child(
                    ui::button("import-choose-sandbox", Kind::Primary)
                        .label(ryn_text::text!("import-sandbox-button"))
                        .build(t)
                        .flex_none()
                        .on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.choose_import_folder(cx)
                            }),
                        ),
                );
        }
        let path = sheet.form.source_path().display().to_string();
        let row = div()
            .flex()
            .gap(px(8.))
            .child(
                ui::inp(t, false, false)
                    .tnum()
                    .flex_1()
                    .min_w_0()
                    .child(icon(Icon::Folder, 14., c(colors.icon)))
                    .child(div().flex_1().min_w_0().truncate().child(path.clone())),
            )
            .child(
                ui::button("import-choose", Kind::Normal)
                    .label(ryn_text::text!("import-choose"))
                    .build(t)
                    .a11y(
                        gpui::A11y::labeled(
                            gpui::Role::Button,
                            ryn_text::text!("import-choose-name"),
                        )
                        .description(ryn_text::text!(
                            "import-choose-spoken",
                            folder = path.as_str()
                        )),
                    )
                    .flex_none()
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.choose_import_folder(cx)),
                    ),
            );
        let was = status_line();
        let was = if sheet.form.scanning.is_some() {
            Some(
                was.text_color(c(colors.ink_2))
                    .child(ryn_text::text!("import-reading")),
            )
        } else if let Some(error) = &sheet.form.error {
            Some(error_line(t, error))
        } else {
            sheet.form.scan.as_ref().map(|scan| {
                let ok = scan.books > 0;
                let ink = if ok { colors.positive } else { colors.ink_2 };
                was.debug_selector(|| "import-found".into())
                    .text_color(c(ink))
                    .when(ok, |d| d.child(icon(Icon::Check, 12., c(ink))))
                    .child(library::scan_line(scan))
            })
        };
        let said = if sheet.form.scanning.is_some() {
            Some(ryn_text::text!("import-reading").to_owned())
        } else if let Some(error) = &sheet.form.error {
            Some(error.clone())
        } else {
            sheet.form.scan.as_ref().map(|scan| {
                let found = ryn_text::text!(
                    "import-scan-spoken",
                    line = library::scan_line(scan),
                    folder = path.as_str()
                );
                match &sheet.renamed {
                    Some(name) => ryn_text::text!(
                        "import-scan-renamed-spoken",
                        found = found,
                        name = name.as_str()
                    ),
                    None => found,
                }
            })
        };
        // "Reading the library…" shows with the sheet: as a live line, Orca says it before the name
        // of the dialog.
        let live = if sheet.form.scanning.is_some() {
            gpui::Live::Off
        } else {
            gpui::Live::Polite
        };
        let was = was.map(|was| {
            let said = said.unwrap_or_default();
            div()
                .id(("import-said", crate::library::words_key(&said)))
                .a11y(gpui::A11y::new(gpui::Role::Status).label(said).live(live))
                .child(was.a11y_hidden())
        });
        div().flex().flex_col().child(row).children(was)
    }

    fn import_into(
        &self,
        t: &Theme,
        sheet: &ImportSheet,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let new = sheet.form.into_new_library();
        let name_focus = sheet.name.focus_handle(cx);
        let focused = name_focus.is_focused(window);
        if !sheet.form.offers_a_choice() {
            return div().flex().flex_col().child(
                option(t, "import-into-new", true)
                    .a11y(gpui::A11y::labeled(
                        gpui::Role::Group,
                        ryn_text::text!("import-into-new-spoken"),
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .a11y_hidden()
                                    .child(ryn_text::text!("import-new-library")),
                            )
                            .child(
                                ui::inp(t, false, focused)
                                    .mt(px(6.))
                                    .w(px(280.))
                                    .child(div().flex_1().min_w_0().child(sheet.name.clone())),
                            ),
                    ),
            );
        }
        let choices = sheet.form.libraries.len() + 1;
        // The description says the place too: Orca 46 says the place of a radio button only on
        // Where Am I.
        let place = |index: usize| {
            ryn_text::text!("import-into-place-spoken", index = index, count = choices)
        };
        let mut group = div()
            .flex()
            .flex_col()
            .a11y(gpui::A11y::labeled(
                gpui::Role::RadioGroup,
                ryn_text::text!("import-field-into"),
            ))
            .on_key_down(
                cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
                    if name_focus.is_focused(window) {
                        return;
                    }
                    let Some(sheet) = &this.imports.books else {
                        return;
                    };
                    let targets: Vec<Option<LibraryId>> = std::iter::once(None)
                        .chain(sheet.form.libraries.iter().map(|(l, _)| Some(l.id.clone())))
                        .collect();
                    if targets.len() < 2 {
                        return;
                    }
                    let at = targets
                        .iter()
                        .position(|t| *t == sheet.form.into)
                        .unwrap_or(0);
                    let Some(next) = ui::choice_move(event, at, targets.len()) else {
                        return;
                    };
                    let focus = sheet.choice_focus.clone();
                    this.set_import_into(targets[next].clone(), cx);
                    window.focus(&focus);
                    cx.stop_propagation();
                }),
            );
        group = group.child(ui::roving(
            option(t, "import-into-new", new)
                .a11y(
                    gpui::A11y::labeled(
                        gpui::Role::RadioButton,
                        ryn_text::text!("import-new-library"),
                    )
                    .toggled(new)
                    .position(1, choices)
                    .description(place(1)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(ryn_text::text!("import-new-library"))
                        .child(
                            ui::inp(t, false, focused)
                                .mt(px(6.))
                                .w(px(280.))
                                .child(div().flex_1().min_w_0().child(sheet.name.clone())),
                        ),
                )
                .on_click(
                    cx.listener(|this, _: &ClickEvent, _, cx| this.set_import_into(None, cx)),
                ),
            new,
            &sheet.choice_focus,
        ));
        for (index, (library, books)) in sheet.form.libraries.iter().enumerate() {
            let on = sheet.form.into.as_ref() == Some(&library.id);
            let (line, spoken) = match *books {
                None => (None, library.name.clone()),
                Some(0) => (
                    Some(ryn_text::text!("import-empty").to_owned()),
                    ryn_text::text!("import-into-empty-spoken", name = library.name.as_str()),
                ),
                Some(books) => {
                    let line = ryn_view::format::books_text(books.into());
                    let spoken = ryn_text::text!(
                        "import-into-library-spoken",
                        name = library.name.as_str(),
                        books = line.as_str()
                    );
                    (Some(line), spoken)
                }
            };
            let id = library.id.clone();
            group = group.child(ui::roving(
                option(t, ("import-into-library", index), on)
                    .debug_selector(move || format!("import-into-library {index}"))
                    .a11y(
                        gpui::A11y::labeled(gpui::Role::RadioButton, spoken)
                            .toggled(on)
                            .position(index + 2, choices)
                            .description(place(index + 2)),
                    )
                    .child(
                        // A width from the text alone can stay at the width of one letter.
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(library.name.clone())
                            .children(line.map(|line| ui::sm(t).child(line))),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.set_import_into(Some(id.clone()), cx)
                    })),
                on,
                &sheet.choice_focus,
            ));
        }
        group
    }

    pub fn import_form_mut(&mut self) -> Option<&mut ImportForm> {
        self.imports.books.as_mut().map(|s| &mut s.form)
    }

    fn import_books(&self, t: &Theme, sheet: &ImportSheet, cx: &mut Context<Self>) -> Div {
        let colors = &t.colors;
        let library = sheet.form.into_name().unwrap_or_default().to_owned();
        let books = field(t, ryn_text::text!("import-field-books"), false);
        if let Some(error) = &sheet.form.compare_error {
            return books.child(
                div()
                    .id("import-compare-error")
                    .a11y(
                        gpui::A11y::new(gpui::Role::Status)
                            .label(error.clone())
                            .live(gpui::Live::Polite),
                    )
                    .child(error_line(t, error).a11y_hidden()),
            );
        }
        if sheet.form.comparing() {
            return books.child(ui::sm(t).child(ryn_text::text!(
                "import-books-comparing",
                library = library.as_str()
            )));
        }
        let items = book_items(&sheet.form);
        let have = sheet.form.have_count();
        let new = items.len().saturating_sub(have + usize::from(have > 0));
        let mut note = ryn_text::text!("import-books-new", new = new, library = library.as_str());
        if have > 0 {
            note.push(' ');
            note.push_str(ryn_text::text!("import-books-have-note"));
        }
        let count = items.len();
        let shown = count.min(BOOK_ROWS_SHOWN) as f32;
        let list = uniform_list(
            "import-books",
            count,
            cx.processor(|view, range: Range<usize>, _, cx| {
                let t = theme::active(cx);
                let Some(sheet) = &view.imports.books else {
                    return Vec::new();
                };
                let mut items = book_items(&sheet.form);
                let end = range.end.min(items.len());
                let start = range.start.min(end);
                items
                    .drain(start..end)
                    .enumerate()
                    .map(|(at, item)| book_item(t, start + at, item, cx).into_any_element())
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(sheet.books.clone())
        .h(px(shown * BOOK_ROW_HEIGHT));
        books.child(ui::sm(t).child(note)).child(
            div()
                .debug_selector(|| "import-books".into())
                .mt(px(8.))
                .rounded(px(10.))
                .border_1()
                .border_color(c(colors.line))
                .overflow_hidden()
                .child(list),
        )
    }
}

fn book_item(
    t: &Theme,
    index: usize,
    item: BookItem,
    cx: &mut Context<LibraryWindow>,
) -> AnyElement {
    let colors = &t.colors;
    match item {
        BookItem::Have { library, count } => div()
            .debug_selector(|| "import-books-have".into())
            .h(px(BOOK_ROW_HEIGHT))
            .flex()
            .items_end()
            .px(px(12.))
            .pb(px(8.))
            .border_t_1()
            .border_color(c(colors.line))
            .font_weight(FontWeight(600.))
            .child(ui::sm(t).child(ryn_text::text!(
                "import-books-have",
                library = library.as_str(),
                count = count
            )))
            .into_any_element(),
        BookItem::Book(row) => {
            let book = row.id;
            div()
                .id(("import-book", index))
                .debug_selector(move || format!("import-book {index}"))
                .a11y(
                    gpui::A11y::labeled(gpui::Role::CheckBox, row.title.clone())
                        .description(row.authors.clone())
                        .toggled(row.ticked),
                )
                .h(px(BOOK_ROW_HEIGHT))
                .flex()
                .items_start()
                .gap(px(10.))
                .px(px(12.))
                .py(px(6.))
                .cursor_pointer()
                .when(!row.have, |d| d.bg(c(colors.accent_wash)))
                .child(div().mt(px(2.)).a11y_hidden().child(ui::check(
                    t,
                    if row.ticked {
                        ui::Check::On
                    } else {
                        ui::Check::Off
                    },
                )))
                .child(
                    div()
                        .a11y_hidden()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .font_weight(FontWeight(500.))
                                .child(row.title),
                        )
                        .child(ui::sm(t).truncate().child(row.authors)),
                )
                .on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.toggle_import_book(book, cx)
                    }),
                )
                .into_any_element()
        }
    }
}

fn field(t: &Theme, label: &str, named: bool) -> Div {
    let label = ui::lbl(t, label, false);
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .child(if named { label.a11y_hidden() } else { label })
}

fn status_line() -> Div {
    div()
        .mt(px(6.))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(12.))
        .line_height(px(16.))
}

fn error_line(t: &Theme, error: &str) -> Div {
    let ink = c(t.colors.negative);
    status_line()
        .text_color(ink)
        .child(icon(Icon::Alert, 12., ink))
        .child(div().flex_1().min_w_0().child(error.to_owned()))
}

fn option(t: &Theme, id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    sheet::option_shell(id).child(ui::radio(t, on).a11y_hidden())
}

fn home_relative(path: &std::path::Path, home: Option<&std::path::Path>) -> String {
    match home.map(|home| path.strip_prefix(home)) {
        Some(Ok(rest)) if rest.as_os_str().is_empty() => "~".to_owned(),
        Some(Ok(rest)) => format!("~/{}", rest.display()),
        _ => path.display().to_string(),
    }
}

#[cfg(test)]
#[path = "sheet_tests.rs"]
mod tests;
