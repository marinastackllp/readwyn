//! Settings › Other devices: Readwyn server (with its line "Network" and the menu bar
//! icon), "Show libraries from" (this Mac, or another device by address and pairing code),
//! the paired devices and their requests, the reader apps; on another device, "Your
//! access" and the books kept offline. "Pair a device…" opens the pairing code in a sheet.
//! `docs/information/server.md`, "Words in the UI", says when a text here says "server" and
//! when "device".

use ryn_api::{LinkState, PairedMac};
use ryn_view::settings::devices as actions;
use ryn_view::settings::devices::{AnswerFocus, Answered};

use super::*;

const PAIR_SHEET: f32 = 520.0;

/// The name of the menu of the access of the device `name` for a screen reader: "Access of
/// Sid’s iPad", the name of the button that opens it.
fn menu_name(name: &str) -> String {
    ryn_text::text!("settings-devices-level-menu-spoken", name = name)
}

/// GPUI keeps the focus and a started click by element ID: an ID with the index of the row
/// gives them to another device when the rows change places.
fn row_id(name: &'static str, key: &str) -> ElementId {
    (ElementId::from(name), key.to_owned()).into()
}

/// A text in sentences for a screen reader, in place of the drawn texts in it. The text is
/// the value of the label: AT-SPI gives the value of a label as its name, and not its label
/// (`label_comes_from_value` of AccessKit). A label with only a label is a text without
/// words, and Orca reads nothing of it as the focus goes into its panel.
fn spoken_text(text: String) -> gpui::A11y {
    gpui::A11y::new(gpui::Role::Label).value(text)
}

/// The warning under the line "Network" while other devices can reach the server
/// (`.notice.warn` on `SettingsMacs.dc.html`).
fn network_warning(t: &Theme, warning: String) -> Div {
    div()
        .flex()
        .items_start()
        .gap(px(12.))
        .px(px(12.))
        .py(px(8.))
        .rounded(px(12.))
        .bg(c(t.colors.warn_wash))
        // `.notice` keeps its 1 px border; `.notice.warn` only makes it transparent
        // (`quire.css`).
        .border_1()
        .border_color(c(t.colors.warn_wash))
        .child(
            div()
                .flex_none()
                .mt(px(1.))
                .child(icon(Icon::Alert, 16., c(t.colors.warn))),
        )
        // The text wraps in the box (`SettingsMacs.dc.html`): without a width of its own,
        // the line ran out of the box ("this computer" on Linux).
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
        // The parts of the server of this Mac stay until the app shows the libraries of the
        // other device, also after a failed Connect (`PairEnter.dc.html`).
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
            if level.can_save() {
                rows.add(
                    t,
                    ryn_text::text!("settings-devices-offline-books"),
                    None,
                    self.offline_books(t, cx),
                );
            }
            // The setting keeps its state: the line says what the server of this Mac
            // does (`SettingsRemoteServerOn.dc.html`).
            let (line, note) = actions::server_while_remote(self.state.server.as_ref());
            rows.add(
                t,
                ryn_text::text!("settings-devices-app-server"),
                None,
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(div().text_color(c(t.colors.ink_2)).child(line))
                    .child(ui::sm(t).child(note)),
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

    /// The group "Readwyn server" of this Mac, from top to bottom: the switch line, the
    /// notes, "This Mac: …", the line "Network" with its error and its warning, and the
    /// checkbox of the icon in the menu bar or the tray (`SettingsMacs.dc.html`). The tab
    /// has four groups. The focus order follows the drawn order.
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
        // The settings or the key of the server do not parse: "Reset…", a small
        // `.btn-danger` under the message (`SettingsMacsDamaged.dc.html`,
        // `SettingsMacsKeyDamaged.dc.html`). Its alert says what goes.
        if let Some(file) = parts.reset {
            body = body.child(
                div().flex().child(
                    small_button(
                        "reset-damaged-file",
                        Kind::Danger,
                        ryn_text::text!("settings-reset"),
                    )
                    .build(t)
                    .debug_selector(|| "reset-damaged-file".into())
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.ask(Confirm::ResetFile { file }, cx)
                        },
                    )),
                ),
            );
        }
        if let Some(warning) = parts.warning {
            body = body.child(network_warning(t, warning));
        }
        if parts.paused {
            // The note of the pause, with its button at the end of the box
            // (`SettingsMacsPaused.dc.html`).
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

    /// The switch line of the group "Readwyn server", then its notes and "This Mac: …".
    fn server_switch(
        &mut self,
        t: &Theme,
        status: &ServerStatus,
        parts: &actions::ServerParts,
        cx: &mut Context<Self>,
    ) -> Div {
        // The switch moves at the click, and says "Starting…" or "Stopping…" until the
        // status of the server shows the new setting (`SettingsMacsStarting.dc.html`).
        let on = self.state.server_switch_on();
        let switching = self.state.server_switch_line();
        let mut head = div()
            .flex()
            .items_center()
            .gap(px(12.))
            // The switch says the name of the server, not only "On" or "Off" beside it.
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
            // A screen reader hears the line in sentences, with the noun of each request:
            // the drawn "1 asks to connect" names nobody that asks. A long line wraps to a
            // second line before it ends with "…".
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
        // The code field goes away when the pairing ends: the focus goes to the card of the
        // other device, not to the frame of the window.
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
        // A choice of one: the chosen item is the one tab stop of the group, and the arrow
        // keys choose the other item and take the focus with them. The arrows act only on
        // the items, not in the address field under "Another device".
        let this_mac = radio_item(this_mac, !another, &self.radio_focus[0]);
        // The radio group has a gap of 6 px only while Another device is chosen
        // (`PairEnter.dc.html`); with This Mac the two options touch (`SettingsMacs.dc.html`).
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
        // The card of a connected device sits 8 px under "Another device" (`.lst` with
        // `margin-top: 8px` on `SettingsRemoteRead.dc.html`); the address field of the
        // pairing screens sits 14 px under it.
        let card = connection.shows_another_mac();
        let mut detail = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(if card { 8. } else { 14. }))
            // The radio button says the name: the drawn copy is hidden, or flat review
            // reads "Another device" twice.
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
                // `.sm.neg`, 8 px under the card (`SettingsRemoteFlushStopped.dc.html`).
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
                    // The code field takes the keys as soon as it shows: the user types
                    // the code without a click first.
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
                            // The code field shows only after Connect: the button says that
                            // it comes next.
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
        // `.sm.neg` (`PairWrongServer.dc.html`).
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
                    // The line wraps in the column: a text in a flex row does not shrink
                    // below its one line, and a translation or a long name of a device
                    // can be wider than the column.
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
            // This Mac closed the connection before it sent anything: a server with
            // another key than the pinned key.
            if let Some(note) = connection.message_note() {
                entry = entry.child(
                    ui::sm(t)
                        .debug_selector(|| "address-note".into())
                        .child(note),
                );
            }
            // The pin of a paired device refused it: "Forget Sid’s iMac…", a small
            // `.btn-danger` 4 px under the note (`PairWrongServer.dc.html`).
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

    /// The well where the user types the code that the other device shows (`.cbx`).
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
            // `PairHeadless.dc.html`: the command as code, on the window ground.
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
        let actions::CodeBoxes {
            digits,
            current: next,
        } = actions::code_boxes(&self.code_input.read(cx).text());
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
            // The field takes the keys over the boxes, and draws nothing. The flex row
            // stretches the field to the height of the boxes, so a click anywhere on a
            // box focuses it.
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
                            .build(t)
                            .on_click(
                                cx.listener(|this, _: &ClickEvent, _, cx| this.pair_with_code(cx)),
                            ),
                    )
                    .child(
                        ui::button("ask-to-pair", Kind::Link)
                            .label(actions::ask_to_pair_label(&name))
                            .build(t)
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.connection_call(actions::ask_to_pair, cx)
                            })),
                    ),
            )
    }

    /// The well while this Mac waits for Allow (`PairWaiting.dc.html`): the device, where
    /// its owner allows the request, the pairing number with what to check, and Cancel.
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
        // "Disconnect…" says the device and its state: it takes the focus when a pairing
        // ends, and so the reader hears that the pairing worked. The state has no address:
        // the line of the card says it once.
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
                    this.connection_call(actions::check_connection, cx)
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
            // The text wraps in the column of the form, beside the pill
            // (`SettingsRemoteAdmin.dc.html`): the row takes the width of the column, and
            // the text the rest of the row. Without a width of its own, the long text of
            // the Admin level ran past the right edge of the window. The level and what it
            // allows are one text in sentences, with the drawn texts hidden: Orca does not
            // read the level alone, a text of one word.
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
            body = body.child(
                button.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.connection_call(move |backend| actions::ask_for_level(backend, next), cx)
                })),
            );
        }
        body
    }

    fn offline_books(&mut self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let any = self.state.offline.books > 0;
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
            .child(ui::sm(t).child(actions::offline_note(&self.state.connection.name)))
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
            let mut m = ui::menu(t, "listen-menu").w(px(300.));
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
        // The line "Network" of the group "Readwyn server", 4 px lower than the gap of the
        // group (`SettingsMacs.dc.html`). The menu and the field say their names: the drawn
        // labels are hidden, or flat review reads them twice. Each label stays with its
        // control: a line without room wraps between the two pairs.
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
        // The row of an answered request goes with its Allow or Deny button: the focus goes
        // in the same frame to the access button of the device, else to "Pair a device…".
        // Otherwise it falls to the window, and Orca says only "Settings frame".
        let answer_focus = self.state.answer_focus();
        if answer_focus.is_some() && !self.answer_moved {
            self.answer_moved = true;
            window.focus(&self.answer_focus);
        }
        let focus_pair = answer_focus == Some(AnswerFocus::PairButton);
        let mut body = div().flex().flex_col().gap(px(10.));
        // While the server starts, the notice with "Turn on" does not show
        // (`SettingsMacsStarting.dc.html`).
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
            if status.enabled {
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
        }
        body
    }

    /// The row of a request to pair: the name of the device, when it asked, the pairing
    /// number and what to check, the level of access, Deny, and Allow.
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
            // The text of the row is one label in sentences, with the drawn texts
            // hidden: otherwise Orca reads only " asks to connect", without the
            // name, a text of fewer than three words. Allow says the pairing number
            // and what to check.
            .child(
                row_text()
                    .a11y(spoken_text(actions::request_row_spoken(request, now)))
                    // One text, the name in bold: a long message wraps between
                    // its words, and the no-break space at its start keeps the name
                    // with the first word.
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
                    // The pairing number and what to check (`SettingsMacs.dc.html`,
                    // `.pnum`).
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
                // Allow says the pairing number and what to check: no other tab
                // stop reaches the number.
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

    /// The row of a request for more access of a paired device: the name, what it asks for,
    /// Deny, and Allow.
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
            // The text of the row is one label in sentences, as for a request to pair.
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
        // The access button of the device whose request the owner answered gets the focus
        // when the row of the request goes ([`SettingsState::answer_focus`]): the first row
        // with that name.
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
        // The button says the device whose access it chooses.
        let spoken = ryn_text::text!(
            "settings-devices-level-spoken",
            name = device,
            level = level.label()
        );
        menu_button(button, spoken, open).on_click(
            cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_menu(menu.clone(), cx)),
        )
    }

    /// The menu of the access levels. `name` is the name of the menu for a screen reader:
    /// the name of the button that opens it ("Access of Sid’s iPad"). Without a name, Orca
    /// names the menu by the caution under Admin.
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
            // The menu opens on the chosen level, and the chosen level says that it is.
            let chosen = level == current;
            // The caution of a level is a sentence of its item: nothing that is not an item
            // is a node of the menu, and the drawn caution is hidden. The item says a
            // sentence that stands alone: the menu opens on Read, whose drawn line starts
            // with "Also".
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
                                // Without a width of its own, the text runs on one line
                                // past the right edge of the menu (`PairCode.dc.html`
                                // wraps it).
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

    fn server_call(
        &mut self,
        work: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.note_applied();
        self.state.message = None;
        self.call(None, cx, work, |view, (), cx| {
            view.load_devices(cx);
            shared::publish(Change::Server, cx);
        });
    }

    /// Notes the request that the owner answers now: its row goes with the focused button,
    /// and the focus then goes to a control that stays ([`SettingsState::answer_focus`]).
    fn note_answer(&mut self, answered: Answered) {
        self.state.answer_asked(answered);
        self.answer_moved = false;
    }

    /// Turns Readwyn server on or off. The switch moves at once, and the state line says
    /// "Starting…" or "Stopping…" until the status of the server shows the new setting.
    fn switch_server(&mut self, on: bool, cx: &mut Context<Self>) {
        self.note_applied();
        self.state.message = None;
        self.state.begin_server_switch(on);
        self.call(
            None,
            cx,
            move |backend| Ok(actions::set_server_enabled(backend, on)),
            |view, result, cx| {
                view.state.apply_server_switch(result);
                view.load_devices(cx);
                shared::publish(Change::Server, cx);
            },
        );
        cx.notify();
    }

    /// Answers a request that the list shows (`answer_request`, `answer_access_request`),
    /// then loads the requests again. The list loads them again also when the server
    /// refuses the answer because another request replaced the shown one: the list then
    /// shows the request that waits now, with the message of the server.
    fn answer_call(
        &mut self,
        work: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.state.message = None;
        self.call(
            None,
            cx,
            move |backend| Ok(work(backend)),
            |view, answer, cx| {
                view.state.apply_answer(answer);
                view.load_devices(cx);
                shared::publish(Change::Server, cx);
            },
        );
    }

    fn connection_call(
        &mut self,
        work: impl FnOnce(&dyn Backend) -> ApiResult<Connection> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.state.message = None;
        self.call(None, cx, work, |view, connection, cx| {
            view.set_connection(connection.clone(), cx);
            shared::publish(Change::Connection(connection), cx);
            view.load_devices(cx);
        });
    }

    pub(super) fn connect_to_address(&mut self, cx: &mut Context<Self>) {
        let Some(address) = actions::typed_address(&self.address_input.read(cx).text()) else {
            return;
        };
        if !crate::switch_may_go_on(cx) {
            return;
        }
        self.connection_call(move |backend| actions::connect_to(backend, &address), cx);
    }

    pub(super) fn pair_with_code(&mut self, cx: &mut Context<Self>) {
        if !crate::switch_may_go_on(cx) {
            return;
        }
        let code = actions::typed_code(&self.code_input.read(cx).text());
        self.code_input
            .update(cx, |input, cx| input.set_text("", cx));
        self.connection_call(move |backend| actions::pair_with_code(backend, &code), cx);
    }

    /// Forgets the pinned key of server `id` after it refused the device at the address.
    pub(super) fn forget_server(&mut self, id: String, cx: &mut Context<Self>) {
        self.connection_call(move |backend| actions::forget_server(backend, &id), cx);
    }

    /// "This Mac" of "Show libraries from", by a click or an arrow key.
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
        self.connection_call(actions::use_this_mac, cx);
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
            None,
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

    /// Types `digits` in the pairing code, for the screen captures.
    pub fn type_pairing_code(&mut self, digits: &str, cx: &mut Context<Self>) {
        self.code_input
            .update(cx, |input, cx| input.set_text(digits, cx));
        cx.notify();
    }

    /// Types `address` in the address of another device, for the screen captures.
    pub fn type_address(&mut self, address: &str, cx: &mut Context<Self>) {
        self.state.choosing_another = true;
        self.address_input
            .update(cx, |input, cx| input.set_text(address, cx));
        cx.notify();
    }

    /// The pairing sheet (`PairCode`): the address and the code to type on the other
    /// device, and the level that the device gets.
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
        let shown = state::sheet_code(&code, &self.state.macs);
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
            // `PairCodeLocked.dc.html`: the closed code struck through, the message, and
            // New code.
            Some(message) => {
                // GPUI draws a strikethrough at three quarters of the ascent, below the
                // middle of the digits. The line of the board (2 px through the middle of
                // the digits) is a bar of its own: 25 px down the line of 52 px.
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
                    // `PairCode.dc.html`: while the menu of "It can" is open, the body
                    // keeps a space of 120 px after the row, with the gap of 18 px of
                    // `.sh-b` before it, so the menu ends near the foot of the sheet. The
                    // gap here is 14 px, so the space is 124 px.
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

/// "Sid's MacBook Air asks to connect": the name in bold, then the message, which starts
/// with a no-break space (`settings-devices-asks-to-connect`).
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
