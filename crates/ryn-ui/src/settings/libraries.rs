//! Settings › Libraries: the libraries with their figures, their order, and their
//! actions, the note on storage, and the command-line program on a Mac
//! (`SettingsLibraries.dc.html`, `SettingsLibrariesDelete.dc.html`,
//! `SettingsLibrariesCommandLine.dc.html`, `SettingsLibrariesCommandLineStore.dc.html`). The
//! space of each library is in Settings › 3D library (`library3d.rs`), and the reading
//! services have their own tab (`reading_services.rs`).

use ryn_api::{Job, LibraryId, LibraryInfo, LibraryStats};

use super::*;

/// The narrowest text column of the row of a library beside its buttons. If the column
/// would get less, the buttons go to a line of their own under the text, at the right, as
/// in a finding row of Health (`FINDING_TEXT_MIN`). The narrowest English column of
/// `SettingsLibraries.dc.html` is about 146 px (the row Kids, beside "Open"), so English
/// keeps its rows. Before, the buttons stayed while the column was as narrow as its widest
/// word: in Spanish the row Kids had about 60 px, and its status wrapped to one word a line.
const TEXT_MIN: f32 = 128.0;

/// A library that the user drags by its row to another place in the list. Its place can
/// change during the drag, if another device changes the order.
#[derive(Debug, Clone)]
pub struct DraggedLibrary {
    pub id: LibraryId,
    pub name: String,
}

/// The facts of the row of a library, which [`SettingsWindow::library_row`] gives to its
/// text and its buttons.
struct LibraryLine {
    index: usize,
    library: LibraryInfo,
    open_now: bool,
    stats: LibraryStats,
    /// The message in place of the figures (`SettingsState::stats_unread`).
    unread: Option<String>,
    job: Option<Job>,
    editing: bool,
    /// The row of a new library that shows from its save until the list loads again
    /// (`SettingsState::show_saved_name`): its buttons act on nothing.
    pending: bool,
    /// The lines of the row in sentences, which the Rename button says.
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
                // An entry of the list that does not read: its message, under the list
                // (`SettingsLibrariesUnread.dc.html`).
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

    /// The facts of the row of a library.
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
        // The row of a new library that shows from its save until the list loads again
        // (`SettingsState::show_saved_name`): its buttons act on nothing.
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

    /// The row of the library at `index` of the list: the grip, the logo, the text, and the
    /// buttons. `current` is the library that is open now. A drag of the row moves the
    /// library to another place in the list.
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
        // A grip moves the library in the list: a drag, or the up and down arrow keys.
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

    /// The text column of the row of a library: its name with "· open now", or the field of
    /// its new name; its size; and the progress of a compaction, else its compact line.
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
        // The column is never narrower than the widest word of its lines.
        // The column takes the room beside the buttons, but never less than
        // `TEXT_MIN`: then the buttons go to a line of their own under it.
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
            // The Rename button says the name, and its description the lines in
            // sentences. Otherwise Orca reads the drawn texts of all the rows as one run,
            // with a stray "·" and without the names. The drawn texts are hidden, and the
            // row has no text of its own: otherwise Orca reads it as a text of the panel
            // and then again as the description of Rename. "· open now" follows the
            // name in the line (`SettingsLibraries.dc.html`). If the line has no room
            // for both, the note wraps under the name: the note never cuts the name.
            // Only a name that is wider than the whole line ends with "…". The
            // separator dot stays on the line of the name, so that no line starts with
            // it: "Home library ·" / "jetzt geöffnet". Its no-break space keeps the gap
            // before the note.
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
            // "Freeing space · 40%" wraps beside the bar in the text column
            // (`SettingsLibraries.dc.html`). Text alone in a flex row keeps the width of
            // one line and runs under "Rename…": the label gets `flex_1` and `min_w_0`.
            // The bar and the label shrink in proportion to their widths, as the browser
            // draws the board, and the label is never narrower than its widest word:
            // "Compacting" never breaks inside the word. The Rename button says the line.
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
                    // The line keeps its widest word itself (`LabelWidths`); a text of
                    // GPUI gives no smallest width to the column.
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

    /// The buttons of the row of a library: Open, Rename or the buttons of the edit, Stop or
    /// Compact, Show in Finder (only for a library of this Mac), and Delete.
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
        // Each button of the row says the library that it acts on: Tab does not reach
        // the name of the library.
        let name = library.name.as_str();
        // The buttons are one group. If the text column beside them would get
        // narrower than `TEXT_MIN`, or than its widest word (Tamil), the group moves to
        // a line of its own under the text, at the right, and the text breaks no word
        // (`FitText::keeps_words`).
        let mut actions = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.))
            .ml_auto();
        // "Open", the first action of each row whose library the library window does not
        // show (`SettingsLibraries.dc.html`): the library window shows the library, as a
        // choice in the library switcher does, and comes to the front. Settings stays
        // open. Its name says the library; the Rename button after it says the row in
        // words, once.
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
                    // The row loses its "Open" when the library window shows the library:
                    // the focus of Settings goes to the Rename button of the same row.
                    this.rename_target = Some(RenameTarget::Library(open_id.clone()));
                    shared::publish(Change::OpenLibrary(open_id.clone()), cx);
                    cx.notify();
                })),
            );
        }
        if !editing {
            let (rename_id, rename_name) = (library.id.clone(), library.name.clone());
            let spoken = ryn_text::text!("settings-libraries-rename-spoken", name = name);
            // The button gets the focus back when the edit of the name ends, and says
            // the saved name. A new library gives it to the Rename button of its row,
            // once the row shows.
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
            // The row of a new library before the list loads again: its click does
            // nothing, but it keeps the button a tab stop for the focus. The button
            // says the row that the load gives an empty library ("0 books.").
            // Otherwise its figures come with the load as a new description of the
            // focused button, and Orca says the row twice.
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
                        None,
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

    /// The row of a new library: its field, Create, and Cancel.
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

    /// "Create library…" and "Import from calibre…".
    fn library_buttons(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        // "Create library…" gets the focus back when the edit of a new library ends without
        // a library: Cancel, Escape, or a save before its row shows.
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

    /// The second part of the group "Command line" in the App Sandbox: the folders that
    /// readwyn-cli can use (`SettingsLibrariesCommandLineFolders.dc.html`), a row for each
    /// folder with "Remove", then "Add Folder…". Without folders, the list does not show.
    fn command_line_folders(&mut self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        use ryn_view::settings::command_line;
        let shown = self.state.command_line.shown_folders()?;
        let mut group = div().flex().flex_col().gap(px(10.)).child(shown.intro);
        // `access.json` does not parse: its message and "Reset…" take the place of the list
        // and of "Add Folder…" (`SettingsLibrariesCommandLineDamaged.dc.html`).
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
                        SharedString::from(format!("command-line-remove-{index}")),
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
                    this.call(
                        None,
                        cx,
                        move |backend| Ok(command_line::remove_folder(backend, &folder)),
                        |view, reply, cx| {
                            if let Some(message) =
                                view.state.command_line.apply_folders_reply(reply)
                            {
                                view.state.message = Some(message);
                            }
                            cx.notify();
                        },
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

    /// "Add Folder…": the folder dialog of macOS. Its choice gives the app access to the
    /// folder, which the app keeps as a bookmark for the program.
    fn add_command_line_folder(&mut self, cx: &mut Context<Self>) {
        // A folder of books: the dialog opens where the books usually are.
        let folder =
            crate::start_folder::chooser_start_folder(crate::start_folder::Chooser::Books, None);
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(ryn_text::text!("settings-command-line-allow-folder").into()),
            directory: Some(folder),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut folders))) = paths.await else {
                return;
            };
            let Some(folder) = folders.pop() else { return };
            let _ = this.update(cx, |view, cx| {
                view.call(
                    None,
                    cx,
                    move |backend| {
                        Ok(ryn_view::settings::command_line::allow_folder(
                            backend, &folder,
                        ))
                    },
                    |view, reply, cx| {
                        if let Some(message) = view.state.command_line.apply_folders_reply(reply) {
                            view.state.message = Some(message);
                        }
                        cx.notify();
                    },
                );
            });
        })
        .detach();
    }

    /// The group "Command line" on a Mac: "Install…", or the command and "Copy command" in
    /// the App Store build, or the line of an installed program.
    fn command_line_group(&mut self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        use ryn_view::settings::command_line::{self, GroupAction};
        let shown = self.state.command_line.shown()?;
        let mut group = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(ryn_text::text!("settings-command-line-intro"));
        if let Some(command) = shown.command.clone() {
            // `SettingsLibrariesCommandLineStore.dc.html`: the command as code, on the window
            // ground, as the pairing hint shows `ryn-server code`.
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
                        // The reply carries its error: the group leaves "Installing…" also
                        // when the install fails.
                        this.call(
                            None,
                            cx,
                            |backend| Ok(command_line::install(backend)),
                            |view, reply, _| {
                                if let Some(message) = view.state.command_line.apply_install(reply)
                                {
                                    view.state.message = Some(message);
                                }
                            },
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

    fn compact(&mut self, library: LibraryId, cx: &mut Context<Self>) {
        self.call(
            None,
            cx,
            move |backend| settings_actions::compact(backend, &library),
            |view, job, cx| {
                view.state.apply_compact(job);
                cx.notify();
            },
        );
    }

    /// "Delete…" of a library: it asks first (`SettingsLibrariesDelete.dc.html`). It is
    /// dimmed, with the reason in its tooltip, for the only library and for a library that
    /// runs a job.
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
        // Its name says the library, as the other buttons of the row do: each row has a
        // "Delete…", and a screen reader hears which library it deletes. A dimmed button
        // says why in its description, as its tooltip does.
        let spoken = ryn_text::text!("settings-libraries-delete-spoken", name = name);
        let button = match blocked {
            Some(blocked) => {
                spoken_button_described(button.build(t), spoken, blocked.tooltip().into(), true)
            }
            None => spoken_button(button.build(t), spoken, false),
        };
        // `negative` also while it is disabled: `.btn[disabled] { opacity: .42 }` fades the
        // red of `.btn-danger` (`SettingsLibraries.dc.html`, "Fiction archive").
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
        self.call(
            Some(("libraries", Self::load_libraries)),
            cx,
            settings_actions::load_libraries,
            |view, reply, _| {
                view.state.apply_libraries(reply);
                view.close_menu_of_gone_row();
            },
        );
    }

    /// Loads the libraries again if another device changed their list. While the app is
    /// hidden, the check waits for a later tick (`crate::presence`).
    pub(super) fn check_libraries(&mut self, cx: &mut Context<Self>) {
        if !cx.default_global::<crate::presence::Presence>().is_shown() {
            return;
        }
        self.call(
            Some(("libraries-version", Self::check_libraries)),
            cx,
            |backend| Ok(settings_actions::load_libraries_version(backend)),
            |view, version, cx| {
                if view.state.libraries_changed(version) {
                    view.poll_load(Self::load_libraries, cx);
                }
            },
        );
    }

    /// Moves the library at `from` to `to` at once, then stores the order. The other
    /// windows load the libraries again, so the library switcher follows.
    fn move_library(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        let Some(order) = self.state.begin_move_library(from, to) else {
            return;
        };
        self.call(
            None,
            cx,
            move |backend| settings_actions::set_library_order(backend, &order),
            |view, (), cx| view.run_reload(state::library_order_set(), cx),
        );
        cx.notify();
    }
}

/// The grip of a library: the keyboard path of the drag. The up and down arrow keys move
/// the library. Its id follows the library, so the focus moves with it.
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
