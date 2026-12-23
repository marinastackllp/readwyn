use ryn_text::text;
use ryn_view::settings::state::Tab;

use super::sidebar::live_dot;
use super::*;

const LIBRARIES_MENU: f32 = 300.;
const LIBRARIES_MENU_MAX: f32 = 460.;
/// The padding of the menu (5 px) and of the item (10 px) on each side.
const MENU_ITEM_INSET: f32 = 30.;
const SWITCHER_LINE_LINES: usize = 3;

impl LibraryWindow {
    pub(super) fn render_switcher(
        &mut self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = &t.colors;
        let open = self.desk.menu == Some(Menu::Libraries);
        let remote = self.state.server.connection.shows_another_mac();
        let name = self
            .state
            .library
            .current_library()
            .map(|l| l.name.clone())
            .unwrap_or_else(|| ryn_text::text!("window-no-library").into());
        let line = self.state.switcher_line();
        let tile = if remote {
            div()
                .size(px(30.))
                .flex_none()
                .rounded(px(8.))
                .bg(c(colors.well))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::Display, 16., c(colors.ink_2)))
        } else {
            div()
                .size(px(30.))
                .flex_none()
                .rounded(px(8.))
                .bg(c(colors.accent))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::Mark, 18., c(colors.on_accent)))
        };
        let edge = if open { colors.ink_2 } else { colors.ctrl_line };
        let hover_edge = colors.ink_2;
        let spoken = if remote {
            text!(
                "window-switcher-spoken-remote",
                name = name.as_str(),
                device = self.state.server.connection.name.as_str(),
                level = state::level_label(self.state.server.connection.effective_level())
            )
        } else if line.is_empty() {
            name.to_string()
        } else {
            text!(
                "window-switcher-spoken",
                name = name.as_str(),
                line = line.as_str()
            )
        };
        let level = self.state.server.connection.effective_level();
        let description = if remote && level == ryn_api::Level::Reading {
            text!("window-switcher-description-remote-read").to_owned()
        } else if remote {
            text!(
                "window-switcher-description-remote",
                access = level.your_access()
            )
        } else {
            // Without the words of the name: Orca 46 dropped "Choose a library" as too like "Home
            // library, 2 books".
            text!("window-switcher-switch-or-create").to_owned()
        };
        let switcher = div()
            .id("library-switcher")
            .debug_selector(|| "library-switcher".into())
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, spoken)
                    .description(description)
                    .expanded(open),
            )
            .w_full()
            .flex()
            .items_center()
            .gap(px(10.))
            .pl(px(7.))
            .pr(px(10.))
            .py(px(7.))
            .rounded(px(10.))
            .border_1()
            .border_color(c(edge))
            .bg(c(colors.ctrl))
            .shadow(theme::shadows(t.shadow.ctrl))
            .cursor_pointer()
            .hover(move |s| s.border_color(c(hover_edge)))
            .child(tile)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(13.5))
                            .line_height(px(18.))
                            .font_weight(FontWeight(600.))
                            .child(crate::fit::fit_text(name, 1)),
                    )
                    .when(!line.is_empty(), |d| {
                        d.child(
                            div()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(c(colors.ink_2))
                                // A cut of the Tamil "இன்னும் புத்தகங்கள் இல்லை" drops "இல்லை"
                                // ("no") and turns the meaning.
                                .child(
                                    crate::fit::fit_text(line, SWITCHER_LINE_LINES)
                                        .shrinks_long_words(10.),
                                ),
                        )
                    }),
            )
            .child(icon(Icon::UpDown, 12., c(colors.icon)))
            .on_click(
                cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::Libraries, cx)),
            );
        let menu = open.then(|| self.libraries_menu(t, window, cx));
        let mut wrapper = div().relative().w_full().child(switcher);
        if let Some(menu) = menu {
            wrapper = wrapper.child(
                div().absolute().top(px(50.)).left_0().size_0().child(
                    deferred(
                        anchored()
                            .anchor(Corner::TopLeft)
                            .snap_to_window_with_margin(px(8.))
                            .child(menu),
                    )
                    .with_priority(2),
                ),
            );
        }
        wrapper
    }

    /// The names of the libraries do not count: a long name ends with "…" and does not widen the
    /// menu.
    fn libraries_menu_width(&self, t: &Theme, window: &Window) -> f32 {
        let body = t.text.body.family;
        let width =
            |text: &str, size: f32, weight: f32| ui::text_width(window, text, body, size, weight);
        let remote = self.state.server.connection.shows_another_mac();
        let mut lines = Vec::new();
        if remote {
            let name = ryn_view::library::libraries_on(&self.state.server.connection.name);
            lines.push(
                width(&name, 11.5, 600.)
                    + 6.
                    + 7.
                    + 6.
                    + width(state::level_label(self.state.level()), 11.5, 500.),
            );
        }
        for (index, library) in self.state.library.libraries.iter().enumerate() {
            let (line, offline) = self.state.library_menu_row(&library.id);
            let mut row = 26. + 10. + width(&line, 12., 400.);
            if let Some(offline) = offline {
                row += width(" ·", 12., 400.) + 4. + 11. + 4. + width(&offline, 12., 400.);
            }
            if index < 9 {
                row += 16. + width(&crate::keys::label(&format!("⌘{}", index + 1)), 12., 400.);
            }
            lines.push(row + 10. + 12.);
        }
        let mut actions = Vec::new();
        let mut second_lines = Vec::new();
        if remote {
            actions.push(ryn_text::text!("window-use-libraries-here").to_owned());
            if let Some(count) = self.state.library.extras.this_mac_libraries {
                second_lines.push(ryn_view::library::this_mac_line(count));
            }
            actions.push(ryn_view::library::connection_to(
                &self.state.server.connection.name,
            ));
        } else {
            if self.state.is_admin() {
                actions.push(ryn_text::text!("window-create-library").to_owned());
                actions.push(ryn_text::text!("window-import-calibre").to_owned());
                actions.push(ryn_text::text!("window-manage-libraries").to_owned());
            }
            actions.push(ryn_text::text!("window-use-libraries-other").to_owned());
        }
        lines.extend(
            actions
                .iter()
                .map(|label| 16. + 10. + width(label, ui::MENU_TEXT_SIZE, 400.)),
        );
        lines.extend(
            second_lines
                .iter()
                .map(|line| 16. + 10. + width(line, ui::MENU_SECOND_LINE_SIZE, 400.)),
        );
        let widest = lines.into_iter().fold(0., f32::max) + MENU_ITEM_INSET;
        widest.ceil().clamp(LIBRARIES_MENU, LIBRARIES_MENU_MAX)
    }

    pub(crate) fn libraries_menu(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let remote = self.state.server.connection.shows_another_mac();
        let colors = &t.colors;
        let name = if remote {
            ryn_view::library::libraries_on(&self.state.server.connection.name)
        } else {
            ryn_text::text!("window-libraries-here").to_owned()
        };
        let heading = if remote {
            let connected = !self.state.unreachable();
            ui::menu_heading(t, &name)
                .flex()
                .items_center()
                .gap(px(6.))
                .child(div().flex_1())
                .when(connected, |d| d.child(live_dot(t)))
                .child(
                    div()
                        .font_weight(FontWeight(500.))
                        .child(state::level_label(self.state.level())),
                )
        } else {
            ui::menu_heading(t, &name)
        };
        // Orca counts a heading in the tree as an item, whatever place the items give.
        let heading = heading.a11y_hidden();
        let menu_a11y = gpui::A11y::labeled(gpui::Role::Menu, name);
        let menu_a11y = if remote {
            menu_a11y.description(state::level_label(self.state.level()))
        } else {
            menu_a11y
        };
        let mut menu = ui::menu(t, "libraries-menu")
            .a11y(menu_a11y)
            .debug_selector(|| "libraries-menu".into())
            .w(px(self.libraries_menu_width(t, window)))
            .max_h(px(480.))
            .overflow_y_scroll()
            .child(heading);
        // Without a place on each item, Orca counts the children of the menu, also the heading and
        // the rules.
        let libraries = self.state.library.libraries.len();
        let actions = if remote {
            2
        } else if self.state.is_admin() {
            4
        } else {
            1
        };
        let items = libraries + actions;
        let action_a11y = |label: &str, place: usize| {
            gpui::A11y::labeled(gpui::Role::MenuItem, label.to_owned())
                .position(libraries + place, items)
        };
        for (index, library) in self.state.library.libraries.iter().enumerate() {
            let id = library.id.clone();
            let on = self.state.library.current.as_ref() == Some(&library.id);
            let tile = if on {
                div()
                    .size(px(26.))
                    .flex_none()
                    .rounded(px(7.))
                    .bg(c(colors.accent))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(Icon::Mark, 15., c(colors.on_accent)))
            } else {
                div()
                    .a11y_hidden()
                    .size(px(26.))
                    .flex_none()
                    .rounded(px(7.))
                    .bg(c(colors.well))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(c(colors.ink_2))
                    .text_size(px(11.))
                    .font_weight(FontWeight(700.))
                    .child(state::initials(&library.name))
            };
            let key = (index < 9).then(|| crate::keys::label(&format!("⌘{}", index + 1)));
            let (line, offline) = self.state.library_menu_row(&library.id);
            menu = menu.child(
                ui::menu_row_offline(
                    t,
                    SharedString::from(format!("library-{}", library.id)),
                    tile,
                    &library.name,
                    Some(line.as_str()).filter(|l| !l.is_empty()),
                    offline.as_deref(),
                    key.as_deref(),
                    on,
                )
                // Orca says the key of an item from the drawing: each library draws its key, the
                // open one too.
                .a11y({
                    let a11y = gpui::A11y::new(gpui::Role::MenuItemRadio)
                        .toggled(on)
                        .position(index + 1, items);
                    match key {
                        Some(key) => a11y.shortcut(key),
                        None => a11y,
                    }
                })
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.select_library(id.clone(), cx)
                })),
            );
        }
        if !remote && self.state.is_admin() {
            menu = menu
                .child(ui::menu_rule(t))
                .child(
                    ui::menu_action(
                        "libraries-create",
                        Icon::Plus,
                        ryn_text::text!("window-create-library"),
                    )
                    .build(t)
                    .a11y(action_a11y(ryn_text::text!("window-create-library"), 1))
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.open_create_library(cx)),
                    ),
                )
                .child(
                    ui::menu_action(
                        "libraries-import",
                        Icon::Import,
                        ryn_text::text!("window-import-calibre"),
                    )
                    .build(t)
                    .a11y(action_a11y(ryn_text::text!("window-import-calibre"), 2))
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.open_import(None, cx)),
                    ),
                )
                .child(
                    ui::menu_action(
                        "libraries-manage",
                        Icon::Settings,
                        ryn_text::text!("window-manage-libraries"),
                    )
                    .build(t)
                    .a11y(action_a11y(ryn_text::text!("window-manage-libraries"), 3))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.close_menu(cx);
                        this.open_settings_at(Some(Tab::Libraries), cx)
                    })),
                );
        }
        if remote {
            let mut this_mac = ui::menu_action(
                "libraries-this-mac",
                Icon::Display,
                ryn_text::text!("window-use-libraries-here"),
            );
            let mut this_mac_a11y = action_a11y(ryn_text::text!("window-use-libraries-here"), 1);
            if let Some(count) = self.state.library.extras.this_mac_libraries {
                let line = ryn_view::library::this_mac_line(count);
                this_mac_a11y = this_mac_a11y.description(line.clone());
                this_mac = this_mac.second_line(line);
            }
            return menu
                .child(ui::menu_rule(t))
                .child(this_mac.build(t).a11y(this_mac_a11y).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        this.close_menu(cx);
                        this.use_this_mac(cx)
                    },
                )))
                .child(
                    ui::menu_action(
                        "libraries-connection",
                        Icon::Settings,
                        ryn_view::library::connection_to(&self.state.server.connection.name),
                    )
                    .build(t)
                    .a11y(
                        action_a11y(
                            &ryn_view::library::connection_to(&self.state.server.connection.name),
                            2,
                        )
                        .description(text!("window-connection-description")),
                    )
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.open_settings_at(Some(Tab::Devices), cx)
                    })),
                )
                .into_any_element();
        }
        menu.child(ui::menu_rule(t))
            .child(
                ui::menu_action(
                    "libraries-other",
                    Icon::Display,
                    ryn_text::text!("window-use-libraries-other"),
                )
                .build(t)
                .a11y(action_a11y(
                    ryn_text::text!("window-use-libraries-other"),
                    actions,
                ))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.open_settings_at(Some(Tab::Devices), cx)
                })),
            )
            .into_any_element()
    }
}
