//! "Add books" of the toolbar of the library with its arrow (`Library.dc.html`, `.split`),
//! the menu of the arrow (`LibraryAddMenu.dc.html`): "Choose files…", the import from each
//! connected e-reader, "Import from calibre…", and "Import from Goodreads…", and the controls of the toolbar over an open Filter panel.

use ryn_text::text;

use crate::window::prelude::*;

/// The top of the menu of the arrow: 6 px under the 32 px button (`.menu`, `top: 38px`).
const ADD_MENU_TOP: f32 = 38.;
/// The width of the menu of the arrow (`.menu`, `width: 220px`). A longer item (a
/// translation) makes the menu wider.
const ADD_MENU_WIDTH: f32 = 220.;

impl LibraryWindow {
    /// "Add books" (`label`), and its arrow if the user can import a calibre library: the
    /// arrow opens the menu of the ways to add books. A user who cannot import has no
    /// arrow. The library and the page of a series end their top bars with it. Without
    /// `labelled`, the button shows its icon alone, and the label is its tooltip
    /// (`crate::library::toolbar`).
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
            // The name and the key of "Add books" for a screen reader
            // (`docs/ui/accessibility.md`, "The robots").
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

    /// The menu of the arrow of "Add books" (`LibraryAddMenu.dc.html`).
    fn add_books_menu(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        // The menu has no heading to take its name from: it says the arrow that opens it.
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
            .into_any_element()
    }

    /// A control of the toolbar of the library. While the Filter panel is open, the
    /// control stands over the backdrop of the panel: a press closes the panel, and the
    /// click then does what the control does, so one click on "Sort" opens the Sort menu.
    /// The owner decided this for a panel of the toolbar. The controls over the backdrop are
    /// the status tabs, Sort, the view buttons, and "Add books" with its arrow (`deferred`
    /// with priority 2; the backdrop has priority 1). Every other menu keeps the rule of the
    /// menus (`menu_backdrop`). A control here holds no deferred element while the Filter
    /// panel is open: GPUI cannot defer an element inside a deferred element. The Filter
    /// button stays under the backdrop: a click on it only closes the panel. Without the
    /// panel, the control as it is.
    pub(crate) fn over_filter_panel<E>(&self, control: E, cx: &mut Context<Self>) -> AnyElement
    where
        E: IntoElement + InteractiveElement,
    {
        if self.desk.menu != Some(Menu::Filter) {
            return control.into_any_element();
        }
        // The backdrop is deferred with priority 1 (`menu_backdrop`), and the panel
        // with priority 2 after the controls: the panel stays on top of them.
        deferred(control.on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _: &MouseDownEvent, _, cx| this.close_menu(cx)),
        ))
        .with_priority(2)
        .into_any_element()
    }
}
