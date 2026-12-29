use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::{Appearance, LargerText};
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

fn height_of(view: &Entity<SettingsWindow>, vcx: &mut VisualTestContext, tab: Tab) -> f32 {
    view.update_in(vcx, |v, window, cx| v.show_tab(tab, window, cx));
    settle(vcx);
    vcx.update(|window, _| f(window.bounds().size.height))
}

#[test]
fn settings_asks_for_the_height_of_its_tab_and_for_80_percent_of_the_screen_at_most() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, two_books(), Tab::Services);
    let screen = vcx.update(|window, cx| f(window.display(cx).unwrap().bounds().size.height));

    let short = height_of(&view, vcx, Tab::Services);
    assert!((100. ..screen * 0.5).contains(&short), "{short}");
    assert_eq!(height_of(&view, vcx, Tab::Reading), screen * 0.8);
    assert_eq!(height_of(&view, vcx, Tab::Services), short);

    let mut large = Appearance::default();
    large.accessibility.larger_text = LargerText::Percent200;
    vcx.update(|_, cx| ryn_ui::theme::apply(large, cx));
    let larger = height_of(&view, vcx, Tab::Services);
    assert!(larger > short * 1.8, "{short} at 100 %, {larger} at 200 %");
}
