use ryn_api::ServiceInfo;
use ryn_view::settings::service_key as actions;

use super::*;

const SHEET: f32 = 520.0;

pub struct ServiceKeyFields {
    key_input: Entity<TextInput>,
    secret_input: Entity<TextInput>,
}

impl ServiceKeyFields {
    pub(super) fn new(
        cx: &mut Context<SettingsWindow>,
    ) -> (ServiceKeyFields, Vec<gpui::Subscription>) {
        let key_input = cx.new(|cx| {
            TextInput::new("", cx)
                .bare()
                .a11y_label(ryn_text::text!("settings-service-key-key"))
        });
        let secret_input = cx.new(|cx| {
            TextInput::new("", cx)
                .bare()
                .a11y_label(ryn_text::text!("settings-service-key-secret"))
        });
        let on_event =
            |this: &mut SettingsWindow, event: &InputEvent, cx: &mut Context<SettingsWindow>| {
                match event {
                    InputEvent::Submitted(_) => this.save_service_key(cx),
                    InputEvent::Changed(_) => cx.notify(),
                }
            };
        let subscriptions = vec![
            cx.subscribe(&key_input, move |this, _, event: &InputEvent, cx| {
                on_event(this, event, cx)
            }),
            cx.subscribe(&secret_input, move |this, _, event: &InputEvent, cx| {
                on_event(this, event, cx)
            }),
        ];
        (
            ServiceKeyFields {
                key_input,
                secret_input,
            },
            subscriptions,
        )
    }
}

fn closed_key(reply: actions::KeyReply, service: String, tried: &OpenTry) -> Option<Change> {
    match reply.saved.refusal() {
        Some(message) => Some(Change::SettingNotStored(message)),
        None => {
            tried.saved();
            Some(Change::ServiceKey(service))
        }
    }
}

impl SettingsWindow {
    pub fn open_service_key(
        &mut self,
        service: &ServiceInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu = None;
        self.state.service_key.open(service);
        for input in [&self.keys.key_input, &self.keys.secret_input] {
            input.update(cx, |input, cx| input.set_text("", cx));
        }
        window.focus(&self.keys.key_input.focus_handle(cx));
        cx.notify();
    }

    pub fn type_service_key(&mut self, key: &str, secret: &str, cx: &mut Context<Self>) {
        self.keys
            .key_input
            .update(cx, |input, cx| input.set_text(key, cx));
        self.keys
            .secret_input
            .update(cx, |input, cx| input.set_text(secret, cx));
        cx.notify();
    }

    pub fn show_service_key_refused(&mut self, message: &str, cx: &mut Context<Self>) {
        let keys = &mut self.state.service_key;
        if let Some(sheet) = &keys.sheet {
            let tried = Setting::ServiceKey(&sheet.service).at(&self.state.connection);
            let tried = self.state.notices.begin(tried);
            let reply = actions::KeyReply {
                sheet: sheet.number,
                saved: actions::KeySaved::Refused(message.to_owned()),
            };
            keys.apply_key_saved(reply, &tried);
        }
        cx.notify();
    }

    pub(super) fn close_service_key(&mut self, cx: &mut Context<Self>) {
        self.state.service_key.close();
        for input in [&self.keys.key_input, &self.keys.secret_input] {
            input.update(cx, |input, cx| input.set_text("", cx));
        }
        cx.notify();
    }

    pub fn save_service_key(&mut self, cx: &mut Context<Self>) {
        let key = self.keys.key_input.read(cx).text();
        let secret = self.keys.secret_input.read(cx).text();
        let Some(request) = self.state.service_key.save_request(&key, &secret) else {
            return;
        };
        cx.notify();
        let service = request.service.clone();
        let told = service.clone();
        let tried = self.begin_try(Setting::ServiceKey(&service));
        let of_closed = tried.clone();
        self.change_with_reply(
            Touched::service(&service),
            cx,
            move |backend| actions::save_service_key(backend, &request),
            move |view, reply, cx| view.apply_service_key(service, reply, &tried, cx),
            move |reply| closed_key(reply, told, &of_closed),
        );
    }

    pub(super) fn remove_service_key(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.service_key.remove_request() else {
            return;
        };
        cx.notify();
        let service = request.service.clone();
        let told = service.clone();
        let tried = self.begin_try(Setting::ServiceKey(&service));
        let of_closed = tried.clone();
        self.change_with_reply(
            Touched::service(&service),
            cx,
            move |backend| actions::remove_service_key(backend, &request),
            move |view, reply, cx| view.apply_service_key(service, reply, &tried, cx),
            move |reply| closed_key(reply, told, &of_closed),
        );
    }

    fn apply_service_key(
        &mut self,
        service: String,
        reply: actions::KeyReply,
        tried: &OpenTry,
        cx: &mut Context<Self>,
    ) {
        if self.state.service_key.apply_key_saved(reply, tried) {
            if self.state.service_key.sheet.is_none() {
                self.close_service_key(cx);
            }
            shared::publish(Change::ServiceKey(service), cx);
        }
    }

    pub(super) fn render_service_key_sheet(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let sheet = self.state.service_key.sheet.clone()?;
        let colors = &t.colors;
        let can_save = self.state.service_key.can_save(
            &self.keys.key_input.read(cx).text(),
            &self.keys.secret_input.read(cx).text(),
        );
        let labelled = |label: &'static str, input: &Entity<TextInput>| {
            div()
                .flex()
                .flex_col()
                .child(ui::lbl(t, label, false))
                .child(field(t, input, window, cx).tnum())
        };
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .py(px(20.))
            .px(px(24.))
            .child(labelled(
                ryn_text::text!("settings-service-key-key"),
                &self.keys.key_input,
            ))
            .child(
                labelled(
                    ryn_text::text!("settings-service-key-secret"),
                    &self.keys.secret_input,
                )
                .child(
                    ui::sm(t)
                        .mt(px(6.))
                        .child(sheet.kept_line(&self.state.connection)),
                ),
            );
        if let Some(note) = sheet.disconnect_note() {
            body = body.child(ui::sm(t).child(note));
        }
        if let Some(error) = sheet.error.clone() {
            body = body.child(
                ui::sm(t)
                    .text_color(c(colors.negative))
                    .debug_selector(|| "service-key-error".into())
                    .child(error),
            );
        }
        let mut foot = sheet::foot(t);
        if sheet.saved {
            foot = foot.child(
                ui::button("service-key-remove", Kind::Ghost)
                    .label(ryn_text::text!("settings-service-key-remove"))
                    .disabled(sheet.busy)
                    .build(t)
                    .text_color(c(colors.negative))
                    .debug_selector(|| "service-key-remove".into())
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.remove_service_key(cx)),
                    ),
            );
        }
        let save_label = if sheet.busy {
            ryn_text::text!("settings-service-key-checking")
        } else {
            ryn_text::text!("settings-service-key-save")
        };
        foot = foot
            .child(div().flex_1())
            .child(
                ui::button("service-key-cancel", Kind::Normal)
                    .label(ryn_text::text!("settings-service-key-cancel"))
                    .build(t)
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.close_service_key(cx)),
                    ),
            )
            .child(
                ui::button("service-key-save", Kind::Primary)
                    .label(save_label)
                    .disabled(!can_save)
                    .build(t)
                    .debug_selector(|| "service-key-save".into())
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_service_key(cx))),
            );
        let panel = div()
            .id("service-key-sheet")
            .debug_selector(|| "service-key-sheet".into())
            .occlude()
            .w(px(SHEET))
            .max_w(gpui::relative(0.92))
            .flex()
            .flex_col()
            .rounded(px(14.))
            .bg(c(colors.panel))
            .shadow(theme::shadows(t.shadow.sheet))
            .child(sheet::head(t, sheet.title(), sheet.intro()))
            .child(body)
            .child(foot);
        Some(
            ui::scrim(t, "service-key-scrim")
                .items_start()
                .pt(px(40.))
                .px(px(24.))
                .child(panel)
                .into_any_element(),
        )
    }
}
