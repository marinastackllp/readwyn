//! The import from calibre: the sheet "Import from calibre" (`Import.dc.html`,
//! `ImportIntoLibrary.dc.html` for a library that has books, and `ImportSandbox.dc.html`
//! for the App Sandbox build, where the user picks the folder first), and the watch of the
//! jobs that runs while an import runs (`ImportProgress.dc.html`). The backend scans the
//! folder, compares its books with a library that has books, and runs the import as a job;
//! the window shows what the job says.

use std::ops::Range;

use gpui::{ElementId, ScrollStrategy, UniformListScrollHandle, uniform_list};
use ryn_api::{BookId, Job, JobId, LibraryId};
use ryn_view::import::{CompareRequest, ImportForm, ImportRow, JobsFound, ScanApplied};
use ryn_view::library;

use crate::window::prelude::*;

pub const IMPORT_CONTEXT: &str = "ImportSheet";

const SHEET_WIDTH: f32 = 600.0;
/// The space above the sheet (`.scrim` padding).
const SHEET_TOP: f32 = 52.0;
/// How long the live status says that the window shows the library of a started import.
const IMPORT_SAID_FOR: std::time::Duration = std::time::Duration::from_secs(5);
/// The height of an item of the list of books (`.books .bk` and `.books .hd`).
const BOOK_ROW_HEIGHT: f32 = 50.0;
/// The items that the list of books shows without a scroll: its `max-height` of 350 px.
const BOOK_ROWS_SHOWN: usize = 7;

/// What comes over from calibre (`.keep`), in the order of the board: left column first.
/// In a library that has books, the books get new IDs (`new_ids`), so the identifiers come
/// over without the book IDs (`ImportIntoLibrary.dc.html`).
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
    /// The sheet takes the keyboard focus once it knows whether "Import into" is a choice:
    /// on the chosen choice of "Import into", else on the name of the new library. A focus
    /// on the name field inside the choice makes Orca say "Import into panel. selected"
    /// without the choice (`docs/ui/accessibility.md`, "The robots").
    focus_now: bool,
    /// The choices of "Import into": one tab stop, on the chosen choice. The arrow keys
    /// choose the next or the previous one.
    choice_focus: FocusHandle,
    /// The name that the last scan gave the new library, if it changed the name: the
    /// status of the scan says it. The name changed in silence.
    renamed: Option<String>,
    /// The scroll of the list of books.
    books: UniformListScrollHandle,
}

/// An item of the list of books: a book of [`ImportForm::rows`], or the heading of the
/// books that the library has.
enum BookItem {
    Book(ImportRow),
    Have { library: String, count: usize },
}

/// The items of the list of books: the books that the library does not have, the heading,
/// then the books that it has.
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
    /// Opens the sheet on the calibre library at `source`, or at the default location.
    /// In the App Sandbox without a source, the sheet waits for the user to pick the
    /// folder. "Import from calibre…" opens it from the menu of the arrow of "Add books" in
    /// the toolbar of the library, the library switcher, Settings › Libraries, the welcome
    /// page, and the menu File.
    pub(crate) fn open_import(&mut self, source: Option<PathBuf>, cx: &mut Context<Self>) {
        if !self.state.is_admin() {
            return;
        }
        self.desk.menu = None;
        // A name that no library has (`docs/features.md`, row 9).
        let proposed = ryn_view::import::free_library_name(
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
            // "Import" is off while the name is the name of another library.
            InputEvent::Changed(_) => cx.notify(),
        })
        .detach();
        let form = ryn_view::import::actions::import_form(self.backend.as_ref());
        let scan_now = form.scans_at_open(source.as_deref());
        self.import = Some(ImportSheet {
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
        let Some(sheet) = &mut self.import else {
            return;
        };
        sheet.form.begin_scan(source.clone());
        let asked = source.clone();
        self.call(
            None,
            cx,
            move |backend| ryn_view::import::actions::scan_import(backend, source),
            move |view, scan, cx| {
                let Some(sheet) = &mut view.import else {
                    return;
                };
                match sheet.form.apply_scan(scan, asked.as_deref()) {
                    ScanApplied::Stale => return,
                    ScanApplied::Found { library_name } => {
                        let name = ryn_view::import::free_library_name(
                            &library_name,
                            &view.state.library.libraries,
                        );
                        let before = sheet.name.read(cx).text();
                        sheet.renamed = (before != name).then(|| name.clone());
                        sheet.name.update(cx, |input, cx| input.set_text(&name, cx));
                        // The new books of the scan are compared with the chosen library.
                        view.compare_import_books(cx);
                    }
                    ScanApplied::Failed => {}
                }
                cx.notify();
            },
        );
    }

    /// Loads the libraries of "Import into" with their numbers of books.
    fn count_import_libraries(&mut self, cx: &mut Context<Self>) {
        let libraries = self.state.import_libraries_request();
        self.call(
            None,
            cx,
            move |backend| ryn_view::import::actions::count_libraries(backend, libraries),
            |view, libraries, cx| {
                if let Some(sheet) = &mut view.import {
                    sheet.form.apply_libraries(libraries);
                    view.compare_import_books(cx);
                    cx.notify();
                }
            },
        );
    }

    /// Compares the books of the scan with the library of the import, if the sheet lists
    /// the books (`ImportIntoLibrary.dc.html`).
    fn compare_import_books(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.import else {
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
            cx,
            move |backend| ryn_view::import::actions::compare_books(backend, request),
            move |view, reply, cx| {
                if let Some(sheet) = &mut view.import
                    && sheet.form.apply_compare(asked, reply)
                {
                    sheet.books.scroll_to_item(0, ScrollStrategy::Top);
                    cx.notify();
                }
            },
        );
    }

    /// "Choose…": the folder chooser of the system opens at the default calibre library
    /// location, and the user selects another calibre library folder.
    pub(crate) fn choose_import_folder(&mut self, cx: &mut Context<Self>) {
        if let Some(sheet) = &mut self.import {
            sheet.form.left_for_chooser = true;
            cx.notify();
        }
        let default = ryn_view::import::actions::default_calibre_library(self.backend.as_ref());
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(ryn_text::text!("import-choose-prompt").into()),
            directory: default.is_dir().then_some(default),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut folders))) = paths.await else {
                return;
            };
            let Some(folder) = folders.pop() else { return };
            let _ = this.update(cx, |view, cx| {
                // In the App Sandbox, the app keeps access to the folder that the user
                // selected.
                let remember = folder.clone();
                view.call(
                    None,
                    cx,
                    move |backend| {
                        ryn_view::import::actions::choose_import_folder(backend, &remember)
                    },
                    |_, (), _| {},
                );
                if view.import.is_some() {
                    view.scan_import(Some(folder), cx);
                } else {
                    view.open_import(Some(folder), cx);
                }
            });
        })
        .detach();
    }

    pub(crate) fn close_import(&mut self, cx: &mut Context<Self>) {
        if self.import.take().is_some() {
            self.focus.focus_window = true;
            cx.notify();
        }
    }

    /// "Import into": `None` for a new library.
    fn set_import_into(&mut self, into: Option<LibraryId>, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.import else {
            return;
        };
        if sheet.form.into == into {
            return;
        }
        if let Some(request) = sheet.form.choose_library(into) {
            self.send_import_compare(request, cx);
        }
        cx.notify();
    }

    /// A click on a book of the list ticks or clears it.
    fn toggle_import_book(&mut self, book: BookId, cx: &mut Context<Self>) {
        if let Some(sheet) = &mut self.import {
            sheet.form.toggle(book);
            cx.notify();
        }
    }

    fn start_import(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &self.import else {
            return;
        };
        let typed = sheet.name.read(cx).text();
        if !sheet.form.can_start(&typed, &self.state.library.libraries) {
            return;
        }
        let Some(request) = sheet.form.start_request(&typed) else {
            return;
        };
        self.call(
            Some(ryn_text::text!("import-starting")),
            cx,
            move |backend| ryn_view::import::actions::start_import(backend, request),
            |view, job: Job, cx| {
                view.import = None;
                view.focus.focus_window = true;
                // The import sheet can open over a sheet of the library that shows (from the
                // menu File, or from Settings). Over the library of the import, "Delete
                // shelf" or "Save" of that sheet would act on the wrong library.
                if view.library().as_ref() != Some(&job.library) {
                    view.close_library_sheets(cx);
                }
                let mut switched = None;
                view.nav(|s| switched = s.apply_import_started(job));
                if let Some(words) = switched {
                    view.say_import_library(words, cx);
                }
                view.reload_libraries(cx);
                view.watches._jobs_watch = view.watch_jobs(cx);
            },
        );
    }

    /// A live status of the window says `words` for a few seconds: the import started, and
    /// the window shows the library that the books go into (`docs/ui/accessibility.md`, "The
    /// robots"). The status goes after the pause, so a later import that switches the
    /// library is a new status, which a screen reader says.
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

    /// "Stop import": the import stops after the current book.
    pub(crate) fn stop_job(&mut self, job: JobId, cx: &mut Context<Self>) {
        self.call(
            None,
            cx,
            move |backend| ryn_view::import::actions::stop_job(backend, job),
            |_, (), _| {},
        );
    }

    /// Checks the jobs at the wait of [`ryn_view::import::jobs_wait`]. While the app is
    /// hidden, the check waits; when the app shows again, it runs at once
    /// (`crate::presence`).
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

    /// Takes what the jobs watch or a quit (`window::quit`) found. A finished import shows
    /// its toast and the libraries load again; while books arrive, the library loads its
    /// books again. Returns true while an import runs.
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
        self.covers_jobs_finished(applied.covers_finished, cx);
        self.details_jobs_finished(applied.details_finished, cx);
        if applied.changed {
            cx.notify();
        }
        applied.running
    }

    /// The sheet "Import from calibre" over the window (`.scrim` and `.sheet`).
    pub(crate) fn render_import(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        // The first focus waits for the libraries of "Import into", which decide whether
        // "Import into" is a choice, and for the answer of the scan, which
        // gives the time that the dialog says (`ImportForm::takes_first_focus`).
        if let Some(sheet) = &mut self.import
            && sheet.focus_now
            && sheet.form.takes_first_focus()
        {
            sheet.focus_now = false;
            // In the App Sandbox the sheet waits for a folder, and "Import into" is not
            // there yet: the sheet itself takes the focus. With one target, the name of the
            // new library takes it: there is no choice to make.
            if sheet.form.waits_for_folder() {
                window.focus(&sheet.focus);
            } else if sheet.form.offers_a_choice() {
                window.focus(&sheet.choice_focus);
            } else {
                window.focus(&sheet.name.focus_handle(cx));
            }
        }
        let sheet = self.import.as_ref()?;
        let colors = &t.colors;
        // The dialog says its title and its line as its name and its description, and the
        // head is not read again. Otherwise Orca reads the whole sheet as one run when it
        // opens (`docs/ui/accessibility.md`, "The robots").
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
        // What comes over and the notice under it are one text for a screen reader, in
        // sentences: "What comes over: Book files and covers, …, MOBI and AZW3 converted to
        // EPUB 3. The time shows after you choose the library. You can keep using …". Orca
        // reads the loose texts of a dialog when it opens: as loose texts, the items and
        // the notice are one run without a pause or a lead-in (`docs/ui/accessibility.md`,
        // "The robots"). The notice itself is hidden.
        let spoken = ryn_text::text!(
            "import-sheet-spoken",
            keeps = ryn_view::import::keeps_spoken(&list),
            time = title.as_str(),
            using = text
        );
        // After the folder chooser, the list is no text of the dialog: Orca presented the
        // dialog again when the window was active again, and said the whole list before the
        // focused control (`ImportForm::left_for_chooser`).
        let keeps_a11y = if sheet.form.left_for_chooser {
            gpui::A11y::hidden()
        } else {
            gpui::A11y::labeled(gpui::Role::Label, spoken).plain()
        };
        // `.keep`: two columns of the same width with a 20 px gap, and 6 px between the rows.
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
                        // A longer item wraps inside its column.
                        .child(div().flex_1().min_w_0().child(*keep)),
                );
            }
            if pair.len() == 1 {
                // The last row of an odd list keeps its item in the first column.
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
        // Until the first focus, the dialog is no tab trap. Otherwise the trap gives the
        // focus to the name field in the first frame, before the scan answers, and Orca
        // says the dialog without the time.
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
            // The path is one unit in the note: a line does not break between "~" and
            // "/" (`ryn_api::text_units::unbroken`).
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
                    // The folder is no tab stop: the button says it
                    // (`docs/ui/accessibility.md`, "The robots").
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
        let was = div()
            .mt(px(6.))
            .flex()
            .items_center()
            .gap(px(6.))
            .text_size(px(12.))
            .line_height(px(16.));
        let was = if sheet.form.scanning.is_some() {
            Some(
                was.text_color(c(colors.ink_2))
                    .child(ryn_text::text!("import-reading")),
            )
        } else if let Some(error) = &sheet.form.error {
            Some(
                was.text_color(c(colors.negative))
                    .child(icon(Icon::Alert, 12., c(colors.negative)))
                    .child(error.clone()),
            )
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
        // A screen reader hears the end of the scan: what it found, and in which folder.
        // The line shows no folder, and nothing else says it (`docs/ui/accessibility.md`, "The
        // robots"). Each line is a node of its own, so each is spoken as it shows; the text
        // in it is not spoken again.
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
                // A new folder can give the new library another name: the status says it,
                // so that the name does not change in silence (`docs/ui/accessibility.md`,
                // "The robots").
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
        // The line "Reading the library…" is not live: it shows with the sheet, and as a
        // live line Orca says it before the name of the dialog (`docs/ui/accessibility.md`,
        // "The robots"). The end of the scan is live, and says what the scan found.
        let live = if sheet.form.scanning.is_some() {
            gpui::Live::Off
        } else {
            gpui::Live::Polite
        };
        // The status says the line, and the line is hidden from a screen reader: the
        // dialog read it again, so "Found 8 books, 43 KB" was said twice.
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
            // One target, a new library: the row is drawn as the choice of the board, and
            // is a group named "Import into a new library" around the field of the name,
            // not a radio group of one radio button (`docs/ui/accessibility.md`, "The
            // robots").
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
        // A new library, or a library of the server.
        let choices = sheet.form.libraries.len() + 1;
        // The choices are a radio group "Import into": a screen reader hears each choice
        // and which is on. The group is one tab stop, on the chosen choice, and the arrow
        // keys choose the next or the previous one (`docs/ui/accessibility.md`, "The rules
        // that the robots showed"). The row of a new library holds its name field, which
        // Tab reaches after the row. Each choice says its place in its description: Orca 46
        // says the place of a radio button only on Where Am I (`docs/ui/accessibility.md`,
        // "The known speech of Orca").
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
                    let Some(sheet) = &this.import else {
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
        // Each library of the server, the current library first, with its books.
        for (index, (library, books)) in sheet.form.libraries.iter().enumerate() {
            let on = sheet.form.into.as_ref() == Some(&library.id);
            let line = if *books == 0 {
                ryn_text::text!("import-empty").to_owned()
            } else {
                ryn_view::format::books_text((*books).into())
            };
            // The choice says its library and its books: "Travel, empty", "Home, 412 books".
            let spoken = if *books == 0 {
                ryn_text::text!("import-into-empty-spoken", name = library.name.as_str())
            } else {
                ryn_text::text!(
                    "import-into-library-spoken",
                    name = library.name.as_str(),
                    books = line.as_str()
                )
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
                        // The rest of the row: a width from its text alone can stay at
                        // the width of one letter (docs/ui/gpui.md, "Known traps of GPUI").
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(library.name.clone())
                            .child(ui::sm(t).child(line)),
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

    /// The form of the open sheet "Import from calibre", for a test: the test backend has
    /// no library to offer.
    pub fn import_form_mut(&mut self) -> Option<&mut ImportForm> {
        self.import.as_mut().map(|s| &mut s.form)
    }

    /// The field "Books" of a library that has books (`ImportIntoLibrary.dc.html`): the
    /// books that the library does not have first, highlighted and ticked, then the books
    /// that it has, under their heading, not ticked. A click on a book ticks or clears it.
    fn import_books(&self, t: &Theme, sheet: &ImportSheet, cx: &mut Context<Self>) -> Div {
        let colors = &t.colors;
        let library = sheet.form.into_name().unwrap_or_default().to_owned();
        let books = field(t, ryn_text::text!("import-field-books"), false);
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
                let Some(sheet) = &view.import else {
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

/// An item of the list of books (`.books .bk` and `.books .hd`): 50 px high.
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
                // The row is a check box for a screen reader: its title, its authors, and its
                // tick. The drawn check and the texts are hidden from it.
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

/// A field of the sheet (`.fld`) with its label (`.lbl`). With `named`, the control under
/// the label says it as its name, and the label is hidden from a screen reader.
fn field(t: &Theme, label: &str, named: bool) -> Div {
    let label = ui::lbl(t, label, false);
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .child(if named { label.a11y_hidden() } else { label })
}

/// A choice of "Import into" (`.opt`): the radio, then its text. The row is the radio
/// button for a screen reader: the drawn radio is hidden from it.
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
