use super::*;
use gpui::{AbsoluteLength, Length};

fn at(value: f32) -> Option<Length> {
    Some(px(value).into())
}

fn length(value: f32) -> Option<AbsoluteLength> {
    Some(px(value).into())
}

#[test]
fn the_ring_of_a_new_tile_is_a_gap_in_the_window_colour_and_a_round_accent_ring() {
    let t = Theme::default_theme();
    let [mut gap, mut ring] = cover_rings(t, t.colors.accent);

    let gap = gap.style();
    assert_eq!(gap.inset.top, at(-2.));
    assert_eq!(gap.inset.left, at(-2.));
    assert_eq!(gap.inset.right, at(-2.));
    assert_eq!(gap.inset.bottom, at(-2.));
    assert_eq!(gap.border_widths.top, length(2.));
    assert_eq!(gap.corner_radii.top_left, length(t.shape.cover + 2.));
    assert_eq!(gap.border_color, Some(c(t.colors.win)));

    let ring = ring.style();
    assert_eq!(ring.inset.top, at(-4.));
    assert_eq!(ring.inset.right, at(-4.));
    assert_eq!(ring.border_widths.bottom, length(2.));
    assert_eq!(ring.corner_radii.bottom_right, length(t.shape.cover + 4.));
    assert_eq!(ring.border_color, Some(c(t.colors.accent)));
}

#[test]
fn the_ring_of_a_hovered_tile_is_in_the_line_colour_of_the_controls() {
    let t = Theme::default_theme();
    let [mut gap, mut ring] = cover_rings(t, t.colors.ctrl_line);
    assert_eq!(gap.style().border_color, Some(c(t.colors.win)));
    assert_eq!(ring.style().border_color, Some(c(t.colors.ctrl_line)));
}
