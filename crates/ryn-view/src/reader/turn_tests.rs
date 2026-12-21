use super::*;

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

#[test]
fn a_swipe_turns_once_for_each_gesture() {
    let ltr = ReadingDirection::LeftToRight;
    let mut swipe = Swipe::default();
    assert_eq!(swipe.add(0.0, -40.0, ltr, true, false), None);
    assert_eq!(swipe.add(0.0, -40.0, ltr, false, false), Some(1));
    assert_eq!(swipe.add(0.0, -100.0, ltr, false, false), None);
    assert_eq!(swipe.add(0.0, -100.0, ltr, false, true), None);
    assert_eq!(swipe, Swipe::default());
    assert_eq!(swipe.add(0.0, 100.0, ltr, true, false), Some(-1));
    assert_eq!(swipe.add(0.0, -40.0, ltr, true, false), None);
}

#[test]
fn a_wheel_by_lines_turns_on_each_step() {
    let mut swipe = Swipe::default();
    let rtl = ReadingDirection::RightToLeft;
    assert_eq!(swipe.add(SWIPE_DISTANCE, 0.0, rtl, false, true), Some(1));
    assert_eq!(swipe.add(SWIPE_DISTANCE, 0.0, rtl, false, true), Some(1));
    assert_eq!(swipe.add(0.0, 30.0, rtl, false, true), None);
}
