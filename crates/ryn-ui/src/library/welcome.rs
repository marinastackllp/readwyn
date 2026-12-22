//! The first run (`Welcome.dc.html`): the library has no books. The page offers the ways
//! to fill it: add book files, import from a connected e-reader or from calibre, or use the libraries of another
//! computer. A drop of book files works on this page too.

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
        // While an add of book files runs, "Add books" lets go of the focus: otherwise the
        // file chooser gives the focus back to it as the window comes to the front, and
        // Orca says "Add books" before the result of the add (`docs/ui/accessibility.md`, "The
        // robots"). The focus stays on no control until the add ends: the books show and
        // the search takes it, or "Add books" takes it back.
        let add_focus = !self.state.adding_books();
        // The page names the library and that it has no books: the end of the first run
        // gives the focus to "Add books", and the button alone does not say where it is.
        // Orca says no group around the control that takes the focus from a dialog that
        // went away (its focus before is gone), so "Add books" says the place in its
        // description, and the group has no name: with a name, Orca said the place twice
        // when Tab came into the group (`docs/ui/accessibility.md`, "The robots").
        let spoken = self
            .state
            .library
            .spoken_place()
            .unwrap_or_else(|| ryn_view::format::books_line(Some(0), false));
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
        let head = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(tile)
            .child(
                div()
                    .text_size(px(30.))
                    .line_height(px(36.))
                    .font_weight(FontWeight(600.))
                    .child(text!("library-welcome")),
            )
            .child(
                div()
                    .text_size(px(15.))
                    .line_height(px(23.))
                    .text_color(c(colors.ink_2))
                    .child(text!("library-welcome-lead")),
            );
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
                            // The row "Add books" around it does the same: one stop with
                            // one name. As a second stop, the button said nothing to a
                            // screen reader (`docs/ui/accessibility.md`, "The robots").
                            .no_tab()
                            .a11y_hidden()
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                this.add_books(cx)
                            })),
                    )
                    // The home of the focus at the end of the first run in an empty library.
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
        // The offer of a language comes first: the first run of a system in a language
        // whose script has no font (`WelcomeLanguageOffer.dc.html`).
        let language_offer = self.render_language_offer(t, cx);
        let mut column = div()
            .debug_selector(|| "welcome".into())
            // Without "Add books", Orca says the name of this group as Tab comes in: "My
            // library, No books yet".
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
            // An import that brought no book leaves the library empty: its end shows here
            // (`WelcomeImportStopped.dc.html`).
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

    /// The way "Import from Kobo Clara 2E" for each connected e-reader
    /// (`WelcomeDevice.dc.html`).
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

/// A way to fill the library (`.way`): an icon tile, a title and a line, then the action
/// at the right. The pointer over it fills it with `hover`.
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
        // The title is the name and the line is the description: a name of both is long,
        // and says the formats before the role at each Tab (`docs/ui/accessibility.md`, "The
        // robots").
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
                .child(icon(glyph, 16., c(ink))),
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
