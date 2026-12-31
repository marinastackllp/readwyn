use super::*;
use gpui::{Modifiers, VisualTestContext, point, px};

pub fn click_on_figure(vcx: &mut VisualTestContext, figure: &'static str) {
    let area = bounds(vcx, figure);
    let at = area.origin + point(px(12.), area.size.height / 2.);
    vcx.simulate_click(at, Modifiers::none());
    settle(vcx);
}
