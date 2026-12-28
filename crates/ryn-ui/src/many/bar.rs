use ryn_text::text;

use super::sheet::{BAR_BOTTOM, BAR_HEIGHT, BAR_MENU_ABOVE};
use crate::window::Measured;
use crate::window::prelude::*;

pub(crate) const MENU_GAP: f32 = 8.0;
pub(crate) const BOOKS_BOTTOM: f32 = 48.0;

const BAR_LEFT: f32 = 16.0;
const CLEAR_LINE_ROOM: f32 = 15.0;

#[derive(Default)]
pub(crate) struct BarBounds {
    bar: Measured,
    button: Measured,
    clear: Measured,
}

impl BarBounds {
    pub(crate) fn height(&self) -> f32 {
        self.bar
            .get()
            .map_or(BAR_HEIGHT, |bar| f32::from(bar.size.height))
    }

    pub(crate) fn books_bottom(&self) -> f32 {
        BOOKS_BOTTOM.max(BAR_BOTTOM + self.height() + MENU_GAP)
    }

    fn menu_above(&self) -> f32 {
        match (self.bar.get(), self.button.get()) {
            (Some(bar), Some(button)) => MENU_GAP + f32::from(button.top() - bar.top()),
            _ => BAR_MENU_ABOVE,
        }
    }

    pub(crate) fn keeper(&self) -> impl IntoElement {
        keeper(&self.bar)
    }

    /// `None`: the bar has no frame yet.
    fn clear_starts_row(&self) -> Option<bool> {
        let (bar, clear) = (self.bar.get()?, self.clear.get()?);
        Some(f32::from(clear.left() - bar.left()) < BAR_LEFT + 1.0)
    }

    /// The room of the line stays without the line: else "Clear" could fit into the row before, and
    /// the bar would change in each frame.
    pub(crate) fn clear(&self, t: &Theme, button: impl IntoElement) -> Div {
        let first = self.clear_starts_row();
        div()
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .pl(px(CLEAR_LINE_ROOM))
            .child(keeper(&self.clear))
            .when(first == Some(false), |d| d.child(rule(t)))
            .child(
                div()
                    .relative()
                    .when(first == Some(true), |d| d.left(px(-CLEAR_LINE_ROOM)))
                    .child(button),
            )
    }
}

fn keeper(place: &Measured) -> impl IntoElement {
    let place = place.clone();
    gpui::canvas(
        move |bounds, window, _| {
            if place.replace(Some(bounds)) != Some(bounds) {
                window.on_next_frame(|window, _| window.refresh());
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

pub(crate) fn shell(t: &Theme, count: usize, words: String) -> Stateful<Div> {
    ui::menu_list(t, "selection-bar")
        .debug_selector(|| "selection-bar".into())
        .a11y(gpui::A11y::labeled(
            gpui::Role::Toolbar,
            ryn_view::many::bar_spoken(count),
        ))
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .py(px(8.))
        .pl(px(BAR_LEFT))
        .pr(px(8.))
        .rounded(px(12.))
        // Each count is a node of its own, so a screen reader hears it change. The text in it
        // is not live: else it is spoken again.
        .child(
            div()
                .id(("selection-count", count))
                .debug_selector(|| "selection-count".into())
                .a11y(
                    gpui::A11y::new(gpui::Role::Status)
                        .label(words.clone())
                        .live(gpui::Live::Polite),
                )
                .mr(px(10.))
                .tnum()
                .font_weight(FontWeight(600.))
                .min_w_0()
                .child(
                    div()
                        .a11y(gpui::A11y::new(gpui::Role::GenericContainer).live(gpui::Live::Off))
                        .child(words),
                ),
        )
}

fn rule(t: &Theme) -> Div {
    div()
        .debug_selector(|| "selection-rule".into())
        .absolute()
        .left(px(4.))
        .w(px(1.))
        .h(px(20.))
        .bg(c(t.colors.line))
}

pub(crate) fn clear_button(t: &Theme, focus: &FocusHandle) -> Stateful<Div> {
    ui::button("selection-clear", Kind::Ghost)
        .size(Size::Small)
        .label(text!("many-bar-clear"))
        .build(t)
        .debug_selector(|| "selection-clear".into())
        .track_focus(focus)
        .child(ui::kbd(t, text!("many-key-esc")).ml(px(2.)))
}

pub(crate) fn over_books(bar: impl IntoElement) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(BAR_BOTTOM))
        .px(px(24.))
        .flex()
        .justify_center()
        .child(bar)
}

pub(crate) fn bar_key(
    event: &gpui::KeyDownEvent,
    first: &FocusHandle,
    last: &FocusHandle,
    window: &mut Window,
) -> bool {
    match event.keystroke.key.as_str() {
        "left" if !first.is_focused(window) => window.focus_prev(),
        "right" if !last.is_focused(window) => window.focus_next(),
        "left" | "right" => {}
        "home" => window.focus(first),
        "end" => window.focus(last),
        _ => return false,
    }
    window.set_focus_visible(true);
    true
}

impl LibraryWindow {
    pub(crate) fn anchor_over_bar(
        &self,
        button: impl IntoElement,
        menu: Option<AnyElement>,
    ) -> Div {
        let open = menu.is_some();
        let measured = self.many.bar.button.clone();
        self.anchor_above(button, menu, self.many.bar.menu_above())
            .on_children_prepainted(move |bounds, window, _| {
                if !open {
                    return;
                }
                let now = bounds.first().copied();
                if measured.replace(now) != now {
                    window.on_next_frame(|window, _| window.refresh());
                }
            })
    }
}

#[cfg(test)]
#[path = "bar_tests.rs"]
mod tests;
