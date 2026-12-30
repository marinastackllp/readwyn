use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::{Appearance, DeviceInfo, DeviceOptions};
use ryn_view::settings::state::Tab;
use ryn_view::state::Screen;

#[test]
fn a_choice_of_settings_shows_at_once_in_the_open_library() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_two_books(&mut cx);
    let width = |vcx: &mut VisualTestContext| f(bounds(vcx, "tile 1").size.width);
    let before = width(vcx);
    let settings = vcx
        .update(|_, cx| ryn_ui::settings::open(Some(Tab::Appearance), cx))
        .expect("the Settings window opens");
    let larger = Appearance {
        larger_covers: true,
        ..Appearance::default()
    };
    settings
        .update(vcx, |v, _, cx| v.set_appearance(larger, cx))
        .unwrap();
    settle(vcx);
    let after = width(vcx);
    assert!(after > before, "{before} px, then {after} px");
}

#[test]
fn a_new_name_of_an_e_reader_shows_in_the_library_and_in_the_open_settings() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_devices(&mut cx, Devices::new(vec![kobo_with_id()]));
    update(&view, vcx, |v, _, cx| v.go(Screen::Sync, cx));
    let settings = vcx
        .update(|_, cx| ryn_ui::settings::open(Some(Tab::Ereaders), cx))
        .expect("the Settings window opens");
    let settings_cx = &mut VisualTestContext::from_window(settings.into(), vcx);
    settings_cx.update(|window, _| window.set_a11y_forced(true));
    settle(settings_cx);
    let names = |vcx: &mut VisualTestContext| {
        settle(vcx);
        let in_library = view.read_with(vcx, |v, _| v.state.sync.known[0].name.clone());
        let in_settings = settings.read_with(vcx, |v, _| v.state.ereaders[0].name.clone());
        (
            in_library,
            in_settings.expect("the Settings window is open"),
        )
    };

    press_button(settings_cx, "Rename ");
    press(settings_cx, "secondary-a");
    settings_cx.simulate_input("Bedside Kobo");
    press(settings_cx, "enter");
    let bedside = "Bedside Kobo".to_owned();
    assert_eq!(names(vcx), (bedside.clone(), bedside));

    update(&view, vcx, |v, window, cx| {
        v.start_device_rename(window, cx)
    });
    vcx.simulate_input("Reading Kobo");
    update(&view, vcx, |v, window, cx| v.save_device_name(window, cx));
    let reading = "Reading Kobo".to_owned();
    assert_eq!(names(vcx), (reading.clone(), reading));
}

#[test]
fn a_default_option_of_the_sync_page_stays_after_the_next_choice_in_settings() {
    let mut cx = TestAppContext::single();
    let mut fake = kobo_counts_fake();
    fake.devices = vec![DeviceInfo {
        key: None,
        ..kobo()
    }];
    let stored = fake.stored_device_options.clone();
    let (view, vcx) = open_sync(&mut cx, fake);
    let settings = vcx
        .update(|_, cx| ryn_ui::settings::open(Some(Tab::Ereaders), cx))
        .expect("the Settings window opens");
    let settings_cx = &mut VisualTestContext::from_window(settings.into(), vcx);
    settings_cx.update(|window, _| window.set_a11y_forced(true));
    settle(settings_cx);
    let shown = settings
        .read_with(vcx, |v, _| v.state.device_options)
        .unwrap();

    update(&view, vcx, |v, _, cx| v.toggle_skip_finished(cx));
    let merge = "Merge highlights, notes and words";
    let nodes = tree(settings_cx);
    let (merge, _) = find_with_id(&nodes, Role::CheckBox, merge).expect(merge);
    a11y_press(settings_cx, merge);
    let expected = DeviceOptions {
        skip_finished_when_reopened: !shown.skip_finished_when_reopened,
        merge: !shown.merge,
        ..shown
    };
    assert_eq!(*stored.lock().unwrap(), Some(expected));
}
