use ryn_api::{Job, LibraryId, LibraryInfo, LibraryStats};

use super::*;

/// The narrowest English column is about 146 px, so English keeps its buttons beside the text.
const TEXT_MIN: f32 = 128.0;

#[derive(Debug, Clone)]
pub struct DraggedLibrary {
    pub id: LibraryId,
    pub name: String,
}

struct LibraryLine {
    index: usize,
    library: LibraryInfo,
    open_now: bool,
    stats: LibraryStats,
    unread: Option<String>,
    job: Option<Job>,
    editing: bool,
    pending: bool,
    row_spoken: String,
}

struct LibraryGhost(String);

impl Render for LibraryGhost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme::active(cx);
        div()
            .px(px(12.))
            .py(px(6.))
            .rounded(px(8.))
            .bg(c(t.colors.panel))
            .shadow(theme::shadows(t.shadow.pop))
            .text_color(c(t.colors.ink))
            .text_size(px(13.5))
            .child(self.0.clone())
    }
}

impl SettingsWindow {
    pub(super) fn render_libraries(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Rows {
        let now = ryn_api::Timestamp::now();
        let current = shared::hub(cx).read(cx).current_library.clone();
        let mut rows = Rows::new(self.one_column);
        let mut libraries = list(t);
        for index in 0..self.state.libraries.len() {
            libraries =
                libraries.child(self.library_row(t, index, current.as_ref(), now, window, cx));
        }
        if self.state.editing == Some(Editing::NewLibrary) {
            libraries = libraries.child(self.new_library_row(t, window, cx));
        }
        let buttons = self.library_buttons(t, cx);
        let place = state::libraries_place(&self.state.connection);
        rows.add(
            t,
            ryn_text::text!("settings-libraries-libraries"),
            Some(place),
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .when(
                    !self.state.libraries.is_empty() || self.state.editing.is_some(),
                    |d| d.child(libraries),
                )
                .children(self.state.unread_libraries.iter().map(|message| {
                    ui::sm(t)
                        .debug_selector(|| "unread-library".to_owned())
                        .text_color(c(t.colors.negative))
                        .child(message.clone())
                }))
                .child(buttons),
        );
        rows.add(
            t,
            ryn_text::text!("settings-libraries-storage"),
            None,
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(ryn_text::text!(
                    "settings-libraries-app-keeps-every-change-log"
                ))
                .child(ui::sm(t).child(ryn_text::text!(
                    "settings-libraries-compact-deletes-removed-books"
                ))),
        );
        if let Some(mut group) = self.command_line_group(t, cx) {
            if let Some(folders) = self.command_line_folders(t, cx) {
                group = group.child(folders.mt(px(6.)));
            }
            let label = ryn_text::text!("settings-libraries-command-line");
            rows.add(t, label, None, group);
        }
        rows
    }

    fn library_line(
        &self,
        index: usize,
        library: LibraryInfo,
        open_now: bool,
        now: ryn_api::Timestamp,
    ) -> LibraryLine {
        let stats = self
            .state
            .stats
            .get(&library.id)
            .cloned()
            .unwrap_or_default();
        let job = state::running_compaction(&self.state.jobs, &library.id).cloned();
        let editing = self.state.editing == Some(Editing::Library(library.id.clone()));
        let pending = library.id == state::pending_library_id();
        let unread = self.state.stats_unread.get(&library.id).cloned();
        let row_spoken = unread.clone().unwrap_or_else(|| {
            state::library_lines_spoken(open_now, &stats, job.as_ref().map(|job| job.percent), now)
        });
        LibraryLine {
            index,
            library,
            open_now,
            stats,
            unread,
            job,
            editing,
            pending,
            row_spoken,
        }
    }

    fn library_row(
        &self,
        t: &Theme,
        index: usize,
        current: Option<&LibraryId>,
        now: ryn_api::Timestamp,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let remote = self.state.connection.shows_another_mac();
        let count = self.state.libraries.len();
        let library = self.state.libraries[index].clone();
        let open_now = current == Some(&library.id);
        let line = self.library_line(index, library, open_now, now);
        let (library, editing) = (&line.library, line.editing);
        let logo = if line.open_now {
            tile(t.colors.accent, t.colors.on_accent).child(icon(
                Icon::Mark,
                18.,
                c(t.colors.on_accent),
            ))
        } else {
            tile(t.colors.well, t.colors.ink_2).child(ryn_view::state::initials(&library.name))
        };
        let text = self.library_text(t, &line, now, window, cx);
        let grip = (count > 1).then(|| library_grip(t, index, count, &library.name, cx));
        let mut row = list_row(t, index == 0)
            .flex_wrap()
            .children(grip)
            .child(logo)
            .child(text);
        row = row.child(self.library_actions(t, &line, remote, cx));
        let drop_target = cx.entity().downgrade();
        let hover = t.colors.accent_wash;
        div()
            .id(SharedString::from(format!("library-row-{}", library.id)))
            .when(count > 1 && !editing, |d| {
                d.on_drag(
                    DraggedLibrary {
                        id: library.id.clone(),
                        name: library.name.clone(),
                    },
                    |dragged, _, _, cx| cx.new(|_| LibraryGhost(dragged.name.clone())),
                )
            })
            .drag_over::<DraggedLibrary>(move |style, _, _, _| style.bg(c(hover)))
            .on_drop(move |dragged: &DraggedLibrary, _, cx| {
                let _ = drop_target.update(cx, |view, cx| {
                    let mut libraries = view.state.libraries.iter();
                    if let Some(from) = libraries.position(|l| l.id == dragged.id) {
                        view.move_library(from, index, cx);
                    }
                });
            })
            .child(row)
    }

    fn library_text(
        &self,
        t: &Theme,
        line: &LibraryLine,
        now: ryn_api::Timestamp,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let (index, library, open_now) = (line.index, &line.library, line.open_now);
        let (stats, job, editing) = (&line.stats, &line.job, line.editing);
        let mut text = div()
            .debug_selector(move || format!("library-text-{index}"))
            .flex_grow()
            .flex_shrink()
            .flex_basis(px(TEXT_MIN))
            .flex()
            .flex_col();
        if editing {
            text = text.child(self.name_field(t, window, cx).min_w_0());
        } else {
            // Orca reads the drawn texts of all rows as one run, so they are hidden: the Rename
            // button says the name and the lines.
            let name = div()
                .min_w_0()
                .flex()
                .items_baseline()
                .gap_x(px(4.))
                .child(
                    div()
                        .debug_selector(move || format!("library-name-text-{index}"))
                        .min_w_0()
                        .child(crate::fit::fit_text(library.name.clone(), 1)),
                )
                .when(open_now, |d| {
                    // Not UI text: the separator dot of a line.
                    d.child(
                        ui::sm(t)
                            .debug_selector(move || format!("library-open-now-dot-{index}"))
                            .flex_none()
                            .child("·\u{a0}"),
                    )
                });
            text = text.child(
                div()
                    .debug_selector(move || format!("library-name-{index}"))
                    .min_w_0()
                    .a11y_hidden()
                    .flex()
                    .flex_wrap()
                    .items_baseline()
                    .child(name)
                    .when(open_now, |d| {
                        d.child(
                            ui::sm(t)
                                .debug_selector(move || format!("library-open-now-{index}"))
                                .flex_none()
                                .child(ryn_text::text!("settings-libraries-now-open")),
                        )
                    }),
            );
        }
        let size = match &line.unread {
            Some(message) => ui::sm(t)
                .debug_selector(move || format!("library-unread-{index}"))
                .text_color(c(t.colors.negative))
                .child(crate::fit::fit_text(message.clone(), usize::MAX).keeps_words()),
            None => ui::sm(t).tnum().child(
                crate::fit::fit_text(state::library_size_line(stats), usize::MAX).keeps_words(),
            ),
        };
        text = text.child(size.a11y_hidden());
        text = match &job {
            // A text in a flex row keeps the width of one line and runs under "Rename…", so the
            // label gets `flex_1` and `min_w_0`.
            Some(job) => {
                let line = state::compacting_line(job.percent);
                let widths = job_notice::LabelWidths::of(t, window, &line);
                text.child(
                    job_notice::progress_line_fitted(
                        t,
                        72.,
                        f32::from(job.percent),
                        line.clone(),
                        div()
                            .debug_selector(move || format!("library-progress-label-{index}"))
                            .flex_1()
                            .min_w_0()
                            .child(line),
                        widths,
                    )
                    .min_w_0()
                    .a11y_hidden(),
                )
            }
            None if line.unread.is_some() => text,
            None => text.child(
                ui::sm(t).tnum().a11y_hidden().child(
                    crate::fit::fit_text(state::library_compact_line(stats, now), usize::MAX)
                        .keeps_words(),
                ),
            ),
        };
        text
    }

    fn library_actions(
        &self,
        t: &Theme,
        line: &LibraryLine,
        remote: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let (index, library, open_now) = (line.index, &line.library, line.open_now);
        let (stats, editing, pending) = (&line.stats, line.editing, line.pending);
        let row_spoken = line.row_spoken.clone();
        let id = |what: &str| SharedString::from(format!("library-{what}-{index}"));
        let name = library.name.as_str();
        let mut actions = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.))
            .ml_auto();
        if !editing && state::library_opens(&library.id, open_now) {
            let open_id = library.id.clone();
            actions = actions.child(
                spoken_button(
                    small_button(
                        id("open"),
                        Kind::Normal,
                        ryn_text::text!("settings-libraries-open"),
                    )
                    .build(t),
                    ryn_text::text!("settings-libraries-open-spoken", name = name),
                    false,
                )
                .debug_selector(move || format!("library-open-{index}"))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    // The row loses its "Open", so the focus goes to its Rename button.
                    this.rename_target = Some(RenameTarget::Library(open_id.clone()));
                    shared::publish(Change::OpenLibrary(open_id.clone()), cx);
                    cx.notify();
                })),
            );
        }
        if !editing {
            let (rename_id, rename_name) = (library.id.clone(), library.name.clone());
            let spoken = ryn_text::text!("settings-libraries-rename-spoken", name = name);
            let target = match &self.rename_target {
                Some(RenameTarget::Library(id)) => *id == library.id,
                Some(RenameTarget::NewLibrary(Some(saved))) => *saved == library.name,
                _ => false,
            };
            let button = small_button(
                id("rename"),
                Kind::Ghost,
                ryn_text::text!("settings-libraries-rename"),
            )
            .build(t);
            // The empty click keeps the button a tab stop for the focus. It has its description
            // before the load: otherwise Orca says the row twice.
            let button = if pending {
                spoken_button_described(button, spoken, row_spoken, false).on_click(|_, _, _| {})
            } else {
                spoken_button_described(button, spoken, row_spoken, false).on_click(cx.listener(
                    move |this, _: &ClickEvent, window, cx| {
                        this.edit_name(
                            Editing::Library(rename_id.clone()),
                            &rename_name,
                            window,
                            cx,
                        )
                    },
                ))
            };
            actions = actions.child(
                button
                    .when(target, |b| b.track_focus(&self.rename_focus))
                    .debug_selector(move || format!("library-rename-{index}")),
            );
        } else {
            actions = actions.children(self.edit_buttons(t, cx));
        }
        actions = match line.job.clone() {
            Some(job) => actions.child(
                spoken_button(
                    small_button(
                        id("stop"),
                        Kind::Ghost,
                        ryn_text::text!("settings-libraries-stop"),
                    )
                    .build(t),
                    ryn_text::text!("settings-libraries-stop-spoken", name = name),
                    false,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let job = job.id;
                    this.call(
                        Setting::StopJob(job),
                        |reason| {
                            ryn_text::text!("settings-libraries-work-not-stopped", reason = reason)
                        },
                        cx,
                        move |backend| settings_actions::stop_job(backend, job),
                        |view, (), cx| view.load_jobs(cx),
                    );
                })),
            ),
            None => {
                let library_id = library.id.clone();
                let can = stats.can_compact();
                actions.child(
                    spoken_button(
                        small_button(
                            id("compact"),
                            Kind::Ghost,
                            ryn_text::text!("settings-libraries-compact"),
                        )
                        .disabled(!can)
                        .build(t),
                        ryn_text::text!("settings-libraries-compact-spoken", name = name),
                        !can,
                    )
                    .when(can, |b| {
                        b.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.compact(library_id.clone(), cx)
                        }))
                    }),
                )
            }
        };
        if !remote {
            let folder = library.data_folder.clone();
            actions = actions.child(
                spoken_button(
                    ui::button(id("finder"), Kind::Normal)
                        .size(Size::Small)
                        .icon(Icon::Folder)
                        .tooltip(ryn_text::text!("settings-libraries-show-in-finder"))
                        .build(t),
                    ryn_text::text!("settings-libraries-show-in-finder-spoken", name = name),
                    false,
                )
                .when(!pending, |b| {
                    b.on_click(move |_, _, cx| cx.reveal_path(&folder))
                }),
            );
        }
        if !editing {
            actions = actions.child(self.delete_button(t, index, &library.id, name, cx));
        }
        actions
    }

    fn new_library_row(&self, t: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let first = self.state.libraries.is_empty();
        let can = self.can_save_name(cx);
        list_row(t, first)
            .child(tile(t.colors.well, t.colors.ink_2).child(icon(
                Icon::Plus,
                14.,
                c(t.colors.icon),
            )))
            .child(row_text().child(self.name_field(t, window, cx)))
            .child(
                small_button(
                    "create-save",
                    Kind::Primary,
                    ryn_text::text!("settings-libraries-create"),
                )
                .disabled(!can)
                .build(t)
                .when(can, |b| {
                    b.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        let name = this.edited_name(cx);
                        this.save_name(name, cx)
                    }))
                }),
            )
            .child(
                small_button(
                    "create-cancel",
                    Kind::Ghost,
                    ryn_text::text!("settings-libraries-cancel"),
                )
                .build(t)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.state.editing = None;
                    cx.notify();
                })),
            )
    }

    fn library_buttons(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let create_target = match &self.rename_target {
            Some(RenameTarget::NewLibrary(None)) => true,
            Some(RenameTarget::NewLibrary(Some(saved))) => {
                !self.state.libraries.iter().any(|l| l.name == *saved)
            }
            _ => false,
        };
        div()
            .flex()
            .gap(px(8.))
            .child(
                small_button(
                    "create-library",
                    Kind::Normal,
                    ryn_text::text!("settings-libraries-create-library"),
                )
                .icon(Icon::Plus)
                .build(t)
                .when(create_target, |b| b.track_focus(&self.rename_focus))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.edit_name(Editing::NewLibrary, "", window, cx)
                })),
            )
            .child(
                small_button(
                    "import-calibre",
                    Kind::Normal,
                    ryn_text::text!("settings-libraries-import-from-calibre"),
                )
                .build(t)
                .on_click(|_, _, cx| shared::publish(Change::ImportCalibre, cx)),
            )
    }

    fn command_line_folders(&mut self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        use ryn_view::settings::command_line;
        let shown = self.state.command_line.shown_folders()?;
        let mut group = div().flex().flex_col().gap(px(10.)).child(shown.intro);
        if let Some(message) = shown.damaged {
            let file = ryn_api::DamagedFile::FolderAccess;
            let reset = small_button(
                "reset-folder-access",
                Kind::Danger,
                ryn_text::text!("settings-reset"),
            )
            .build(t)
            .debug_selector(|| "reset-folder-access".to_owned())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.ask(Confirm::ResetFile { file }, cx)
            }));
            return Some(
                group
                    .child(ui::sm(t).text_color(c(t.colors.negative)).child(message))
                    .child(div().flex().child(reset)),
            );
        }
        if !shown.rows.is_empty() {
            let mut folders = list(t);
            for (index, row) in shown.rows.into_iter().enumerate() {
                let folder = row.folder.clone();
                let remove = spoken_button(
                    small_button(
                        SharedString::from(format!("command-line-remove-{}", row.path)),
                        Kind::Ghost,
                        ryn_text::text!("settings-command-line-remove-folder"),
                    )
                    .build(t),
                    ryn_text::text!(
                        "settings-command-line-remove-folder-spoken",
                        folder = row.name.as_str()
                    ),
                    false,
                )
                .debug_selector(move || format!("command-line-remove-{index}"))
                .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                    if ui::repeats(event) {
                        return;
                    }
                    let folder = folder.clone();
                    this.change_command_line_folders(
                        Setting::FolderRemoved(&folder.clone()),
                        move |backend| command_line::remove_folder(backend, &folder),
                        cx,
                    );
                }));
                folders = folders.child(
                    list_row(t, index == 0)
                        .child(icon(Icon::Folder, 15., c(t.colors.icon)))
                        .child(row_text().child(row.name).child(ui::sm(t).child(row.path)))
                        .child(remove),
                );
            }
            group = group.child(folders);
        }
        let add = small_button(
            "command-line-add-folder",
            Kind::Normal,
            ryn_text::text!("settings-command-line-add-folder"),
        )
        .icon(Icon::Plus)
        .build(t)
        .debug_selector(|| "command-line-add-folder".to_owned())
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.add_command_line_folder(cx)));
        Some(group.child(div().flex().gap(px(8.)).child(add)))
    }

    fn add_command_line_folder(&mut self, cx: &mut Context<Self>) {
        self.state.message = None;
        self.begin_try(Setting::FolderChooser).saved();
        cx.notify();
        let chooser = crate::start_folder::Chooser::Books;
        crate::start_folder::in_start_folder(chooser, None, cx, |_, folder, cx| {
            Self::choose_command_line_folder(folder, cx)
        });
    }

    fn choose_command_line_folder(folder: std::path::PathBuf, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(ryn_text::text!("settings-command-line-allow-folder").into()),
            directory: Some(folder),
        });
        crate::chooser_answer::when_answered(paths, cx, |view: &mut Self, folders, cx| {
            let folder = match folders {
                Ok(mut folders) => folders.pop(),
                Err(message) => {
                    let chooser = view.begin_try(Setting::FolderChooser);
                    view.refused(&chooser, message);
                    cx.notify();
                    return;
                }
            };
            let Some(folder) = folder else { return };
            view.change_command_line_folders(
                Setting::FolderAllowed(&folder.clone()),
                move |backend| ryn_view::settings::command_line::allow_folder(backend, &folder),
                cx,
            );
        });
    }

    pub(super) fn change_command_line_folders(
        &mut self,
        tried: impl Into<Try>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<Vec<std::path::PathBuf>> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let tried = self.begin_try(tried);
        let closed = tried.clone();
        self.change_with_reply(
            Touched::folder_access(),
            cx,
            work,
            move |view, reply, cx| {
                if reply.is_ok() {
                    tried.saved();
                }
                if let Some(message) = view.state.command_line.apply_folders_reply(reply) {
                    view.refused(&tried, &message);
                }
                cx.notify();
            },
            move |reply| after_close(&closed, setting_not_saved_text, reply, |_| None),
        );
    }

    fn command_line_group(&mut self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        use ryn_view::settings::command_line::{self, GroupAction};
        let shown = self.state.command_line.shown()?;
        let mut group = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(ryn_text::text!("settings-command-line-intro"));
        if let Some(command) = shown.command.clone() {
            group = group.child(
                div()
                    .px(px(8.))
                    .py(px(6.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(c(t.colors.line))
                    .bg(c(t.colors.win))
                    .text_color(c(t.colors.ink))
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .font_family(crate::reader::canvas::MONOSPACE)
                    .debug_selector(|| "command-line-command".to_owned())
                    .child(command),
            );
        }
        let button = match shown.action {
            Some(GroupAction::Install) => {
                let label = if shown.installing {
                    ryn_text::text!("settings-command-line-installing")
                } else {
                    ryn_text::text!("settings-command-line-install")
                };
                let button = spoken_button(
                    small_button("command-line-install", Kind::Normal, label).build(t),
                    ryn_text::text!("settings-command-line-install-spoken").to_owned(),
                    shown.installing,
                )
                .debug_selector(|| "command-line-install".to_owned());
                Some(if shown.installing {
                    button.opacity(0.45)
                } else {
                    button.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if !this.state.command_line.begin_install() {
                            return;
                        }
                        cx.notify();
                        // The reply carries its error, so the group leaves "Installing…" also when
                        // the install fails.
                        let tried = this.begin_try(Setting::CommandLine);
                        let closed = tried.clone();
                        this.run_past_close(
                            cx,
                            |backend| Some(command_line::install(backend)),
                            move |view, reply, _| match view.state.command_line.apply_install(reply)
                            {
                                Some(message) => view.refused(&tried, &message),
                                None => tried.saved(),
                            },
                            move |reply| after_close(&closed, already_said, reply, |_| None),
                        );
                    }))
                })
            }
            Some(GroupAction::Copy) => {
                let label = if shown.copied {
                    ryn_text::text!("settings-command-line-copied")
                } else {
                    ryn_text::text!("settings-command-line-copy")
                };
                Some(
                    small_button("command-line-copy", Kind::Normal, label)
                        .build(t)
                        .debug_selector(|| "command-line-copy".to_owned())
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(command) = this.state.command_line.copy() {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(command));
                                cx.notify();
                            }
                        })),
                )
            }
            None => None,
        };
        if let Some(button) = button {
            group = group.child(div().flex().items_center().gap(px(10.)).child(button));
        }
        Some(group.child(ui::sm(t).child(shown.note)))
    }

    fn name_field(&self, t: &Theme, window: &Window, cx: &App) -> Div {
        div()
            .max_w(px(320.))
            .child(field(t, self.edited_input(), window, cx))
    }

    pub(super) fn compact(&mut self, library: LibraryId, cx: &mut Context<Self>) {
        self.start_job(
            Setting::Compact(&library.clone()),
            |reason| ryn_text::text!("settings-libraries-space-not-freed", reason = reason),
            cx,
            move |backend| settings_actions::compact(backend, &library),
            |view, job, cx| {
                view.state.apply_compact(job);
                cx.notify();
            },
            |_| None,
        );
    }

    fn delete_button(
        &self,
        t: &Theme,
        index: usize,
        library: &LibraryId,
        name: &str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let blocked = self.state.delete_blocked(library);
        let mut button = small_button(
            SharedString::from(format!("library-delete-{index}")),
            Kind::Ghost,
            ryn_text::text!("settings-libraries-delete"),
        )
        .disabled(blocked.is_some());
        if let Some(blocked) = blocked {
            button = button.tooltip(blocked.tooltip());
        }
        let library = library.clone();
        let spoken = ryn_text::text!("settings-libraries-delete-spoken", name = name);
        let button = match blocked {
            Some(blocked) => {
                spoken_button_described(button.build(t), spoken, blocked.tooltip().into(), true)
            }
            None => spoken_button(button.build(t), spoken, false),
        };
        button
            .debug_selector(move || format!("library-delete-{index}"))
            .text_color(c(t.colors.negative))
            .when(blocked.is_none(), |b| {
                b.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(confirm) = this.state.delete_library_confirm(&library) {
                        this.ask(confirm, cx);
                    }
                }))
            })
    }

    pub(super) fn load_libraries(&mut self, cx: &mut Context<Self>) {
        self.load_choices(
            ("libraries", Self::load_libraries),
            |orders| vec![&orders.libraries],
            cx,
            settings_actions::load_libraries,
            |view, reply, _| {
                view.state.apply_libraries(reply);
                view.close_menu_of_gone_row();
            },
        );
    }

    pub(super) fn check_libraries(&mut self, cx: &mut Context<Self>) {
        if !cx.default_global::<crate::presence::Presence>().is_shown() {
            return;
        }
        self.load(
            ("libraries-version", Self::check_libraries),
            cx,
            |backend| Ok(settings_actions::load_libraries_version(backend)),
            |view, version, cx| {
                if view.state.libraries_changed(version) {
                    view.poll_load(Self::load_libraries, cx);
                }
            },
        );
    }

    pub(super) fn move_library(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        let Some(order) = self.state.begin_move_library(from, to) else {
            return;
        };
        let turn = shared::store_orders(cx).libraries.next();
        self.store(
            Setting::LibraryOrder,
            Touched::default(),
            turn,
            Some(Change::Libraries),
            cx,
            move |backend| settings_actions::set_library_order(backend, &order),
            |view, cx| view.run_reload(state::library_order_set(), cx),
        );
        cx.notify();
    }
}

/// The id follows the library, not the index, so the focus moves with it.
fn library_grip(
    t: &Theme,
    index: usize,
    count: usize,
    name: &str,
    cx: &mut Context<SettingsWindow>,
) -> Stateful<Div> {
    div()
        .id(SharedString::from(format!("library-grip-{name}")))
        .debug_selector(move || format!("library-grip-{index}"))
        .tab_control()
        .a11y(
            gpui::A11y::labeled(gpui::Role::Button, state::move_library_label(name))
                .description(ryn_text::text!("settings-reading-up-down-arrow-keys-move")),
        )
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(24.))
        .ml(px(-6.))
        .mr(px(-6.))
        .rounded(px(6.))
        .cursor_grab()
        .child(icon(Icon::Grip, 12., c(t.colors.icon)))
        .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
            let to = match event.keystroke.key.as_str() {
                "up" => index.checked_sub(1),
                "down" => Some(index + 1).filter(|to| *to < count),
                _ => return,
            };
            cx.stop_propagation();
            if let Some(to) = to {
                this.move_library(index, to, cx);
            }
        }))
}
