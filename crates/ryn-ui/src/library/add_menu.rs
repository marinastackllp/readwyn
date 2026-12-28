use ryn_text::text;

use crate::window::prelude::*;

const ADD_MENU_TOP: f32 = 38.;
const ADD_MENU_WIDTH: f32 = 220.;

impl LibraryWindow {
    pub(crate) fn add_books_control(
        &self,
        t: &Theme,
        label: &'static str,
        labelled: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let import = self.state.is_admin();
        let main = ui::button("add-books", Kind::Primary).icon(Icon::Plus);
        let mut main = if labelled {
            main.label(label)
        } else {
            main.tooltip(label)
        };
        if import {
            main = main.joined(ui::Joined::Right);
        }
        let main = main
            .build(t)
            .a11y(gpui::A11y::labeled(gpui::Role::Button, label).shortcut(crate::keys::label("⌘O")))
            .debug_selector(|| "add-books".into())
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.add_books(cx)));
        if !import {
            return self.over_filter_panel(main, cx);
        }
        let open = self.desk.menu == Some(Menu::AddBooks);
        let arrow = ui::button("add-books-more", Kind::Primary)
            .caret()
            .joined(ui::Joined::Left)
            .tooltip(text!("library-add-books-more"))
            .menu_open(open)
            .build(t)
            .debug_selector(|| "add-books-more".into())
            .on_click(
                cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::AddBooks, cx)),
            );
        let menu = open.then(|| self.add_books_menu(t, cx));
        let split = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(1.))
            .child(main)
            .child(self.anchor(arrow, menu, ADD_MENU_TOP, true));
        self.over_filter_panel(split, cx)
    }

    fn add_books_menu(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        ui::menu(t, "add-books-menu")
            .a11y(gpui::A11y::labeled(
                gpui::Role::Menu,
                text!("library-add-books-more"),
            ))
            .debug_selector(|| "add-books-menu".into())
            .min_w(px(ADD_MENU_WIDTH))
            .child(
                ui::menu_action(
                    "add-choose-files",
                    Icon::File,
                    text!("library-add-choose-files"),
                )
                .build(t)
                .debug_selector(|| "add-choose-files".into())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.close_menu(cx);
                    this.add_books(cx);
                })),
            )
            .children(self.device_import_items(t, cx))
            .child(
                ui::menu_action(
                    "add-import-calibre",
                    Icon::Import,
                    text!("library-add-import-calibre"),
                )
                .build(t)
                .debug_selector(|| "add-import-calibre".into())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_import(None, cx))),
            )
            .child(
                ui::menu_action(
                    "add-import-goodreads",
                    Icon::Notebook,
                    text!("library-add-import-goodreads"),
                )
                .build(t)
                .debug_selector(|| "add-import-goodreads".into())
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.open_goodreads_import(window, cx)
                })),
            )
            .children(self.browse_source_item(t, cx))
            .into_any_element()
    }

    fn browse_source_item(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let source = self.state.offered_book_source()?;
        let item = ui::menu_action(
            "add-browse-source",
            Icon::Book,
            text!("library-browse-source", source = source),
        )
        .build(t)
        .debug_selector(|| "add-browse-source".into())
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.close_menu(cx);
            this.open_book_source(cx);
        }));
        Some(div().child(ui::menu_rule(t)).child(item))
    }

    /// While the Filter panel is open, `control` must hold no deferred element: GPUI cannot defer
    /// an element inside a deferred element.
    pub(crate) fn over_filter_panel<E>(&self, control: E, cx: &mut Context<Self>) -> AnyElement
    where
        E: IntoElement + InteractiveElement,
    {
        if self.desk.menu != Some(Menu::Filter) {
            return control.into_any_element();
        }
        // The backdrop has priority 1. The panel has priority 2 too, and stays on top because it
        // comes after the controls.
        deferred(control.on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _: &MouseDownEvent, _, cx| this.close_menu(cx)),
        ))
        .with_priority(2)
        .into_any_element()
    }
}
