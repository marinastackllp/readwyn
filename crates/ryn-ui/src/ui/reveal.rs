//! A part of a page that scrolls into view: the page records where it draws the part, and
//! a scroll shows the part. The screen captures show a part under the end of the window
//! with it, when a translation makes the page taller than English (Settings › Reading ›
//! Look up, the ignored findings of Clean up).

use std::cell::Cell;
use std::rc::Rc;

use gpui::{Bounds, IntoElement, Pixels, ScrollHandle, Styled, canvas, point, px};

/// The bounds of a part in a scroll, as the last frame drew it at the scroll offset 0. A
/// clone records into the same cell.
#[derive(Clone, Default)]
pub struct Drawn(Rc<Cell<Option<Bounds<Pixels>>>>);

impl Drawn {
    /// An element over the whole of its parent that records the bounds of the parent in
    /// `scroll`. The parent is `relative()`.
    pub fn recorder(&self, scroll: &ScrollHandle) -> impl IntoElement {
        let drawn = self.0.clone();
        let scroll = scroll.clone();
        canvas(
            move |mut bounds, _, _| {
                bounds.origin.y -= scroll.offset().y;
                drawn.set(Some(bounds));
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// Scrolls `scroll` by the least amount that shows the bottom of the part, with
    /// `margin` px under it, as far as the scroll goes. A part that already shows keeps
    /// the scroll as it is. Returns true if the scroll changed.
    pub fn reveal_in(&self, scroll: &ScrollHandle, margin: f32) -> bool {
        let Some(part) = self.0.get() else {
            return false;
        };
        let offset = scroll.offset();
        let bottom = part.bottom() + offset.y;
        let view = scroll.bounds().bottom();
        if bottom <= view {
            return false;
        }
        let most = scroll.max_offset().height;
        let y = (offset.y - (bottom - view + px(margin))).max(-most);
        if y == offset.y {
            return false;
        }
        scroll.set_offset(point(offset.x, y));
        true
    }
}
