//! Settings › E-readers (`SettingsDevices.dc.html`): every e-reader that synced with a
//! library, also when it is not connected, with its drawing, its name, "Connected" if it
//! is, its books, and the date of its first or last sync, and with "Rename…" and "Forget…"
//! at the Admin level ([`SettingsWindow::ereader_row`]). A name applies in every library.
//! A rename or a forget shows at once on the Sync screen, on the device card (which then
//! no longer names a forgotten device), and in "Your e-readers"; a part that does not load keeps what shows, with no error. Then "When an
//! e-reader connects", the defaults of the options of a device, and "Backups".

use crate::sheet::SyncFirstAnswer;
use ryn_api::devices::KnownDevice;
use ryn_view::settings::backups::{self, BackupRow};

use super::*;

/// "Connected" beside the name of an e-reader, in green after a dot of 5 px
/// (`SettingsDevices.dc.html`).
fn connected_mark(t: &Theme) -> Div {
    let text = ryn_text::text!("settings-ereaders-connected");
    let mut mark = live_line_as(t, text, None, 1, 5.)
        .debug_selector(|| "ereader-connected".into())
        .text_color(c(t.colors.positive));
    // The baseline of the mark is the foot of its dot: the middle of the line of the name.
    mark.style().align_self = Some(gpui::AlignItems::Center);
    mark
}

impl SettingsWindow {
    pub(super) fn render_ereaders(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Rows {
        let admin = self.state.connection.effective_level().is_admin();
        let mut rows = Rows::new(self.one_column);
        let body = if self.state.ereaders.is_empty() {
            ui::sm(t)
                .pt(px(6.))
                .child(self.state.no_ereader_line())
                .into_any_element()
        } else {
            let mut devices = list(t);
            for (index, device) in self.state.ereaders.clone().into_iter().enumerate() {
                let row = self.ereader_row(t, index, &device, admin, window, cx);
                devices = devices.child(row);
            }
            devices.into_any_element()
        };
        rows.add(
            t,
            ryn_text::text!("settings-ereaders-your-e-readers"),
            None,
            body,
        );

        rows.add_choice(
            t,
            ryn_text::text!("settings-ereaders-when-e-reader-connects"),
            None,
            self.on_connect_choice(t, cx),
        );

        let options = self.state.device_options;
        // The row says that its check box is a default, as "Syncing" draws it: a reader
        // looks for a setting of one e-reader here.
        rows.add_described(
            t,
            ryn_text::text!("settings-ereaders-sending-books"),
            ryn_text::text!("settings-ereaders-sending-books-spoken").to_owned(),
            // The check box is the first control of the row: it says the sentence of the
            // row too, which Orca does not say as the description of the row.
            option_row_described(
                t,
                "kepub",
                Mark::Check(options.convert_to_kepub),
                ryn_text::text!("settings-ereaders-convert-epub-kepub-kobo-e"),
                Some(ryn_text::text!("settings-ereaders-same-text-kobos-page-numbers").into()),
                Some(sentences(
                    ryn_text::text!("settings-ereaders-same-text-kobos-page-numbers"),
                    ryn_text::text!("settings-ereaders-sending-books-spoken"),
                )),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.set_device_options(
                    DeviceOptions {
                        convert_to_kepub: !options.convert_to_kepub,
                        ..options
                    },
                    cx,
                )
            })),
        );
        rows.add_choice(
            t,
            ryn_text::text!("settings-ereaders-send-kindle-books-as"),
            None,
            self.kindle_choice(t, cx),
        );
        rows.add(
            t,
            ryn_text::text!("settings-ereaders-syncing"),
            Some(ryn_text::text!("settings-ereaders-defaults-each-review-can-change").into()),
            syncing_options(t, options, cx),
        );
        let backups = self.render_backups(t, cx);
        rows.add(
            t,
            ryn_text::text!("settings-ereaders-backups"),
            None,
            backups,
        );
        rows
    }

    /// The row of a known e-reader: its drawing, its name or the field of its new name, its
    /// line, Rename or the buttons of the edit, and Forget at the Admin level.
    fn ereader_row(
        &self,
        t: &Theme,
        index: usize,
        device: &KnownDevice,
        admin: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let editing = self.state.editing == Some(Editing::Ereader(device.key.clone()));
        let row_spoken = state::ereader_row_spoken(device);
        let mut text = row_text();
        if editing {
            text = text.child(
                div()
                    .max_w(px(320.))
                    .child(field(t, &self.edit_input, window, cx)),
            );
        } else {
            // The Rename button says the name and the line in sentences, as one
            // text: a drawn name as a loose text was read apart from the row, and
            // not again after a rename. The drawn texts are hidden, and the row has
            // no text of its own: otherwise Orca reads it as a text of the panel
            // and then again as the description of Rename.
            text = text.child(
                div()
                    .debug_selector(|| "ereader-name".into())
                    .a11y_hidden()
                    .flex()
                    .items_baseline()
                    .gap(px(8.))
                    .child(device.name.clone())
                    .when(device.connected.is_some(), |d| d.child(connected_mark(t))),
            );
        }
        text = text.child(ui::sm(t).a11y_hidden().child(state::ereader_line(device)));
        let id = |what: &str| SharedString::from(format!("ereader-{what}-{index}"));
        let mut row = list_row(t, index == 0)
            .child(ereader_drawing(t))
            .child(text);
        // Each button says the e-reader that it acts on: Tab does not reach the name.
        if !editing {
            let (key, name) = (device.key.clone(), device.name.clone());
            let spoken = ryn_text::text!("settings-ereaders-rename-spoken", name = name.as_str());
            // The button gets the focus back when the edit of the name ends: it
            // says the saved name.
            let target = self.rename_target == Some(RenameTarget::Ereader(key.clone()));
            row = row.child(
                spoken_button_described(
                    small_button(
                        id("rename"),
                        Kind::Ghost,
                        ryn_text::text!("settings-ereaders-rename"),
                    )
                    .build(t),
                    spoken,
                    row_spoken,
                    false,
                )
                .when(target, |b| b.track_focus(&self.rename_focus))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.edit_name(Editing::Ereader(key.clone()), &name, window, cx)
                })),
            );
        } else {
            row = row.children(self.edit_buttons(t, cx));
        }
        if admin {
            let (key, name) = (device.key.clone(), device.name.clone());
            let spoken = ryn_text::text!("settings-ereaders-forget-spoken", name = name.as_str());
            row = row.child(
                spoken_button(
                    small_button(
                        id("forget"),
                        Kind::Normal,
                        ryn_text::text!("settings-ereaders-forget"),
                    )
                    .build(t),
                    spoken,
                    false,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.ask(
                        Confirm::ForgetEreader {
                            key: key.clone(),
                            name: name.clone(),
                        },
                        cx,
                    )
                })),
            );
        }
        row
    }

    /// What the app does when an e-reader connects. A choice of one: the arrow keys choose
    /// the other answer.
    fn on_connect_choice(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let actions = [OnDeviceConnect::ShowSync, OnDeviceConnect::Stay];
        let mut connect = div().flex().flex_col().on_key_down(cx.listener(
            move |this, event: &KeyDownEvent, _, cx| {
                let index = actions
                    .iter()
                    .position(|a| *a == this.state.on_connect)
                    .unwrap_or(0);
                let Some(next) = ui::choice_arrow_move(event, index, actions.len()) else {
                    return;
                };
                cx.stop_propagation();
                this.set_on_connect(actions[next], cx);
            },
        ));
        for (index, (action, title, sub)) in [
            (
                OnDeviceConnect::ShowSync,
                ryn_text::text!("settings-ereaders-show-sync-changes-counted"),
                None,
            ),
            (
                OnDeviceConnect::Stay,
                ryn_text::text!("settings-ereaders-stay-where-i-am"),
                Some(ryn_text::text!(
                    "settings-ereaders-sidebar-still-shows-device-its"
                )),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let on = self.state.on_connect == action;
            let row = option_row(
                t,
                ("on-connect", action as usize),
                Mark::Radio {
                    on,
                    index,
                    count: actions.len(),
                },
                title,
                sub.map(str::to_owned),
            )
            .on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| this.set_on_connect(action, cx)),
            );
            connect = connect.child(radio_item(row, on, &self.radio_focus[0]));
        }
        connect
    }

    /// "Send Kindle books as", a choice of one: each choice says where the Kindle lists the
    /// book and what it shows as the cover (`docs/devices/kindle.md`, "Sending books"). It
    /// is a default, as the KEPUB check box: "Options for this device" of a Kindle changes it
    /// for that Kindle.
    fn kindle_choice(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let options = self.state.device_options;
        let kinds = [KindleContentType::Ebok, KindleContentType::Pdoc];
        let mut kindle = div().flex().flex_col().on_key_down(cx.listener(
            move |this, event: &KeyDownEvent, _, cx| {
                let options = this.state.device_options;
                let index = kinds
                    .iter()
                    .position(|k| *k == options.kindle_content_type)
                    .unwrap_or(0);
                let Some(next) = ui::choice_arrow_move(event, index, kinds.len()) else {
                    return;
                };
                cx.stop_propagation();
                this.set_device_options(
                    DeviceOptions {
                        kindle_content_type: kinds[next],
                        ..options
                    },
                    cx,
                );
            },
        ));
        for (index, kind) in kinds.into_iter().enumerate() {
            let (title, listed, cover) = match kind {
                KindleContentType::Ebok => (
                    ryn_text::text!("settings-ereaders-kindle-as-books"),
                    ryn_text::text!("settings-ereaders-kindle-books-listed"),
                    ryn_text::text!("settings-ereaders-kindle-books-cover"),
                ),
                KindleContentType::Pdoc => (
                    ryn_text::text!("settings-ereaders-kindle-as-personal-documents"),
                    ryn_text::text!("settings-ereaders-kindle-documents-listed"),
                    ryn_text::text!("settings-ereaders-kindle-documents-cover"),
                ),
            };
            let sub = sentences(listed, cover);
            let spoken = sentences(
                &sub,
                ryn_text::text!("settings-ereaders-sending-books-spoken"),
            );
            let on = options.kindle_content_type == kind;
            let row = option_row_described(
                t,
                ("kindle-content-type", index),
                Mark::Radio {
                    on,
                    index,
                    count: kinds.len(),
                },
                title,
                Some(sub),
                Some(spoken),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                let options = this.state.device_options;
                this.set_device_options(
                    DeviceOptions {
                        kindle_content_type: kind,
                        ..options
                    },
                    cx,
                )
            }));
            kindle = kindle.child(radio_item(row, on, &self.radio_focus[1]));
        }
        kindle
    }

    /// What the app does when an e-reader connects.
    fn set_on_connect(&mut self, action: OnDeviceConnect, cx: &mut Context<Self>) {
        self.note_applied();
        self.state.on_connect = action;
        self.call(
            None,
            cx,
            move |backend| settings_actions::set_on_device_connect(backend, action),
            |_, (), cx| shared::publish(Change::EreaderOptions, cx),
        );
        cx.notify();
    }

    fn set_device_options(&mut self, options: DeviceOptions, cx: &mut Context<Self>) {
        self.note_applied();
        self.state.device_options = options;
        self.call(
            None,
            cx,
            move |backend| settings_actions::set_device_options(backend, options),
            |_, (), cx| shared::publish(Change::EreaderOptions, cx),
        );
        cx.notify();
    }
}

impl SettingsWindow {
    /// The body of "Backups": the note, the note of the last restore, the list of the
    /// backups of each e-reader (`SettingsDevicesBackups.dc.html`), and "Show backups in
    /// Finder". The state is in `ryn_view::settings::backups`.
    fn render_backups(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let now = ryn_api::Timestamp::now();
        let offset = shared::local_offset();
        let mut body = div().flex().flex_col().gap(px(8.)).child(ryn_text::text!(
            "settings-ereaders-before-every-write-app-saves"
        ));
        if let Some(note) = self.state.backups.note() {
            body = body.child(
                ui::sm(t)
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .text_color(c(t.colors.ink))
                    .debug_selector(|| "backups-restored".into())
                    .child(div().flex_none().mt(px(2.)).child(icon(
                        Icon::Check,
                        14.,
                        c(t.colors.positive),
                    )))
                    .child(div().flex_1().min_w_0().child(note.to_owned())),
            );
        }
        let groups = self.state.backups.groups(
            &self.state.ereaders,
            &self.state.connected_ereaders,
            now,
            offset,
        );
        for (g, group) in groups.into_iter().enumerate() {
            let mut name = div().flex().items_baseline().gap(px(8.)).child(
                div()
                    .font_weight(FontWeight(600.))
                    .child(group.name.clone()),
            );
            if group.connected {
                name = name.child(connected_mark(t));
            }
            if let Some(line) = group.line {
                name = name.child(ui::sm(t).child(line));
            }
            let mut backups = list(t).child(
                list_row(t, true)
                    .py(px(8.))
                    .bg(c(t.colors.well))
                    .child(row_text().child(name)),
            );
            for (r, row) in group.rows.into_iter().enumerate() {
                backups = backups.child(
                    list_row(t, false)
                        .child(
                            row_text()
                                .child(div().tnum().child(row.time.clone()))
                                .child(ui::sm(t).child(row.what.clone())),
                        )
                        .child(self.restore_button(t, g, r, row, cx)),
                );
            }
            if let Some(show_all) = group.show_all {
                let key = group.key.clone();
                backups = backups.child(
                    list_row(t, false).px(px(4.)).py(px(4.)).child(
                        small_button(
                            SharedString::from(format!("backups-show-all-{g}")),
                            Kind::Ghost,
                            &show_all,
                        )
                        .build(t)
                        .debug_selector(move || format!("backups-show-all-{g}"))
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.state.backups.show_all(&key);
                                cx.notify();
                            },
                        )),
                    ),
                );
            }
            body = body.child(backups);
        }
        body.child(
            div().flex().child(
                small_button(
                    "show-backups",
                    Kind::Normal,
                    ryn_text::text!("settings-ereaders-show-backups-in-finder"),
                )
                .build(t)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.call(
                        None,
                        cx,
                        settings_actions::device_backups_folder,
                        |_, folder, cx| cx.open_with_system(&folder),
                    );
                })),
            ),
        )
    }

    /// "Restore…" of a backup: it opens the alert. It is dimmed, with the reason in its
    /// tooltip and its description, if the e-reader of the backup is not connected or a
    /// restore runs. It says "Restoring…" while its restore runs.
    fn restore_button(
        &self,
        t: &Theme,
        group: usize,
        index: usize,
        row: BackupRow,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let label = if row.running {
            ryn_text::text!("settings-ereaders-restoring")
        } else {
            ryn_text::text!("settings-ereaders-restore")
        };
        let selector = format!("backup-restore-{group}-{index}");
        let mut button = small_button(SharedString::from(selector.clone()), Kind::Normal, label)
            .disabled(row.blocked.is_some());
        if let Some(blocked) = &row.blocked {
            button = button.tooltip(blocked.clone());
        }
        let button = match row.blocked {
            Some(reason) => spoken_button_described(button.build(t), row.spoken, reason, true),
            None => {
                let name = row.name;
                spoken_button(button.build(t), row.spoken, false).on_click(cx.listener(
                    move |this, _: &ClickEvent, window, cx| {
                        let ereaders = this.state.ereaders.clone();
                        let connected = this.state.connected_ereaders.clone();
                        if this.state.backups.ask_restore(&name, &ereaders, &connected) {
                            window.focus(&this.restore_focus);
                        }
                        cx.notify();
                    },
                ))
            }
        };
        button.debug_selector(move || selector.clone())
    }

    /// The alert of a restore (`SettingsDevicesRestore.dc.html`): the tag "Experimental"
    /// over the default button "Sync first, then restore", "Restore without syncing", and
    /// Cancel. Without an open library, "Restore" and Cancel
    /// (`SettingsDevicesRestoreNoLibrary.dc.html`). Cancel and Escape close it, and the
    /// e-reader stays as it is.
    pub(super) fn render_restore_alert(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let library = shared::hub(cx).read(cx).current_library.clone();
        let alert = self.state.backups.restore_alert(
            library.as_ref(),
            ryn_api::Timestamp::now(),
            shared::local_offset(),
        )?;
        let now = if alert.sync_first {
            (
                "restore-now",
                Kind::Normal,
                ryn_text::text!("settings-ereaders-restore-now"),
            )
        } else {
            (
                "restore-go",
                Kind::Danger,
                ryn_text::text!("settings-ereaders-restore-go"),
            )
        };
        Some(
            sheet::sync_first_alert(
                t,
                sheet::SyncFirstAlert {
                    scrim: "restore-scrim",
                    id: "restore-alert",
                    title: &alert.title,
                    text: &alert.text,
                    sync_first: alert.sync_first.then(|| {
                        (
                            "restore-sync-first",
                            ryn_text::text!("settings-ereaders-restore-sync-first"),
                        )
                    }),
                    now,
                    cancel: ("restore-cancel", ryn_text::text!("settings-mod-cancel")),
                },
                &self.restore_focus,
                window,
                cx,
                |this, answer, window, cx| match answer {
                    SyncFirstAnswer::SyncFirst => this.restore(true, window, cx),
                    SyncFirstAnswer::Now => this.restore(false, window, cx),
                    SyncFirstAnswer::Cancel => this.cancel_restore(window, cx),
                },
            )
            .into_any_element(),
        )
    }

    /// Cancel and Escape of the alert of a restore: the e-reader stays as it is, and the
    /// focus goes back to the window.
    pub(super) fn cancel_restore(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.backups.cancel_restore();
        window.focus(&self.focus);
        cx.notify();
    }

    /// A button of the alert that restores: the sync Device → Readwyn into the library of
    /// the library window first if `sync_first`, then the restore. Then the note names the
    /// backup that undoes it, the list loads again, and the other windows check the
    /// e-readers again.
    fn restore(&mut self, sync_first: bool, window: &mut Window, cx: &mut Context<Self>) {
        let library = shared::hub(cx).read(cx).current_library.clone();
        let Some(request) = self.state.backups.take_restore(
            library,
            sync_first,
            ryn_api::Timestamp::now(),
            shared::local_offset(),
        ) else {
            return;
        };
        window.focus(&self.focus);
        self.state.message = None;
        let asked = request.clone();
        self.call(
            None,
            cx,
            move |backend| Ok(backups::restore(backend, &asked)),
            move |view, reply, cx| {
                if let Some(message) = view.state.backups.apply_restore(
                    &request,
                    reply,
                    ryn_api::Timestamp::now(),
                    shared::local_offset(),
                ) {
                    view.state.message = Some(message);
                }
                // Every window loads the e-readers again: this tab its list of backups,
                // the library window the Sync screen and the device card.
                shared::publish(Change::Ereaders, cx);
            },
        );
        cx.notify();
    }
}

fn ereader_drawing(t: &Theme) -> Div {
    div()
        .flex_none()
        .w(px(22.))
        .h(px(26.))
        .flex()
        .justify_center()
        .child(
            div()
                .relative()
                .w(px(18.))
                .h(px(25.))
                .rounded(px(3.5))
                .border(px(1.5))
                .border_color(c(t.colors.ink_2))
                .bg(c(t.colors.ctrl))
                .child(
                    div()
                        .absolute()
                        .top(px(2.5))
                        .left(px(2.))
                        .right(px(2.))
                        .h(px(16.))
                        .rounded(px(1.))
                        .bg(c(t.colors.well)),
                ),
        )
}

/// The defaults of the sync. Each check box says what it does as the same option of the
/// Sync page says it, and that it is the default that "Options for this device" changes for
/// one e-reader, as the KEPUB check box does.
fn syncing_options(t: &Theme, options: DeviceOptions, cx: &mut Context<SettingsWindow>) -> Div {
    div()
        .flex()
        .flex_col()
        .child(
            option_row_described(
                t,
                "merge",
                Mark::Check(options.merge),
                ryn_text::text!("settings-ereaders-merge-highlights-notes-words-instead"),
                Some(ryn_text::text!("settings-ereaders-off-replaces-them-so-each").into()),
                Some(sentences(
                    ryn_text::text!("settings-ereaders-merge-spoken"),
                    ryn_text::text!("settings-ereaders-sending-books-spoken"),
                )),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.set_device_options(
                    DeviceOptions {
                        merge: !options.merge,
                        ..options
                    },
                    cx,
                )
            })),
        )
        .child(
            option_row_described(
                t,
                "keep-finished",
                Mark::Check(options.skip_finished_when_reopened),
                ryn_text::text!("settings-ereaders-keep-finished-books"),
                Some(
                    ryn_view::sync::directions_whole_message(ryn_text::text!(
                        "settings-ereaders-device-app-leaves-books-that"
                    ))
                    .into(),
                ),
                // The same words as the option of the Sync page: what On and Off
                // do, for any device (`ryn_view::sync::keep_finished_spoken`).
                Some(sentences(
                    &ryn_view::sync::keep_finished_spoken(ryn_text::text!("sync-device")),
                    ryn_text::text!("settings-ereaders-sending-books-spoken"),
                )),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.set_device_options(
                    DeviceOptions {
                        skip_finished_when_reopened: !options.skip_finished_when_reopened,
                        ..options
                    },
                    cx,
                )
            })),
        )
}
