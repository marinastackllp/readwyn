//! The bounds of the selection bar in the last frame (`EpubMergeBar.dc.html`,
//! `LibrarySelect.dc.html`). A control that does not fit beside the others (a longer
//! translation) goes to a second row of the bar. The menus of the bar, the room under the
//! books, and the toasts over the bar follow the height of the whole bar.

use gpui::{AnyElement, Div, IntoElement, Styled};

use super::sheet::{BAR_BOTTOM, BAR_HEIGHT, BAR_MENU_ABOVE};
use crate::window::{LibraryWindow, Measured};

/// How far a menu of the bar ends over the top of the whole bar
/// (`.selbar .menu{bottom:calc(100% + 8px)}`).
pub(crate) const MENU_GAP: f32 = 8.0;
/// The room under the books without the bar (`.body`, 48 px).
pub(crate) const BOOKS_BOTTOM: f32 = 48.0;

/// The bounds of the bar and of the button of its open menu in the last frame.
#[derive(Default)]
pub(crate) struct BarBounds {
    bar: Measured,
    button: Measured,
}

impl BarBounds {
    /// The height of the bar: `BAR_HEIGHT`, or more when its controls take two rows.
    pub(crate) fn height(&self) -> f32 {
        self.bar
            .get()
            .map_or(BAR_HEIGHT, |bar| f32::from(bar.size.height))
    }

    /// The room under the books while the bar shows: at the end of the books, the last row
    /// ends `MENU_GAP` over the bar, also over a bar of two rows.
    pub(crate) fn books_bottom(&self) -> f32 {
        BOOKS_BOTTOM.max(BAR_BOTTOM + self.height() + MENU_GAP)
    }

    /// How far over the top of its button a menu of the bar ends: `MENU_GAP` over the top
    /// of the bar. Until a frame measured the button, as a button of the first row.
    fn menu_above(&self) -> f32 {
        match (self.bar.get(), self.button.get()) {
            (Some(bar), Some(button)) => MENU_GAP + f32::from(button.top() - bar.top()),
            _ => BAR_MENU_ABOVE,
        }
    }

    /// An element over the whole bar that keeps its bounds. A new size or place of the bar
    /// draws the window again: the menus, the books, and the toasts follow it.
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
    /// A button of the selection bar with its menu over the bar: the menu ends `MENU_GAP`
    /// over the top of the whole bar, so that a menu of a button of the second row never
    /// covers the first row. A new place of the button places the menu again in the next
    /// frame.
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
