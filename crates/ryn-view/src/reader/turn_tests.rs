use super::ScrollPhase::{Ended, Moved, Started};
use super::*;
use std::time::Duration;

const W: f32 = 800.0;

#[test]
fn easing_starts_and_ends_slowly() {
    assert_eq!(ease(0.0), 0.0);
    assert_eq!(ease(1.0), 1.0);
    assert_eq!(ease(0.5), 0.5);
    assert!(ease(0.1) < 0.1 && ease(0.9) > 0.9);
}

#[test]
fn slide_moves_both_spreads_together() {
    let f = frame(PageTurn::Slide, Direction::Forward, 0.25, W);
    assert_eq!((f.from.x, f.to.x), (-200.0, 600.0));
    let b = frame(PageTurn::Slide, Direction::Backward, 0.25, W);
    assert_eq!((b.from.x, b.to.x), (200.0, -600.0));
    let end = frame(PageTurn::Slide, Direction::Forward, 1.0, W);
    assert_eq!(end.to.x, 0.0);
}

#[test]
fn cover_slides_one_spread_over_the_other() {
    let f = frame(PageTurn::Cover, Direction::Forward, 0.5, W);
    assert_eq!((f.from.x, f.to.x, f.from_on_top), (0.0, 400.0, false));
    assert_eq!(f.edge, Some(400.0));
    let b = frame(PageTurn::Cover, Direction::Backward, 0.5, W);
    assert_eq!((b.from.x, b.to.x, b.from_on_top), (400.0, 0.0, true));
}

#[test]
fn fade_crosses_the_opacities() {
    let f = frame(PageTurn::Fade, Direction::Forward, 0.3, W);
    assert!((f.from.opacity - 0.7).abs() < 1e-6 && (f.to.opacity - 0.3).abs() < 1e-6);
    assert_eq!((f.from.x, f.to.x), (0.0, 0.0));
}

#[test]
fn swing_starts_and_ends_at_rest() {
    assert_eq!(swing(0.0), 0.0);
    assert!((swing(1.0) - 1.0).abs() < 1e-6);
    assert!((swing(0.5) - 0.5).abs() < 1e-6);
    assert!(swing(0.1) < 0.1 && swing(0.9) > 0.9);
}

#[test]
fn none_shows_the_new_spread_at_once() {
    let f = frame(PageTurn::None, Direction::Forward, 0.0, W);
    assert_eq!((f.from.opacity, f.to.opacity), (0.0, 1.0));
}

#[test]
fn a_side_click_turns_in_the_outer_zones_only() {
    assert_eq!(side_click(0.0, 1000.0), Some(Direction::Backward));
    assert_eq!(side_click(340.0, 1000.0), Some(Direction::Backward));
    assert_eq!(side_click(360.0, 1000.0), None);
    assert_eq!(side_click(500.0, 1000.0), None);
    assert_eq!(side_click(640.0, 1000.0), None);
    assert_eq!(side_click(660.0, 1000.0), Some(Direction::Forward));
    assert_eq!(side_click(999.0, 1000.0), Some(Direction::Forward));
}

#[test]
fn a_swipe_goes_forward_against_the_reading_direction() {
    let ltr = ReadingDirection::LeftToRight;
    let rtl = ReadingDirection::RightToLeft;
    assert_eq!(swipe_forward(-30.0, 5.0, ltr), 30.0);
    assert_eq!(swipe_forward(-30.0, 5.0, rtl), -30.0);
    assert_eq!(swipe_forward(5.0, -30.0, ltr), 30.0);
    assert_eq!(swipe_forward(5.0, -30.0, rtl), 30.0);
    assert_eq!(swipe_forward(20.0, 20.0, rtl), -20.0);
}

const LTR: ReadingDirection = ReadingDirection::LeftToRight;
const RTL: ReadingDirection = ReadingDirection::RightToLeft;

struct Gestures {
    swipe: Swipe,
    now: Instant,
    direction: ReadingDirection,
}

impl Gestures {
    fn new(direction: ReadingDirection) -> Self {
        Self {
            swipe: Swipe::default(),
            now: Instant::now(),
            direction,
        }
    }

    fn wait(&mut self, millis: u64) {
        self.now += Duration::from_millis(millis);
    }

    fn add(&mut self, by: ScrollBy, phase: ScrollPhase) -> Option<isize> {
        self.wait(10);
        let at = self.now;
        self.swipe.add(Scroll { by, phase, at }, self.direction)
    }

    fn pixels(&mut self, phase: ScrollPhase, dy: f32) -> Option<isize> {
        self.add(ScrollBy::Pixels(0.0, dy), phase)
    }

    fn lines(&mut self, dy: f32) -> Option<isize> {
        self.add(ScrollBy::Lines(0.0, dy), Moved)
    }

    fn turns(&mut self, lines: &[f32]) -> Vec<isize> {
        lines.iter().filter_map(|&dy| self.lines(dy)).collect()
    }
}

#[test]
fn a_swipe_turns_once_for_each_gesture() {
    let mut hand = Gestures::new(LTR);
    assert_eq!(hand.pixels(Started, -40.0), None);
    assert_eq!(hand.pixels(Moved, -40.0), Some(1));
    assert_eq!(hand.pixels(Moved, -100.0), None);
    assert_eq!(hand.pixels(Ended, -100.0), None);
    assert_eq!(hand.pixels(Started, 100.0), Some(-1));
    assert_eq!(hand.pixels(Started, -40.0), None);
}

#[test]
fn fingers_that_rest_on_the_trackpad_do_not_end_the_swipe() {
    let mut hand = Gestures::new(LTR);
    assert_eq!(hand.pixels(Started, -40.0), None);
    hand.wait(2000);
    assert_eq!(hand.pixels(Moved, -40.0), Some(1));
    hand.wait(2000);
    assert_eq!(hand.pixels(Moved, -100.0), None);
    assert_eq!(hand.pixels(Ended, 0.0), None);
}

#[test]
fn each_swipe_turns_on_a_system_that_sends_no_start_and_no_end() {
    let mut hand = Gestures::new(LTR);
    for turn in [1, 1, -1] {
        let dy = -40.0 * turn as f32;
        assert_eq!(hand.pixels(Moved, dy), None);
        assert_eq!(hand.pixels(Moved, dy), Some(turn));
        assert_eq!(hand.pixels(Moved, dy), None);
        assert_eq!(hand.pixels(Moved, dy), None);
        hand.wait(300);
    }
    assert_eq!(hand.pixels(Moved, -40.0), None);
    hand.wait(300);
    assert_eq!(hand.pixels(Moved, -40.0), None, "two short swipes");
}

#[test]
fn the_momentum_after_a_swipe_does_not_turn_again() {
    let mut hand = Gestures::new(LTR);
    for _ in 0..2 {
        assert_eq!(hand.pixels(Started, -40.0), None);
        assert_eq!(hand.pixels(Moved, -40.0), Some(1));
        assert_eq!(hand.pixels(Ended, 0.0), None);
        for dy in [-50.0, -40.0, -30.0] {
            assert_eq!(hand.pixels(Moved, dy), None);
        }
    }
    assert_eq!(hand.pixels(Started, -60.0), Some(1));
}

#[test]
fn a_short_flick_turns_once_with_its_momentum() {
    let mut hand = Gestures::new(LTR);
    assert_eq!(hand.pixels(Started, -40.0), None);
    assert_eq!(hand.pixels(Ended, 0.0), None);
    assert_eq!(hand.pixels(Moved, -50.0), Some(1));
    assert_eq!(hand.pixels(Moved, -80.0), None);
}

#[test]
fn a_wheel_by_lines_turns_on_each_step() {
    let mut wheel = Gestures::new(RTL);
    let step = ScrollBy::Lines(1.0, 0.0);
    assert_eq!(wheel.add(step, Moved), Some(1));
    assert_eq!(wheel.add(step, Moved), Some(1));
    assert_eq!(wheel.lines(0.5), None);
    let mut wheel = Gestures::new(LTR);
    assert_eq!(wheel.turns(&[-3.0, -3.0, 3.0, -2.999_999_8]), [1, 1, -1, 1]);
    assert_eq!(wheel.pixels(Started, -100.0), Some(1));
    assert_eq!(wheel.turns(&[-3.0, -3.0]), [1, 1]);
    assert_eq!(wheel.turns(&[-0.999_999_8; 2]), [1, 1]);
}

#[test]
fn each_notch_turns_a_page_also_if_the_speed_of_the_wheel_gives_parts_of_a_line() {
    let mut wheel = Gestures::new(LTR);
    let mut notch = |dy| {
        wheel.wait(50);
        wheel.add(ScrollBy::Notches(0.0, dy), Moved)
    };
    assert_eq!([-1.4, -2.3, -3.1].map(&mut notch), [Some(1); 3]);
    assert_eq!(notch(1.2), Some(-1));
    assert_eq!([-0.1, -0.1].map(&mut notch), [Some(1); 2]);
    assert_eq!(notch(0.0), None);
}

#[test]
fn parts_of_a_line_add_up_to_one_turn_for_each_gesture() {
    let mut slow = Gestures::new(LTR);
    for _ in 0..2 {
        assert_eq!(slow.turns(&[-0.25; 3]), []);
        assert_eq!(slow.turns(&[-0.25; 9]), [1]);
        slow.wait(300);
    }
    let mut fast = Gestures::new(LTR);
    assert_eq!(fast.turns(&[-1.2; 6]), [1]);
    fast.wait(300);
    assert_eq!(fast.turns(&[1.2; 6]), [-1]);
}

#[test]
fn a_swipe_that_moves_by_a_whole_line_once_turns_one_page() {
    let mut hand = Gestures::new(LTR);
    assert_eq!(hand.turns(&[-0.4, -1.3, -1.0, -2.0, -0.7]), [1]);
    hand.wait(300);
    assert_eq!(hand.turns(&[-1.0, -1.3, -2.0, -0.7]), [1]);
    hand.wait(300);
    assert_eq!(hand.turns(&[-3.0, -3.0]), [1, 1], "a wheel after a swipe");
}
