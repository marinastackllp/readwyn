use crate::common;

use std::sync::{Arc, Mutex};

use common::*;
use gpui::accesskit::{Live, NodeId, Role};
use gpui::{Entity, TestAppContext, VisualTestContext, WindowHandle, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::notices::Setting;
use ryn_view::settings::state::Tab;

const NOT_SAVED: &str = "The setting was not saved. The disk is full.";

type Settings = Entity<SettingsWindow>;

fn refusing() -> (Fake, Arc<Mutex<bool>>) {
    let fake = Fake::new(Vec::new());
    let fails = fake.saves_fail.clone();
    *fails.lock().unwrap() = true;
    (fake, fails)
}

fn choose_larger_covers(view: &Settings, vcx: &mut VisualTestContext) {
    view.update(vcx, |v, cx| {
        let larger = Appearance {
            larger_covers: true,
            ..Appearance::default()
        };
        v.set_appearance(larger, cx);
    });
    settle(vcx);
}

fn choose_wide_margins(view: &Settings, vcx: &mut VisualTestContext) {
    view.update(vcx, |v, cx| {
        let wide = ReaderSettings {
            margins: ReaderMargins::Wide,
            ..v.state.reader
        };
        v.set_reader(wide, cx);
    });
    settle(vcx);
}

fn refuse(view: &Settings, vcx: &mut VisualTestContext, failures: &[&str]) {
    view.update(vcx, |v, cx| {
        for failure in failures {
            let tried = v
                .state
                .notices
                .begin(Setting::Voice(failure).of_this_computer());
            tried.refused(failure);
        }
        cx.notify();
    });
    settle(vcx);
}

fn alerts(vcx: &mut VisualTestContext) -> Vec<(NodeId, String, Option<Live>)> {
    let nodes = tree(vcx);
    let alerts = nodes.iter().filter(|(_, n)| n.role() == Role::Alert);
    alerts
        .map(|(id, n)| (*id, name(&nodes, n), n.live()))
        .collect()
}

fn words(vcx: &mut VisualTestContext) -> Vec<String> {
    alerts(vcx).into_iter().map(|(_, words, _)| words).collect()
}

#[test]
fn a_failure_stays_at_another_setting_and_another_tab_until_the_same_setting_is_saved() {
    let mut cx = TestAppContext::single();
    let (fake, fails) = refusing();
    let stored = fake.stored_changes.clone();
    let (view, vcx) = open_settings(&mut cx, fake, Tab::Reading);
    choose_wide_margins(&view, vcx);
    assert_eq!(words(vcx), [NOT_SAVED]);

    *fails.lock().unwrap() = false;
    choose_larger_covers(&view, vcx);
    assert_eq!(
        stored.lock().unwrap().len(),
        1,
        "the other setting is saved"
    );
    assert_eq!(words(vcx), [NOT_SAVED], "another setting");
    view.update_in(vcx, |v, window, cx| v.show_tab(Tab::Language, window, cx));
    settle(vcx);
    assert_eq!(words(vcx), [NOT_SAVED], "another tab");

    choose_wide_margins(&view, vcx);
    assert_eq!(words(vcx), [""; 0], "the same setting");
}

fn open_again(vcx: &mut VisualTestContext) -> WindowHandle<SettingsWindow> {
    let settings = vcx.update(|_, cx| ryn_ui::settings::open(Some(Tab::Appearance), cx));
    settle(vcx);
    settings.expect("the Settings window opens")
}

fn shown_in(settings: WindowHandle<SettingsWindow>, vcx: &VisualTestContext) -> Vec<String> {
    let mut vcx = VisualTestContext::from_window(settings.into(), vcx);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(&mut vcx);
    words(&mut vcx)
}

fn close(settings: WindowHandle<SettingsWindow>, vcx: &mut VisualTestContext) {
    settings
        .update(vcx, |_, window, _| window.remove_window())
        .unwrap();
}

/// `saved_at_the_close`: the user tries the setting again and closes Settings at once.
fn after_a_close(saved_at_the_close: bool) -> Vec<String> {
    let mut cx = TestAppContext::single();
    let (fake, fails) = refusing();
    let (_library, vcx) = open(&mut cx, fake, Appearance::default(), WIDTH, HEIGHT);
    let settings = open_again(vcx);
    choose_larger_covers(&settings.entity(vcx).unwrap(), vcx);
    assert_eq!(shown_in(settings, vcx), [NOT_SAVED]);
    if saved_at_the_close {
        *fails.lock().unwrap() = false;
        settings
            .update(vcx, |v, _, cx| {
                let now = ryn_ui::theme::appearance(cx);
                v.set_appearance(now, cx);
            })
            .unwrap();
    }
    close(settings, vcx);
    settle(vcx);
    let again = open_again(vcx);
    shown_in(again, vcx)
}

#[test]
fn a_new_opening_of_settings_shows_the_failure_again() {
    assert_eq!(after_a_close(false), [NOT_SAVED]);
}

#[test]
fn a_store_that_ends_after_the_close_of_settings_ends_the_failure() {
    assert_eq!(after_a_close(true), [""; 0]);
}

fn dismiss_gives_the_focus_back_to_the_control_before_it(vcx: &mut VisualTestContext) {
    let dismiss = Some((Role::Button, "Dismiss".to_owned()));
    let mut before = focused(vcx);
    for _ in 0..80 {
        press(vcx, "tab");
        let now = focused(vcx);
        if now == dismiss {
            break;
        }
        before = now;
    }
    assert_eq!(focused(vcx), dismiss);
    press(vcx, "enter");
    assert_eq!(words(vcx), [""; 0]);
    assert!(before.is_some(), "a control was before it");
    assert_eq!(focused(vcx), before);
}

#[test]
fn dismiss_takes_the_keyboard_and_gives_the_focus_back_to_the_control_before_it() {
    let mut cx = TestAppContext::single();
    let (fake, _) = refusing();
    let (view, vcx) = open_settings(&mut cx, fake, Tab::Appearance);
    vcx.update(|window, _| window.activate_window());
    press(vcx, "tab");
    let control = focused(vcx);
    refuse(&view, vcx, &["The font was not saved."]);
    assert_eq!(focused(vcx), control, "the failure takes no focus");
    dismiss_gives_the_focus_back_to_the_control_before_it(vcx);
}

#[test]
fn a_failure_is_spoken_one_time_and_again_when_it_comes_again() {
    let mut cx = TestAppContext::single();
    let (fake, _) = refusing();
    let (view, vcx) = open_settings(&mut cx, fake, Tab::Appearance);
    let spoken = |vcx: &mut VisualTestContext| {
        let alerts = alerts(vcx);
        let [(id, words, Some(Live::Assertive))] = alerts.as_slice() else {
            panic!("{alerts:?}");
        };
        assert_eq!(words, NOT_SAVED);
        *id
    };
    choose_larger_covers(&view, vcx);
    let first = spoken(vcx);
    view.update(vcx, |_, cx| cx.notify());
    settle(vcx);
    assert_eq!(spoken(vcx), first, "a new frame says nothing");
    choose_larger_covers(&view, vcx);
    assert_ne!(spoken(vcx), first, "a new node is spoken");
}

/// 608 × 320 is Settings with Larger text at 200 % on a screen of 800 px.
#[track_caller]
fn failures_fit_in_the_smallest_settings(language: &str) {
    in_language(language);
    let reason = ryn_text::text!("fault-disk-full");
    let title = "Middlemarch: A Study of Provincial Life";
    let failures = [
        ryn_text::text!("book-rating-not-saved", title = title, reason = reason),
        ryn_text::text!("book-status-not-saved", title = title, reason = reason),
        ryn_text::text!("book-progress-not-saved", title = title, reason = reason),
        ryn_text::text!(
            "book-shelf-on-not-saved",
            title = title,
            shelf = "Victorian novels",
            reason = reason
        ),
    ];
    let failures: Vec<&str> = failures.iter().map(|f| f.as_ref()).collect();
    let mut cx = TestAppContext::single();
    let (fake, _) = refusing();
    let (view, vcx) = open_settings(&mut cx, fake, Tab::Appearance);
    vcx.simulate_resize(size(px(608.), px(320.)));
    for count in [1, 2, 4] {
        refuse(&view, vcx, &failures[..count]);
        let toast = bounds(vcx, "toast");
        assert!(
            f(toast.left()) >= 0. && f(toast.right()) <= 608.,
            "{toast:?}"
        );
        assert!(
            f(toast.top()) >= 0. && f(toast.bottom()) <= 320.,
            "{toast:?}"
        );
        for part in ["toast-text", "toast-dismiss"] {
            let part = bounds(vcx, part);
            assert!(
                part.top() >= toast.top() && part.bottom() <= toast.bottom(),
                "{count}: {part:?} in {toast:?}"
            );
        }
    }
}

#[test]
fn failures_fit_in_the_smallest_settings_in_german() {
    ryn_test_rules::own_process!();
    failures_fit_in_the_smallest_settings("de");
}

#[test]
fn failures_fit_in_the_smallest_settings_in_tamil() {
    ryn_test_rules::own_process!();
    failures_fit_in_the_smallest_settings("ta");
}

#[test]
fn a_failure_over_a_sheet_is_at_the_top_and_its_dismiss_gives_the_focus_back_to_the_sheet() {
    let mut cx = TestAppContext::single();
    let (mut fake, _) = refusing();
    fake.services = vec![ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected: true,
        unreadable: false,
        last_synced: None,
        developer_key: DeveloperKeyState::Configured,
    }];
    let (view, vcx) = open_settings(&mut cx, fake, Tab::Services);
    vcx.update(|window, _| window.activate_window());
    click_on(vcx, "service-key-0");
    refuse(&view, vcx, &["The font was not saved."]);
    let (toast, save) = (bounds(vcx, "toast"), bounds(vcx, "service-key-save"));
    assert_eq!(f(toast.top()), 4.);
    assert!(toast.bottom() <= save.top(), "{toast:?} covers {save:?}");
    dismiss_gives_the_focus_back_to_the_control_before_it(vcx);
}
