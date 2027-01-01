use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext, WindowHandle};
use ryn_api::{DeviceInfo, DeviceOptions};
use ryn_ui::LibraryWindow;
use ryn_ui::settings::SettingsWindow;
use ryn_ui::shared::store_orders;
use ryn_view::settings::state::Tab;

const MERGE: &str = "Merge highlights, notes and words";

pub(crate) fn kobo_before_its_first_sync() -> Fake {
    let mut fake = kobo_counts_fake();
    fake.devices = vec![DeviceInfo {
        key: None,
        ..kobo()
    }];
    fake
}

pub(crate) fn settings_beside(vcx: &mut VisualTestContext) -> WindowHandle<SettingsWindow> {
    let settings = vcx
        .update(|_, cx| ryn_ui::settings::open(Some(Tab::Ereaders), cx))
        .expect("the Settings window opens");
    let settings_cx = &mut VisualTestContext::from_window(settings.into(), vcx);
    settings_cx.update(|window, _| window.set_a11y_forced(true));
    settle(settings_cx);
    settings
}

pub(crate) fn press_merge_in(settings: &WindowHandle<SettingsWindow>, vcx: &VisualTestContext) {
    let settings_cx = &mut VisualTestContext::from_window((*settings).into(), vcx);
    let nodes = tree(settings_cx);
    let (merge, _) = find_with_id(&nodes, Role::CheckBox, MERGE).expect(MERGE);
    a11y_click(settings_cx, merge);
}

pub(crate) fn shown_in(
    view: &Entity<LibraryWindow>,
    settings: &WindowHandle<SettingsWindow>,
    vcx: &VisualTestContext,
) -> [Option<DeviceOptions>; 2] {
    let in_settings = settings.read_with(vcx, |v, _| v.state.device_options);
    let in_library = view.read_with(vcx, |v, _| v.state.sync.shown_options());
    [in_library, in_settings.ok()]
}

fn press_on_the_sync_page(vcx: &mut VisualTestContext, title: &str) {
    let nodes = tree(vcx);
    let (switch, _) = find_with_id(&nodes, Role::Switch, title).expect(title);
    a11y_click(vcx, switch);
    // A press on a switch out of sight waits for the frame that scrolls to it.
    vcx.simulate_next_frame();
}

type Press = fn(&mut VisualTestContext, &WindowHandle<SettingsWindow>);

/// The second press comes before the store of the first one begins.
fn two_quick_choices_stay(cx: &mut TestAppContext, first: Press, second: Press) {
    let fake = kobo_before_its_first_sync();
    let stored = fake.stored_device_options.clone();
    let (view, vcx) = open_sync(cx, fake);
    let settings = settings_beside(vcx);
    let [Some(before), _] = shown_in(&view, &settings, vcx) else {
        panic!("the options show");
    };
    first(vcx, &settings);
    second(vcx, &settings);
    let expected = DeviceOptions {
        skip_finished_when_reopened: !before.skip_finished_when_reopened,
        merge: !before.merge,
        ..before
    };
    assert_eq!(*stored.lock().unwrap(), None, "no store began");
    assert_eq!(shown_in(&view, &settings, vcx), [Some(expected); 2]);
    settle(vcx);
    assert_eq!(*stored.lock().unwrap(), Some(expected));
    assert_eq!(shown_in(&view, &settings, vcx), [Some(expected); 2]);
}

const KEEP_FINISHED_ON_THE_SYNC_PAGE: Press =
    |vcx, _| press_on_the_sync_page(vcx, "Keep finished books");
const MERGE_ON_THE_SYNC_PAGE: Press = |vcx, _| press_on_the_sync_page(vcx, "Merge");
const MERGE_IN_SETTINGS: Press = |vcx, settings| press_merge_in(settings, vcx);

#[gpui::test]
fn two_quick_choices_on_the_sync_page_stay(cx: &mut TestAppContext) {
    two_quick_choices_stay(cx, KEEP_FINISHED_ON_THE_SYNC_PAGE, MERGE_ON_THE_SYNC_PAGE);
}

#[gpui::test]
fn a_choice_on_the_sync_page_stays_with_the_next_one_in_settings(cx: &mut TestAppContext) {
    two_quick_choices_stay(cx, KEEP_FINISHED_ON_THE_SYNC_PAGE, MERGE_IN_SETTINGS);
}

#[gpui::test]
fn a_choice_in_settings_stays_with_the_next_one_on_the_sync_page(cx: &mut TestAppContext) {
    two_quick_choices_stay(cx, MERGE_IN_SETTINGS, KEEP_FINISHED_ON_THE_SYNC_PAGE);
}

#[gpui::test]
fn two_quick_choices_for_one_e_reader_stay(cx: &mut TestAppContext) {
    let fake = kobo_counts_fake();
    let stored = fake.stored_device_options.clone();
    let (view, vcx) = open_sync(cx, fake);
    let before = view.read_with(vcx, |v, _| v.state.sync.shown_options());
    press_on_the_sync_page(vcx, "Keep finished books");
    press_on_the_sync_page(vcx, "Merge");
    settle(vcx);
    let expected = before.map(|before| DeviceOptions {
        skip_finished_when_reopened: !before.skip_finished_when_reopened,
        merge: !before.merge,
        ..before
    });
    assert_eq!(*stored.lock().unwrap(), expected);
    let shown = view.read_with(vcx, |v, _| v.state.sync.shown_options());
    assert_eq!(shown, expected);
}

/// The store of the first choice failed, and its reply comes after the second choice.
#[gpui::test]
fn a_failed_choice_that_the_next_one_stores_shows_no_message(cx: &mut TestAppContext) {
    let fake = kobo_before_its_first_sync();
    let (stored, fails) = (fake.stored_device_options.clone(), fake.saves_fail.clone());
    let (view, vcx) = open_sync(cx, fake);
    let defaults = vcx.update(|_, cx| store_orders(cx).device_options.defaults.clone());
    *fails.lock().unwrap() = true;
    press_on_the_sync_page(vcx, "Keep finished books");
    while !defaults.last_store_failed() {
        assert!(vcx.executor().tick(), "the store runs");
    }
    *fails.lock().unwrap() = false;
    press_on_the_sync_page(vcx, "Merge");
    let chosen = view.read_with(vcx, |v, _| v.state.sync.shown_options());
    settle(vcx);
    assert_eq!(*stored.lock().unwrap(), chosen);
    let said = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    assert_eq!(said, None);
}

#[gpui::test]
fn after_a_failed_store_each_window_shows_the_stored_options(cx: &mut TestAppContext) {
    let fake = kobo_before_its_first_sync();
    let fails = fake.saves_fail.clone();
    let (view, vcx) = open_sync(cx, fake);
    let settings = settings_beside(vcx);
    let before = shown_in(&view, &settings, vcx);
    *fails.lock().unwrap() = true;
    press_on_the_sync_page(vcx, "Keep finished books");
    assert_ne!(shown_in(&view, &settings, vcx), before);
    settle(vcx);
    let said = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    assert_eq!(
        said.as_deref(),
        Some("The setting was not saved. The disk is full.")
    );
    assert_eq!(shown_in(&view, &settings, vcx), before);
}

fn message(view: &Entity<LibraryWindow>, vcx: &VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| v.state.notices.message.clone())
}

/// The e-reader of the second fake has its own options.
fn another_option_ends_no_failure(quick: bool) {
    for fake in [kobo_before_its_first_sync(), kobo_counts_fake()] {
        let mut cx = TestAppContext::single();
        let fails = fake.saves_fail.clone();
        let (view, vcx) = open_sync(&mut cx, fake);
        let refused = Some("The setting was not saved. The disk is full.");
        *fails.lock().unwrap() = true;
        press_on_the_sync_page(vcx, "Merge");
        if quick {
            press_on_the_sync_page(vcx, "Keep finished books");
        }
        settle(vcx);
        assert_eq!(message(&view, vcx).as_deref(), refused);
        *fails.lock().unwrap() = false;
        press_on_the_sync_page(vcx, "Keep finished books");
        settle(vcx);
        assert_eq!(message(&view, vcx).as_deref(), refused);
        press_on_the_sync_page(vcx, "Merge");
        settle(vcx);
        assert_eq!(message(&view, vcx), None);
    }
}

#[test]
fn another_option_of_an_e_reader_ends_no_failure() {
    another_option_ends_no_failure(false);
}

/// The library refuses both with one store.
#[test]
fn another_option_ends_no_failure_of_an_option_that_was_chosen_with_it() {
    another_option_ends_no_failure(true);
}
