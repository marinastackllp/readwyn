use crate::sheet::SyncFirstAnswer;
use ryn_api::devices::KnownDevice;
use ryn_view::failure::Place;
use ryn_view::long_tasks::LongTask;
use ryn_view::settings::backups::{self, BackupRow};
use ryn_view::sync::DeviceIdentity;

use super::*;

fn connected_mark(t: &Theme) -> Div {
    let text = ryn_text::text!("settings-ereaders-connected");
    let mut mark = live_line_as(t, text, None, 1, 5.)
        .debug_selector(|| "ereader-connected".into())
        .text_color(c(t.colors.positive));
    // The baseline of the mark is the foot of its dot, so its middle aligns with the line of the
    // name instead.
    mark.style().align_self = Some(gpui::AlignItems::Center);
    mark
}

/// Without a key, the options are the defaults.
pub(crate) fn device_options_try(
    key: Option<&str>,
    before: &DeviceOptions,
    now: &DeviceOptions,
) -> Try {
    let of = match key {
        Some(key) => format!("device-options-of-{key:?}"),
        None => "device-options".to_owned(),
    };
    Try::of_fields(&of, Place::App, &stored_fields(before), stored_fields(now))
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
        rows.add_described(
            t,
            ryn_text::text!("settings-ereaders-sending-books"),
            ryn_text::text!("settings-ereaders-sending-books-spoken").to_owned(),
            // The check box says the sentence of the row too: Orca does not say it as the
            // description of the row.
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
            // Rename says the name and the line. The drawn texts are hidden: otherwise Orca reads
            // them as a text of the panel, and again as the description of Rename.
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
        if !editing {
            let (key, name) = (device.key.clone(), device.name.clone());
            let spoken = ryn_text::text!("settings-ereaders-rename-spoken", name = name.as_str());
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

    pub(super) fn set_on_connect(&mut self, action: OnDeviceConnect, cx: &mut Context<Self>) {
        self.state.on_connect = action;
        let turn = shared::store_orders(cx).on_connect.next();
        self.save(
            Setting::OnDeviceConnect,
            Touched::default(),
            turn,
            Some(Change::EreaderOptions),
            cx,
            move |backend| settings_actions::set_on_device_connect(backend, action),
            |_, cx| shared::publish(Change::EreaderOptions, cx),
        );
        cx.notify();
    }

    pub(super) fn set_device_options(&mut self, options: DeviceOptions, cx: &mut Context<Self>) {
        if !self.state.device_options_read {
            self.load_ereader_options(cx);
            return;
        }
        let before = std::mem::replace(&mut self.state.device_options, options);
        shared::publish(Change::DefaultOptions(options), cx);
        let turn = shared::store_orders(cx).device_options.defaults.next();
        self.save(
            device_options_try(None, &before, &options),
            Touched::device_options(None),
            turn,
            Some(Change::EreaderOptions),
            cx,
            move |backend| settings_actions::set_device_options(backend, options),
            |_, cx| shared::publish(Change::EreaderOptions, cx),
        );
        cx.notify();
    }
}

impl SettingsWindow {
    fn render_backups(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let now = ryn_api::Timestamp::now();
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
            ryn_api::local_offset,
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
                        Setting::BackupsFolder,
                        |reason| {
                            ryn_text::text!("settings-ereaders-backups-not-shown", reason = reason)
                        },
                        cx,
                        settings_actions::device_backups_folder,
                        |_, folder, cx| cx.open_with_system(&folder),
                    );
                })),
            ),
        )
    }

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
            ryn_api::local_offset,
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

    pub(super) fn cancel_restore(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.backups.cancel_restore();
        window.focus(&self.focus);
        cx.notify();
    }

    pub(super) fn restore(
        &mut self,
        sync_first: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let library = shared::hub(cx).read(cx).current_library.clone();
        let Some(request) = self.state.backups.take_restore(
            library,
            sync_first,
            ryn_api::Timestamp::now(),
            ryn_api::local_offset,
        ) else {
            return;
        };
        window.focus(&self.focus);
        let asked = request.clone();
        let target = &request.target;
        let device = DeviceIdentity::of(target.key.as_deref(), &target.mount);
        let tried = self.begin_try(Setting::Restore(&request.backup, device));
        let closed = tried.clone();
        let work = shared::long_tasks(cx).during(
            LongTask::RestoreBackup,
            ryn_api::Computer::default(),
            move |backend| Some(backups::restore(backend, &asked)),
        );
        self.run_past_close(
            cx,
            work,
            move |view, reply, cx| {
                match view.state.backups.apply_restore(
                    &request,
                    reply,
                    ryn_api::Timestamp::now(),
                    ryn_api::local_offset,
                ) {
                    Some(message) => view.refused(&tried, &message),
                    None => tried.saved(),
                }
                shared::publish(Change::Ereaders, cx);
            },
            move |reply| after_close_always(&closed, already_said, reply, Change::Ereaders),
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
