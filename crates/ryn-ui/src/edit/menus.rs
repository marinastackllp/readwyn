use gpui::prelude::*;
use gpui::{A11y, Div, Role, Stateful, Window};

use crate::theme::Theme;
use crate::ui;

const VOICE_MENU: f32 = 320.;
/// The padding of the menu and of an item on both sides, the gap before the check, the check, and
/// the borders.
const VOICE_LINE_ROOM: f32 = 2. * 5. + 2. * 10. + 10. + 14. + 2.;
const VOICE_MENU_MOST: f32 = 560.;

/// A menu without a name takes its first heading as its name, for example "Natural menu".
pub(super) fn named_menu(t: &Theme, id: &'static str, name: &str) -> Stateful<Div> {
    ui::menu(t, id).a11y(A11y::labeled(Role::Menu, name.to_owned()))
}

pub(super) fn voice_menu_width(t: &Theme, window: &Window, lines: [&String; 2]) -> f32 {
    let widest = lines
        .into_iter()
        .map(|line| ui::text_width(window, line, t.text.body.family, 12., 400.))
        .fold(0., f32::max);
    (widest + VOICE_LINE_ROOM)
        .ceil()
        .clamp(VOICE_MENU, VOICE_MENU_MOST)
}
