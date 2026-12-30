use gpui::prelude::FluentBuilder;
use gpui::{
    A11y, AnyElement, AppContext, Context, Div, Focusable, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Role, Stateful, StatefulInteractiveElement, Styled, Window, div,
    px,
};
use ryn_text::text;
use ryn_view::reader::folio;

use super::ReaderView;
use super::desk::OwnCard;
use crate::input::{InputEvent, TextInput};
use crate::theme::shadows;
use crate::ui::{self, Kind, Size, TextStyled, c};

pub(super) const SHORTCUT: &str = "⌥⌘G";

impl ReaderView {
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

    pub fn go_to_page_open(&self) -> bool {
        self.popovers.go_to_page.is_some()
    }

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

    fn go_to_page_target(&self, cx: &gpui::App) -> Option<usize> {
        let input = self.popovers.go_to_page.as_ref()?;
        folio::page_entry(&input.read(cx).text(), self.model.page_total()?)
    }

    fn submit_go_to_page(&mut self, cx: &mut Context<Self>) {
        let Some((chapter, offset)) = self
            .go_to_page_target(cx)
            .and_then(|page| self.model.page_place(page))
        else {
            return;
        };
        self.close_go_to_page();
        self.go_to(chapter, offset, cx);
        // Without this, Orca reads the first line of the left page also for a right page of a
        // spread.
        self.model.place.a11y_caret = Some((chapter, offset));
    }

    pub(super) fn render_page_button(&self, line: String, cx: &mut Context<Self>) -> AnyElement {
        let t = self.theme;
        if self.model.page_total().is_none() {
            return div().flex_none().child(line).into_any_element();
        }
        let open = self.popovers.go_to_page.is_some();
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
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, _, _, _| view.pointer.own_card = Some(OwnCard::GoToPage)),
            )
            .on_click(cx.listener(|view, _, window, cx| view.toggle_go_to_page(window, cx)));
        // The margin is on the box, not on the button: there, taffy gives the box no width, and the
        // percent of the footer moves 50 px to the left.
        div()
            .relative()
            .flex_none()
            .ml(px(-10.))
            .flex()
            .child(button)
            .children(self.render_go_to_page(cx).map(|popover| popover.left_0()))
            .into_any_element()
    }

    /// The popover is where it is at the page button, which starts 10 px before the line.
    pub(super) fn render_back_with_go_to_page(
        &self,
        label: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let popover = self.render_go_to_page(cx);
        self.render_back(label, cx)
            .relative()
            .children(popover.map(|popover| popover.left(px(-10.))))
            .into_any_element()
    }

    fn render_go_to_page(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let t = self.theme;
        let input = self.popovers.go_to_page.clone()?;
        let total = self.model.page_total()?;
        let valid = self.go_to_page_target(cx).is_some();
        let go = ui::button("reader-go-to-page-go", Kind::Primary)
            .size(Size::Small)
            .label(text!("reader-go-to-page-go"))
            .disabled(!valid)
            .build(t)
            .on_click(cx.listener(|view, _, _, cx| view.submit_go_to_page(cx)));
        let popover = div()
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
            );
        Some(popover)
    }
}
