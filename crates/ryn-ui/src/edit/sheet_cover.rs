use super::*;

pub(super) fn change_cover(open: bool) -> ui::Button {
    ui::button("change-cover", Kind::Normal)
        .size(Size::Small)
        .label(text!("edit-change-cover"))
        .caret()
        .pressed(open)
        .full_width()
}

pub(super) fn column_width(window: &Window, t: &Theme) -> f32 {
    SIDE.max(change_cover(false).one_line_width(window, t))
}

pub(super) fn frame() -> Div {
    div().w(px(SIDE)).flex_none()
}
