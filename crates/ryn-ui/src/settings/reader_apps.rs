//! Settings › Other devices › Reader apps, after "Paired devices": the switch "Share with
//! reader apps (OPDS)", the address of the catalogue with its port, the notice of the
//! network, the reader apps with "Currently reading" and Remove…, and the sheet "Add a
//! reader app…" (`SettingsReaderApps`, `SettingsReaderAppsOff`, `SettingsReaderAppsServerOff`,
//! `SettingsReaderAppsThisMac`, `OpdsAdd`, `OpdsAdded`, `OpdsRemove`).
//! `docs/information/server.md`, "Reader apps (OPDS)", says why the catalogue has no HTTPS.
//!
//! - The switch is dimmed while Readwyn server is off, and the part then tells the user to
//!   turn it on.
//! - The address with Copy and the field "Catalogue port" show while both settings are on.
//!   "Add a reader app…" shows only while both settings are on. The list of the reader apps
//!   with Remove…, which asks first, shows also while a setting is off.
//! - The notice under the address comes from `ReaderApps::notice` and `CatalogueNotice`: a
//!   warning while the listening address is not this Mac only (anything on that network can
//!   reach the catalogue, and the reader apps send their password in clear; it names the
//!   network of "Network" as the warning of the server does), and a note while it is this
//!   Mac only (only apps on this Mac can reach the catalogue; choose a network in "Network").
//!   A port that the catalogue cannot hold shows its error in red (`ReaderApps::listen_error`).
//! - "Other names" (`ReaderApps::names`, `Backend::set_reader_app_names`) holds the other
//!   names of this Mac that the catalogue answers, separated by commas or spaces. Return
//!   saves the field. `crates/ryn-server/src/opds/names.rs` gives the rules of a name and
//!   `MAX_NAMES`: a wrong name, or too many names, give an error, and the setting stays as it
//!   was. The note under the field says that the address and the `.local` name of this Mac
//!   always work.

use ryn_api::{NewReaderApp, ReaderApp};
use ryn_view::settings::reader_apps::{self as actions, ReaderAppSheet, ReaderAppsState};

use super::*;

const SHEET: f32 = 520.0;

pub struct ReaderAppsView {
    pub state: ReaderAppsState,
    port_input: Entity<TextInput>,
    names_input: Entity<TextInput>,
    name_input: Entity<TextInput>,
}

impl ReaderAppsView {
    pub(super) fn new(
        cx: &mut Context<SettingsWindow>,
    ) -> (ReaderAppsView, Vec<gpui::Subscription>) {
        // The port field says its name: otherwise Orca says its sample port as its name.
        let port_input = cx.new(|cx| {
            TextInput::new("7314", cx)
                .bare()
                .a11y_label(ryn_text::text!("settings-reader-apps-port"))
        });
        let names_input = cx.new(|cx| {
            TextInput::new(
                ryn_text::text!("settings-reader-apps-other-names-example"),
                cx,
            )
            .bare()
        });
        let name_input = cx.new(|cx| {
            TextInput::new(
                ryn_text::text!("settings-reader-apps-kindle-scribe-koreader"),
                cx,
            )
            .bare()
        });
        let subscriptions = vec![
            cx.subscribe(&port_input, |this, _, event: &InputEvent, cx| {
                if let InputEvent::Submitted(_) = event {
                    this.save_reader_app_port(cx);
                }
            }),
            cx.subscribe(&names_input, |this, _, event: &InputEvent, cx| {
                if let InputEvent::Submitted(_) = event {
                    this.save_reader_app_names(cx);
                }
            }),
            cx.subscribe(&name_input, |this, _, event: &InputEvent, cx| match event {
                InputEvent::Submitted(_) => this.add_reader_app(cx),
                InputEvent::Changed(_) => cx.notify(),
            }),
        ];
        (
            ReaderAppsView {
                state: ReaderAppsState::default(),
                port_input,
                names_input,
                name_input,
            },
            subscriptions,
        )
    }
}

impl SettingsWindow {
    pub(super) fn load_reader_apps(&mut self, cx: &mut Context<Self>) {
        self.call(
            Some(("reader-apps", Self::load_reader_apps)),
            cx,
            actions::load_reader_apps,
            |view, apps, cx| {
                if let Some(port) = view.opds.state.apply_reader_apps(apps) {
                    view.opds
                        .port_input
                        .update(cx, |input, cx| input.set_text(&port, cx));
                }
                if let Some(names) = view.opds.state.names_text() {
                    view.opds
                        .names_input
                        .update(cx, |input, cx| input.set_text(&names, cx));
                }
                cx.notify();
            },
        );
    }

    fn reader_app_call(
        &mut self,
        work: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.state.message = None;
        self.call(None, cx, work, |view, (), cx| view.load_reader_apps(cx));
    }

    fn save_reader_app_port(&mut self, cx: &mut Context<Self>) {
        let text = self.opds.port_input.read(cx).text();
        let Some(port) = self.state.typed_port(&text) else {
            cx.notify();
            return;
        };
        self.reader_app_call(
            move |backend| actions::set_reader_app_port(backend, port),
            cx,
        );
    }

    fn save_reader_app_names(&mut self, cx: &mut Context<Self>) {
        let names = actions::typed_names(&self.opds.names_input.read(cx).text());
        self.reader_app_call(
            move |backend| actions::set_reader_app_names(backend, &names),
            cx,
        );
    }

    pub fn open_add_reader_app(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        self.opds.state.show_add(false);
        self.opds
            .name_input
            .update(cx, |input, cx| input.set_text("", cx));
        window.focus(&self.opds.name_input.focus_handle(cx));
        cx.notify();
    }

    /// Types `name` in the sheet "Add a reader app", for the screen captures.
    pub fn type_reader_app_name(&mut self, name: &str, cx: &mut Context<Self>) {
        self.opds
            .name_input
            .update(cx, |input, cx| input.set_text(name, cx));
        cx.notify();
    }

    /// Adds the reader app of the sheet. The sheet then shows its password.
    pub fn add_reader_app(&mut self, cx: &mut Context<Self>) {
        let typed = self.opds.name_input.read(cx).text();
        let Some(request) = self.opds.state.add_request(&typed) else {
            return;
        };
        self.state.message = None;
        self.call(
            None,
            cx,
            move |backend| actions::add_reader_app(backend, &request),
            |view, added, cx| {
                view.opds.state.apply_added(added);
                view.load_reader_apps(cx);
            },
        );
    }

    /// Shows the sheet of a reader app that was added, for the screen captures.
    pub fn show_added_reader_app(&mut self, added: NewReaderApp, cx: &mut Context<Self>) {
        self.opds.state.apply_added(added);
        cx.notify();
    }

    pub(super) fn close_reader_app_sheet(&mut self, cx: &mut Context<Self>) {
        self.opds.state.close_sheet();
        self.load_reader_apps(cx);
    }

    pub(super) fn reader_apps_part(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(apps) = self.opds.state.apps.clone() else {
            return ui::sm(t)
                .pt(px(6.))
                .child(ryn_text::text!("settings-reader-apps-loading"));
        };
        let colors = &t.colors;
        let sharing = apps.sharing;
        let shown = actions::sharing_switch(&apps);
        let switch = if shown.enabled {
            ui::switch(t, "reader-apps-switch", shown.on).on_click(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.reader_app_call(
                        move |backend| actions::set_reader_app_sharing(backend, !sharing),
                        cx,
                    )
                },
            ))
        } else {
            ui::switch_inactive(t, "reader-apps-switch")
        };
        let mut body = div().flex().flex_col().gap(px(10.)).child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(switch)
                .child(ryn_text::text!(
                    "settings-reader-apps-share-reader-apps-opds"
                )),
        );
        body = body.child(ui::sm(t).child(shown.note));
        if shown.on {
            let mut line = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.))
                .mt(px(4.))
                .child(ui::sm(t).child(ryn_text::text!("settings-reader-apps-address")));
            if let Some(address) = apps.address() {
                let copied = address.to_owned();
                line = line
                    .child(
                        div()
                            .tnum()
                            .font_family(t.text.number.family)
                            .font_weight(FontWeight(600.))
                            .child(address.to_owned()),
                    )
                    .child(
                        small_button(
                            "copy-catalogue",
                            Kind::Ghost,
                            ryn_text::text!("settings-reader-apps-copy"),
                        )
                        .build(t)
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(copied.clone()))
                        }),
                    );
            }
            line = line
                .child(div().flex_1())
                // The field says the name: the drawn copy is hidden, or flat review reads it twice.
                .child(
                    ui::sm(t)
                        .a11y_hidden()
                        .child(ryn_text::text!("settings-reader-apps-port")),
                )
                .child(
                    div()
                        .w(px(80.))
                        .tnum()
                        .font_family(t.text.number.family)
                        .child(field(t, &self.opds.port_input, window, cx)),
                );
            body = body.child(line);
            if let Some(error) = &apps.listen_error {
                body = body.child(
                    ui::sm(t)
                        .text_color(c(colors.negative))
                        .child(error.clone()),
                );
            }
            body = body
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(ui::sm(t).child(ryn_text::text!("settings-reader-apps-other-names")))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .debug_selector(|| "reader-app-names".into())
                                .child(field(t, &self.opds.names_input, window, cx)),
                        ),
                )
                .child(ui::sm(t).child(ryn_text::text!("settings-reader-apps-other-names-note")));
            if let Some(notice) = apps.notice() {
                // The warning names the network of the line "Network", as the warning of
                // the server does.
                let networks = self
                    .state
                    .server
                    .as_ref()
                    .map_or(&[][..], |s| s.networks.as_slice());
                let text = notice.text(networks);
                let (fill, edge, glyph, mark) = if notice.is_warning() {
                    (colors.warn_wash, colors.warn_wash, Icon::Alert, colors.warn)
                } else {
                    (colors.well, colors.line, Icon::Info, colors.icon)
                };
                body = body.child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(12.))
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(12.))
                        .bg(c(fill))
                        .border_1()
                        .border_color(c(edge))
                        .child(div().mt(px(1.)).child(icon(glyph, 16., c(mark))))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(12.5))
                                .line_height(px(17.))
                                .child(text),
                        ),
                );
            }
        }
        let now = ryn_api::Timestamp::now();
        if apps.apps.is_empty() {
            if shown.on {
                body = body.child(ui::sm(t).child(ryn_text::text!(
                    "settings-reader-apps-no-reader-apps-yet-add"
                )));
            }
        } else {
            let rows: Vec<AnyElement> = apps
                .apps
                .iter()
                .enumerate()
                .map(|(index, app)| {
                    self.reader_app_row(t, index, app, now, cx)
                        .into_any_element()
                })
                .collect();
            body = body.child(list(t).children(rows));
        }
        if shown.on {
            body = body.child(
                div().flex().child(
                    small_button(
                        "add-reader-app",
                        Kind::Normal,
                        ryn_text::text!("settings-reader-apps-add-a-reader-app"),
                    )
                    .icon(Icon::Plus)
                    .build(t)
                    .debug_selector(|| "add-reader-app".into())
                    .on_click(cx.listener(
                        |this, _: &ClickEvent, window, cx| this.open_add_reader_app(window, cx),
                    )),
                ),
            );
        }
        body
    }

    fn reader_app_row(
        &mut self,
        t: &Theme,
        index: usize,
        app: &ReaderApp,
        now: ryn_api::Timestamp,
        cx: &mut Context<Self>,
    ) -> Div {
        let (id, reading) = (app.id.clone(), app.currently_reading);
        let (remove_id, remove_name) = (app.id.clone(), app.name.clone());
        list_row(t, index == 0)
            .child(tile(t.colors.well, t.colors.ink_2).child(icon(
                Icon::Device,
                15.,
                c(t.colors.ink_2),
            )))
            .child(
                row_text()
                    .child(app.name.clone())
                    .child(ui::sm(t).child(state::reader_app_seen_line(app, now))),
            )
            .child(
                div()
                    .id(("reader-app-reading", index))
                    .debug_selector(move || format!("reader-app-reading {index}"))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .cursor_pointer()
                    .child(ui::check(
                        t,
                        if reading {
                            ui::Check::On
                        } else {
                            ui::Check::Off
                        },
                    ))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .line_height(px(17.))
                            .child(ryn_text::text!("settings-reader-apps-currently-reading")),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        let id = id.clone();
                        this.reader_app_call(
                            move |backend| {
                                actions::set_reader_app_currently_reading(backend, &id, !reading)
                            },
                            cx,
                        )
                    })),
            )
            .child(
                small_button(
                    ("remove-reader-app", index),
                    Kind::Ghost,
                    ryn_text::text!("settings-reader-apps-remove"),
                )
                .build(t)
                .debug_selector(move || format!("remove-reader-app {index}"))
                .text_color(c(t.colors.negative))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.ask(
                        Confirm::RemoveReaderApp {
                            id: remove_id.clone(),
                            name: remove_name.clone(),
                        },
                        cx,
                    )
                })),
            )
    }

    /// The sheet "Add a reader app" (`OpdsAdd`), and then its sign-in (`OpdsAdded`).
    pub(super) fn render_reader_app_sheet(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let sheet = self.opds.state.sheet.clone()?;
        let colors = &t.colors;
        let header = |title: String, text: &str| sheet::head(t, title, text.to_owned());
        let footer = || sheet::foot(t).child(div().flex_1());
        let (head, body, foot) = match sheet {
            ReaderAppSheet::Add { currently_reading } => {
                let named = self
                    .opds
                    .state
                    .can_add(&self.opds.name_input.read(cx).text());
                let body = div()
                    .flex()
                    .flex_col()
                    .gap(px(18.))
                    .py(px(20.))
                    .px(px(24.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(ui::lbl(
                                t,
                                ryn_text::text!("settings-reader-apps-name"),
                                false,
                            ))
                            .child(field(t, &self.opds.name_input, window, cx))
                            .child(ui::sm(t).mt(px(6.)).child(ryn_text::text!(
                                "settings-reader-apps-name-helps-you-tell-reader"
                            ))),
                    )
                    .child(
                        option_row(
                            t,
                            "add-reader-app-reading",
                            Mark::Check(currently_reading),
                            ryn_text::text!("settings-reader-apps-show-currently-reading"),
                            Some(
                                ryn_text::text!("settings-reader-apps-reader-app-also-lists-books")
                                    .into(),
                            ),
                        )
                        .debug_selector(|| "add-reader-app-reading".into())
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.opds.state.show_add(!currently_reading);
                                cx.notify();
                            },
                        )),
                    );
                let mut add = ui::button("add-reader-app-go", Kind::Primary)
                    .label(ryn_text::text!("settings-reader-apps-add"));
                if !named {
                    add = add.disabled(true);
                }
                let foot = footer()
                    .child(
                        ui::button("add-reader-app-cancel", Kind::Normal)
                            .label(ryn_text::text!("settings-reader-apps-cancel"))
                            .build(t)
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.close_reader_app_sheet(cx)
                            })),
                    )
                    .child(
                        add.build(t)
                            .debug_selector(|| "add-reader-app-go".into())
                            .on_click(
                                cx.listener(|this, _: &ClickEvent, _, cx| this.add_reader_app(cx)),
                            ),
                    );
                (
                    header(
                        ryn_text::text!("settings-reader-apps-add-a-reader-app-2").to_owned(),
                        ryn_text::text!("settings-reader-apps-app-makes-user-name-password"),
                    ),
                    body,
                    foot,
                )
            }
            ReaderAppSheet::Added(added) => {
                let label = |text: &str| ui::sm(t).w(px(110.)).flex_none().child(text.to_owned());
                let value = |id: &'static str, text: String| {
                    let copied = text.clone();
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .tnum()
                                .font_family(t.text.number.family)
                                .text_size(px(15.))
                                .font_weight(FontWeight(600.))
                                .child(text),
                        )
                        .child(
                            small_button(
                                id,
                                Kind::Ghost,
                                ryn_text::text!("settings-reader-apps-copy"),
                            )
                            .build(t)
                            .on_click(move |_, _, cx| {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                    copied.clone(),
                                ))
                            }),
                        )
                };
                let line = |name: &str, content: Div| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(16.))
                        .child(label(name))
                        .child(div().flex_1().min_w_0().child(content))
                };
                let address = match added.address.clone() {
                    Some(address) => value("copy-reader-address", address),
                    None => ui::sm(t)
                        .text_color(c(colors.negative))
                        .child(ryn_text::text!(
                            "settings-reader-apps-catalogue-off-turn-share-reader"
                        )),
                };
                let body = div()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .py(px(20.))
                    .px(px(24.))
                    .child(line(
                        ryn_text::text!("settings-reader-apps-address"),
                        address,
                    ))
                    .child(line(
                        ryn_text::text!("settings-reader-apps-user-name"),
                        value("copy-reader-user", added.app.user.clone()),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(16.))
                            .child(
                                label(ryn_text::text!("settings-reader-apps-password")).pt(px(4.)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(value("copy-reader-password", added.password.clone()))
                                    .child(ui::sm(t).child(ryn_text::text!(
                                        "settings-reader-apps-shows-only-now-if-you"
                                    ))),
                            ),
                    );
                let foot = footer().child(
                    ui::button("reader-app-done", Kind::Primary)
                        .label(ryn_text::text!("settings-reader-apps-done"))
                        .build(t)
                        .debug_selector(|| "reader-app-done".into())
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.close_reader_app_sheet(cx)
                        })),
                );
                (
                    header(
                        added.app.name.clone(),
                        ryn_text::text!("settings-reader-apps-reader-app-add-opds-catalogue"),
                    ),
                    body,
                    foot,
                )
            }
        };
        let sheet = div()
            .id("reader-app-sheet")
            .debug_selector(|| "reader-app-sheet".into())
            .occlude()
            .w(px(SHEET))
            .max_w(gpui::relative(0.92))
            .flex()
            .flex_col()
            .rounded(px(14.))
            .bg(c(colors.panel))
            .shadow(theme::shadows(t.shadow.sheet))
            .child(head)
            .child(body)
            .child(foot);
        Some(
            ui::scrim(t, "reader-app-scrim")
                .items_start()
                .pt(px(40.))
                .px(px(24.))
                .child(sheet)
                .into_any_element(),
        )
    }
}
