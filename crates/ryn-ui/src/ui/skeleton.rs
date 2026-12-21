//! The skeleton (`.skel`): a grey bar where content will show once it loads, in `line`
//! with the radius of `.skel` (`design/quire/quire.css`).
//!
//! - A skeleton shows only after [`SKELETON_DELAY`].
//! - A skeleton is hidden from screen readers. The screen says "Loading…" once, in a status
//!   node.
//! - The screens with a skeleton: the book screen while the details of its book load
//!   (`BookLoadingSkeleton.dc.html`). The cover, the title, and the authors do not wait:
//!   they come from the row of the list (`ViewState::opening_row`, `BookLoading.dc.html`).
//! - A capture holds the state before the threshold with
//!   `LibraryWindow::set_skeleton_delay` (the screen `book-loading`).

use std::time::Duration;

use gpui::{Div, InteractiveElement, Styled, div, px};

use super::c;
use crate::theme::Theme;

/// A skeleton shows only if its content takes longer than this. Before that, the place
/// stays empty, so a fast load never flashes. Studies of response times put the limit of an
/// instant reply at about 100 ms and of an unbroken flow at about 1 s; 300 ms lets most
/// loads of a local library end before the skeleton, and shows the skeleton well before the
/// user wonders.
pub const SKELETON_DELAY: Duration = Duration::from_millis(300);

/// The radius of a skeleton (`.skel { border-radius: 6px }`).
pub const SKELETON_RADIUS: f32 = 6.0;

/// A skeleton bar `height` px high: `width` px wide, or as wide as its row with `None`. A
/// screen reader does not hear it: the screen says "Loading…" once, in a status node.
pub fn skeleton(t: &Theme, width: Option<f32>, height: f32) -> Div {
    skeleton_rounded(t, width, height, SKELETON_RADIUS)
}

/// [`skeleton`] with the radius `radius`: a bar that stands for a button or a well has
/// their radius (`BookLoadingSkeleton.dc.html`).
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
