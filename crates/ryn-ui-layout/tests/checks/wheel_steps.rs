use crate::common;

use std::time::Duration;

use common::*;
use gpui::{
    Modifiers, ScrollDelta, ScrollWheelEvent, TestAppContext, TouchPhase, VisualTestContext, point,
};

#[test]
fn a_notch_of_the_mouse_wheel_moves_the_library_in_steps_and_not_at_once() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = open_with(&mut cx, Fake::new(numbered_books(200)));
    let place =
        |vcx: &mut VisualTestContext| f(vcx.debug_bounds("tile 1").expect("the first book").top());
    let start = place(vcx);
    let position = bounds(vcx, "tile 1").center();
    vcx.simulate_event(ScrollWheelEvent {
        position,
        delta: ScrollDelta::Lines(point(0., -3.)),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
    });
    settle(vcx);
    assert_eq!(place(vcx), start, "the notch moved the list at once");

    let mut places = vec![start];
    for _ in 0..20 {
        vcx.executor().advance_clock(Duration::from_millis(32));
        vcx.simulate_next_frame();
        settle(vcx);
        places.push(place(vcx));
    }
    let steps: Vec<f32> = places.windows(2).map(|p| p[0] - p[1]).collect();
    let moving = steps.iter().take_while(|step| **step > 0.).count();
    assert!(moving >= 3, "{places:?}");
    assert!(steps[moving..].iter().all(|step| *step == 0.), "{places:?}");
    assert!(
        (places[0] - places[20] - 60.).abs() < 0.1,
        "a notch of three lines of 20 px: {places:?}"
    );
}
