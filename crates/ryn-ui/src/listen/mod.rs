//! The GPUI parts of listening that are not in a screen of their own: the audiobook of
//! the book screen. The player of the reader is in `crate::reader::listen`, and the Speak
//! section of Settings is in `crate::settings::speak`. The state and the actions are in
//! `ryn_view::listen` (`docs/reading/listening.md`).

use gpui::{Div, ElementId, Stateful, div, prelude::*, px};

use crate::assets::{Icon, icon};
use crate::theme::Theme;
use crate::ui::c;

pub(crate) mod audiobook;
pub mod picker;

/// The square play button of the sample of a voice (`.btn-sm.btn-plain.btn-ic`), in the rows
/// of Settings › Reading › Listen and of the sheet "Create audiobook". `playing`: the sample
/// plays, and a click stops it. A site adds the name and the click. The voice picker has a
/// round button (`SettingsSpeakPicker.dc.html`).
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
