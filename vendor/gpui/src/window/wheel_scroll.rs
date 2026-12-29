//! Readwyn: eased scrolling for the line deltas of a mouse wheel.
//!
//! A mouse wheel with notches sends one line delta for each notch. A scroll container
//! that adds each delta at once jumps by several lines at a time. Other macOS apps move
//! the content over a short time instead. This module spreads each delta over the
//! frames that follow it: every frame moves a share of the distance that is left, so the
//! movement slows down towards its end.

use super::Window;
use crate::{App, Pixels, Point, point, px};
use std::{
    rc::Rc,
    time::{Duration, Instant},
};

/// The time constant of the ease. After one time constant, 63 % of the distance is
/// done. After three, 95 % is done.
pub(crate) const TIME_CONSTANT: Duration = Duration::from_millis(40);

/// The distance on one axis below which the scroll ends with one last step.
const END_DISTANCE: f32 = 0.5;

/// Moves a scroll container by the given distance.
pub(crate) type ApplyScroll = Rc<dyn Fn(Point<Pixels>, &mut Window, &mut App)>;

/// The eased scroll of one scroll container.
pub(crate) struct WheelScroll {
    remaining: Point<Pixels>,
    last: Instant,
    apply: ApplyScroll,
}

/// Adds a wheel delta to the distance that is left. On each axis, a delta in the
/// opposite direction replaces the distance that is left.
fn add_delta(remaining: Point<Pixels>, delta: Point<Pixels>) -> Point<Pixels> {
    fn axis(remaining: Pixels, delta: Pixels) -> Pixels {
        if remaining.0 * delta.0 < 0.0 {
            delta
        } else {
            remaining + delta
        }
    }
    point(axis(remaining.x, delta.x), axis(remaining.y, delta.y))
}

/// Returns the step for a frame `elapsed` after the last step, and the distance that is
/// left after the step.
fn step(remaining: Point<Pixels>, elapsed: Duration) -> (Point<Pixels>, Point<Pixels>) {
    let left = (-elapsed.as_secs_f32() / TIME_CONSTANT.as_secs_f32()).exp();
    let axis = |remaining: Pixels| {
        let rest = remaining.0 * left;
        if rest.abs() < END_DISTANCE {
            (remaining, px(0.))
        } else {
            (remaining - px(rest), px(rest))
        }
    };
    let (step_x, rest_x) = axis(remaining.x);
    let (step_y, rest_y) = axis(remaining.y);
    (point(step_x, step_y), point(rest_x, rest_y))
}

impl Window {
    /// Readwyn: moves the scroll container `key` by a wheel `delta` over the next
    /// frames. `apply` moves the container by one step. A later call with the same key
    /// adds to the distance that is left and replaces `apply`.
    pub(crate) fn scroll_by_wheel(
        &mut self,
        key: usize,
        delta: Point<Pixels>,
        cx: &App,
        apply: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) {
        if delta.x.0 == 0.0 && delta.y.0 == 0.0 {
            return;
        }
        let now = cx.background_executor().now();
        let apply: ApplyScroll = Rc::new(apply);
        self.wheel_scrolls
            .entry(key)
            .and_modify(|scroll| {
                scroll.remaining = add_delta(scroll.remaining, delta);
                scroll.apply = apply.clone();
            })
            .or_insert_with(|| WheelScroll {
                remaining: delta,
                last: now,
                apply: apply.clone(),
            });
        if !self.wheel_scroll_scheduled {
            self.wheel_scroll_scheduled = true;
            self.on_next_frame(Self::step_wheel_scrolls);
        }
    }

    fn step_wheel_scrolls(&mut self, cx: &mut App) {
        let now = cx.background_executor().now();
        let mut steps = Vec::new();
        for scroll in self.wheel_scrolls.values_mut() {
            let (delta, rest) = step(scroll.remaining, now.saturating_duration_since(scroll.last));
            scroll.remaining = rest;
            scroll.last = now;
            steps.push((scroll.apply.clone(), delta));
        }
        self.wheel_scrolls
            .retain(|_, scroll| scroll.remaining.x.0 != 0.0 || scroll.remaining.y.0 != 0.0);
        if self.wheel_scrolls.is_empty() {
            self.wheel_scroll_scheduled = false;
        } else {
            self.on_next_frame(Self::step_wheel_scrolls);
        }
        for (apply, delta) in steps {
            apply(delta, self, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_delta_in_the_same_direction_adds_to_the_distance_left() {
        let sum = add_delta(point(px(0.), px(-10.)), point(px(0.), px(-20.)));
        assert_eq!(sum, point(px(0.), px(-30.)));
    }

    #[test]
    fn a_delta_in_the_opposite_direction_replaces_the_distance_left() {
        let sum = add_delta(point(px(5.), px(-10.)), point(px(5.), px(20.)));
        assert_eq!(sum, point(px(10.), px(20.)));
    }

    #[test]
    fn a_step_moves_a_share_of_the_distance_and_keeps_the_total() {
        let (delta, rest) = step(point(px(0.), px(-100.)), Duration::from_millis(16));
        assert!(delta.y.0 < -20.0 && delta.y.0 > -50.0, "{delta:?}");
        assert_eq!(delta.y + rest.y, px(-100.));
        assert_eq!(delta.x, px(0.));
    }

    #[test]
    fn the_scroll_ends_within_a_few_time_constants() {
        let mut remaining = point(px(0.), px(-300.));
        let mut total = px(0.);
        let mut frames = 0;
        while remaining.y.0 != 0.0 {
            let (delta, rest) = step(remaining, Duration::from_micros(16_667));
            total += delta.y;
            remaining = rest;
            frames += 1;
            assert!(frames < 30, "the scroll did not end");
        }
        assert_eq!(total, px(-300.));
        assert!(frames >= 6, "the scroll ended after {frames} frames");
    }
}
