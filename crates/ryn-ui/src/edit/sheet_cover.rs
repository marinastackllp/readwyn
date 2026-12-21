//! The cover column of the edit sheet (`EditDetails.dc.html`): the cover, its lines, and
//! "Change cover". The column is `SIDE` wide, or wider if "Change cover" needs more room
//! for its label on one line (a longer translation). The cover stays at its left.

use super::*;

/// "Change cover", whose menu is `open`.
pub(super) fn change_cover(open: bool) -> ui::Button {
    ui::button("change-cover", Kind::Normal)
        .size(Size::Small)
        .label(text!("edit-change-cover"))
        .caret()
        .pressed(open)
        .full_width()
}

/// The width of the cover column: `SIDE`, or the width of "Change cover" with its label
/// on one line.
pub(super) fn column_width(window: &Window, t: &Theme) -> f32 {
    SIDE.max(change_cover(false).one_line_width(window, t))
}

/// The box of the cover, `SIDE` wide in a wider column: the ring of a new cover goes
/// around the cover, not around the column.
pub(super) fn frame() -> Div {
    div().w(px(SIDE)).flex_none()
}
