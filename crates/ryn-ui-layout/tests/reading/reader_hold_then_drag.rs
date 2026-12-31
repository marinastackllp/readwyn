use crate::common;
use crate::common::speech_of_a_word::with_two_readings;

use common::*;
use gpui::{Modifiers, MouseButton, TestAppContext, point, px};
use ryn_ui::reader::{HOLD, ReaderView};

#[test]
fn a_drag_after_a_hold_closes_look_up_and_selects() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short_with_highlights(&mut cx, with_two_readings(), Vec::new());
    let shows = |r: &ReaderView| {
        let marks = &r.model.marks;
        (marks.lookup.is_some(), marks.selection.is_some())
    };
    let on_a_word = read_reader(&view, vcx, |r| {
        let (left, top) = r.text_origin(1280., 0).expect("the page");
        point(px(left + 80.), px(top + 10.))
    });

    vcx.simulate_mouse_down(on_a_word, MouseButton::Left, Modifiers::none());
    settle(vcx);
    assert_eq!(read_reader(&view, vcx, shows), (false, false));
    vcx.executor().advance_clock(HOLD);
    settle(vcx);
    assert!(read_reader(&view, vcx, shows).0, "a hold looks up the word");

    let to = on_a_word + point(px(120.), px(0.));
    vcx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    settle(vcx);
    assert_eq!(read_reader(&view, vcx, shows), (false, true));
    vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(vcx);
    assert_eq!(read_reader(&view, vcx, shows), (false, true));
}
