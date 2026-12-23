//! "Go to page…" (`design/quire/ReaderGoToPage.dc.html`): the page number of the footer is
//! a button. It and Go › Go to page… (⌥⌘G) open a popover above the footer with the
//! field "Page", the pages of the book, and "Go". Return or "Go" turns to the page, and
//! Escape closes the popover. The pages and their places come from
//! `ryn_view::reader::folio` and `ReaderModel::page_place`.

use gpui::prelude::FluentBuilder;
use gpui::{
    A11y, AnyElement, AppContext, Context, Div, Focusable, InteractiveElement, IntoElement,
    ParentElement, Role, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use ryn_text::text;
use ryn_view::reader::folio;

use super::ReaderView;
use crate::input::{InputEvent, TextInput};
use crate::theme::{Theme, shadows};
use crate::ui::{self, Kind, Size, TextStyled, c};

/// The shortcut of "Go to page…", as the tooltip shows it. The keys of the page that F1
/// says name it too (`ReaderView::say_keys`).
pub(super) const SHORTCUT: &str = "⌥⌘G";

impl ReaderView {
    /// Opens the popover with the page that shows in the field, selected.
    pub(super) fn open_go_to_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.popovers.go_to_page.is_some() || self.model.page_total().is_none() {
            return;
        }
        let page = self
            .model
            .current_page()
            .map(|p| p.to_string())
            .unwrap_or_default();
        let input = cx.new(|cx| {
            let mut input = TextInput::new("", cx).a11y_label(text!("reader-go-to-page-field"));
            input.set_text(&page, cx);
            input.select_all_text(cx);
            input
        });
        cx.subscribe(&input, |view, _, event: &InputEvent, cx| match event {
            InputEvent::Submitted(_) => view.submit_go_to_page(cx),
            InputEvent::Changed(_) => cx.notify(),
        })
        .detach();
        window.focus(&input.focus_handle(cx));
        self.popovers.go_to_page = Some(input);
        cx.notify();
    }

    /// The popover of "Go to page…" is open.
    pub fn go_to_page_open(&self) -> bool {
        self.popovers.go_to_page.is_some()
    }

    /// Closes the popover. It returns true if it was open.
    pub(super) fn close_go_to_page(&mut self) -> bool {
        self.popovers.go_to_page.take().is_some()
    }

    fn toggle_go_to_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.close_go_to_page() {
            cx.notify();
        } else {
            self.open_go_to_page(window, cx);
        }
    }

    /// The page that the field names, if it is a page of the book.
    fn go_to_page_target(&self, cx: &gpui::App) -> Option<usize> {
        let input = self.popovers.go_to_page.as_ref()?;
        folio::page_entry(&input.read(cx).text(), self.model.page_total()?)
    }

    /// Turns to the page of the field and closes the popover. A number outside the book
    /// does nothing.
    fn submit_go_to_page(&mut self, cx: &mut Context<Self>) {
        let Some((chapter, offset)) = self
            .go_to_page_target(cx)
            .and_then(|page| self.model.page_place(page))
        else {
            return;
        };
        // The trap of the popover gives the focus back when it closes.
        self.close_go_to_page();
        self.go_to(chapter, offset, cx);
        // The caret of the screen reader goes to the start of the page, also on the right
        // page of a spread: otherwise Orca reads the first line of the left page for the
        // page that the reader asked for.
        self.model.place.a11y_caret = Some((chapter, offset));
    }

    /// The page number of the footer as a button, with the popover above it while it is
    /// open. Without a page count the line stays text.
    pub(super) fn render_page_button(&self, line: String, cx: &mut Context<Self>) -> AnyElement {
        let t = self.theme;
        if self.model.page_total().is_none() {
            return div().flex_none().child(line).into_any_element();
        }
        let open = self.popovers.go_to_page.is_some();
        // The chevron gives the page number the look of a control at rest
        // (`Reader.dc.html`): without it, the page number reads as plain text.
        let button = ui::button("reader-go-to-page", Kind::Ghost)
            .size(Size::Small)
            .label(line)
            .caret_of(11.)
            .tooltip(text!(
                "reader-go-to-page-pages-tip",
                shortcut = crate::keys::label(SHORTCUT)
            ))
            .menu_open(open)
            .build(t)
            .debug_selector(|| "reader-go-to-page".into())
            .text_color(c(t.colors.ink_2))
            .font_weight(gpui::FontWeight::NORMAL)
            .when(open, |b| b.bg(c(t.colors.hover)))
            .on_click(cx.listener(|view, _, window, cx| view.toggle_go_to_page(window, cx)));
        // The text of the button starts at the edge of the line: its padding goes 10 px
        // past it (`margin-left: -10px`). The margin is on the box around the button: on
        // a button in a box that takes the width of its content, taffy gives the box no
        // width, and the percent of the footer moves 50 px to the left.
        div()
            .relative()
            .flex_none()
            .ml(px(-10.))
            .flex()
            .child(button)
            .children(
                self.popovers
                    .go_to_page
                    .as_ref()
                    .map(|input| self.render_go_to_page(t, input.clone(), cx)),
            )
            .into_any_element()
    }

    fn render_go_to_page(
        &self,
        t: &Theme,
        input: gpui::Entity<TextInput>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let total = self.model.page_total().unwrap_or(0);
        let valid = self.go_to_page_target(cx).is_some();
        let go = ui::button("reader-go-to-page-go", Kind::Primary)
            .size(Size::Small)
            .label(text!("reader-go-to-page-go"))
            .disabled(!valid)
            .build(t)
            .on_click(cx.listener(|view, _, _, cx| view.submit_go_to_page(cx)));
        div()
            .debug_selector(|| "reader-go-to-page-popover".into())
            .id("reader-go-to-page-popover")
            .a11y(A11y::labeled(
                Role::Dialog,
                text!("reader-go-to-page-title"),
            ))
            .key_context(ui::MENU_CONTEXT)
            .tab_trap()
            .occlude()
            .absolute()
            // At the left edge of the button, and 50 px over its bottom: at the bottom of
            // the sheet (`.gop` of `ReaderGoToPage.dc.html`).
            .left_0()
            .bottom(px(50.))
            .w(px(260.))
            .p(px(14.))
            .flex()
            .flex_col()
            .rounded(px(10.))
            .bg(c(t.colors.panel))
            .text_color(c(t.colors.ink))
            .shadow(shadows(t.shadow.pop))
            .face(t.text.body.family, 13.5, 400.)
            .child(ui::lbl(t, text!("reader-go-to-page-field"), false).mb(px(6.)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(div().w(px(96.)).tnum().child(input))
                    .child(ui::sm(t).tnum().child(folio::page_range(total)))
                    .child(div().flex_1())
                    .child(go),
            )
    }
}
