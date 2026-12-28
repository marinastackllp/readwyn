use gpui::img;
use ryn_api::ReviewTeaser;
use ryn_text::text;
use ryn_view::book_sources::{NoticeAction, QueueCard};
use ryn_view::state::{CardSection, SyncPlace};

use super::*;

/// The sidebar and the card less their padding and edge, the drawing of the device, two gaps, the
/// eject button (4 px of it in the padding of the card), and the live dot with its gap.
const LINE_BESIDE_EJECT: f32 =
    SIDEBAR_WIDTH - 2. * 12. - 1. - 2. * (12. + 1.) - 22. - 2. * 10. - (28. - 4.) - (7. + 6.);

impl LibraryWindow {
    pub(crate) fn render_sidebar(
        &mut self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = &t.colors;
        let current = self.state.screen.sidebar_place();
        let counts = self.state.appearance.counts_in_sidebar;
        let books = counts.then(|| self.library_books()).flatten();
        let highlights = (counts && self.state.shows_highlights())
            .then(|| self.state.notebook.total())
            .flatten();
        let words = counts.then(|| self.notebook_words()).flatten();
        let library_count = books.map(state::grouped);
        let notebook_count = highlights.or(words).map(state::grouped);
        let mut nav = div()
            .mt(px(18.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                nav_item(
                    t,
                    "nav-library",
                    Icon::Library,
                    text!("window-place-library"),
                    current == Screen::Library,
                )
                .a11y(place_a11y(
                    Place::Library,
                    books,
                    current == Screen::Library,
                ))
                .children(library_count.map(|n| nav_count(t, n, current == Screen::Library)))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.open_place(Screen::Library, window, cx)
                })),
            )
            .child(
                nav_item(
                    t,
                    "nav-notebook",
                    Icon::Notebook,
                    text!("window-place-notebook"),
                    current == Screen::Notebook,
                )
                .a11y(notebook_a11y(
                    highlights,
                    words,
                    current == Screen::Notebook,
                ))
                .children(notebook_count.map(|n| nav_count(t, n, current == Screen::Notebook)))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.open_place(Screen::Notebook, window, cx)
                })),
            );
        let mut year_row = None;
        if self.state.shows_stats() {
            if let Some(card) = self.state.stats.season_card() {
                let year = card.year;
                year_row = Some(year_review_row(t, card).mb(px(8.)).on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.open_story(year, cx)),
                ));
            }
            nav = nav.child(
                nav_item(
                    t,
                    "nav-stats",
                    Icon::Stats,
                    text!("window-place-stats"),
                    current == Screen::Stats,
                )
                .a11y(place_a11y(Place::Stats, None, current == Screen::Stats))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.open_place(Screen::Stats, window, cx)
                })),
            );
        }
        if self.state.can_save() {
            let findings = counts
                .then(|| self.state.health.total())
                .flatten()
                .map(u64::from);
            let count = findings.map(state::grouped);
            nav = nav.child(
                nav_item(
                    t,
                    "nav-health",
                    Icon::Health,
                    text!("window-place-health"),
                    current == Screen::Health,
                )
                .a11y(place_a11y(
                    Place::Health,
                    findings,
                    current == Screen::Health,
                ))
                .children(count.map(|n| nav_count(t, n, current == Screen::Health)))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.go(Screen::Health, cx))),
            );
        }
        let needs_access = self.state.sync.device().is_some_and(|d| d.needs_access);
        match state::sync_place(&self.state) {
            SyncPlace::Shown => {
                nav = nav.child(
                    nav_item(
                        t,
                        "nav-sync",
                        Icon::Sync,
                        text!("window-place-sync"),
                        current == Screen::Sync,
                    )
                    .a11y(self.sync_a11y(current == Screen::Sync))
                    .track_focus(&self.focus.nav_sync)
                    .when(needs_access, |d| d.child(request_dot(t)))
                    // If the focus stayed on the item, Orca would say nothing.
                    .on_click(cx.listener(
                        |this, _: &ClickEvent, window, cx| {
                            this.go(Screen::Sync, cx);
                            if this.state.screen == Screen::Sync {
                                this.focus_sync_screen(window);
                            }
                        },
                    )),
                );
            }
            SyncPlace::Disabled(reason) => {
                nav = nav.child(
                    nav_item(t, "nav-sync", Icon::Sync, text!("window-place-sync"), false)
                        .opacity(0.42)
                        .cursor_default()
                        .tooltip(move |_, cx| {
                            cx.new(|_| ui::Tooltip(reason.clone().into())).into()
                        }),
                );
            }
            SyncPlace::Hidden => {}
        }
        if let Some(name) = self.state.source_place() {
            let on = current == Screen::BookSources;
            nav = nav.child(
                nav_item(t, "nav-book-source", Icon::Book, name, on)
                    .a11y(gpui::A11y::labeled(gpui::Role::Button, name.to_owned()).selected(on))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_book_source(cx))),
            );
        }
        let card = self
            .render_status_card(t, window, cx)
            .map(|card| self.with_device_menu(t, card, cx));
        let requests = self.state.server.shows_requests();
        let settings = nav_item(
            t,
            "nav-settings",
            Icon::Settings,
            text!("window-place-settings"),
            false,
        )
        .a11y(
            gpui::A11y::labeled(gpui::Role::Button, text!("window-place-settings"))
                .shortcut(crate::keys::label("⌘,")),
        )
        .child(if requests {
            request_dot(t).into_any_element()
        } else {
            nav_count(t, crate::keys::label("⌘,"), false).into_any_element()
        })
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_settings(cx)));
        // In a scroll, the auto height of the column counts its bottom padding twice: a foot of 12
        // px stands in its place.
        let column = div()
            .debug_selector(|| "sidebar-column".into())
            .flex_grow()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .px(px(12.))
            .child(self.render_switcher(t, window, cx))
            .child(nav)
            .child(div().debug_selector(|| "sidebar-spacer".into()).flex_1())
            .children(self.render_crash_card(t, cx))
            .children(self.render_update_card(t, cx))
            .children(year_row)
            .children(card)
            .child(settings)
            .child(div().h(px(12.)).flex_none());
        div()
            .debug_selector(|| "sidebar".into())
            .w(px(SIDEBAR_WIDTH))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .bg(c(colors.side))
            .border_r_1()
            .border_color(c(colors.line))
            // The window controls of macOS sit in this strip.
            .child(
                crate::chrome::drag_area(div())
                    .h(px(TOOLBAR_HEIGHT))
                    .flex_none(),
            )
            .child(
                div()
                    .id("sidebar-scroll")
                    .debug_selector(|| "sidebar-scroll".into())
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .child(column),
            )
            .into_any_element()
    }

    fn render_status_card(
        &mut self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let colors = &t.colors;
        let sections = state::card_sections(&self.state);
        if sections.is_empty() {
            return None;
        }
        let only = sections.len() == 1;
        if let [CardSection::Guest { name, connected }] = sections.as_slice() {
            let ask = self.guest_ask_button(t, name, *connected, cx);
            return Some(guest_card(t, name, *connected, ask));
        }
        if let [CardSection::NoDevice { line }] = sections.as_slice() {
            return Some(no_device_card(t, line));
        }
        let mut card = div()
            .debug_selector(|| "status-card".into())
            .mb(px(6.))
            .flex()
            .flex_col()
            .rounded(px(12.))
            .overflow_hidden()
            .bg(c(colors.win))
            .border_1()
            .border_color(c(colors.line));
        for (i, section) in sections.into_iter().enumerate() {
            let sec = card_section_shell(t, i, only);
            card = card.child(self.card_section(t, window, sec, section, only, cx));
        }
        Some(card)
    }

    fn guest_ask_button(
        &self,
        t: &Theme,
        name: &str,
        connected: bool,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        self.state.server.ask_button(name, connected).map(|ask| {
            ui::button("ask-for-access", Kind::Normal)
                .size(Size::Small)
                .label(ask.label)
                .full_width()
                .disabled(ask.disabled)
                .build(t)
                .mt(px(4.))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.ask_for_next_level(cx)))
        })
    }

    fn card_section(
        &mut self,
        t: &Theme,
        window: &Window,
        sec: Div,
        section: CardSection,
        only: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        match section {
            CardSection::Request {
                id,
                name,
                level,
                number,
                same_number,
                at,
            } => request_section(sec, t, &name, level, &number, same_number).child(
                self.answer_buttons(t, "", id, cx, move |this, id, allow, cx| {
                    this.answer_request(id, at, allow, cx)
                }),
            ),
            CardSection::Device {
                title,
                line,
                needs_access,
                hints,
            } => {
                let button = self.device_card_button(t, &title, &line, needs_access, cx);
                let eject = self.eject_button(t, window, &line, cx);
                let head = div()
                    .id("device-card-head")
                    .debug_selector(|| "device-card-head".into())
                    .cursor_pointer()
                    .child(device_head(t, &title, &line, true, false, eject))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.open_place(Screen::Sync, window, cx)
                    }));
                // The button says the hints with the line (`SyncState::card_spoken`).
                let hints = device_hints(t, &hints).map(Div::a11y_hidden);
                sec.child(head).children(hints).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(div().flex_1().min_w_0().child(button))
                        .child(self.device_more_button(t, &title, cx)),
                )
            }
            CardSection::Blocked { title, line, hints } => {
                let eject = self.eject_button(t, window, &line, cx);
                sec.child(device_head(t, &title, &line, true, false, eject))
                    .children(device_hints(t, &hints))
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .child(self.device_more_button(t, &title, cx)),
                    )
            }
            CardSection::NoDevice { line } => sec.child(device_head(
                t,
                ryn_text::text!("window-no-device"),
                &line,
                false,
                true,
                None,
            )),
            CardSection::Guest { name, connected } => {
                sec.child(guest_card(t, &name, connected, None))
            }
            CardSection::Access {
                id,
                name,
                line,
                level,
                at,
            } => sec
                .debug_selector(|| "access-request".into())
                .child(section_title(t, Icon::Laptop, &name))
                .child(section_line(t, &line).mt(px(-4.)))
                .child(
                    self.answer_buttons(t, "access-", id, cx, move |this, id, allow, cx| {
                        this.answer_access(id, level, at, allow, cx)
                    }),
                ),
            CardSection::Import {
                title,
                percent,
                line,
                note,
            } => import_section(sec, t, only, percent, [&title, &line, &note]),
            CardSection::Downloads(queue) => self.queue_section(t, sec, &queue, cx),
            CardSection::Sending { title, line } => sec
                .child(section_title(t, Icon::Upload, &title))
                .child(section_line(t, &line).mt(px(-4.))),
            CardSection::Waiting { line } => waiting_section(sec, t, &line),
        }
    }

    fn queue_section(&self, t: &Theme, sec: Div, queue: &QueueCard, cx: &mut Context<Self>) -> Div {
        let (look, glyph) = crate::book_sources::notice_look(queue.kind);
        let ink = match look {
            ui::NoticeKind::Warn => t.colors.warn,
            _ => t.colors.icon,
        };
        // The page has the bar for a screen reader.
        let bar = queue
            .share
            .map(|share| ui::meter_hidden(t, share * 100., 4.));
        let top = if bar.is_some() { -2. } else { -4. };
        let sec = sec
            .debug_selector(|| "queue-section".into())
            .child(section_title_in(glyph, ink, &queue.title))
            .children(bar)
            .child(section_line(t, &queue.line).tnum().mt(px(top)));
        if let Some(opens) = &queue.opens {
            let hover = t.colors.hover;
            let button = sec
                .id("queue-section")
                .a11y(
                    gpui::A11y::labeled(gpui::Role::Button, queue.title.clone())
                        .description(opens.clone()),
                )
                .cursor_pointer()
                .hover(move |s| s.bg(c(hover)))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.notice_action(NoticeAction::Show, cx)
                }));
            return div().child(button);
        }
        let buttons = queue.buttons.iter().enumerate().map(|(n, button)| {
            let action = button.action;
            let mut shown = ui::button(("queue-button", n), Kind::Normal)
                .size(Size::Small)
                .label(button.label)
                .full_width();
            if let Some(spoken) = &button.spoken {
                shown = shown.spoken(spoken.clone());
            }
            shown
                .build(t)
                .debug_selector(move || format!("queue-button {n}"))
                .flex_grow()
                .flex_shrink()
                // Two short names stand side by side. A long one takes a row.
                .w_auto()
                .flex_basis(gpui::auto())
                .min_w_0()
                .max_w_full()
                .on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.notice_action(action, cx)),
                )
        });
        let buttons: Vec<Stateful<Div>> = buttons.collect();
        sec.child(div().flex().flex_wrap().gap(px(6.)).children(buttons))
    }

    fn answer_buttons(
        &self,
        t: &Theme,
        prefix: &str,
        id: String,
        cx: &mut Context<Self>,
        answer: impl Fn(&mut Self, String, bool, &mut Context<Self>) + Clone + 'static,
    ) -> Div {
        let deny = id.clone();
        let answer_deny = answer.clone();
        let allow = SharedString::from(format!("{prefix}allow-{id}"));
        div()
            .flex()
            .gap(px(6.))
            .child(
                ui::button(
                    SharedString::from(format!("{prefix}deny-{deny}")),
                    Kind::Normal,
                )
                .size(Size::Small)
                .label(ryn_text::text!("window-pair-deny"))
                .full_width()
                .build(t)
                .flex_1()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    answer_deny(this, deny.clone(), false, cx)
                })),
            )
            .child(
                ui::button(allow.clone(), Kind::Primary)
                    .size(Size::Small)
                    .label(ryn_text::text!("window-pair-allow"))
                    .full_width()
                    .build(t)
                    .debug_selector(move || allow.into())
                    .flex_1()
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        answer(this, id.clone(), true, cx)
                    })),
            )
    }

    fn device_card_button(
        &self,
        t: &Theme,
        title: &str,
        line: &str,
        needs_access: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let button = if needs_access {
            ui::button("device-access", Kind::Normal)
                .size(Size::Small)
                .label(ryn_text::text!("window-device-access"))
                .full_width()
                .build(t)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.give_device_access(cx)))
        } else {
            let spoken_line = self.state.sync.device().map_or_else(
                || line.to_owned(),
                |device| self.state.sync.card_spoken(device),
            );
            let counts = self
                .state
                .sync
                .device()
                .and_then(|d| self.state.sync.counts_of(&d.mount_point));
            let label = ryn_view::sync::device_card_button(counts);
            ui::button("device-review", Kind::Normal)
                .size(Size::Small)
                .label(label)
                .full_width()
                .build(t)
                .a11y(
                    gpui::A11y::labeled(gpui::Role::Button, label).description(ryn_text::text!(
                        "window-device-spoken",
                        device = title,
                        line = spoken_line.as_str()
                    )),
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.review_device_changes(window, cx)
                }))
        };
        button.on_action(
            cx.listener(|this, _: &crate::menus::BookMenu, _, cx| this.open_device_menu(cx)),
        )
    }

    fn device_more_button(&self, t: &Theme, device: &str, cx: &mut Context<Self>) -> Stateful<Div> {
        let open = self.desk.menu == Some(Menu::Device);
        ui::button("device-more", Kind::Normal)
            .size(Size::Small)
            .icon(Icon::More)
            .tooltip(text!("window-device-more"))
            .pressed(open)
            .menu_open(open)
            .build(t)
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Button,
                    text!("window-device-more-spoken", device = device),
                )
                .expanded(open),
            )
            .debug_selector(|| "device-more".into())
            .track_focus(&self.focus.device_more)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                let stroke = &event.keystroke;
                if stroke.key == "down" && !stroke.modifiers.modified() {
                    cx.stop_propagation();
                    this.open_device_menu(cx);
                }
            }))
            .on_action(
                cx.listener(|this, _: &crate::menus::BookMenu, _, cx| this.open_device_menu(cx)),
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::Device, cx)))
    }

    fn open_device_menu(&mut self, cx: &mut Context<Self>) {
        if self.desk.menu != Some(Menu::Device) {
            self.desk.menu = Some(Menu::Device);
            cx.notify();
        }
    }

    fn with_device_menu(&self, t: &Theme, card: Div, cx: &mut Context<Self>) -> Div {
        let Some(device) = self.device_menu_name() else {
            return card;
        };
        if self.desk.menu != Some(Menu::Device) {
            return card;
        }
        div().relative().child(card).child(
            div().absolute().top(px(-6.)).left_0().size_0().child(
                deferred(
                    anchored()
                        .anchor(Corner::BottomLeft)
                        .snap_to_window_with_margin(px(8.))
                        .child(self.device_menu(t, &device, cx)),
                )
                .with_priority(2),
            ),
        )
    }

    fn device_menu_name(&self) -> Option<String> {
        let sync = &self.state.sync;
        sync.device().map(|device| {
            ryn_view::sync::device_name(device, sync.registered(), sync.known_of(device))
        })
    }

    fn device_menu(&self, t: &Theme, device: &str, cx: &mut Context<Self>) -> AnyElement {
        ui::menu(t, "device-menu")
            .a11y(gpui::A11y::labeled(gpui::Role::Menu, device.to_owned()))
            .debug_selector(|| "device-menu".into())
            .w(px(240.))
            .on_action(cx.listener(|this, _: &crate::ui::CloseMenu, window, cx| {
                this.desk.menu = None;
                window.focus(&this.focus.device_more);
                cx.notify();
            }))
            .child(ui::menu_heading(t, device).a11y_hidden())
            .child(
                ui::menu_action(
                    "device-menu-sync",
                    Icon::Sync,
                    text!("window-device-menu-sync"),
                )
                .second_line(self.state.sync.menu_sync_line())
                .build(t)
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.close_menu(cx);
                    this.open_place(Screen::Sync, window, cx)
                })),
            )
            // No "Eject device" here: the eject button of the head of the card ejects.
            .into_any_element()
    }

    fn eject_button(
        &self,
        t: &Theme,
        window: &Window,
        line: &str,
        cx: &mut Context<Self>,
    ) -> Option<Eject> {
        let label = self.state.sync.eject_label()?;
        let button = ui::button("device-eject", Kind::Ghost)
            .size(Size::Small)
            .icon(Icon::Eject)
            .icon_ink(t.colors.icon)
            .icon_px(14.)
            .tooltip(label)
            .build(t)
            .debug_selector(|| "device-eject".into())
            .flex_none()
            .mr(px(-4.))
            // The head of a supported device opens Sync at a click: the click of this button does
            // not reach it.
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                cx.stop_propagation();
                this.eject_device_from(Some(EjectFrom::Card), window, cx)
            }));
        // A word wider than the room beside the button (Tamil "இணைக்கப்பட்டது") puts the button on
        // the row of the name.
        let body = t.text.body.family;
        let widest = crate::fit::widest_word(line, &mut |word| {
            ui::text_width(window, word, body, 12., 400.)
        });
        Some(Eject {
            button,
            by_name: widest > LINE_BESIDE_EJECT,
        })
    }

    fn answer_access(
        &mut self,
        id: String,
        level: ryn_api::Level,
        at: ryn_api::Timestamp,
        allow: bool,
        cx: &mut Context<Self>,
    ) {
        let answer = ryn_view::server::AccessAnswer {
            id,
            level,
            at,
            allow,
        };
        self.store_change(
            cx,
            Touched::server(),
            move |backend| ryn_view::server::actions::answer_access(backend, &answer),
            |view, reply, cx| {
                view.state.apply_access_answer(reply);
                cx.notify();
            },
        );
    }
}

pub(crate) fn nav_item(
    t: &Theme,
    id: &'static str,
    glyph: Icon,
    label: &str,
    on: bool,
) -> Stateful<Div> {
    let colors = &t.colors;
    let (fill, ink, glyph_ink, weight) = if on {
        (
            Some(colors.accent_wash),
            colors.accent_ink,
            colors.accent_ink,
            600.,
        )
    } else {
        (None, colors.ink, colors.icon, 500.)
    };
    let hover = colors.hover;
    let mut d = div()
        .id(id)
        .debug_selector(move || id.into())
        .flex()
        .flex_none()
        .items_center()
        .gap(px(10.))
        .h(px(34.))
        .px(px(10.))
        .rounded(px(8.))
        .text_color(c(ink))
        .font_weight(FontWeight(weight))
        .cursor_pointer()
        .child(icon(glyph, 16., c(glyph_ink)))
        .child(div().flex_1().min_w_0().truncate().child(label.to_owned()));
    d = match fill {
        Some(fill) => d.bg(c(fill)),
        None => d.hover(move |s| s.bg(c(hover))),
    };
    d
}

fn year_review_row(t: &Theme, card: &ReviewTeaser) -> Stateful<Div> {
    let colors = &t.colors;
    let title = ryn_view::stats::year_title(card.year);
    let stack = ryn_view::stats::row_stack(card);
    let place = div().relative().flex_none().size(px(cover_stack::STACK));
    let place = if stack.is_empty() {
        place.flex().items_center().justify_center().child(
            div()
                .size(px(32.))
                .flex_none()
                .rounded(px(8.))
                .bg(c(colors.accent))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::Gift, 18., c(colors.on_accent))),
        )
    } else {
        let covers = stack.iter().map(|b| b.cover.clone()).collect();
        let side = px(cover_stack::picture_side());
        place.child(
            img(cover_stack::stack_image(
                covers,
                cover_stack::StackLook::of(t),
            ))
            .absolute()
            .left(px(-cover_stack::PAD))
            .top(px(-cover_stack::PAD))
            .w(side)
            .h(side),
        )
    };
    div()
        .id("nav-year-review")
        .debug_selector(|| "nav-year-review".into())
        .a11y(
            gpui::A11y::labeled(gpui::Role::Button, title.clone())
                .description(ryn_view::stats::row_description(card)),
        )
        .flex()
        .flex_none()
        .items_center()
        .gap(px(12.))
        .my(px(2.))
        .py(px(8.))
        .px(px(10.))
        .rounded(px(10.))
        .bg(c(colors.accent_wash))
        .cursor_pointer()
        .child(place)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .line_height(px(17.))
                .child(
                    div()
                        .min_w_0()
                        .text_color(c(colors.accent_ink))
                        .font_weight(FontWeight(600.))
                        .child(crate::fit::fit_text(title, 2)),
                )
                .child(
                    div()
                        .min_w_0()
                        .text_size(px(12.))
                        .text_color(c(colors.ink_2))
                        .child(crate::fit::fit_text(ryn_view::stats::row_line(card), 2)),
                ),
        )
}

fn nav_count(t: &Theme, text: String, on: bool) -> Div {
    div()
        .flex_none()
        .text_size(px(12.))
        .font_weight(FontWeight(500.))
        .text_color(c(if on {
            t.colors.accent_ink
        } else {
            t.colors.ink_2
        }))
        .tnum()
        .child(text)
}

fn request_dot(t: &Theme) -> Div {
    div()
        .flex_none()
        .size(px(8.))
        .rounded_full()
        .bg(c(t.colors.accent))
}

fn device_head(
    t: &Theme,
    title: &str,
    line: &str,
    live: bool,
    absent: bool,
    eject: Option<Eject>,
) -> Div {
    let colors = &t.colors;
    let drawing = if absent {
        icon(Icon::NoDevice, 22., c(colors.ctrl_line))
            .h(px(30.))
            .into_any_element()
    } else {
        div()
            .flex_none()
            .w(px(20.))
            .h(px(28.))
            .m(px(1.))
            .rounded(px(3.5))
            .border(px(1.5))
            .border_color(c(colors.ink_2))
            .bg(c(colors.ctrl))
            .pt(px(2.))
            .px(px(1.5))
            .child(
                div()
                    .w(px(14.))
                    .h(px(19.))
                    .rounded(px(1.))
                    .bg(c(colors.well)),
            )
            .into_any_element()
    };
    let mut status = div()
        .debug_selector(|| "device-line".into())
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(c(colors.ink_2));
    if live {
        status = status.child(live_dot(t));
    }
    let name = div()
        .debug_selector(|| "device-name".into())
        .flex_1()
        .min_w_0()
        .text_size(px(13.))
        .line_height(px(18.))
        .font_weight(FontWeight(if absent { 500. } else { 600. }))
        .text_color(c(if absent { colors.ink_2 } else { colors.ink }))
        .child(crate::fit::fit_text(title.to_owned(), 1));
    let (beside, by_name) = match eject {
        Some(Eject { button, by_name }) if by_name => (None, Some(button)),
        Some(Eject { button, .. }) => (Some(button), None),
        None => (None, None),
    };
    let name_row = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(name)
        .children(by_name.map(|button| button.my(px(-5.))));
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(drawing)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(name_row)
                .child(
                    status
                        .child(div().child(crate::fit::fit_text(line.to_owned(), 3).keeps_words())),
                ),
        )
        .children(beside)
}

struct Eject {
    button: Stateful<Div>,
    by_name: bool,
}

pub(crate) fn live_dot(t: &Theme) -> Div {
    div()
        .flex_none()
        .size(px(7.))
        .rounded_full()
        .bg(c(t.colors.positive))
}

fn no_device_card(t: &Theme, line: &str) -> Div {
    div()
        .debug_selector(|| "no-device-card".into())
        .mb(px(6.))
        .p(px(12.))
        .rounded(px(12.))
        .border_1()
        .border_dashed()
        .border_color(c(t.colors.line))
        .child(device_head(
            t,
            ryn_text::text!("window-no-device"),
            line,
            false,
            true,
            None,
        ))
}

fn card_section_shell(t: &Theme, i: usize, only: bool) -> Div {
    div()
        .flex()
        .flex_col()
        .when(only, |d| d.p(px(12.)).gap(px(12.)))
        .when(!only, |d| d.px(px(12.)).py(px(11.)).gap(px(8.)))
        .when(i > 0, |d| d.border_t_1().border_color(c(t.colors.line)))
}

fn request_section(
    sec: Div,
    t: &Theme,
    name: &str,
    level: ryn_api::Level,
    number: &str,
    same_number: String,
) -> Div {
    sec.child(section_title(t, Icon::Laptop, name))
        .child(
            div()
                .mt(px(-4.))
                .text_size(px(11.5))
                .line_height(px(16.))
                .text_color(c(t.colors.ink_2))
                .child(ryn_view::library::pair_request_line(level)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .debug_selector(|| "request-number".into())
                        .tnum()
                        .font_family(t.text.number.family)
                        .text_size(px(22.))
                        .line_height(px(28.))
                        .font_weight(FontWeight(600.))
                        .child(theme::tracked(number, 0.06)),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .line_height(px(16.))
                        .child(same_number),
                ),
        )
}

fn import_section(
    sec: Div,
    t: &Theme,
    only: bool,
    percent: u8,
    [title, line, note]: [&str; 3],
) -> Div {
    // The notice of the library has the progress bar for a screen reader: a second bar makes Orca
    // say each change twice.
    let bar = ui::meter_hidden(t, percent.into(), 4.);
    let sec = sec.debug_selector(|| "import-section".into());
    if only {
        sec.gap(px(8.))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.))
                            .line_height(px(18.))
                            .font_weight(FontWeight(600.))
                            .child(crate::fit::fit_text(title.to_owned(), 2).keeps_words()),
                    )
                    .child(
                        section_line(t, &ryn_text::percent(percent))
                            .tnum()
                            .flex_none()
                            .ml_auto(),
                    ),
            )
            .child(bar)
            .child(section_line(t, note))
    } else {
        sec.child(section_title(t, Icon::Import, title))
            .child(bar)
            .child(section_line(t, line).mt(px(-2.)))
    }
}

fn waiting_section(sec: Div, t: &Theme, line: &str) -> Div {
    sec.debug_selector(|| "waiting-section".into())
        .gap(px(6.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .flex_none()
                        .size(px(7.))
                        .rounded_full()
                        .bg(c(t.colors.warn)),
                )
                .child(
                    div()
                        .min_w_0()
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .font_weight(FontWeight(600.))
                        .child(crate::fit::fit_text(
                            ryn_text::text!("window-waiting-to-send"),
                            2,
                        )),
                ),
        )
        .child(section_line(t, line))
}

fn section_title(t: &Theme, glyph: Icon, text: &str) -> Div {
    section_title_in(glyph, t.colors.icon, text)
}

fn section_title_in(glyph: Icon, ink: theme::Rgba, text: &str) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(13.))
        .line_height(px(18.))
        .font_weight(FontWeight(600.))
        .child(icon(glyph, 16., c(ink)))
        .child(
            div()
                .min_w_0()
                .child(crate::fit::fit_text(text.to_owned(), usize::MAX).shrinks_long_words(10.)),
        )
}

fn device_hints(t: &Theme, hints: &[String]) -> Option<Div> {
    (!hints.is_empty()).then(|| {
        div()
            .debug_selector(|| "device-hints".into())
            .flex()
            .flex_col()
            .gap(px(2.))
            .mt(px(-4.))
            .children(hints.iter().map(|hint| section_line(t, hint)))
    })
}

fn section_line(t: &Theme, text: &str) -> Div {
    div()
        .type_style(&crate::theme::ty::XS)
        .text_color(c(t.colors.ink_2))
        .child(text.to_owned())
}

fn guest_card(t: &Theme, name: &str, connected: bool, ask: Option<Stateful<Div>>) -> Div {
    let colors = &t.colors;
    let line = |ok: bool, text: &str| {
        div()
            .flex()
            .items_start()
            .gap(px(8.))
            .text_size(px(12.5))
            .line_height(px(17.))
            .when(!ok, |d| d.text_color(c(colors.ink_2)))
            .child(div().mt(px(2.)).child(icon(
                if ok { Icon::Check } else { Icon::Close },
                13.,
                c(if ok { colors.positive } else { colors.ink_2 }),
            )))
            .child(div().flex_1().min_w_0().child(text.to_owned()))
    };
    div()
        .debug_selector(|| "role-card".into())
        .mb(px(6.))
        .rounded(px(12.))
        .overflow_hidden()
        .border_1()
        .border_color(c(colors.warn_line))
        .bg(c(colors.win))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(8.))
                .gap_y(px(4.))
                .px(px(12.))
                .py(px(9.))
                .bg(c(colors.warn_wash))
                .text_color(c(colors.warn))
                .text_size(px(13.))
                .line_height(px(18.))
                .font_weight(FontWeight(600.))
                .child(icon(Icon::EyeOff, 15., c(colors.warn)))
                .child(
                    div()
                        .debug_selector(|| "guest-heading".into())
                        .flex_1()
                        .child(
                            crate::fit::fit_text(ryn_text::text!("window-guest-private"), 2)
                                .keeps_words(),
                        ),
                )
                .child(
                    div()
                        .debug_selector(|| "guest-badge".into())
                        .flex_none()
                        .ml_auto()
                        .px(px(7.))
                        .rounded(px(9.))
                        .border_1()
                        .border_color(c(colors.warn))
                        .text_size(px(11.))
                        .line_height(px(18.))
                        .child(theme::tracked(ryn_text::text!("window-guest-badge"), 0.06)),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(7.))
                .px(px(12.))
                .pt(px(10.))
                .pb(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .text_size(px(12.5))
                        .line_height(px(17.))
                        .when(connected, |d| d.child(live_dot(t)))
                        // One text with the name in bold: the words give the space before the name,
                        // or none after a full-width colon ("接続先：Sid's iMac").
                        .child(div().flex_1().min_w_0().child(server_line(name, connected))),
                )
                .child(line(true, ryn_text::text!("window-guest-open")))
                .child(line(false, ryn_text::text!("window-guest-nothing-saved")))
                .children(ask),
        )
}

fn server_line(name: &str, connected: bool) -> gpui::StyledText {
    let line = if connected {
        ryn_text::text!("window-guest-connected-line", name = name)
    } else {
        ryn_text::text!("window-guest-unreachable-line", name = name)
    };
    let bold = line.find(name).map_or(0..0, |at| at..at + name.len());
    gpui::StyledText::new(line).with_highlights([(
        bold,
        gpui::HighlightStyle {
            font_weight: Some(FontWeight(600.)),
            ..Default::default()
        },
    )])
}

fn rail_item(
    t: &Theme,
    id: &'static str,
    glyph: Icon,
    name: &str,
    spoken: String,
    on: bool,
) -> Stateful<Div> {
    let colors = &t.colors;
    let hover = colors.hover;
    let tip: SharedString = name.to_owned().into();
    let d = div()
        .id(id)
        .debug_selector(move || id.into())
        .a11y(gpui::A11y::labeled(gpui::Role::Button, spoken).selected(on))
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(40.))
        .h(px(36.))
        .rounded(px(8.))
        .cursor_pointer()
        .child(icon(
            glyph,
            16.,
            c(if on { colors.accent_ink } else { colors.icon }),
        ))
        .tooltip(move |_, cx| cx.new(|_| ui::Tooltip(tip.clone())).into());
    if on {
        d.bg(c(colors.accent_wash))
    } else {
        d.hover(move |s| s.bg(c(hover)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Library,
    Notebook,
    Stats,
    Health,
    Sync,
}

fn place_spoken(place: Place, count: Option<u64>) -> String {
    match (place, count) {
        (Place::Library, Some(n)) => {
            text!(
                "window-place-library-spoken",
                count = n,
                shown = state::grouped(n)
            )
        }
        (Place::Notebook, Some(n)) => {
            text!(
                "window-place-notebook-spoken",
                count = n,
                shown = state::grouped(n)
            )
        }
        (Place::Health, Some(n)) => {
            text!(
                "window-place-health-spoken",
                count = n,
                shown = state::grouped(n)
            )
        }
        (Place::Library, None) => text!("window-place-library").to_owned(),
        (Place::Notebook, None) => text!("window-place-notebook").to_owned(),
        (Place::Health, None) => text!("window-place-health").to_owned(),
        (Place::Stats, _) => text!("window-place-stats").to_owned(),
        (Place::Sync, _) => text!("window-place-sync").to_owned(),
    }
}

fn place_a11y(place: Place, count: Option<u64>, on: bool) -> gpui::A11y {
    let a11y = gpui::A11y::labeled(gpui::Role::Button, place_spoken(place, count)).selected(on);
    match place {
        Place::Notebook => a11y.description(text!("window-place-notebook-description")),
        _ => a11y,
    }
}

fn notebook_a11y(highlights: Option<u64>, words: Option<u64>, on: bool) -> gpui::A11y {
    let a11y = place_a11y(Place::Notebook, highlights, on);
    match words {
        Some(n) => a11y.label(text!(
            "window-place-notebook-words-spoken",
            notebook = place_spoken(Place::Notebook, highlights),
            count = n,
            shown = state::grouped(n)
        )),
        None => a11y,
    }
}

impl LibraryWindow {
    /// If the focus stayed on the item of the sidebar, Orca would say nothing of the screen and
    /// keep the flat review of the screen before.
    pub fn open_place(&mut self, screen: Screen, window: &mut Window, cx: &mut Context<Self>) {
        self.go(screen, cx);
        if self.state.screen != screen {
            return;
        }
        match screen {
            Screen::Notebook => window.focus(&self.notebook.tabs),
            Screen::Stats => {
                self.desk.focus_stats = true;
                cx.notify();
            }
            Screen::Sync => self.focus_sync_screen(window),
            Screen::Library => {
                self.book.focus_books = true;
                cx.notify();
            }
            _ => {}
        }
    }

    fn notebook_words(&self) -> Option<u64> {
        self.state.notebook.counts.map(|c| u64::from(c.words))
    }

    fn sync_a11y(&self, on: bool) -> gpui::A11y {
        let a11y = place_a11y(Place::Sync, None, on);
        let sync = &self.state.sync;
        match sync.device() {
            Some(device) => {
                let name =
                    ryn_view::sync::device_name(device, sync.registered(), sync.known_of(device));
                a11y.description(text!("window-sync-description", device = name.as_str()))
            }
            None => a11y,
        }
    }

    fn library_books(&self) -> Option<u64> {
        let library = &self.state.library;
        (library.loaded && library.query_facets.is_some())
            .then_some(u64::from(library.facets.total))
    }
}

fn rail_dot(t: &Theme) -> Div {
    request_dot(t).absolute().top(px(6.)).right(px(6.))
}

impl LibraryWindow {
    pub(crate) fn render_rail(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let colors = &t.colors;
        let current = self.state.screen.sidebar_place();
        let counts = self.state.appearance.counts_in_sidebar;
        let notice = self.state.crash.report().is_some() || self.state.update_notice().is_some();
        // The card of the sidebar is out of the view here.
        let stopped = self.state.queue_has_fault() && !self.state.shows_queue_notice();
        let mut spoken = gpui::A11y::labeled(gpui::Role::Button, text!("window-show-sidebar"))
            .expanded(self.desk.sidebar_open);
        if stopped {
            spoken = spoken.description(text!("book-sources-rail-spoken"));
        }
        let show = rail_item(
            t,
            "rail-sidebar",
            Icon::Sidebar,
            text!("window-show-sidebar"),
            text!("window-show-sidebar").to_owned(),
            false,
        )
        .a11y(spoken)
        .when(notice || stopped, |d| d.child(rail_dot(t)))
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.desk.sidebar_open = true;
            cx.notify();
        }));
        let books = counts.then(|| self.library_books()).flatten();
        let highlights = (counts && self.state.shows_highlights())
            .then(|| self.state.notebook.total())
            .flatten();
        let words = counts.then(|| self.notebook_words()).flatten();
        let mut nav = div()
            .mt(px(6.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(2.))
            .child(
                rail_item(
                    t,
                    "rail-library",
                    Icon::Library,
                    text!("window-place-library"),
                    place_spoken(Place::Library, books),
                    current == Screen::Library,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.open_place(Screen::Library, window, cx)
                })),
            )
            .child(
                rail_item(
                    t,
                    "rail-notebook",
                    Icon::Notebook,
                    text!("window-place-notebook"),
                    place_spoken(Place::Notebook, highlights),
                    current == Screen::Notebook,
                )
                .a11y(notebook_a11y(
                    highlights,
                    words,
                    current == Screen::Notebook,
                ))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.open_place(Screen::Notebook, window, cx)
                })),
            );
        if self.state.shows_stats() {
            nav = nav.child(
                rail_item(
                    t,
                    "rail-stats",
                    Icon::Stats,
                    text!("window-place-stats"),
                    text!("window-place-stats").to_owned(),
                    current == Screen::Stats,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.open_place(Screen::Stats, window, cx)
                })),
            );
        }
        if self.state.can_save() {
            let findings = counts
                .then(|| self.state.health.total())
                .flatten()
                .map(u64::from);
            nav = nav.child(
                rail_item(
                    t,
                    "rail-health",
                    Icon::Health,
                    text!("window-place-health"),
                    place_spoken(Place::Health, findings),
                    current == Screen::Health,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.go(Screen::Health, cx))),
            );
        }
        let needs_access = self.state.sync.device().is_some_and(|d| d.needs_access);
        match state::sync_place(&self.state) {
            SyncPlace::Shown => {
                nav = nav.child(
                    rail_item(
                        t,
                        "rail-sync",
                        Icon::Sync,
                        text!("window-place-sync"),
                        text!("window-place-sync").to_owned(),
                        current == Screen::Sync,
                    )
                    .a11y(self.sync_a11y(current == Screen::Sync))
                    .when(needs_access, |d| d.child(rail_dot(t)))
                    // If the focus stayed on the item, Orca would say nothing.
                    .on_click(cx.listener(
                        |this, _: &ClickEvent, window, cx| {
                            this.go(Screen::Sync, cx);
                            if this.state.screen == Screen::Sync {
                                this.focus_sync_screen(window);
                            }
                        },
                    )),
                );
            }
            SyncPlace::Disabled(reason) => {
                nav = nav.child(
                    rail_item(
                        t,
                        "rail-sync",
                        Icon::Sync,
                        &reason,
                        text!("window-place-sync").to_owned(),
                        false,
                    )
                    .opacity(0.42)
                    .cursor_default(),
                );
            }
            SyncPlace::Hidden => {}
        }
        if let Some(name) = self.state.source_place() {
            nav = nav.child(
                rail_item(
                    t,
                    "rail-book-source",
                    Icon::Book,
                    name,
                    name.to_owned(),
                    current == Screen::BookSources,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_book_source(cx))),
            );
        }
        let requests = self.state.server.shows_requests();
        let settings = rail_item(
            t,
            "rail-settings",
            Icon::Settings,
            text!("window-place-settings"),
            text!("window-place-settings").to_owned(),
            false,
        )
        .a11y(
            gpui::A11y::labeled(gpui::Role::Button, text!("window-place-settings"))
                .shortcut(crate::keys::label("⌘,")),
        )
        .when(requests, |d| d.child(rail_dot(t)))
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_settings(cx)));
        div()
            .debug_selector(|| "sidebar".into())
            .w(px(RAIL_WIDTH))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .px(px(8.))
            .pb(px(10.))
            .bg(c(colors.side))
            .border_r_1()
            .border_color(c(colors.line))
            .child(
                crate::chrome::drag_area(div())
                    .w_full()
                    .h(px(TOOLBAR_HEIGHT))
                    .flex_none(),
            )
            .child(show)
            .child(
                div()
                    .flex_none()
                    .w(px(28.))
                    .h(px(1.))
                    .my(px(6.))
                    .bg(c(colors.line)),
            )
            .child(
                div()
                    .id("rail-places")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(nav),
            )
            .child(settings)
            .into_any_element()
    }

    pub(crate) fn render_sidebar_over(
        &mut self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let sidebar = self.render_sidebar(t, window, cx);
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(
                div()
                    .id("sidebar-scrim")
                    .no_tab()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .bg(gpui::rgba(0x0d10172e))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.desk.sidebar_open = false;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("sidebar-over")
                    .debug_selector(|| "sidebar-over".into())
                    .a11y(gpui::A11y::labeled(
                        gpui::Role::Dialog,
                        text!("window-sidebar"),
                    ))
                    .key_context(ui::MENU_CONTEXT)
                    .tab_trap()
                    .occlude()
                    .absolute()
                    .top_0()
                    .left_0()
                    .h_full()
                    .bg(c(t.colors.side))
                    .shadow(theme::shadows(t.shadow.pop))
                    .child(sidebar),
            )
            .into_any_element()
    }
}
