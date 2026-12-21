//! The timers of the library window wait while the app is hidden (`ryn_ui::presence`): the
//! check for devices, the check of the server, and the watch of the jobs. When the app
//! shows again, each runs at once.

use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;

/// The call of each timer to the backend (`Fake::timer_calls`).
const TIMERS: [&str; 3] = ["detect_devices", "server_status", "jobs"];

/// The calls of each timer so far.
fn counts(calls: &Arc<Mutex<Vec<&'static str>>>) -> [usize; 3] {
    let calls = calls.lock().unwrap();
    TIMERS.map(|timer| calls.iter().filter(|c| **c == timer).count())
}

/// Lets `seconds` of time pass, one second at a time.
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
    // A run that started before the app hid ends.
    wait_seconds(vcx, 3);
    let hidden = counts(&calls);
    wait_seconds(vcx, 60);
    assert_eq!(
        counts(&calls),
        hidden,
        "no timer runs while the app is hidden"
    );
    // The app shows again: each timer runs at once, before any time passes.
    set_shown(vcx, true);
    assert_eq!(counts(&calls), hidden.map(|count| count + 1));
    wait_seconds(vcx, 10);
    for ((timer, now), before) in TIMERS.iter().zip(counts(&calls)).zip(hidden) {
        assert!(now > before + 1, "{timer} runs at its interval again");
    }
}
