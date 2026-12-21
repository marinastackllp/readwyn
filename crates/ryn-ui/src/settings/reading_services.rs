//! Settings › Reading services: the reading services, for example Goodreads, with Connect…,
//! Disconnect…, and the developer key of each service (`SettingsReadingServices.dc.html`,
//! `SettingsLibrariesServiceKey.dc.html`). The sheet of the key is in `service_key.rs`. The
//! sync with a service runs from the Sync screen.

use super::*;

impl SettingsWindow {
    pub(super) fn render_services(&mut self, t: &Theme, cx: &mut Context<Self>) -> Rows {
        let mut rows = Rows::new(self.one_column);
        let rows_of = (!self.state.services.is_empty()).then(|| self.service_list(t, cx));
        let note = ryn_text::text!("settings-libraries-services-sync-screen");
        let services = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .children(rows_of)
            .child(ui::sm(t).child(note));
        let label = ryn_text::text!("settings-libraries-reading-services");
        rows.add(t, label, None, services);
        rows
    }

    fn service_list(&mut self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let mut services = list(t);
        for (index, service) in self.state.services.clone().into_iter().enumerate() {
            let letter = service
                .name
                .chars()
                .next()
                .map(|c| c.to_lowercase().to_string())
                .unwrap_or_default();
            let mut text = row_text().child(service.name.clone());
            let id = |what: &str| SharedString::from(format!("service-{what}-{index}"));
            let step = state::service_step(&service, self.state.connecting.as_deref());
            // "Developer key…" opens the sheet of the key (`SettingsReadingServices.dc.html`): a
            // service that takes a key and has one.
            let key_button = (service.developer_key.takes_a_key()
                && step != state::ServiceStep::NeedsKey)
                .then(|| {
                    let opened = service.clone();
                    small_button(
                        id("key"),
                        Kind::Ghost,
                        ryn_text::text!("settings-libraries-developer-key"),
                    )
                    .build(t)
                    .debug_selector(move || format!("service-key-{index}"))
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, window, cx| {
                            this.open_service_key(&opened, window, cx)
                        },
                    ))
                });
            let action = match step {
                state::ServiceStep::NeedsKey => {
                    text = text.child(
                        ui::sm(t).child(ryn_text::text!("settings-libraries-needs-developer-key")),
                    );
                    let opened = service.clone();
                    small_button(
                        id("add-key"),
                        Kind::Normal,
                        ryn_text::text!("settings-libraries-add-key"),
                    )
                    .build(t)
                    .debug_selector(move || format!("service-add-key-{index}"))
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, window, cx| {
                            this.open_service_key(&opened, window, cx)
                        },
                    ))
                }
                state::ServiceStep::Connected(scope) => {
                    text = text.child(
                        // `SettingsReadingServices.dc.html` wraps the scope of Goodreads to a
                        // second line; a longer translation takes a third.
                        live_lines(t, scope, 3)
                            .debug_selector(move || format!("service-line-{index}")),
                    );
                    let (sid, name) = (service.id.clone(), service.name.clone());
                    let spoken = ryn_text::text!(
                        "settings-libraries-disconnect-spoken",
                        name = name.as_str()
                    );
                    spoken_button(
                        small_button(
                            id("disconnect"),
                            Kind::Normal,
                            ryn_text::text!("settings-libraries-disconnect"),
                        )
                        .build(t),
                        spoken,
                        false,
                    )
                    .debug_selector(move || format!("service-disconnect-{index}"))
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.ask(
                                Confirm::DisconnectService {
                                    id: sid.clone(),
                                    name: name.clone(),
                                },
                                cx,
                            )
                        },
                    ))
                }
                state::ServiceStep::Connecting => {
                    text = text.child(ui::sm(t).child(ryn_text::text!(
                        "settings-libraries-allow-access-browser-then-click"
                    )));
                    let sid = service.id.clone();
                    small_button(
                        id("finish"),
                        Kind::Primary,
                        ryn_text::text!("settings-libraries-finish-connecting"),
                    )
                    .build(t)
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            let sid = sid.clone();
                            this.call(
                                None,
                                cx,
                                move |backend| settings_actions::finish_connect(backend, &sid),
                                |view, (), cx| {
                                    view.state.apply_finish_connect();
                                    view.load_services(cx);
                                    shared::publish(Change::Services, cx);
                                },
                            );
                        },
                    ))
                }
                state::ServiceStep::NotConnected => {
                    text = text.child(
                        ui::sm(t).child(ryn_text::text!("settings-libraries-not-connected")),
                    );
                    let sid = service.id.clone();
                    spoken_button(
                        small_button(
                            id("connect"),
                            Kind::Normal,
                            ryn_text::text!("settings-libraries-connect"),
                        )
                        .build(t),
                        ryn_text::text!(
                            "settings-libraries-connect-spoken",
                            name = service.name.as_str()
                        ),
                        false,
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            let sid = sid.clone();
                            this.call(
                                None,
                                cx,
                                move |backend| settings_actions::begin_connect(backend, sid),
                                |view, (sid, start), cx| {
                                    view.state.apply_begin_connect(sid);
                                    cx.open_url(&start.url);
                                },
                            );
                        },
                    ))
                }
            };
            services = services.child(
                list_row(t, index == 0)
                    .child(
                        tile(t.colors.well, t.colors.ink_2)
                            .text_size(px(13.))
                            .child(letter),
                    )
                    .child(text)
                    .children(key_button)
                    .child(action),
            );
        }
        services
    }
}
