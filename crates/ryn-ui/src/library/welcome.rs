use ryn_view::settings::state::Tab;

use crate::window::prelude::*;
use ryn_text::text;

const COLUMN: f32 = 560.0;

impl LibraryWindow {
    pub(crate) fn render_welcome(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let colors = &t.colors;
        if !self.state.library.loaded {
            return self
                .page(t)
                .child(self.empty_toolbar(t))
                .child(ui::sm(t).px(px(28.)).child(text!("library-loading")))
                .into_any_element();
        }
        let admin = self.state.is_admin();
        // While an add runs, "Add books" has no focus. Otherwise the file chooser gives the focus
        // back to it, and Orca says "Add books" before the result.
        let add_focus = !self.state.adding_books();
        // Orca says no group around the control that takes the focus from a closed dialog, so "Add
        // books" says the place, and the group has no name.
        let spoken = self
            .state
            .library
            .spoken_place()
            .unwrap_or_else(|| ryn_view::format::books_line(Some(0), false));
        let head = head(t, text!("library-welcome"), text!("library-welcome-lead"));
        let mut ways = div().flex().flex_col().gap(px(10.));
        if admin {
            ways = ways
                .child(
                    way(
                        t,
                        "welcome-add",
                        Icon::Plus,
                        true,
                        text!("library-welcome-add"),
                        text!("library-welcome-add-line"),
                    )
                    .a11y(
                        gpui::A11y::labeled(gpui::Role::Button, text!("library-welcome-add"))
                            .description(text!(
                                "library-welcome-add-spoken",
                                place = spoken.as_str(),
                                line = text!("library-welcome-add-line")
                            ))
                            .shortcut(crate::keys::label("⌘O")),
                    )
                    .child(
                        ui::button("welcome-choose", Kind::Primary)
                            .label(text!("library-welcome-choose"))
                            .build(t)
                            .flex_none()
                            .no_tab()
                            .a11y_hidden()
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                this.add_books(cx)
                            })),
                    )
                    .when(add_focus, |row| row.track_focus(&self.focus.welcome))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.add_books(cx))),
                )
                .children(self.device_ways(t, cx))
                .child(
                    way(
                        t,
                        "welcome-import",
                        Icon::Import,
                        false,
                        text!("library-welcome-import"),
                        text!("library-welcome-import-line"),
                    )
                    .child(icon(Icon::ChevronRight, 16., c(colors.icon)))
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.open_import(None, cx)),
                    ),
                );
        }
        ways = ways.child(
            way(
                t,
                "welcome-remote",
                Icon::Display,
                false,
                text!("library-welcome-remote"),
                text!("library-welcome-remote-line"),
            )
            .child(icon(Icon::ChevronRight, 16., c(colors.icon)))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.open_settings_at(Some(Tab::Devices), cx)
            })),
        );
        // The last one: the books of the user come first.
        ways = ways.children(self.source_way(t, cx));
        let language_offer = self.render_language_offer(t, cx);
        let mut column = div()
            .debug_selector(|| "welcome".into())
            .a11y(if admin {
                gpui::A11y::new(gpui::Role::Group)
            } else {
                gpui::A11y::labeled(gpui::Role::Group, spoken)
            })
            .w(px(COLUMN))
            .max_w_full()
            .flex()
            .flex_col()
            .gap(px(28.))
            .children(language_offer)
            .children(self.render_import_done(t, cx))
            .child(head)
            .child(ways);
        if admin {
            column = column.child(
                ui::sm(t)
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .text_color(c(colors.ink_2))
                    .child(icon(Icon::Tray, 14., c(colors.icon)))
                    .child(text!("library-welcome-drop")),
            );
        }
        self.welcome_page(t, column)
    }

    pub(crate) fn render_connection_unread(
        &self,
        t: &Theme,
        why: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let title = text!("library-connection-unread");
        let try_again = ui::button("connection-try-again", Kind::Primary)
            .label(text!("library-try-again"))
            .build(t)
            .debug_selector(|| "connection-try-again".into())
            .track_focus(&self.focus.welcome)
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, text!("library-try-again"))
                    .description(why.to_owned()),
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.try_again(cx)));
        let here = ui::button("connection-use-here", Kind::Normal)
            .label(text!("library-connection-unread-here"))
            .build(t)
            .debug_selector(|| "connection-use-here".into())
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.use_this_mac(cx)));
        let column = div()
            .debug_selector(|| "connection-unread".into())
            .a11y(gpui::A11y::labeled(gpui::Role::Group, title))
            .w(px(COLUMN))
            .max_w_full()
            .flex()
            .flex_col()
            .gap(px(28.))
            .child(
                head(t, title, why).child(ui::sm(t).child(text!("library-connection-unread-text"))),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(10.))
                    .child(try_again)
                    .child(here),
            );
        self.welcome_page(t, column)
    }

    fn welcome_page(&self, t: &Theme, column: Div) -> AnyElement {
        self.page(t)
            .child(self.empty_toolbar(t))
            .child(
                div()
                    .id("welcome-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .flex()
                            .justify_center()
                            .pt(px(40.))
                            .px(px(28.))
                            .pb(px(64.))
                            .child(column),
                    ),
            )
            .into_any_element()
    }

    fn source_way(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let source = self.state.offered_book_source()?;
        let (line, _) = ryn_view::book_sources::about();
        let row = way(
            t,
            "welcome-source",
            Icon::Book,
            false,
            &text!("library-browse-source", source = source),
            &line,
        )
        .child(icon(Icon::ChevronRight, 16., c(t.colors.icon)))
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_book_source(cx)));
        Some(row)
    }

    fn device_ways(&self, t: &Theme, cx: &mut Context<Self>) -> Vec<Stateful<Div>> {
        let way_of = |(index, source): (usize, ryn_view::import::ImportSource)| {
            way(
                t,
                ("welcome-device", index),
                Icon::Device,
                false,
                &text!("import-device-title", device = source.name.as_str()),
                text!("import-device-welcome-line"),
            )
            .child(icon(Icon::ChevronRight, 16., c(t.colors.icon)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.open_device_import(Some(&source.mount), cx)
            }))
        };
        let sources = self.state.import_sources();
        sources.into_iter().enumerate().map(way_of).collect()
    }
}

fn head(t: &Theme, title: &str, lead: &str) -> Div {
    let colors = &t.colors;
    let tile = div()
        .size(px(52.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(13.))
        .bg(c(colors.accent))
        // The mark is 53 of its 64 units high: 34 px draws it 28 px high.
        .child(icon(Icon::Mark, 34., c(colors.on_accent)));
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(tile)
        .child(
            div()
                .face(crate::theme::TITLE_FACE, 30., 600.)
                .line_height(px(36.))
                .child(title.to_owned()),
        )
        .child(
            div()
                .text_size(px(15.))
                .line_height(px(23.))
                .text_color(c(colors.ink_2))
                .child(lead.to_owned()),
        )
}

fn way(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    glyph: Icon,
    accent: bool,
    title: &str,
    text: &str,
) -> Stateful<Div> {
    let colors = &t.colors;
    let (fill, ink) = if accent {
        (colors.accent, colors.on_accent)
    } else {
        (colors.well, colors.ink_2)
    };
    let (hover, hover_edge) = (colors.hover, colors.ctrl_line);
    let id = id.into();
    let selector = id.to_string();
    div()
        .id(id)
        .debug_selector(move || selector)
        .a11y(
            gpui::A11y::labeled(gpui::Role::Button, title.to_owned()).description(text.to_owned()),
        )
        .flex()
        .items_center()
        .gap(px(16.))
        .px(px(18.))
        .py(px(16.))
        .rounded(px(14.))
        .border_1()
        .border_color(c(colors.line))
        .bg(c(colors.win))
        .cursor_pointer()
        .hover(move |s| s.bg(c(hover)).border_color(c(hover_edge)))
        .child(
            div()
                .size(px(40.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(10.))
                .bg(c(fill))
                .child(icon(glyph, 18., c(ink))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().font_weight(FontWeight(600.)).child(title.to_owned()))
                .child(ui::sm(t).text_color(c(colors.ink_2)).child(text.to_owned())),
        )
}
