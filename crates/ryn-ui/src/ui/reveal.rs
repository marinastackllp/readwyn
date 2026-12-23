use std::cell::Cell;
use std::rc::Rc;

use gpui::{Bounds, IntoElement, Pixels, ScrollHandle, Styled, canvas, point, px};

#[derive(Clone, Default)]
pub struct Drawn(Rc<Cell<Option<Bounds<Pixels>>>>);

impl Drawn {
    /// The parent is `relative()`.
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
