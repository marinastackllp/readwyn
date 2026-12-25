use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::presence::{Change, changed};

const TIMERS: [&str; 3] = ["detect_devices", "server_status", "jobs"];

fn counts(calls: &Arc<Mutex<Vec<&'static str>>>) -> [usize; 3] {
    let calls = calls.lock().unwrap();
    TIMERS.map(|timer| calls.iter().filter(|c| **c == timer).count())
}

fn wait_seconds(vcx: &mut VisualTestContext, seconds: u64) {
    for _ in 0..seconds {
        vcx.executor().advance_clock(Duration::from_secs(1));
        vcx.run_until_parked();
    }
}

fn set_shown(vcx: &mut VisualTestContext, shown: bool) {
    vcx.update(|_, cx| ryn_ui::presence::set_shown(shown, cx));
    vcx.run_until_parked();
}

#[test]
fn the_timers_of_the_window_wait_while_the_app_is_hidden() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let calls = fake.timer_calls.clone();
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    wait_seconds(vcx, 10);
    let shown = counts(&calls);
    for (timer, count) in TIMERS.iter().zip(shown) {
        assert!(count > 0, "{timer} runs while the app shows");
    }
    set_shown(vcx, false);
    wait_seconds(vcx, 3);
    let hidden = counts(&calls);
    wait_seconds(vcx, 60);
    assert_eq!(
        counts(&calls),
        hidden,
        "no timer runs while the app is hidden"
    );
    set_shown(vcx, true);
    assert_eq!(counts(&calls), hidden.map(|count| count + 1));
    wait_seconds(vcx, 10);
    for ((timer, now), before) in TIMERS.iter().zip(counts(&calls)).zip(hidden) {
        assert!(now > before + 1, "{timer} runs at its interval again");
    }
}

fn asked_to_pair() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.server = Some(ServerStatus {
        enabled: true,
        running: true,
        show: Some(ShowRequest {
            id: 1,
            url: "readwyn://server/pair".into(),
            more: Vec::new(),
            at: Timestamp::now(),
        }),
        ..ServerStatus::default()
    });
    fake
}

fn settings_open(vcx: &mut VisualTestContext) -> bool {
    vcx.update(|_, cx| ryn_ui::settings::window(cx).is_some())
}

#[test]
fn a_request_of_the_menu_bar_icon_opens_settings_while_the_window_is_minimized() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(&mut cx, asked_to_pair(), Appearance::default(), 1280., 800.);
    set_shown(vcx, false);
    wait_seconds(vcx, 3);
    assert!(!settings_open(vcx), "no request is read while hidden");
    vcx.update(|_, cx| ryn_ui::presence::activated(cx));
    wait_seconds(vcx, 3);
    assert!(settings_open(vcx), "Settings opens");
}

#[test]
fn a_request_opens_settings_while_the_active_app_has_only_a_minimized_window() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(&mut cx, asked_to_pair(), Appearance::default(), 1280., 800.);
    set_shown(vcx, false);
    vcx.update(|_, cx| changed(Change::Request, cx));
    wait_seconds(vcx, 3);
    assert!(settings_open(vcx), "Settings opens without an activation");
}

#[test]
fn the_timers_wait_again_after_the_app_is_active_with_a_minimized_window() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let calls = fake.timer_calls.clone();
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    set_shown(vcx, false);
    vcx.update(|_, cx| ryn_ui::presence::activated(cx));
    wait_seconds(vcx, 20);
    let before = counts(&calls);
    wait_seconds(vcx, 60);
    assert_eq!(counts(&calls), before, "no timer runs");
    vcx.update(|_, cx| ryn_ui::presence::activated(cx));
    set_shown(vcx, true);
    wait_seconds(vcx, 60);
    assert!(counts(&calls)[1] > before[1] + 10, "a shown window goes on");
}
