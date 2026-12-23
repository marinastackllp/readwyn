use std::time::Duration;

use gpui::{Div, InteractiveElement, Styled, div, px};

use super::c;
use crate::theme::Theme;

/// Most loads of a local library end before this, so that a fast load never flashes.
pub const SKELETON_DELAY: Duration = Duration::from_millis(300);

pub const SKELETON_RADIUS: f32 = 6.0;

pub fn skeleton(t: &Theme, width: Option<f32>, height: f32) -> Div {
    skeleton_rounded(t, width, height, SKELETON_RADIUS)
}

pub fn skeleton_rounded(t: &Theme, width: Option<f32>, height: f32, radius: f32) -> Div {
    let bar = div()
        .flex_none()
        .h(px(height))
        .rounded(px(radius))
        .bg(c(t.colors.line))
        .a11y_hidden();
    match width {
        Some(width) => bar.w(px(width)),
        None => bar.w_full(),
    }
}
