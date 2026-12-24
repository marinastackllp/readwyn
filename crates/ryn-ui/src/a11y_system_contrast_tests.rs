use gpui::TestAppContext;
use ryn_api::{Accessibility, Appearance, Scheme};

use crate::motion::linux::store_contrast;
use crate::theme::{self, Theme};

fn start(cx: &mut TestAppContext, chosen: Option<bool>) -> Appearance {
    let appearance = Appearance {
        scheme: Scheme::Light,
        accessibility: Accessibility {
            stronger_contrast: chosen,
            ..Accessibility::default()
        },
        ..Appearance::default()
    };
    cx.update(|cx| {
        crate::install(cx);
        super::watch(cx);
        theme::apply(appearance, cx);
    });
    cx.run_until_parked();
    appearance
}

fn shows(cx: &mut TestAppContext, appearance: Appearance, strong: bool) -> bool {
    cx.update(|cx| {
        let theme = Theme::of_contrast(false, appearance.accent, strong);
        super::stronger_contrast(cx) == strong && std::ptr::eq(theme::active(cx), theme)
    })
}

#[gpui::test]
fn the_theme_follows_the_contrast_of_the_system_while_the_app_runs(cx: &mut TestAppContext) {
    let appearance = start(cx, None);
    assert!(shows(cx, appearance, false));
    for strong in [true, false] {
        store_contrast(strong);
        cx.run_until_parked();
        assert!(shows(cx, appearance, strong), "the system: {strong}");
    }
}

#[gpui::test]
fn a_chosen_contrast_stays_when_the_system_changes(cx: &mut TestAppContext) {
    let appearance = start(cx, Some(false));
    store_contrast(true);
    cx.run_until_parked();
    assert!(shows(cx, appearance, false));
}
