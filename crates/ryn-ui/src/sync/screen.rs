use gpui::{ObjectFit, StyledImage, img, svg};
use ryn_api::{DeviceInfo, ServiceInfo, Timestamp};
use ryn_view::settings::state::Tab;
use ryn_view::sync::{self as view, DirectionCard};
use ryn_view::sync::{DeviceOption, EjectRequest};

use crate::device_art;
use crate::window::prelude::*;

const SIDE_MARGIN: f32 = 28.0;
const BODY_MAX: f32 = 920.0 - 2.0 * SIDE_MARGIN;
const NAME_FIELD_MIN: f32 = 160.0;

/// The button of the review speaks the text of this notice (`view::direction_spoken`).
fn eject_notice(t: &Theme, waits: &view::EjectNotice, cx: &mut Context<LibraryWindow>) -> Div {
    let eject = ui::button("sync-card-eject", Kind::Normal)
        .size(Size::Small)
        .label(ryn_text::text!("sync-screen-eject-device"))
        .build(t)
        .debug_selector(|| "sync-card-eject".into())
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.eject_device(window, cx)));
    ui::notice_shell(t, ui::NoticeKind::Warn, Icon::Eject)
        .debug_selector(|| "sync-eject-notice".into())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .a11y_hidden()
                        .font_weight(FontWeight(600.))
                        .child(waits.title.clone()),
                )
                .child(ui::sm(t).a11y_hidden().child(waits.text.clone()))
                .child(div().flex().mt(px(8.)).child(eject)),
        )
}

impl LibraryWindow {
    pub(crate) fn render_sync(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // The button takes the focus after this frame, so that a screen reader gets the new name
        // and the result once, and not as changes of a focused button.
        if let Some(direction) = self.focus.sync_result.take() {
            cx.spawn_in(window, async move |this, cx| {
                let _ = this.update_in(cx, |this, window, cx| {
                    this.focus_applied_button(direction, window, cx)
                });
            })
            .detach();
        }
        let held = [SyncDirection::FromDevice, SyncDirection::ToDevice]
            .into_iter()
            .find(|direction| self.focus.sync_card(*direction).is_focused(window));
        let device = self.state.sync.device().cloned();
        let mut toolbar = ui::toolbar(t, false)
            .child(ui::h1(t, ryn_text::text!("sync-screen-sync")))
            .child(div().flex_1());
        let shown = device.as_ref().filter(|d| !d.needs_access);
        if let Some(device) = shown {
            let sync = &self.state.sync;
            let well = view::device_well(
                device,
                sync.registered(),
                sync.known_of(device),
                sync.waiting_for_eject(),
            );
            toolbar = toolbar.child(
                described(
                    ui::button("eject-device", Kind::Normal)
                        .icon(Icon::Eject)
                        .label(ryn_text::text!("sync-screen-eject-device"))
                        .build(t),
                    view::device_spoken(&well),
                )
                .track_focus(&self.focus.sync_eject)
                .on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.eject_device(window, cx)),
                ),
            );
        }
        let toolbar = toolbar.children(crate::chrome::bar_controls(
            t,
            self.chrome,
            crate::chrome::Set::All,
        ));
        let mut body = div()
            .w_full()
            .max_w(px(BODY_MAX))
            .flex()
            .flex_col()
            .gap(px(28.));
        match &device {
            None => {
                body = body.child(self.no_device_box(t));
                if !self.state.sync.known.is_empty() {
                    body = body.child(self.your_devices(t, cx));
                }
            }
            Some(device) if device.blocked.is_some() => {
                body = body
                    .child(self.device_box(t, device, window, cx))
                    .children(self.blocked_panel(t, device, cx));
            }
            Some(device) if device.needs_access => {
                body = body
                    .child(self.device_box(t, device, window, cx))
                    .child(self.access_panel(t, device, cx))
                    .children(self.device_options(t, device, cx));
            }
            Some(device) => {
                body = body
                    .child(self.device_box(t, device, window, cx))
                    .child(self.direction_section(t, device, held, cx))
                    .children(self.unavailable_section(t, device))
                    .children(self.device_only(t, device, window, cx))
                    .children(self.device_options(t, device, cx));
            }
        }
        if self.state.library.current.is_some()
            && self.state.is_admin()
            && !self.state.sync.services.is_empty()
        {
            body = body.child(self.reading_services(t, cx));
        }
        if device.is_some() && !self.state.sync.recent.is_empty() {
            body = body.child(self.recent_syncs(t));
        }
        self.page(t)
            .child(toolbar)
            .child(
                div()
                    .id("sync-page")
                    .debug_selector(|| "sync-page".into())
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.lists.sync_scroll)
                    .pt(px(12.))
                    .px(px(SIDE_MARGIN))
                    .pb(px(48.))
                    .child(body),
            )
            .into_any_element()
    }

    fn device_box(
        &self,
        t: &Theme,
        device: &DeviceInfo,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = &t.colors;
        let sync = &self.state.sync;
        let well = view::device_well(
            device,
            sync.registered(),
            sync.known_of(device),
            sync.waiting_for_eject(),
        );
        let renamable = sync
            .rename_target()
            .is_some_and(|k| sync.known_of(device).is_some_and(|d| d.key == k.key));
        let renaming = renamable && sync.renames();
        let title = if renaming {
            self.device_name_field(t, window, cx)
        } else {
            device_title(t, &well.title)
        };
        let rename = (renamable && !renaming).then(|| {
            ui::button("device-rename", Kind::Ghost)
                .size(Size::Small)
                .label(ryn_text::text!("sync-screen-rename"))
                .build(t)
                .a11y(gpui::A11y::labeled(
                    gpui::Role::Button,
                    ryn_text::text!("sync-screen-rename-spoken", device = well.title.as_str()),
                ))
                .debug_selector(|| "device-rename".into())
                .track_focus(&self.focus.sync_rename)
                .flex_none()
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.start_device_rename(window, cx)
                }))
        });
        div()
            .debug_selector(|| "sync-device".into())
            .flex()
            .items_center()
            .gap(px(24.))
            .px(px(24.))
            .py(px(20.))
            .rounded(px(12.))
            .bg(c(colors.well))
            .child(
                img(device_art::device_art(
                    well.art.as_deref(),
                    device_art::ArtColours::of(t),
                ))
                .flex_none()
                .w(px(66.))
                .h(px(92.))
                .object_fit(ObjectFit::Contain),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .flex_1()
                    .min_w_0()
                    .child(title)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .font_weight(FontWeight(500.))
                            .text_color(c(colors.positive))
                            .child(crate::window::sidebar::live_dot(t))
                            .child(well.connection),
                    )
                    .child(ui::sm(t).child(well.facts)),
            )
            .children(rename)
    }

    fn device_name_field(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let input = &self.inputs.device_name;
        let focused = input.focus_handle(cx).is_focused(window);
        div()
            .debug_selector(|| "device-name-edit".into())
            .flex()
            .items_center()
            .gap(px(8.))
            .max_w(px(480.))
            .on_action(
                cx.listener(|this, _: &crate::input::CloseMenu, window, cx| {
                    this.cancel_device_rename(window, cx)
                }),
            )
            .child(
                ui::inp(t, false, focused)
                    .flex_1()
                    .min_w(px(NAME_FIELD_MIN))
                    .child(
                        div()
                            .debug_selector(|| "device-name-field".into())
                            .flex_1()
                            .min_w_0()
                            .child(input.clone()),
                    ),
            )
            .child(
                ui::button("device-name-save", Kind::Primary)
                    .size(Size::Small)
                    .label(ryn_text::text!("sync-screen-save"))
                    .build(t)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.save_device_name(window, cx)
                    })),
            )
            .child(
                ui::button("device-name-cancel", Kind::Normal)
                    .size(Size::Small)
                    .label(ryn_text::text!("sync-screen-cancel"))
                    .build(t)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.cancel_device_rename(window, cx)
                    })),
            )
    }

    pub fn start_device_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.state.sync.start_rename() else {
            return;
        };
        let input = self.inputs.device_name.clone();
        input.update(cx, |input, cx| {
            input.set_text(&name, cx);
            input.select_all_text(cx);
        });
        window.focus(&input.focus_handle(cx));
        cx.notify();
    }

    pub fn save_device_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.state.sync.renames() {
            return;
        }
        let name = self.inputs.device_name.read(cx).text();
        let request = self.state.sync.rename_request(&name);
        window.focus(&self.focus.sync_rename);
        cx.notify();
        let Some(request) = request else {
            return;
        };
        let asked = request.clone();
        let store = ryn_view::sync::actions::begin_rename_device(&open_stores(cx), request);
        let step = Step::quiet("device-name", self.state.place_of_computer(), &asked.key);
        self.store_result_before_quit(step, cx, store, move |view, result, cx| match result {
            Ok(()) => crate::shared::publish(crate::shared::Change::Ereaders, cx),
            Err(error) => view.state.apply_rename_failed(&asked, error),
        });
    }

    pub fn cancel_device_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.sync.cancel_rename();
        window.focus(&self.focus.sync_rename);
        cx.notify();
    }

    pub fn scroll_sync_to_end(&self) {
        self.lists.sync_scroll.scroll_to_bottom();
    }

    pub fn scroll_review_to_end(&self) {
        self.lists.review_scroll.scroll_to_bottom();
    }

    fn blocked_panel(&self, t: &Theme, device: &DeviceInfo, cx: &mut Context<Self>) -> Option<Div> {
        let colors = &t.colors;
        let (title, message) = view::blocked_message(device)?;
        Some(
            div()
                .debug_selector(|| "sync-blocked".into())
                .flex()
                .flex_col()
                .gap(px(16.))
                .p(px(24.))
                .rounded(px(14.))
                .border_1()
                .border_color(c(colors.line))
                .bg(c(colors.win))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(14.))
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(px(40.))
                                .rounded(px(10.))
                                .bg(c(colors.well))
                                .child(icon(Icon::Info, 18., c(colors.ink_2))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(px(16.))
                                        .line_height(px(22.))
                                        .font_weight(FontWeight(600.))
                                        .child(title),
                                )
                                .child(div().text_color(c(colors.ink_2)).child(message)),
                        ),
                )
                .child(
                    div().flex().pl(px(54.)).child(
                        ui::button("device-try-again", Kind::Primary)
                            .label(ryn_text::text!("sync-try-again"))
                            .build(t)
                            .debug_selector(|| "device-try-again".into())
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.check_devices_now(cx)
                            })),
                    ),
                ),
        )
    }
    /// After an eject this box takes the focus (`Self::ejected`). It holds the focus handle of the
    /// Sync screen only while no sheet or alert of the screen does.
    fn no_device_box(&self, t: &Theme) -> Div {
        let sync = &self.state.sync;
        let holds = sync.dialog.is_none() && !sync.eject_alert;
        div()
            .debug_selector(|| "sync-no-device".into())
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Group,
                    ryn_text::text!("sync-screen-no-device-connected"),
                )
                .description(ryn_text::text!(
                    "sync-screen-connect-kobo-kindle-sync-reads"
                )),
            )
            .when(holds, |d| d.track_focus(&self.focus.sync_focus))
            .flex()
            .items_center()
            .gap(px(24.))
            .p(px(24.))
            .rounded(px(14.))
            .border(px(1.5))
            .border_dashed()
            .border_color(c(t.colors.ctrl_line))
            .child(
                img(device_art::no_device_art(device_art::ArtColours::of(t)))
                    .flex_none()
                    .w(px(66.))
                    .h(px(92.))
                    .object_fit(ObjectFit::Contain),
            )
            .child(
                div()
                    .a11y_hidden()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .min_w_0()
                    .child(device_title(
                        t,
                        ryn_text::text!("sync-screen-no-device-connected"),
                    ))
                    .child(
                        div()
                            .debug_selector(|| "sync-no-device-text".into())
                            .text_color(c(t.colors.ink_2))
                            .child(ryn_text::text!(
                                "sync-screen-connect-kobo-kindle-sync-reads"
                            )),
                    ),
            )
    }

    fn your_devices(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let now = Timestamp::now();
        let mut list = card(t);
        for (i, device) in self.state.sync.known.iter().enumerate() {
            list = list.child(
                card_row(t, i == 0)
                    .child(small_reader(t, device.art.as_deref()))
                    .child(row_text(
                        t,
                        div().child(device.name.clone()),
                        Some(view::known_device_line(device, now, ryn_api::local_offset)),
                    ))
                    .child(
                        described(
                            ui::button(("device-options", i), Kind::Ghost)
                                .size(Size::Small)
                                .label(ryn_text::text!("sync-screen-options"))
                                .build(t),
                            device.name.clone(),
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, _, cx| {
                                this.open_settings_at(Some(Tab::Ereaders), cx)
                            },
                        )),
                    ),
            );
        }
        section(t, ryn_text::text!("sync-screen-your-devices"), None).child(list)
    }

    fn access_panel(&self, t: &Theme, device: &DeviceInfo, cx: &mut Context<Self>) -> Div {
        let colors = &t.colors;
        let mount = device.mount_point.clone();
        div()
            .debug_selector(|| "sync-access".into())
            .flex()
            .flex_col()
            .gap(px(16.))
            .p(px(24.))
            .rounded(px(14.))
            .bg(c(colors.accent_wash))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(40.))
                            .rounded(px(10.))
                            .bg(c(colors.win))
                            .child(icon(Icon::Key, 16., c(colors.accent_ink))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .line_height(px(22.))
                                    .font_weight(FontWeight(600.))
                                    .child(ryn_text::text!(
                                        "sync-screen-give-access",
                                        name = device.name.as_str()
                                    )),
                            )
                            .child(
                                div()
                                    .text_color(c(colors.ink_2))
                                    .child(view::pick_once_text(device)),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.))
                    .pl(px(54.))
                    .child(
                        ui::button("device-access", Kind::Primary)
                            .label(ryn_text::text!(
                                "sync-screen-select",
                                name = device.name.as_str()
                            ))
                            .build(t)
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.choose_device_access(mount.clone(), cx)
                            })),
                    )
                    .child(
                        ui::sm(t)
                            .child(ryn_text::text!("sync-screen-finder-window-opens-at-device")),
                    ),
            )
    }

    fn direction_section(
        &self,
        t: &Theme,
        device: &DeviceInfo,
        held: Option<SyncDirection>,
        cx: &mut Context<Self>,
    ) -> Div {
        let mount = &device.mount_point;
        let maker = view::maker_of(device);
        let lacks: Vec<ryn_api::DeviceFeature> =
            device.unavailable.iter().map(|u| u.feature).collect();
        let library = self.state.sync_library_name();
        let facts = view::CardFacts {
            maker: &maker,
            known_maker: view::named_maker(device).is_some(),
            kind: device.kind,
            lacks: &lacks,
            library: &library,
            books_to_add: self.state.sync.device_books_to_add(),
            shares_no_book: self.state.sync.shares_no_book(),
            placed_highlights: self.state.sync.placed_highlights_of(mount),
            count_failed: self.state.sync.count_failed_of(mount),
        };
        let cards = view::direction_cards(
            self.state.sync.counts_of(mount),
            self.state.applied_sync(mount),
            &facts,
            Timestamp::now(),
        );
        let first_send = view::offers_a_first_send(&cards, self.state.library.library_total());
        let mut grid = div().flex().flex_wrap().gap(px(16.));
        for card in cards {
            let holds = held == Some(card.direction);
            grid = grid.child(self.direction_card(t, &card, mount.clone(), holds, cx));
        }
        experimental_section(
            t,
            ryn_text::text!("sync-screen-choose-what-to-sync"),
            Some(ryn_text::text!(
                "sync-screen-run-either-direction-first-only"
            )),
        )
        .gap(px(12.))
        .child(grid)
        .child(if first_send {
            self.first_send_notice(t, &maker, cx)
        } else {
            ui::notice_of(
                t,
                ui::NoticeKind::Info,
                Icon::Info,
                ryn_text::text!("sync-screen-where-two-differ-target-takes"),
                ryn_text::text!("sync-screen-so-order-matters-after-you"),
            )
        })
    }

    fn first_send_notice(&self, t: &Theme, maker: &str, cx: &mut Context<Self>) -> Div {
        let send = self.state.sync.device_marks().map_or_else(
            || ryn_text::text!("library-send-to-device").to_owned(),
            |marks| marks.send_label,
        );
        ui::notice_of(
            t,
            ui::NoticeKind::Info,
            Icon::Info,
            &ryn_text::text!("sync-screen-send-a-book-first", maker = maker),
            &ryn_text::text!("sync-screen-how-to-send", button = send.as_str()),
        )
        .debug_selector(|| "sync-first-send".into())
        .child(
            ui::button("sync-open-library", Kind::Normal)
                .size(Size::Small)
                .label(ryn_text::text!("sync-screen-open-library"))
                .build(t)
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.open_place(Screen::Library, window, cx)
                })),
        )
    }

    fn direction_card(
        &self,
        t: &Theme,
        card: &DirectionCard,
        mount: PathBuf,
        holds: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = &t.colors;
        let direction = card.direction;
        let (id, card_id) = match direction {
            SyncDirection::FromDevice => ("sync-from-device", "sync-from-device-panel"),
            SyncDirection::ToDevice => ("sync-to-device", "sync-to-device-panel"),
        };
        let device_node = node(t)
            .bg(c(colors.well))
            .border_1()
            .border_color(c(colors.line))
            .child(
                div()
                    .w(px(16.))
                    .h(px(20.))
                    .rounded(px(3.))
                    .border(px(1.5))
                    .border_color(c(colors.ink_2)),
            );
        let readwyn_node =
            node(t)
                .bg(c(colors.accent))
                .child(icon(Icon::Mark, 22., c(colors.on_accent)));
        let arrow = svg()
            .path(Icon::FlowArrow.path())
            .flex_none()
            .w(px(28.))
            .h(px(12.))
            .text_color(c(colors.ink_2));
        let flow = div().flex().items_center().gap(px(10.));
        let flow = if card.done {
            flow.child(node(t).bg(c(colors.positive_wash)).child(icon(
                Icon::Check,
                18.,
                c(colors.positive),
            )))
        } else {
            match direction {
                SyncDirection::FromDevice => {
                    flow.child(device_node).child(arrow).child(readwyn_node)
                }
                SyncDirection::ToDevice => flow.child(readwyn_node).child(arrow).child(device_node),
            }
        };
        let count = match (card.done, card.count) {
            _ if card.count_failed.is_some() => div()
                .flex_1()
                .min_w(px(180.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .debug_selector(move || format!("{id}-count-failed"))
                .child(
                    ui::sm(t)
                        .a11y_hidden()
                        .text_color(c(colors.negative))
                        .child(ryn_text::text!("sync-screen-count-failed")),
                )
                .child(ui::sm(t).a11y_hidden().children(card.count_failed.clone()))
                .into_any_element(),
            _ if card.carries_nothing => ui::sm(t)
                .a11y_hidden()
                .child(ryn_text::text!("sync-screen-no-changes"))
                .into_any_element(),
            _ if card.none_shared => ui::sm(t)
                .a11y_hidden()
                .child(ryn_text::text!("sync-screen-none-shared"))
                .into_any_element(),
            (true, _) => ui::sm(t)
                .a11y_hidden()
                .text_color(c(colors.positive))
                .child(ryn_text::text!("sync-screen-up-to-date"))
                .into_any_element(),
            (false, _) if card.places.is_some() => ui::sm(t)
                .a11y_hidden()
                .children(card.places.clone())
                .into_any_element(),
            (false, Some(count)) => {
                let (line, bold) = view::direction_count(count.changes, count.books);
                ui::sm(t)
                    .tnum()
                    .a11y_hidden()
                    .child(gpui::StyledText::new(line).with_highlights([(
                        bold,
                        gpui::HighlightStyle {
                            font_weight: Some(FontWeight(600.)),
                            color: Some(c(colors.ink)),
                            ..Default::default()
                        },
                    )]))
                    .into_any_element()
            }
            (false, None) => ui::sm(t)
                .a11y_hidden()
                .child(ryn_text::text!("sync-screen-counting-changes"))
                .into_any_element(),
        };
        let off = card.carries_nothing;
        let button = if card.done || card.none_shared {
            ui::button(id, Kind::Ghost).size(Size::Small)
        } else if card.next {
            ui::button(id, Kind::Primary)
        } else {
            ui::button(id, Kind::Normal)
        }
        .label(card.button.clone())
        .disabled(off)
        .build(t);
        let focus = self.focus.sync_direction(direction).clone();
        let said = gpui::A11y::new(gpui::Role::Button)
            .description(view::direction_spoken(card))
            .disabled(off);
        let button = button.a11y(said).when(!off, |b| {
            b.track_focus(&focus)
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.preview_sync(mount.clone(), direction, window, cx)
                }))
        });
        // The node of an element without an ID takes its ID from the focus handle that it tracks.
        // With an ID, the node of the card stays the same while it holds the focus.
        let mut d = div()
            .id(card_id)
            .a11y(gpui::A11y::labeled(gpui::Role::Group, card.title))
            .when(holds, |d| {
                d.track_focus(self.focus.sync_card(direction))
                    .focus_visible(|style| style)
            })
            .debug_selector(move || format!("{id}-card"))
            .flex_1()
            .min_w(px(300.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .p(px(20.))
            .rounded(px(14.))
            .border_1();
        d = if card.done {
            d.bg(c(colors.well)).border_color(gpui::transparent_black())
        } else if card.next {
            d.bg(c(colors.win))
                .border_color(c(colors.accent))
                .shadow(theme::shadows(&[theme::Shadow::new(
                    0.,
                    0.,
                    0.,
                    1.,
                    colors.accent,
                )]))
        } else {
            d.bg(c(colors.win)).border_color(c(colors.line))
        };
        // The description of the button holds the text and the count. A screen reader that enters
        // the card reads loose labels too, then the same again with the button.
        d.child(flow)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight(600.))
                            .child(card.title),
                    )
                    .child(ui::sm(t).a11y_hidden().child(card.text.clone())),
            )
            .children(card.waits.as_ref().map(|waits| eject_notice(t, waits, cx)))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.))
                    .child(count)
                    .when(card.count_failed.is_none(), |d| d.child(div().flex_1()))
                    .child(button),
            )
    }

    fn device_only(
        &self,
        t: &Theme,
        device: &DeviceInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let contents = self.state.sync.device_contents.as_ref()?;
        if contents.not_in_library.is_empty() {
            return None;
        }
        let colors = &t.colors;
        let sync = &self.state.sync;
        let name = view::device_name(device, sync.registered(), sync.known_of(device));
        let library = self.state.sync_library_name();
        let (line, bold) = view::device_only_head(contents.not_in_library.len(), &name, &library);
        let head = gpui::StyledText::new(line).with_highlights([(
            bold,
            gpui::HighlightStyle {
                font_weight: Some(FontWeight(600.)),
                ..Default::default()
            },
        )]);
        let shown = self.state.sync.show_device_extras;
        let spoken = view::device_only_spoken(contents.not_in_library.len(), &name);
        let toggle = ui::button("device-extras", Kind::Normal)
            .size(Size::Small)
            .label(if shown {
                ryn_text::text!("sync-screen-hide")
            } else {
                ryn_text::text!("sync-screen-show")
            })
            .build(t)
            .debug_selector(|| "device-extras".into())
            .a11y(
                gpui::A11y::new(gpui::Role::Button)
                    .expanded(shown)
                    .description(spoken),
            )
            .child(icon(
                if shown {
                    Icon::ChevronUp
                } else {
                    Icon::ChevronDown
                },
                12.,
                c(colors.icon),
            ))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.state.sync.show_device_extras = !this.state.sync.show_device_extras;
                cx.notify();
            }));
        let mount = device.mount_point.clone();
        let import = self
            .state
            .import_sources()
            .iter()
            .any(|s| s.mount == mount)
            .then(|| {
                ui::button("device-only-import", Kind::Normal)
                    .size(Size::Small)
                    .label(ryn_text::text!("sync-device-only-import"))
                    .build(t)
                    .debug_selector(|| "device-only-import".into())
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.open_device_import(Some(&mount), cx)
                    }))
            });
        let mut list = card(t).debug_selector(|| "sync-device-only".into()).child(
            card_row(t, true)
                .child(row_text(
                    t,
                    div().child(head),
                    Some(ryn_text::text!(
                        "sync-device-only-note",
                        count = contents.not_in_library.len()
                    )),
                ))
                .children(import)
                .child(toggle),
        );
        if shown {
            let count = contents.not_in_library.len();
            let focus =
                window.use_keyed_state("sync-device-only-focus", cx, |_, cx| DeviceOnlyFocus {
                    list: cx.focus_handle().tab_stop(true),
                    at: 0,
                });
            let (handle, at) = {
                let state = focus.read(cx);
                (state.list.clone(), state.at.min(count.saturating_sub(1)))
            };
            let to_book = handle.clone();
            let mut books = div()
                .flex()
                .flex_col()
                .a11y(gpui::A11y::labeled(
                    gpui::Role::List,
                    ryn_text::text!("sync-device-only-list"),
                ))
                .on_key_down(
                    cx.listener(move |_, event: &gpui::KeyDownEvent, window, cx| {
                        if event.keystroke.modifiers.modified() || count == 0 {
                            return;
                        }
                        let now = focus.read(cx).at.min(count - 1);
                        let next = match event.keystroke.key.as_str() {
                            "up" => now.saturating_sub(1),
                            "down" => (now + 1).min(count - 1),
                            "home" => 0,
                            "end" => count - 1,
                            _ => return,
                        };
                        focus.update(cx, |f, _| f.at = next);
                        window.focus(&to_book);
                        window.set_focus_visible(true);
                        cx.stop_propagation();
                        cx.notify();
                    }),
                );
            for (i, book) in contents.not_in_library.iter().enumerate() {
                let item = card_row(t, false)
                    .id(("sync-device-book", i))
                    .a11y(
                        gpui::A11y::labeled(gpui::Role::ListItem, view::device_book_spoken(book))
                            .position(i + 1, count),
                    )
                    .focus_ring_inset()
                    .child(
                        div()
                            .a11y_hidden()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .w(px(30.))
                            .h(px(44.))
                            .rounded(px(3.))
                            .bg(c(colors.well))
                            .border_1()
                            .border_color(c(colors.line))
                            .text_size(px(11.))
                            .font_weight(FontWeight(600.))
                            .text_color(c(colors.ink_2))
                            .child(view::initial(&book.title)),
                    )
                    .child(
                        row_text(t, div().child(book.title.clone()), book.author.clone())
                            .a11y_hidden(),
                    )
                    .child(
                        ui::sm(t)
                            .tnum()
                            .a11y_hidden()
                            .flex_none()
                            .child(view::device_book_facts(book)),
                    );
                books = books.child(ui::roving(item, i == at, &handle));
            }
            list = list.child(books);
        }
        // Do not wrap the card in a plain `div()`: its rows then take the width of their longest
        // line, and a long head pushes "Hide" out of the card.
        Some(list)
    }

    fn unavailable_section(&self, t: &Theme, device: &DeviceInfo) -> Option<Div> {
        let rows = view::unavailable_rows(device);
        if rows.is_empty() {
            return None;
        }
        let mut list = card(t);
        for (i, (name, reason)) in rows.into_iter().enumerate() {
            list =
                list.child(card_row(t, i == 0).child(row_text(t, div().child(name), Some(reason))));
        }
        Some(
            section(
                t,
                &view::unavailable_title(device),
                Some(ryn_text::text!("sync-screen-app-leaves-these-out-every")),
            )
            .debug_selector(|| "sync-unavailable".into())
            .child(list),
        )
    }

    fn device_options(
        &self,
        t: &Theme,
        device: &DeviceInfo,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        // Neither option acts on an Android Tolino: it takes no reading values, and its notes.txt
        // only grows.
        if device.kind == ryn_api::DeviceKind::AndroidTolino {
            return None;
        }
        let rows = view::device_option_rows(device, self.state.sync.shown_options());
        let maker = view::maker_of(device);
        let mut list = card(t);
        for (i, row) in rows.into_iter().enumerate() {
            let option = row.option;
            let id = match option {
                DeviceOption::Kepub => "convert-kepub",
                DeviceOption::KindlePersonalDocuments => "kindle-personal-documents",
                DeviceOption::KeepFinished => "keep-finished",
                DeviceOption::Merge => "merge-option",
            };
            let spoken = match option {
                DeviceOption::Merge => view::merge_spoken(None, &maker),
                DeviceOption::KeepFinished => view::keep_finished_spoken(&maker),
                DeviceOption::Kepub | DeviceOption::KindlePersonalDocuments => row.hint.to_owned(),
            };
            let a11y = gpui::A11y::labeled(gpui::Role::Switch, row.title)
                .toggled(row.on)
                .description(spoken);
            let switch = if row.ready {
                ui::switch(t, id, row.on).a11y(a11y).on_click(cx.listener(
                    move |this, _: &ClickEvent, _, cx| this.toggle_device_option(option, cx),
                ))
            } else {
                ui::switch_inactive(t, id).a11y(a11y.disabled(true))
            };
            list = list.child(
                card_row(t, i == 0)
                    .child(row_text(t, div().child(row.title), Some(row.hint.into())).a11y_hidden())
                    .child(switch),
            );
        }
        let title = ryn_text::text!("sync-screen-options-for-this-device");
        Some(
            section(t, title, self.state.sync.options_note())
                .child(list.a11y(gpui::A11y::labeled(gpui::Role::Group, title))),
        )
    }

    fn reading_services(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let mut list = card(t);
        for (i, service) in self.state.sync.services.clone().iter().enumerate() {
            list = list.child(self.service_row(t, i == 0, service, cx));
        }
        section(t, ryn_text::text!("sync-screen-reading-services"), None).child(list)
    }

    fn service_row(
        &self,
        t: &Theme,
        first: bool,
        service: &ServiceInfo,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = &t.colors;
        let view::ServiceRow { line, label } =
            self.state
                .sync
                .service_row(service, Timestamp::now(), ryn_api::local_offset);
        let id = service.id.clone();
        let disconnect = service.id.clone();
        let asked = service.clone();
        card_row(t, first)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(30.))
                    .rounded(px(8.))
                    .bg(c(colors.well))
                    .font_weight(FontWeight(700.))
                    .text_color(c(colors.ink_2))
                    .child(view::initial(&service.name).to_lowercase()),
            )
            .child(row_text(t, div().child(service.name.clone()), Some(line)))
            .when(service.connected, |d| {
                d.child(
                    described(
                        ui::button(
                            SharedString::from(format!("disconnect-{disconnect}")),
                            Kind::Ghost,
                        )
                        .size(Size::Small)
                        .label(ryn_text::text!("sync-screen-disconnect"))
                        .build(t),
                        service.name.clone(),
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, window, cx| {
                            this.state.sync.ask_disconnect(&asked);
                            window.focus(&this.focus.sync_focus);
                            cx.notify();
                        },
                    )),
                )
            })
            .child(
                ui::button(SharedString::from(format!("service-{id}")), Kind::Normal)
                    .size(Size::Small)
                    .label(label)
                    .build(t)
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.service_action(id.clone(), window, cx)
                    })),
            )
    }

    fn recent_syncs(&self, t: &Theme) -> Div {
        let now = Timestamp::now();
        let mut list = card(t);
        for (i, record) in self.state.sync.recent.iter().enumerate() {
            let (time, title, result) = view::recent_row(record, now, ryn_api::local_offset);
            list = list.child(
                card_row(t, i == 0)
                    .child(ui::sm(t).tnum().w(px(120.)).flex_none().child(time))
                    .child(row_text(t, div().child(title), None))
                    .child(ui::sm(t).tnum().flex_none().child(result)),
            );
        }
        section(t, ryn_text::text!("sync-screen-recent-syncs"), None).child(list)
    }

    pub(crate) fn render_sync_alert(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.render_disconnect_alert(t, cx)
            .or_else(|| self.render_eject_alert(t, cx))
    }

    fn render_disconnect_alert(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (title, text, action) = self.state.sync.disconnect_alert_text()?;
        let go = sheet::alert_button(t, "disconnect-go", Kind::Danger, action).on_click(
            cx.listener(|this, _: &ClickEvent, window, cx| {
                window.focus(&this.focus.main);
                if let Some(service) = this.state.sync.confirm_disconnect() {
                    this.disconnect_service(service, cx);
                }
                cx.notify();
            }),
        );
        let cancel = sheet::alert_button(
            t,
            "disconnect-cancel",
            Kind::Normal,
            ryn_text::text!("sync-screen-cancel"),
        )
        .on_click(
            cx.listener(|this, _: &ClickEvent, window, cx| this.close_disconnect_alert(window, cx)),
        );
        Some(
            sheet::focused_alert(
                t,
                sheet::AlertText {
                    scrim: "disconnect-scrim",
                    id: "disconnect-alert",
                    title: &title,
                    text: &text,
                    buttons: vec![go.into_any_element(), cancel.into_any_element()],
                },
                &self.focus.sync_focus,
            )
            .on_action(cx.listener(|this, _: &CloseDialog, window, cx| {
                this.close_disconnect_alert(window, cx)
            }))
            .into_any_element(),
        )
    }

    fn close_disconnect_alert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.sync.cancel_disconnect();
        window.focus(&self.focus.main);
        cx.notify();
    }

    fn render_eject_alert(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.state.sync.eject_alert {
            return None;
        }
        let device = self.state.sync.device()?;
        let maker = view::maker_of(device);
        let wait = sheet::alert_button(
            t,
            "eject-wait",
            Kind::Primary,
            ryn_text::text!("sync-screen-wait"),
        )
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.wait_for_eject(window, cx)));
        let eject = sheet::alert_button(
            t,
            "eject-stop",
            Kind::Normal,
            ryn_text::text!("sync-screen-stop-and-eject"),
        )
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            this.close_eject_alert(window, cx);
            this.eject_now(window, cx);
        }));
        Some(
            sheet::focused_alert(
                t,
                sheet::AlertText {
                    scrim: "eject-scrim",
                    id: "eject-alert",
                    title: &view::writing_alert_title(&maker),
                    text: ryn_text::text!("sync-screen-wait-sync-finish-before-you"),
                    buttons: vec![wait.into_any_element(), eject.into_any_element()],
                },
                &self.focus.sync_focus,
            )
            .on_action(
                cx.listener(|this, _: &CloseDialog, window, cx| this.wait_for_eject(window, cx)),
            )
            .into_any_element(),
        )
    }

    pub(crate) fn load_sync(&mut self, cx: &mut Context<Self>) {
        let library = self.library();
        let request = self.state.sync.load_request(library);
        let asked = request.clone();
        let read = self.begin_options_read(request.key.as_deref(), cx);
        self.call(
            None,
            |reason| ryn_text::text!("sync-not-loaded", reason = reason),
            cx,
            move |backend| ryn_view::sync::actions::load_sync(backend, &request),
            move |view, mut loaded, cx| {
                if view.missed_a_choice(&asked, &read, cx) {
                    loaded.options = None;
                }
                view.state.sync.apply_load(&asked, loaded);
            },
        );
    }

    pub(crate) fn device_connected(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
            |reason| ryn_text::text!("sync-not-loaded", reason = reason),
            cx,
            ryn_view::sync::actions::device_connected,
            |view, action, cx| {
                if view.state.shows_sync_on_connect(action) {
                    view.go(Screen::Sync, cx);
                }
            },
        );
    }

    pub fn focus_sync_screen(&self, window: &mut Window) {
        let sync = &self.state.sync;
        let ejectable = sync.device().filter(|d| !d.needs_access).is_some();
        if ejectable {
            window.focus(&self.focus.sync_eject);
        } else if sync.device().is_none() && sync.dialog.is_none() && !sync.eject_alert {
            window.focus(&self.focus.sync_focus);
        }
    }

    pub fn eject_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.eject_device_from(None, window, cx);
    }

    pub(crate) fn eject_device_from(
        &mut self,
        from: Option<EjectFrom>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.state.sync.ejects() {
            return;
        }
        let waits = self.state.sync.start_eject();
        // The end of the eject must not take the focus from a control that the user went to
        // meanwhile.
        self.desk.eject_from = from.filter(|f| waits || !matches!(f, EjectFrom::Toast(_)));
        if waits {
            window.focus(&self.focus.sync_focus);
            cx.notify();
        } else {
            self.eject_now(window, cx);
        }
    }

    fn eject_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(EjectRequest { mount, name }) = self.state.sync.begin_eject() else {
            return;
        };
        let step = Step::of(
            ryn_text::text!("sync-screen-ejecting-the-device"),
            Place::App,
            self.state.sync.identity_at(&mount),
        );
        let work = long_tasks(cx).during(
            LongTask::EjectDevice,
            self.state.server.computer(),
            move |backend| {
                let devices = ryn_view::sync::actions::eject_now(backend, &mount);
                Ok((mount, devices))
            },
        );
        self.call_in(
            Some(step),
            |reason| ryn_text::text!("sync-not-ejected", reason = reason),
            window,
            cx,
            work,
            move |view, (mount, devices), window, cx| {
                view.state.sync.end_eject(&mount);
                match devices {
                    Ok(devices) => view.ejected(&name, devices, window, cx),
                    Err(error) => view.state.notices.failure(error, |reason| {
                        ryn_text::text!("sync-not-loaded", reason = reason)
                    }),
                }
            },
        );
    }

    pub fn ejected(
        &mut self,
        name: &str,
        devices: Vec<DeviceInfo>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.state.apply_ejected(name, devices) {
            self.devices_changed(cx);
        }
        let from_card = matches!(self.desk.eject_from.take(), Some(EjectFrom::Card));
        let sync = &self.state.sync;
        let shows_sync = self.state.screen == Screen::Sync && sync.device().is_none();
        if (from_card || shows_sync) && !window.trap_open() {
            window.focus(if from_card {
                &self.focus.nav_sync
            } else {
                &self.focus.sync_focus
            });
        }
        cx.notify();
    }

    /// The button of the toast that opened the alert is gone, so the alert cannot give the focus
    /// back to it.
    fn close_eject_alert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.sync.eject_alert = false;
        if let Some(EjectFrom::Toast(Some(back))) = &self.desk.eject_from {
            window.focus(back);
        }
        cx.notify();
    }

    fn wait_for_eject(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_eject_alert(window, cx);
        self.desk.eject_from = None;
    }

    fn disconnect_service(&mut self, service: String, cx: &mut Context<Self>) {
        self.store_change(
            Step::quiet(
                "service-disconnect",
                self.state.place_of_computer(),
                &service,
            ),
            |reason| ryn_text::text!("sync-services-not-loaded", reason = reason),
            cx,
            Touched::service(&service),
            move |backend| ryn_view::sync::actions::disconnect_service(backend, &service),
            |view, services, cx| {
                view.state.apply_service_disconnected(services);
                crate::shared::publish(crate::shared::Change::Services, cx);
            },
        );
    }

    pub(crate) fn load_services(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
            |reason| ryn_text::text!("sync-services-not-loaded", reason = reason),
            cx,
            ryn_view::sync::actions::load_services,
            |view, services, _| view.state.sync.apply_services(services),
        );
    }

    pub(crate) fn give_device_access(&mut self, cx: &mut Context<Self>) {
        if let Some(device) = self.state.sync.device() {
            let mount = device.mount_point.clone();
            self.choose_device_access(mount, cx);
        }
    }

    fn choose_device_access(&mut self, mount: PathBuf, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(ryn_text::text!("sync-screen-allow").into()),
            directory: Some(mount.clone()),
        });
        self.when_chosen(paths, cx, move |view, mut folders, cx| {
            let Some(folder) = folders.pop() else { return };
            view.store_change(
                Step::quiet(
                    "device-folder",
                    Place::App,
                    view.state.sync.identity_at(&mount),
                ),
                |reason| ryn_text::text!("sync-folder-access-not-saved", reason = reason),
                cx,
                Touched::folder_access(),
                move |backend| {
                    ryn_view::sync::actions::choose_device_access(backend, &folder, &mount)
                },
                |view, devices, cx| {
                    if view.state.sync.set_devices(devices) {
                        view.devices_changed(cx);
                    }
                },
            );
        });
    }
}

struct DeviceOnlyFocus {
    list: FocusHandle,
    at: usize,
}

/// `a11y` replaces all that `ui::button` says, also a menu or a tooltip.
fn described(button: Stateful<Div>, description: impl Into<SharedString>) -> Stateful<Div> {
    button.a11y(gpui::A11y::new(gpui::Role::Button).description(description))
}

fn small_reader(t: &Theme, art: Option<&str>) -> Div {
    let colors = &t.colors;
    let (width, side, screen) = if device_art::has_grip(art) {
        (20.5, 3.7, 18.)
    } else {
        (18.5, 2., 16.5)
    };
    div().flex().flex_none().justify_center().w(px(22.)).child(
        div()
            .debug_selector(|| "small-reader".into())
            .w(px(width))
            .h(px(25.5))
            .rounded(px(3.5))
            .border(px(1.3))
            .border_color(c(colors.ink_2))
            .bg(c(colors.ctrl))
            .pt(px(2.4))
            .pl(px(side))
            .child(
                div()
                    .w(px(12.))
                    .h(px(screen))
                    .rounded(px(1.))
                    .bg(c(colors.well)),
            ),
    )
}

fn device_title(t: &Theme, text: &str) -> Div {
    div()
        .text_size(px(20.))
        .line_height(px(26.))
        .font_weight(FontWeight(600.))
        .text_color(c(t.colors.ink))
        .child(text.to_owned())
}

fn section(t: &Theme, title: &str, sub: Option<&str>) -> Div {
    section_of(t, ui::h2(t, title), sub)
}

fn experimental_section(t: &Theme, title: &str, sub: Option<&str>) -> Div {
    let line = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(ui::h2(t, title))
        .child(ui::experimental_tag(t));
    section_of(t, line, sub)
}

fn section_of(t: &Theme, title: impl IntoElement, sub: Option<&str>) -> Div {
    let mut head = div().flex().flex_col().gap(px(2.)).child(title);
    if let Some(sub) = sub {
        head = head.child(ui::sm(t).child(sub.to_owned()));
    }
    div().flex().flex_col().gap(px(10.)).child(head)
}

fn card(t: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(14.))
        .overflow_hidden()
        .bg(c(t.colors.win))
        .border_1()
        .border_color(c(t.colors.line))
}

fn card_row(t: &Theme, first: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(16.))
        .px(px(20.))
        .py(px(14.))
        .when(!first, |d| d.border_t_1().border_color(c(t.colors.line)))
}

fn row_text(t: &Theme, first: Div, second: Option<String>) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(first)
        .when_some(second, |d, second| d.child(ui::sm(t).child(second)))
}

fn node(_t: &Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(36.))
        .rounded(px(10.))
}
