use ryn_api::{GuestSees, LinkState, PairedMac};
use ryn_view::settings::devices as actions;
use ryn_view::settings::devices::{AnswerFocus, Answered};

use super::*;
use crate::background;

const PAIR_SHEET: f32 = 520.0;

fn menu_name(name: &str) -> String {
    ryn_text::text!("settings-devices-level-menu-spoken", name = name)
}

/// GPUI keeps the focus and a started click by element ID: an index would give them to another
/// device when the rows change places.
fn row_id(name: &'static str, key: &str) -> ElementId {
    (ElementId::from(name), key.to_owned()).into()
}

/// The text is the value: AT-SPI gives the value of a label as its name (`label_comes_from_value`
/// of AccessKit). Orca reads nothing of a label that has only a label.
fn spoken_text(text: String) -> gpui::A11y {
    gpui::A11y::new(gpui::Role::Label).value(text)
}

fn network_warning(t: &Theme, warning: String) -> Div {
    div()
        .flex()
        .items_start()
        .gap(px(12.))
        .px(px(12.))
        .py(px(8.))
        .rounded(px(12.))
        .bg(c(t.colors.warn_wash))
        .border_1()
        .border_color(c(t.colors.warn_wash))
        .child(
            div()
                .flex_none()
                .mt(px(1.))
                .child(icon(Icon::Alert, 16., c(t.colors.warn))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(12.5))
                .line_height(px(17.))
                .child(warning),
        )
}

impl SettingsWindow {
    pub(super) fn render_devices(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Rows {
        let mut rows = Rows::new(self.one_column);
        let connection = self.state.connection.clone();
        let this_mac = self.state.shows_server_of_this_mac();
        if this_mac {
            rows.add(
                t,
                ryn_text::text!("settings-devices-app-server"),
                None,
                self.server_group(t, window, cx),
            );
        }
        rows.add_choice(
            t,
            ryn_text::text!("settings-devices-show-libraries-from"),
            None,
            self.libraries_from(t, window, cx),
        );
        if !this_mac {
            let level = connection.effective_level();
            rows.add(
                t,
                ryn_text::text!("settings-devices-your-access"),
                Some(actions::access_set_on(&connection.name)),
                self.your_access(t, level, cx),
            );
            if self.state.offers_offline_books() {
                rows.add(
                    t,
                    ryn_text::text!("settings-devices-offline-books"),
                    None,
                    self.offline_books(t, cx),
                );
            }
            let server = actions::server_while_remote(self.state.server.as_ref());
            rows.add(
                t,
                ryn_text::text!("settings-devices-app-server"),
                None,
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_color(c(if server.fault {
                                t.colors.negative
                            } else {
                                t.colors.ink_2
                            }))
                            .child(server.line),
                    )
                    .child(ui::sm(t).child(server.note)),
            );
            return rows;
        }
        if let Some(status) = self.state.server.clone() {
            rows.add(
                t,
                ryn_text::text!("settings-devices-paired-devices"),
                None,
                self.paired_devices(t, &status, window, cx),
            );
            rows.add(
                t,
                ryn_text::text!("settings-devices-reader-apps"),
                None,
                self.reader_apps_part(t, window, cx),
            );
        }
        rows
    }

    fn server_group(&mut self, t: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let Some(status) = self.state.server.clone() else {
            return ui::sm(t)
                .pt(px(6.))
                .child(ryn_text::text!("settings-devices-loading"));
        };
        let parts = self.state.server_parts();
        let mut body = self.server_switch(t, &status, &parts, cx);
        if parts.network {
            body = body.child(self.listen_on(t, &status, window, cx));
        }
        if let Some(error) = parts.listen_error {
            body = body.child(ui::sm(t).text_color(c(t.colors.negative)).child(error));
        }
        if let Some(file) = parts.reset {
            body = body.child(self.reset_file_button(t, "reset-damaged-file", file, cx));
        }
        if let Some(warning) = parts.warning {
            body = body.child(network_warning(t, warning));
        }
        if parts.paused {
            body = body.child(
                network_warning(t, ryn_text::text!("settings-state-sharing-paused").into())
                    .items_center()
                    .child(
                        ui::button("share-here", Kind::Normal)
                            .size(Size::Small)
                            .label(ryn_text::text!("settings-devices-share-here"))
                            .build(t)
                            .flex_none()
                            .debug_selector(|| "share-here".into())
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                if let Some(request) = this.state.share_here_request() {
                                    this.server_call(
                                        move |backend| actions::set_listen(backend, request),
                                        cx,
                                    );
                                }
                            })),
                    ),
            );
        }
        if parts.tray_icon {
            let shown = status.menu_bar_icon;
            body = body.child(
                option_row(
                    t,
                    "menu-bar-icon",
                    Mark::Check(shown),
                    state::tray_option(ryn_api::system::NAME),
                    Some(
                        ryn_text::text!("settings-devices-while-server-shows-who-connected").into(),
                    ),
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let on = !shown;
                    this.server_call(move |backend| actions::set_menu_bar_icon(backend, on), cx)
                })),
            );
        }
        body
    }

    pub(super) fn reset_file_button(
        &self,
        t: &Theme,
        id: &'static str,
        file: ryn_api::DamagedFile,
        cx: &mut Context<Self>,
    ) -> Div {
        div().flex().child(
            small_button(id, Kind::Danger, ryn_text::text!("settings-reset"))
                .build(t)
                .debug_selector(move || id.into())
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.ask(Confirm::ResetFile { file }, cx)
                })),
        )
    }

    fn server_switch(
        &mut self,
        t: &Theme,
        status: &ServerStatus,
        parts: &actions::ServerParts,
        cx: &mut Context<Self>,
    ) -> Div {
        let on = self.state.server_switch_on();
        let switching = self.state.server_switch_line();
        let mut head = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                ui::switch(t, "server-switch", on)
                    .a11y(
                        gpui::A11y::labeled(
                            gpui::Role::Switch,
                            ryn_text::text!("settings-devices-app-server"),
                        )
                        .toggled(on),
                    )
                    .debug_selector(|| "server-switch".into())
                    .on_click(
                        cx.listener(move |this, _: &ClickEvent, _, cx| this.switch_server(!on, cx)),
                    ),
            )
            .child(div().font_weight(FontWeight(600.)).child(if on {
                ryn_text::text!("settings-devices-on")
            } else {
                ryn_text::text!("settings-devices-off")
            }));
        if let Some(line) = switching {
            head = head.child(ui::sm(t).child(line));
        } else if on {
            head = head.child(
                live_lines_spoken(
                    t,
                    state::server_state_line(status),
                    state::server_state_spoken(status),
                    2,
                )
                .debug_selector(|| "server-state-line".into())
                .min_w_0(),
            );
        }
        let mut body = div().flex().flex_col().gap(px(6.)).child(head);
        if parts.status {
            body = body.child(ui::sm(t).child(state::server_note(status)));
            if let Some(note) = state::listen_note(status) {
                body = body.child(ui::sm(t).text_color(c(t.colors.ink)).child(note));
            }
            let mut line = div()
                .flex()
                .flex_wrap()
                .text_size(px(12.5))
                .line_height(px(17.))
                .child(ryn_text::text!("settings-devices-this-mac-name"))
                .child(
                    div()
                        .font_weight(FontWeight(600.))
                        .child(status.name.clone()),
                );
            if let Some(address) = state::this_mac_address(status) {
                line = line.child(format!("\u{a0}· {address}"));
            }
            body = body.child(line);
        }
        if parts.off_note {
            body = body.child(
                ui::sm(t).child(ryn_text::text!("settings-devices-no-other-device-can-open")),
            );
        }
        body
    }

    fn libraries_from(&mut self, t: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let connection = self.state.connection.clone();
        let another = self.state.another_chosen();
        let was_pairing = self.code_entry_shown;
        if !connection.must_pair() {
            self.code_entry_shown = false;
        }
        let this_mac_sub = self.state.this_mac_line();
        let this_mac = option_row(
            t,
            "from-this-mac",
            Mark::Radio {
                on: !another,
                index: 0,
                count: 2,
            },
            ryn_text::text!("settings-devices-this-mac"),
            this_mac_sub,
        )
        .debug_selector(|| "from-this-mac".into())
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.choose_this_mac(cx)));
        let this_mac = radio_item(this_mac, !another, &self.radio_focus[0]);
        let mut group = div()
            .flex()
            .flex_col()
            .when(another, |d| d.gap(px(6.)))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if !this.radio_focus[0].is_focused(window) {
                    return;
                }
                let another = this.state.another_chosen();
                let Some(next) = ui::choice_arrow_move(event, another as usize, 2) else {
                    return;
                };
                cx.stop_propagation();
                if next == 1 && !another {
                    this.state.choosing_another = true;
                    cx.notify();
                } else if next == 0 && another {
                    this.choose_this_mac(cx);
                }
            }))
            .child(this_mac);
        let panel = self.state.another_device();
        if let actions::AnotherDevice::Option { line } = panel {
            let item = option_row(
                t,
                "from-another",
                Mark::Radio {
                    on: false,
                    index: 1,
                    count: 2,
                },
                ryn_text::text!("settings-devices-another-device"),
                Some(line.into()),
            )
            .debug_selector(|| "from-another".into())
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.state.choosing_another = true;
                window.focus(&this.address_input.focus_handle(cx));
                cx.notify();
            }));
            return group.child(radio_item(item, false, &self.radio_focus[0]));
        }
        let card = connection.shows_another_mac();
        let mut detail = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(if card { 8. } else { 14. }))
            .child(
                div()
                    .a11y_hidden()
                    .child(ryn_text::text!("settings-devices-another-device")),
            );
        match panel {
            actions::AnotherDevice::Option { .. } => {}
            actions::AnotherDevice::Card { pending, fault } => {
                if was_pairing {
                    window.focus(&self.card_focus);
                }
                detail = detail.child(self.remote_card(t, &connection, cx));
                if let Some(sentence) = pending {
                    detail = detail.child(ui::sm(t).child(sentence));
                }
                if let Some(message) = fault {
                    detail = detail.child(
                        div()
                            .debug_selector(|| "address-message".into())
                            .mt(px(8.))
                            .text_size(px(12.5))
                            .line_height(px(17.))
                            .text_color(c(t.colors.negative))
                            .child(message),
                    );
                }
            }
            actions::AnotherDevice::Entry { code, waiting } => {
                detail = detail.child(self.address_entry(t, &connection, window, cx));
                if code {
                    if !self.code_entry_shown {
                        self.code_entry_shown = true;
                        window.focus(&self.code_input.focus_handle(cx));
                    }
                    detail = detail.child(self.code_entry(t, &connection, cx));
                }
                if waiting {
                    detail = detail.child(self.waiting(t, &connection, cx));
                }
            }
        }
        group = group.child(
            div()
                .debug_selector(|| "from-another".into())
                .flex()
                .items_start()
                .gap(px(10.))
                .py(px(7.))
                .child(radio_item(
                    ui::radio(t, true).id("from-another-mark").a11y(
                        gpui::A11y::labeled(
                            gpui::Role::RadioButton,
                            ryn_text::text!("settings-devices-another-device"),
                        )
                        .toggled(true)
                        .position(2, 2)
                        .description(radio_place(1, 2, None)),
                    ),
                    true,
                    &self.radio_focus[0],
                ))
                .child(detail),
        );
        group
    }

    fn address_entry(
        &mut self,
        t: &Theme,
        connection: &Connection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let can_connect = actions::can_connect(connection, &self.address_input.read(cx).text());
        let mut entry = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(ui::lbl(t, ryn_text::text!("settings-devices-address"), false).mb_0())
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(
                        div()
                            .w(px(240.))
                            .tnum()
                            .font_family(t.text.number.family)
                            .child(field(t, &self.address_input, window, cx)),
                    )
                    .child(
                        ui::button("connect", Kind::Normal)
                            .label(ryn_text::text!("settings-devices-connect"))
                            .disabled(!can_connect)
                            .build(t)
                            .a11y(
                                gpui::A11y::labeled(
                                    gpui::Role::Button,
                                    ryn_text::text!("settings-devices-connect"),
                                )
                                .description(ryn_text::text!("settings-devices-connect-spoken"))
                                .disabled(!can_connect),
                            )
                            .when(can_connect, |b| {
                                b.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.connect_to_address(cx)
                                }))
                            }),
                    ),
            );
        let negative = |text: String| {
            div()
                .debug_selector(|| "address-message".into())
                .text_size(px(12.5))
                .line_height(px(17.))
                .text_color(c(t.colors.negative))
                .child(text)
        };
        if connection.is_remote() && connection.state == LinkState::NeedsPairing {
            entry = entry.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(c(t.colors.positive))
                    .child(icon(Icon::Check, 12., c(t.colors.positive)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(actions::found_line(&connection.name)),
                    ),
            );
        }
        if let Some(message) = &connection.message
            && connection.is_remote()
        {
            entry = entry.child(negative(message.clone()));
            if let Some(note) = connection.message_note() {
                entry = entry.child(
                    ui::sm(t)
                        .debug_selector(|| "address-note".into())
                        .child(note),
                );
            }
            if let Some(id) = &connection.refused_pin {
                let confirm = Confirm::ForgetServer {
                    id: id.clone(),
                    name: connection.name.clone(),
                };
                entry = entry.child(
                    div().flex().mt(px(4.)).child(
                        small_button(
                            "forget-server",
                            Kind::Danger,
                            &actions::forget_label(&connection.name),
                        )
                        .build(t)
                        .debug_selector(|| "forget-server".into())
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| this.ask(confirm.clone(), cx),
                        )),
                    ),
                );
            }
        }
        entry
    }

    fn code_entry(&mut self, t: &Theme, connection: &Connection, cx: &mut Context<Self>) -> Div {
        let name = connection.name.clone();
        let (hint, command) = connection.pair_hint();
        let mut hint = ui::sm(t)
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .child(hint);
        if let Some(command) = command {
            hint = hint.child(
                div()
                    .px(px(6.))
                    .py(px(1.))
                    .rounded(px(5.))
                    .border_1()
                    .border_color(c(t.colors.line))
                    .bg(c(t.colors.win))
                    .text_color(c(t.colors.ink))
                    .text_size(px(12.))
                    .font_family(crate::reader::canvas::MONOSPACE)
                    .child(command),
            );
        }
        let typed = self.code_input.read(cx).text();
        let can_pair = self.state.can_pair(&typed);
        let actions::CodeBoxes {
            digits,
            current: next,
        } = actions::code_boxes(&typed);
        let mut boxes = div().flex().items_center().gap(px(8.));
        for index in 0..6 {
            if index == 3 {
                boxes = boxes.child(div().w(px(10.)));
            }
            let current = index == next;
            let mut cell = div()
                .w(px(44.))
                .h(px(52.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(9.))
                .border_1()
                .border_color(c(t.colors.ctrl_line))
                .bg(c(t.colors.ctrl))
                .text_size(px(24.))
                .font_weight(FontWeight(600.))
                .tnum()
                .font_family(t.text.number.family)
                .debug_selector(move || format!("pairing-code-box {index}"))
                .children(digits.get(index).map(|d| d.to_string()));
            if current {
                cell = cell
                    .border_color(c(t.colors.accent))
                    .shadow(theme::shadows(&[theme::Shadow::new(
                        0.,
                        0.,
                        0.,
                        3.,
                        t.colors.accent_wash,
                    )]));
            }
            boxes = boxes.child(cell);
        }
        let boxes = div()
            .relative()
            .child(boxes)
            // The field takes the keys over the boxes, and draws nothing. The flex row stretches it
            // over the height of the boxes, so a click on a box focuses it.
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .opacity(0.)
                    .child(self.code_input.clone()),
            );
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .py(px(16.))
            .px(px(18.))
            .rounded(px(12.))
            .bg(c(t.colors.well))
            .child(
                div()
                    .font_weight(FontWeight(600.))
                    .child(connection.pair_title()),
            )
            .child(hint)
            .child(boxes)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        ui::button("pair", Kind::Primary)
                            .label(ryn_text::text!("settings-devices-pair"))
                            .disabled(!can_pair)
                            .build(t)
                            .on_click(
                                cx.listener(|this, _: &ClickEvent, _, cx| this.pair_with_code(cx)),
                            ),
                    )
                    .child(
                        ui::button("ask-to-pair", Kind::Link)
                            .label(actions::ask_to_pair_label(&name))
                            .build(t)
                            .on_click(
                                cx.listener(|this, _: &ClickEvent, _, cx| this.ask_to_pair(cx)),
                            ),
                    ),
            )
    }

    fn waiting(&mut self, t: &Theme, connection: &Connection, cx: &mut Context<Self>) -> Div {
        let mut well = div()
            .debug_selector(|| "waiting-well".into())
            .flex()
            .flex_col()
            .gap(px(12.))
            .py(px(16.))
            .px(px(18.))
            .rounded(px(12.))
            .bg(c(t.colors.well))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .font_weight(FontWeight(600.))
                            .child(actions::waiting_title(&connection.name)),
                    )
                    .child(ui::sm(t).child(ryn_text::text!(
                        "settings-devices-choose-allow-there-notification-settings"
                    ))),
            );
        if let Some((number, same)) = connection.waiting_number() {
            well = well.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        ui::lbl(t, ryn_text::text!("settings-devices-pairing-number"), false)
                            .mb_0(),
                    )
                    .child(
                        div()
                            .debug_selector(|| "waiting-number".into())
                            .tnum()
                            .font_family(t.text.number.family)
                            .text_size(px(44.))
                            .line_height(px(52.))
                            .font_weight(FontWeight(600.))
                            .child(theme::tracked(&number, 0.08)),
                    )
                    .child(ui::sm(t).text_color(c(t.colors.ink)).child(same)),
            );
        }
        well.child(
            div().flex().items_center().gap(px(10.)).child(
                ui::button("cancel-waiting", Kind::Normal)
                    .label(ryn_text::text!("settings-devices-cancel"))
                    .build(t)
                    .debug_selector(|| "cancel-waiting".into())
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.use_this_mac(cx))),
            ),
        )
    }

    fn remote_card(&mut self, t: &Theme, connection: &Connection, cx: &mut Context<Self>) -> Div {
        let line = actions::remote_line(connection);
        // The button takes the focus when a pairing ends, so its name and its state tell a screen
        // reader that the pairing worked.
        let disconnect_spoken = (
            ryn_text::text!(
                "settings-devices-disconnect-spoken",
                name = connection.name.as_str()
            ),
            actions::remote_state_spoken(connection),
        );
        let state = if connection.is_unreachable() {
            ui::sm(t).text_color(c(t.colors.negative)).child(line)
        } else {
            live_line(t, line)
        };
        let name = connection.name.clone();
        let mut row = list_row(t, true)
            .child(tile(t.colors.well, t.colors.ink_2).child(icon(
                device_icon(&name),
                15.,
                c(t.colors.ink_2),
            )))
            .child(row_text().child(name.clone()).child(state));
        if connection.is_unreachable() {
            row = row.child(
                small_button(
                    "try-again",
                    Kind::Ghost,
                    ryn_text::text!("settings-devices-try-again"),
                )
                .build(t)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.call(
                        |reason| ryn_text::text!("server-not-connected", reason = reason),
                        cx,
                        actions::check_connection,
                        Self::connection_changed,
                    )
                })),
            );
        }
        row = row.child(
            small_button(
                "disconnect",
                Kind::Normal,
                ryn_text::text!("settings-devices-disconnect"),
            )
            .build(t)
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, disconnect_spoken.0)
                    .description(disconnect_spoken.1),
            )
            .track_focus(&self.card_focus)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.ask(Confirm::Disconnect { name: name.clone() }, cx)
            })),
        );
        list(t).child(row)
    }

    fn your_access(&mut self, t: &Theme, level: Level, cx: &mut Context<Self>) -> Div {
        let connection = &self.state.connection;
        let pill = div()
            .debug_selector(|| "your-access-pill".into())
            .flex_none()
            .h(px(24.))
            .px(px(10.))
            .flex()
            .items_center()
            .rounded(px(12.))
            .bg(c(t.colors.well))
            .border_1()
            .border_color(c(t.colors.line))
            .text_size(px(12.))
            .font_weight(FontWeight(600.))
            .child(level.label());
        let mut body = div()
            .debug_selector(|| "your-access".into())
            .flex()
            .flex_col()
            .items_start()
            .gap(px(8.))
            // One spoken text for the level and what it allows: Orca does not read a text of one
            // word.
            .child(
                div()
                    .a11y(spoken_text(actions::your_access_spoken(level)))
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(pill.a11y_hidden())
                    .child(
                        div()
                            .debug_selector(|| "your-access-text".into())
                            .a11y_hidden()
                            .flex_1()
                            .min_w_0()
                            .child(level.your_access()),
                    ),
            );
        if let Some(asked) = connection.asked_for {
            body = body.child(ui::sm(t).child(actions::asked_line(&connection.name, asked)));
        } else if let Some((text, link)) = state::ask_action(level, &connection.name)
            && let Some(next) = level.next()
        {
            let kind = if link { Kind::Link } else { Kind::Normal };
            let mut button = small_button("ask-level", kind, &text).build(t);
            if link {
                button = button.ml(px(-6.));
            }
            body = body.child(button.on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| this.ask_for_level(next, cx)),
            ));
        }
        body
    }

    fn offline_books(&mut self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let any = self.state.offline.books > 0;
        let connection = &self.state.connection;
        let note = connection
            .effective_level()
            .can_save()
            .then(|| ui::sm(t).child(actions::offline_note(&connection.name)));
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(div().flex_1().child(self.state.offline.line()))
                    .child(
                        small_button(
                            "remove-offline",
                            Kind::Normal,
                            ryn_text::text!("settings-devices-remove-all"),
                        )
                        .disabled(!any)
                        .build(t)
                        .when(any, |b| {
                            b.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.ask(Confirm::RemoveOffline, cx)
                            }))
                        }),
                    ),
            )
            .children(note)
    }

    fn listen_on(
        &mut self,
        t: &Theme,
        status: &ServerStatus,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let open = self.menu == Some(SettingsMenu::ListenAddress);
        let label = status.listen_label();
        let spoken = ryn_text::text!(
            "settings-devices-listen-on-spoken",
            address = label.as_str()
        );
        let button = menu_button(select(t, "listen-address", label, open), spoken, open)
            .w(px(260.))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.toggle_menu(SettingsMenu::ListenAddress, cx)
            }));
        let menu = open.then(|| {
            let mut m = ui::menu(t, "listen-menu")
                .a11y(gpui::A11y::labeled(
                    gpui::Role::Menu,
                    ryn_text::text!("settings-devices-listen-on"),
                ))
                .w(px(300.));
            for (index, choice) in actions::listen_choices(status).into_iter().enumerate() {
                let request = choice.request;
                m = m.child(
                    chosen_item(
                        ui::menu_item(t, ("listen-choice", index), &choice.text, choice.chosen),
                        choice.chosen,
                        &self.menu_focus,
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.menu = None;
                            let request = request.clone();
                            this.server_call(
                                move |backend| actions::set_listen(backend, request),
                                cx,
                            )
                        },
                    )),
                );
            }
            m.into_any_element()
        });
        let pair = || div().flex().flex_none().items_center().gap(px(8.));
        div()
            .debug_selector(|| "network-line".into())
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .mt(px(4.))
            .child(
                pair()
                    .child(
                        ui::sm(t)
                            .a11y_hidden()
                            .child(ryn_text::text!("settings-devices-listen-on")),
                    )
                    .child(anchor(button, menu, 38.)),
            )
            .child(
                pair()
                    .debug_selector(|| "port-pair".into())
                    .child(
                        ui::sm(t)
                            .a11y_hidden()
                            .child(ryn_text::text!("settings-devices-port")),
                    )
                    .child(
                        div()
                            .w(px(80.))
                            .tnum()
                            .font_family(t.text.number.family)
                            .child(field(t, &self.port_input, window, cx)),
                    ),
            )
    }

    fn paired_devices(
        &mut self,
        t: &Theme,
        status: &ServerStatus,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let now = ryn_api::Timestamp::now();
        let macs = self.state.macs.clone();
        // The row of an answered request goes with its focused button. Without this, the focus
        // falls to the window, and Orca says only "Settings frame".
        let answer_focus = self.state.answer_focus();
        if answer_focus.is_some() && !self.answer_moved {
            self.answer_moved = true;
            window.focus(&self.answer_focus);
        }
        let focus_pair = answer_focus == Some(AnswerFocus::PairButton);
        let mut body = div().flex().flex_col().gap(px(10.));
        if !status.enabled && self.state.server_switch.is_none() {
            body = body.child(
                ui::notice(
                    t,
                    Icon::Info,
                    ryn_text::text!("settings-devices-turn-app-server-let-other"),
                    ryn_text::text!("settings-devices-devices-below-connect-again-when"),
                )
                .child(
                    small_button(
                        "turn-on",
                        Kind::Normal,
                        ryn_text::text!("settings-devices-turn-on"),
                    )
                    .build(t)
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.switch_server(true, cx)),
                    ),
                ),
            );
        }
        let mut rows: Vec<AnyElement> = Vec::new();
        for (index, request) in macs.requests.iter().enumerate() {
            let first = rows.is_empty();
            rows.push(
                self.pairing_request_row(t, index, request, first, now, cx)
                    .into_any_element(),
            );
        }
        for request in &macs.access_requests {
            let first = rows.is_empty();
            rows.push(
                self.access_request_row(t, request, first, now, cx)
                    .into_any_element(),
            );
        }
        for (index, mac) in macs.macs.iter().enumerate() {
            rows.push(
                self.mac_row(t, index, mac, rows.is_empty(), now, cx)
                    .into_any_element(),
            );
        }
        if rows.is_empty() {
            if status.enabled && !status.devices_unread {
                body = body.child(
                    ui::sm(t)
                        .pt(px(6.))
                        .child(ryn_text::text!("settings-devices-no-device-paired-yet")),
                );
            }
        } else {
            body = body.child(list(t).children(rows));
        }
        if status.enabled {
            body = body.child(
                div().flex().child(
                    small_button(
                        "pair-a-device",
                        Kind::Normal,
                        ryn_text::text!("settings-devices-pair-a-device"),
                    )
                    .icon(Icon::Plus)
                    .build(t)
                    .when(focus_pair, |b| b.track_focus(&self.answer_focus))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        let level = this.state.pairing_level;
                        this.open_pairing(level, cx)
                    })),
                ),
            );
            body = body.child(self.guests_can_see(t, status.guest_sees, cx));
        }
        body
    }

    fn guests_can_see(&self, t: &Theme, sees: GuestSees, cx: &mut Context<Self>) -> Stateful<Div> {
        type Change = fn(&mut GuestSees, bool);
        let switches: [(&str, &str, bool, Change); 3] = [
            (
                "guests-see-status",
                ryn_text::text!("settings-devices-guests-status"),
                sees.status,
                |sees, on| sees.status = on,
            ),
            (
                "guests-see-progress",
                ryn_text::text!("settings-devices-guests-progress"),
                sees.progress,
                |sees, on| sees.progress = on,
            ),
            (
                "guests-see-rating",
                ryn_text::text!("settings-devices-guests-rating"),
                sees.rating,
                |sees, on| sees.rating = on,
            ),
        ];
        let title = ryn_text::text!("settings-devices-guests-can-see");
        div()
            .id("guests-can-see")
            .debug_selector(|| "guests-can-see".into())
            .a11y(gpui::A11y::labeled(gpui::Role::Group, title))
            .mt(px(8.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(div().font_weight(FontWeight(600.)).child(title))
            .children(switches.map(|(id, name, on, change)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        ui::switch(t, id, on)
                            .a11y(gpui::A11y::labeled(gpui::Role::Switch, name).toggled(on))
                            .debug_selector(move || id.into())
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.server_call(
                                    move |backend| {
                                        actions::set_guest_sees(backend, |sees| change(sees, !on))
                                    },
                                    cx,
                                )
                            })),
                    )
                    .child(name.to_owned())
            }))
            .child(ui::sm(t).child(ryn_text::text!("settings-devices-guests-note")))
    }

    fn pairing_request_row(
        &self,
        t: &Theme,
        index: usize,
        request: &ryn_api::PairRequest,
        first: bool,
        now: ryn_api::Timestamp,
        cx: &mut Context<Self>,
    ) -> Div {
        let menu = SettingsMenu::RequestLevel {
            id: request.id.clone(),
            at: request.at,
        };
        let key = format!("{}-{}", request.id, request.at.0);
        let level = self.state.request_level(&request.id);
        let rid = request.id.clone();
        let level_menu = (self.menu.as_ref() == Some(&menu)).then(|| {
            self.level_menu(
                t,
                level,
                menu_name(&request.name),
                cx,
                move |this, level, cx| {
                    this.state.set_request_level(rid.clone(), level);
                    cx.notify();
                },
            )
        });
        let (allow, deny) = (request.clone(), request.clone());
        let at = request.at;
        list_row(t, first)
            .debug_selector(move || format!("request-row {index}"))
            .bg(c(t.colors.accent_wash))
            .child(tile(t.colors.win, t.colors.accent_ink).child(icon(
                device_icon(&request.name),
                15.,
                c(t.colors.accent_ink),
            )))
            // One spoken text: Orca does not read a text of fewer than three words, so it read only
            // " asks to connect", without the name.
            .child(
                row_text()
                    .a11y(spoken_text(actions::request_row_spoken(request, now)))
                    .child(
                        div()
                            .a11y_hidden()
                            .debug_selector(move || format!("request-asks {index}"))
                            .child(asks_to_connect(&request.name)),
                    )
                    .child(
                        ui::sm(t)
                            .a11y_hidden()
                            .child(state::requested_when(request.at, now)),
                    )
                    .child(
                        div()
                            .debug_selector(move || format!("request-number {index}"))
                            .a11y_hidden()
                            .mt(px(6.))
                            .tnum()
                            .font_family(t.text.number.family)
                            .text_size(px(20.))
                            .line_height(px(26.))
                            .font_weight(FontWeight(600.))
                            .child(theme::tracked(&request.grouped_number(), 0.06)),
                    )
                    .child(
                        ui::sm(t)
                            .a11y_hidden()
                            .text_color(c(t.colors.ink))
                            .child(request.same_number()),
                    ),
            )
            .child(anchor(
                self.level_button(
                    t,
                    row_id("request-level", &key),
                    level,
                    &request.name,
                    menu,
                    cx,
                ),
                level_menu,
                34.,
            ))
            .child(
                spoken_button(
                    small_button(
                        row_id("deny", &key),
                        Kind::Normal,
                        ryn_text::text!("settings-devices-deny"),
                    )
                    .build(t),
                    ryn_text::text!("settings-devices-deny-spoken", name = request.name.as_str()),
                    false,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let answer = this.state.request_answer(deny.id.clone(), at, false);
                    this.note_answer(Answered::pairing(&deny, false, answer.level));
                    this.answer_call(move |backend| actions::answer_request(backend, &answer), cx)
                })),
            )
            .child(
                spoken_button_described(
                    small_button(
                        row_id("allow", &key),
                        Kind::Primary,
                        ryn_text::text!("settings-devices-allow"),
                    )
                    .build(t),
                    ryn_text::text!(
                        "settings-devices-allow-spoken",
                        name = request.name.as_str()
                    ),
                    actions::allow_request_spoken(request),
                    false,
                )
                .debug_selector(move || format!("request-allow {index}"))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let answer = this.state.request_answer(allow.id.clone(), at, true);
                    this.note_answer(Answered::pairing(&allow, true, answer.level));
                    this.answer_call(move |backend| actions::answer_request(backend, &answer), cx)
                })),
            )
    }

    fn access_request_row(
        &self,
        t: &Theme,
        request: &ryn_api::AccessRequest,
        first: bool,
        now: ryn_api::Timestamp,
        cx: &mut Context<Self>,
    ) -> Div {
        let (allow, deny) = (
            actions::access_answer(request, true),
            actions::access_answer(request, false),
        );
        let key = format!("{}-{}", request.id, request.at.0);
        let (allowed, denied) = (
            Answered::access(request, true),
            Answered::access(request, false),
        );
        list_row(t, first)
            .bg(c(t.colors.accent_wash))
            .child(tile(t.colors.win, t.colors.accent_ink).child(icon(
                device_icon(&request.name),
                15.,
                c(t.colors.accent_ink),
            )))
            .child(
                row_text()
                    .a11y(spoken_text(actions::access_request_row_spoken(
                        request, now,
                    )))
                    .child(
                        div()
                            .a11y_hidden()
                            .flex()
                            .flex_wrap()
                            .child(
                                div()
                                    .font_weight(FontWeight(600.))
                                    .child(request.name.clone()),
                            )
                            .child(actions::asks_for_line(request)),
                    )
                    .child(
                        ui::sm(t)
                            .a11y_hidden()
                            .child(actions::access_request_line(request, now)),
                    ),
            )
            .child(
                spoken_button(
                    small_button(
                        row_id("access-deny", &key),
                        Kind::Normal,
                        ryn_text::text!("settings-devices-deny"),
                    )
                    .build(t),
                    ryn_text::text!("settings-devices-deny-spoken", name = request.name.as_str()),
                    false,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let answer = deny.clone();
                    this.note_answer(denied.clone());
                    this.answer_call(
                        move |backend| actions::answer_access_request(backend, &answer),
                        cx,
                    )
                })),
            )
            .child(
                spoken_button(
                    small_button(
                        row_id("access-allow", &key),
                        Kind::Primary,
                        ryn_text::text!("settings-devices-allow"),
                    )
                    .build(t),
                    ryn_text::text!(
                        "settings-devices-allow-spoken",
                        name = request.name.as_str()
                    ),
                    false,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let answer = allow.clone();
                    this.note_answer(allowed.clone());
                    this.answer_call(
                        move |backend| actions::answer_access_request(backend, &answer),
                        cx,
                    )
                })),
            )
    }

    fn mac_row(
        &mut self,
        t: &Theme,
        index: usize,
        mac: &PairedMac,
        first: bool,
        now: ryn_api::Timestamp,
        cx: &mut Context<Self>,
    ) -> Div {
        let menu = SettingsMenu::MacLevel(mac.id.clone());
        let id = mac.id.clone();
        let level_menu = (self.menu.as_ref() == Some(&menu)).then(|| {
            self.level_menu(
                t,
                mac.level,
                menu_name(&mac.name),
                cx,
                move |this, level, cx| {
                    let id = id.clone();
                    this.server_call(
                        move |backend| actions::set_mac_level(backend, &id, level),
                        cx,
                    )
                },
            )
        });
        let seen = state::device_seen_line(mac, now);
        let seen = if mac.connected {
            live_line(t, seen)
        } else {
            ui::sm(t).child(seen)
        };
        let focus = match self.state.answer_focus() {
            Some(AnswerFocus::Device(name)) => {
                self.state.macs.macs.iter().position(|m| m.name == name) == Some(index)
            }
            _ => false,
        };
        let (remove_id, remove_name) = (mac.id.clone(), mac.name.clone());
        list_row(t, first)
            .child(tile(t.colors.well, t.colors.ink_2).child(icon(
                device_icon(&mac.name),
                15.,
                c(t.colors.ink_2),
            )))
            .child(row_text().child(mac.name.clone()).child(seen))
            .child(anchor(
                self.level_button(
                    t,
                    row_id("mac-level", &mac.id),
                    mac.level,
                    &mac.name,
                    menu,
                    cx,
                )
                .when(focus, |b| b.track_focus(&self.answer_focus)),
                level_menu,
                34.,
            ))
            .child(
                spoken_button(
                    small_button(
                        row_id("remove-device", &mac.id),
                        Kind::Ghost,
                        ryn_text::text!("settings-devices-remove"),
                    )
                    .build(t),
                    ryn_text::text!("settings-devices-remove-spoken", name = mac.name.as_str()),
                    false,
                )
                .text_color(c(t.colors.negative))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.ask(
                        Confirm::RemoveDevice {
                            id: remove_id.clone(),
                            name: remove_name.clone(),
                        },
                        cx,
                    )
                })),
            )
    }

    fn level_button(
        &self,
        t: &Theme,
        id: impl Into<ElementId>,
        level: Level,
        device: &str,
        menu: SettingsMenu,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let open = self.menu.as_ref() == Some(&menu);
        let button = ui::button(id, Kind::Normal)
            .size(Size::Small)
            .label(level.label())
            .caret_of(11.)
            .pressed(open)
            .build(t);
        let spoken = ryn_text::text!(
            "settings-devices-level-spoken",
            name = device,
            level = level.label()
        );
        menu_button(button, spoken, open).on_click(
            cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_menu(menu.clone(), cx)),
        )
    }

    /// Without `name`, Orca names the menu by the caution under Admin.
    fn level_menu(
        &self,
        t: &Theme,
        current: Level,
        name: String,
        cx: &mut Context<Self>,
        choose: impl Fn(&mut Self, Level, &mut Context<Self>) + Clone + 'static,
    ) -> AnyElement {
        let mut m = ui::menu(t, "level-menu")
            .a11y(gpui::A11y::labeled(gpui::Role::Menu, name))
            .debug_selector(|| "level-menu".into())
            .w(px(340.));
        for level in Level::ALL {
            let choose = choose.clone();
            let chosen = level == current;
            let more = match level.caution() {
                Some(caution) => sentences(level.summary_spoken(), caution),
                None => level.summary_spoken().to_owned(),
            };
            let item = menu_choice(
                ui::menu_choice(
                    t,
                    ("level", level as usize),
                    level.label(),
                    level.summary(),
                    chosen,
                ),
                level.label(),
                Some(more.as_str()),
                chosen,
                &self.menu_focus,
            );
            if let Some(caution) = level.caution() {
                m = m.child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            item.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.menu = None;
                                choose(this, level, cx);
                            })),
                        )
                        .child(
                            div()
                                .a11y_hidden()
                                .flex()
                                .items_start()
                                .gap(px(5.))
                                .px(px(10.))
                                .pb(px(4.))
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .font_weight(FontWeight(500.))
                                .text_color(c(t.colors.warn))
                                .child(div().mt(px(2.)).child(icon(
                                    Icon::Alert,
                                    12.,
                                    c(t.colors.warn),
                                )))
                                .child(
                                    div()
                                        .debug_selector(|| "level-caution".into())
                                        .flex_1()
                                        .min_w_0()
                                        .child(caution),
                                ),
                        ),
                );
                continue;
            }
            m = m.child(
                item.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.menu = None;
                    choose(this, level, cx);
                })),
            );
        }
        m.into_any_element()
    }

    pub(super) fn server_call(
        &mut self,
        work: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.change(
            Touched::server(),
            Some(Change::Server),
            cx,
            work,
            |view, (), cx| {
                view.note_applied();
                view.load_devices(cx);
                shared::publish(Change::Server, cx);
            },
        );
    }

    fn note_answer(&mut self, answered: Answered) {
        self.state.answer_asked(answered);
        self.answer_moved = false;
    }

    pub(super) fn switch_server(&mut self, on: bool, cx: &mut Context<Self>) {
        self.state.begin_server_switch(on);
        self.change_with_reply(
            Touched::server(),
            cx,
            move |backend| actions::set_server_enabled(backend, on).map_err(setting_not_saved),
            |view, result, cx| {
                if result.is_ok() {
                    view.note_applied();
                }
                view.state.apply_server_switch(result);
                view.load_devices(cx);
                shared::publish(Change::Server, cx);
            },
            |reply| after_close_always(already_said, reply, Change::Server),
        );
        cx.notify();
    }

    /// The list loads again also when the server refuses the answer: another request replaced the
    /// shown one.
    pub(super) fn answer_call(
        &mut self,
        work: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.change_with_reply(
            Touched::server(),
            cx,
            |backend| {
                work(backend).map_err(not_done(|reason| {
                    ryn_text::text!("server-request-not-answered", reason = reason)
                }))
            },
            |view, answer, cx| {
                view.state.apply_answer(answer);
                view.load_devices(cx);
                shared::publish(Change::Server, cx);
            },
            |reply| after_close_always(already_said, reply, Change::Server),
        );
    }

    fn switch(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<Connection> + Send + 'static,
        done: impl FnOnce(&mut Self, Option<Connection>, &mut Context<Self>) + 'static,
    ) {
        self.state.message = None;
        cx.notify();
        let work = |backend: &dyn Backend| {
            work(backend).map_err(not_done(|reason| {
                ryn_text::text!("server-connection-not-changed", reason = reason)
            }))
        };
        let store = shared::open_stores(cx).begin_switch(work);
        background::run_past_close(
            &self.backend,
            cx,
            move |backend| store.run(backend),
            |_| true,
            move |view, switched, cx| {
                switched.show(|connection| {
                    let connection = view.take_result(already_said, connection);
                    done(view, connection, cx);
                    cx.notify();
                });
            },
            |switched| {
                switched.show(|connection| {
                    Some(match connection {
                        Ok(connection) => Change::Connection(connection),
                        Err(error) => Change::SettingNotStored(error.message),
                    })
                })
            },
        );
    }

    fn switched(&mut self, connection: Option<Connection>, cx: &mut Context<Self>) {
        if let Some(connection) = connection {
            self.connection_changed(connection, cx);
        }
    }

    fn connection_changed(&mut self, connection: Connection, cx: &mut Context<Self>) {
        self.set_connection(connection.clone(), cx);
        shared::publish(Change::Connection(connection), cx);
        self.load_devices(cx);
    }

    pub(super) fn connect_to_address(&mut self, cx: &mut Context<Self>) {
        let Some(address) = actions::typed_address(&self.address_input.read(cx).text()) else {
            return;
        };
        if !crate::switch_may_go_on(cx) {
            return;
        }
        self.state.running_connects += 1;
        let held = crate::held_before_switch(cx);
        self.switch(
            cx,
            move |backend| held.run_then(backend, |b| actions::connect_to(b, &address)),
            |view, connection, cx| {
                view.state.running_connects -= 1;
                view.switched(connection, cx);
            },
        );
    }

    pub(super) fn pair_with_code(&mut self, cx: &mut Context<Self>) {
        let typed = self.code_input.read(cx).text();
        if !self.state.can_pair(&typed) || !crate::switch_may_go_on(cx) {
            return;
        }
        let Some(code) = self.state.begin_pair_with_code(&typed) else {
            return;
        };
        self.code_input
            .update(cx, |input, cx| input.set_text("", cx));
        let held = crate::held_before_switch(cx);
        self.switch(
            cx,
            move |backend| held.run_then(backend, |b| actions::pair_with_code(b, &code)),
            |view, connection, cx| {
                view.state.pairing_runs = false;
                view.switched(connection, cx);
            },
        );
    }

    pub(super) fn ask_to_pair(&mut self, cx: &mut Context<Self>) {
        self.switch(cx, actions::ask_to_pair, Self::switched);
    }

    pub(super) fn ask_for_level(&mut self, level: Level, cx: &mut Context<Self>) {
        let ask = move |backend: &dyn Backend| {
            actions::ask_for_level(backend, level).map_err(not_done(|reason| {
                ryn_text::text!("server-request-not-sent", reason = reason)
            }))
        };
        let store = shared::open_stores(cx).begin_change(Touched::default(), ask);
        self.run_store(store, cx, Self::connection_changed, |connection| {
            Some(Change::Connection(connection.clone()))
        });
    }

    pub(super) fn forget_server(&mut self, id: String, cx: &mut Context<Self>) {
        self.switch(
            cx,
            move |backend| actions::forget_server(backend, &id),
            Self::switched,
        );
    }

    fn choose_this_mac(&mut self, cx: &mut Context<Self>) {
        match self.state.choose_this_mac() {
            actions::ThisMacChoice::Confirm(confirm) => self.ask(confirm, cx),
            actions::ThisMacChoice::UseThisMac => self.use_this_mac(cx),
            actions::ThisMacChoice::Chosen => cx.notify(),
        }
    }

    pub(super) fn use_this_mac(&mut self, cx: &mut Context<Self>) {
        if !crate::switch_may_go_on(cx) {
            return;
        }
        self.state.choosing_another = false;
        let unread = self.state.connection_unread();
        let held = crate::held_before_switch(cx);
        self.switch(
            cx,
            move |backend| held.run_then(backend, actions::use_this_mac),
            move |view, connection, cx| {
                let is_done = connection.is_some();
                view.switched(connection, cx);
                if unread && is_done {
                    shared::publish(Change::Libraries, cx);
                }
            },
        );
    }

    pub(super) fn save_port(&mut self, cx: &mut Context<Self>) {
        let text = self.port_input.read(cx).text();
        let Some(request) = self.state.listen_request(&text) else {
            cx.notify();
            return;
        };
        self.server_call(move |backend| actions::set_listen(backend, request), cx);
    }

    pub fn open_pairing(&mut self, level: Level, cx: &mut Context<Self>) {
        self.menu = None;
        self.state.begin_pairing(level);
        self.call(
            |reason| ryn_text::text!("server-code-not-made", reason = reason),
            cx,
            move |backend| actions::new_pairing_code(backend, level),
            |view, code, cx| {
                view.state.apply_pairing_code(code);
                cx.notify();
            },
        );
    }

    pub(super) fn close_pairing(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        self.state.end_pairing();
        self.load_devices(cx);
        shared::publish(Change::Server, cx);
    }

    pub fn typed_pairing_code(&self, cx: &App) -> String {
        self.code_input.read(cx).text().to_owned()
    }

    pub fn type_pairing_code(&mut self, digits: &str, cx: &mut Context<Self>) {
        self.code_input
            .update(cx, |input, cx| input.set_text(digits, cx));
        cx.notify();
    }

    pub fn type_address(&mut self, address: &str, cx: &mut Context<Self>) {
        self.state.choosing_another = true;
        self.address_input
            .update(cx, |input, cx| input.set_text(address, cx));
        cx.notify();
    }

    pub(super) fn render_pairing(
        &mut self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let code = self.state.pairing.clone()?;
        let colors = &t.colors;
        let menu_open = self.menu == Some(SettingsMenu::PairLevel);
        let level_menu = menu_open.then(|| {
            self.level_menu(
                t,
                code.level,
                ryn_text::text!("settings-devices-it-can").to_owned(),
                cx,
                |this, level, cx| this.open_pairing(level, cx),
            )
        });
        let label = |text: &str| ui::sm(t).w(px(110.)).flex_none().child(text.to_owned());
        let line = |name: &str, value: AnyElement| {
            div()
                .flex()
                .items_center()
                .gap(px(16.))
                .child(label(name))
                .child(div().flex_1().min_w_0().child(value))
        };
        let address = match code.addresses.first() {
            Some(address) => {
                let copied = address.clone();
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .tnum()
                            .font_family(t.text.number.family)
                            .text_size(px(17.))
                            .font_weight(FontWeight(600.))
                            .child(address.clone()),
                    )
                    .child(
                        small_button(
                            "copy-address",
                            Kind::Ghost,
                            ryn_text::text!("settings-devices-copy"),
                        )
                        .build(t)
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(copied.clone()))
                        }),
                    )
                    .into_any_element()
            }
            None => ui::sm(t)
                .text_color(c(colors.negative))
                .child(ryn_text::text!(
                    "settings-devices-mac-listens-itself-only-choose"
                ))
                .into_any_element(),
        };
        let shown = state::sheet_code(&code, &self.state.macs, ryn_api::Timestamp::now());
        let digits = |selector: &'static str| {
            div()
                .debug_selector(move || selector.into())
                .tnum()
                .font_family(t.text.number.family)
                .text_size(px(44.))
                .line_height(px(52.))
                .font_weight(FontWeight(600.))
                .child(theme::tracked(&shown.code, 0.08))
        };
        let code_line = match shown.closed {
            None => div()
                .flex()
                .flex_col()
                .child(digits("pairing-code"))
                .child(ui::sm(t).child(ryn_text::text!(
                    "settings-devices-code-works-also-after-done"
                ))),
            Some(message) => {
                // A bar, not a strikethrough: GPUI draws that at three quarters of the ascent,
                // below the middle of the digits.
                let closed = div()
                    .relative()
                    .text_color(c(colors.ink_2))
                    .opacity(0.45)
                    .child(digits("pairing-code-closed"))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(px(24.))
                            .h(px(2.))
                            .bg(c(colors.ink_2)),
                    );
                let level = code.level;
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(8.))
                    .child(closed)
                    .child(
                        div()
                            .debug_selector(|| "pairing-code-message".into())
                            .font_weight(FontWeight(500.))
                            .text_color(c(colors.negative))
                            .child(message),
                    )
                    .child(
                        small_button(
                            "pairing-new-code",
                            Kind::Normal,
                            ryn_text::text!("settings-devices-new-code"),
                        )
                        .build(t)
                        .debug_selector(|| "pairing-new-code".into())
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| this.open_pairing(level, cx),
                        )),
                    )
            }
        };
        let code_closed = shown.closed.is_some();
        let level_button = ui::button("pair-level", Kind::Normal)
            .label(code.level.label())
            .caret()
            .pressed(menu_open)
            .build(t)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.toggle_menu(SettingsMenu::PairLevel, cx)
            }));
        let footer_text = match &self.state.newly_paired {
            Some(name) => div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_color(c(colors.positive))
                .text_size(px(12.5))
                .child(icon(Icon::Check, 12., c(colors.positive)))
                .child(actions::paired_line(name)),
            None => ui::sm(t)
                .when(code_closed, |d| {
                    d.debug_selector(|| "pairing-foot-closed".into())
                })
                .child(shown.foot),
        };
        let sheet = div()
            .id("pairing-sheet")
            .debug_selector(|| "pairing-sheet".into())
            .occlude()
            .w(px(PAIR_SHEET))
            .max_w(gpui::relative(0.92))
            .flex()
            .flex_col()
            .rounded(px(14.))
            .bg(c(colors.panel))
            .shadow(theme::shadows(t.shadow.sheet))
            .child(sheet::head(
                t,
                ryn_text::text!("settings-devices-pair-a-device-2"),
                ryn_text::text!("settings-devices-other-device-connect-then-code"),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .py(px(20.))
                    .px(px(24.))
                    .child(line(ryn_text::text!("settings-devices-address"), address))
                    .child(if code_closed {
                        div()
                            .flex()
                            .items_start()
                            .gap(px(16.))
                            .child(label(ryn_text::text!("settings-devices-code")).pt(px(17.)))
                            .child(div().flex_1().min_w_0().child(code_line))
                    } else {
                        line(
                            ryn_text::text!("settings-devices-code"),
                            code_line.into_any_element(),
                        )
                    })
                    .child(line(
                        ryn_text::text!("settings-devices-it-can"),
                        div()
                            .flex()
                            .child(anchor(level_button, level_menu, 38.))
                            .into_any_element(),
                    ))
                    // Room for the open menu, so that it ends near the foot of the sheet.
                    .when(menu_open, |d| d.child(div().flex_none().h(px(124.)))),
            )
            .child(
                sheet::foot(t)
                    .child(footer_text)
                    .child(div().flex_1())
                    .child(
                        ui::button("pairing-done", Kind::Primary)
                            .label(ryn_text::text!("settings-devices-done"))
                            .build(t)
                            .on_click(
                                cx.listener(|this, _: &ClickEvent, _, cx| this.close_pairing(cx)),
                            ),
                    ),
            );
        Some(
            ui::scrim(t, "pairing-scrim")
                .items_start()
                .pt(px(40.))
                .px(px(24.))
                .child(sheet)
                .into_any_element(),
        )
    }
}

fn asks_to_connect(name: &str) -> gpui::StyledText {
    let bold = 0..name.len();
    gpui::StyledText::new(format!(
        "{name}{}",
        ryn_text::text!("settings-devices-asks-to-connect")
    ))
    .with_highlights([(
        bold,
        gpui::HighlightStyle {
            font_weight: Some(FontWeight(600.)),
            ..Default::default()
        },
    )])
}

#[cfg(test)]
#[path = "devices_this_mac_ends_a_connect_tests.rs"]
mod devices_this_mac_ends_a_connect_tests;
