//! The menus of the fields of the edit sheet: their names and their widths.

use gpui::prelude::*;
use gpui::{A11y, Div, Role, Stateful, Window};

use crate::theme::Theme;
use crate::ui;

/// The width of the Voice menu on `EditDetailsVoice.dc.html`.
const VOICE_MENU: f32 = 320.;
/// The room around the second line of an item of the Voice menu: the padding of the menu
/// (5 px), the padding of an item (10 px), the gap before the check (10 px), the check
/// (14 px), and the borders of the menu, on both sides.
const VOICE_LINE_ROOM: f32 = 2. * 5. + 2. * 10. + 10. + 14. + 2.;
/// The widest Voice menu: the field under it is about 590 px wide.
const VOICE_MENU_MOST: f32 = 560.;

/// A menu of the sheet, named for a screen reader by the field or the button that opens it:
/// "Voice", "Change cover". A menu without a name takes its first heading as its name
/// ("Natural menu", "Fetch a cover menu"), which says a part of the menu, not what it
/// chooses (`docs/ui/accessibility.md`, "The robots").
pub(super) fn named_menu(t: &Theme, id: &'static str, name: &str) -> Stateful<Div> {
    ui::menu(t, id).a11y(A11y::labeled(Role::Menu, name.to_owned()))
}

/// The width of the Voice menu: the width of its board, or the width of its widest second
/// line (`.mi .sub`, 12 px) if that is wider. A translation of the line of the voice of the
/// system ("Only for looked-up words · English (UK)") is longer than the English, and the
/// line keeps its end, the language of the voice.
pub(super) fn voice_menu_width(t: &Theme, window: &Window, lines: [&String; 2]) -> f32 {
    let widest = lines
        .into_iter()
        .map(|line| ui::text_width(window, line, t.text.body.family, 12., 400.))
        .fold(0., f32::max);
    (widest + VOICE_LINE_ROOM)
        .ceil()
        .clamp(VOICE_MENU, VOICE_MENU_MOST)
}
