use gpui::{AnyElement, Div, IntoElement, Styled};

use super::sheet::{BAR_BOTTOM, BAR_HEIGHT, BAR_MENU_ABOVE};
use crate::window::{LibraryWindow, Measured};

pub(crate) const MENU_GAP: f32 = 8.0;
pub(crate) const BOOKS_BOTTOM: f32 = 48.0;

#[derive(Default)]
pub(crate) struct BarBounds {
    bar: Measured,
    button: Measured,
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
        let bar = self.bar.clone();
        gpui::canvas(
            move |bounds, window, _| {
                if bar.replace(Some(bounds)) != Some(bounds) {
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
