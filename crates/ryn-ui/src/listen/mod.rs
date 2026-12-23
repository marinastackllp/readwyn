use gpui::{Div, ElementId, Stateful, div, prelude::*, px};

use crate::assets::{Icon, icon};
use crate::theme::Theme;
use crate::ui::c;

pub(crate) mod audiobook;
pub mod picker;

pub(crate) fn sample_button(t: &Theme, id: impl Into<ElementId>, playing: bool) -> Stateful<Div> {
    let color = if playing {
        c(t.colors.accent_ink)
    } else {
        c(t.colors.icon)
    };
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded(px(7.))
        .cursor_pointer()
        .when(playing, |d| d.bg(c(t.colors.accent_wash)))
        .hover(|s| s.bg(c(t.colors.hover)))
        .child(icon(
            if playing { Icon::Pause } else { Icon::Play },
            12.,
            color,
        ))
}
