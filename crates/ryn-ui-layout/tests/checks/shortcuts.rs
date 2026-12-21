//! The window "Keyboard shortcuts" of Linux and Windows (`LinuxKeyboardShortcuts.dc.html`):
//! the place of the list that scrolls.

use crate::common;

use common::*;
use gpui::{TestAppContext, VisualTestContext, px, size};
use ryn_api::Appearance;

/// The board gives the list (`.sc-body`) a height of 443 px in the window of 560 px: the
/// list ends 17 px above the bottom of the window, and the rows do not run into its
/// bottom edge. On 2026-12-02 the list of the Linux capture `shortcuts` ran to the
/// bottom edge.
#[test]
fn the_list_ends_above_the_bottom_of_the_window() {
    let cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let handle = cx
        .update(ryn_ui::shortcuts::open)
        .expect("the window opens");
    let mut vcx = VisualTestContext::from_window(handle.into(), &cx);
    vcx.simulate_resize(size(px(480.), px(560.)));
    settle(&mut vcx);
    let list = bounds(&mut vcx, "shortcuts-list");
    assert_eq!(f(list.bottom()), 560. - 17., "{list:?}");
}
