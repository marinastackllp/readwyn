//! The walk of a person with a book in the hand, and the sit down and the stand up at a
//! place to read (`docs/library/3d.md`, "Reading at a table").
//!
//! A [`Walk`] turns the body toward the way first (the head leads), then walks along a
//! smooth curve through the way-points at a human pace, with a smooth start and stop, and
//! looks ahead along the way, a little down. Near the end the view turns toward the place
//! where the walk ends. A [`Sit`] takes the eye from the stand point down to the seat
//! along a curve, or up from the seat to the stand point.

use std::f64::consts::PI;

use super::glide::Curve;
use super::player::{MAX_PITCH, Pose};
use super::{Vec3, angle_delta};

pub const NEAR_SPEED: f64 = 1.3;
/// The cruise speed of the longest walk (`READ_REACH`): a brisk pace.
pub const FAR_SPEED: f64 = 2.4;
/// A walk of at most this length cruises at [`NEAR_SPEED`].
pub const NEAR_LENGTH: f64 = 2.5;
/// A walk of at least this length cruises at [`FAR_SPEED`].
pub const FAR_LENGTH: f64 = 12.0;
/// The most acceleration of the start of a walk, and of its stop (a half cosine wave of
/// the speed): a brisk start of a walk, and a softer stop.
pub const START_ACCELERATION: f64 = 4.0;
pub const STOP_ACCELERATION: f64 = 3.5;
/// The pitch of the view on the walk: a little down, at the floor a few steps ahead.
pub const WALK_PITCH: f64 = -8.0 * PI / 180.0;
/// The view looks at the way this far ahead.
pub const LOOK_AHEAD: f64 = 1.2;
/// Over the last part of the walk, the view turns toward the end direction.
pub const END_TURN: f64 = 1.0;
/// The view turns at most this far away from the way while the feet still move: the rest
/// of the turn comes after the walk.
pub const END_TURN_MAX: f64 = 50.0 * PI / 180.0;
/// Near the end, the view looks down at most this far: at the chair and the table ahead.
pub const END_PITCH_MAX: f64 = 30.0 * PI / 180.0;
/// The time of the turn of the body toward the way: this, and [`TURN_HALF`] more for a
/// half turn.
pub const TURN_TIME: f64 = 0.25;
pub const TURN_HALF: f64 = 0.6;
/// The feet start to move when this share of the turn is over, so that the user does not
/// drift to the side.
pub const TURN_LEAD: f64 = 0.6;
/// The time that the eye takes up from a crouch, or down from a tiptoe, at the start.
pub const RISE_TIME: f64 = 0.6;

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn yaw_of(d: Vec3) -> f64 {
    (-d.x).atan2(-d.z)
}

#[derive(Debug, Clone)]
pub struct Walk {
    /// The way, at the standing height of the eye.
    curve: Curve,
    start: Pose,
    /// The start eye above (or below) the standing height: a crouch or a tiptoe.
    rise: f64,
    /// The direction in which the walk ends, and the pitch.
    end_yaw: f64,
    end_pitch: f64,
    turn_time: f64,
    /// The time when the feet start to move.
    begin: f64,
    speed: f64,
    up: f64,
    down: f64,
    /// The time from the first step to the stop.
    motion: f64,
}

impl Walk {
    /// The walk from the camera at `start` through `waypoints` (at the standing height of
    /// the eye; the last one is the end). The view turns toward `end_yaw` near the end.
    pub fn new(start: Pose, waypoints: &[Vec3], end_yaw: f64) -> Walk {
        let height = waypoints.last().map_or(start.eye.y, |p| p.y);
        let from = Vec3::new(start.eye.x, height, start.eye.z);
        let curve = Curve::new(from, waypoints);
        let length = curve.length();
        let k = ((length - NEAR_LENGTH) / (FAR_LENGTH - NEAR_LENGTH)).clamp(0.0, 1.0);
        // The start and the stop of a cruise speed v cover v² π/4 (1/a₁ + 1/a₂). A short
        // way has no cruise, and a lower top speed.
        let ramps = PI / 4.0 * (1.0 / START_ACCELERATION + 1.0 / STOP_ACCELERATION);
        let speed = (NEAR_SPEED + (FAR_SPEED - NEAR_SPEED) * k).min((length / ramps).sqrt());
        let up = PI / 2.0 * speed / START_ACCELERATION;
        let down = PI / 2.0 * speed / STOP_ACCELERATION;
        let motion = if length < 1e-6 {
            0.0
        } else {
            up + down + (length - speed * (up + down) / 2.0).max(0.0) / speed
        };
        let mut walk = Walk {
            curve,
            start,
            rise: start.eye.y - height,
            end_yaw,
            end_pitch: WALK_PITCH,
            turn_time: 0.0,
            begin: 0.0,
            speed: speed.max(1e-9),
            up,
            down,
            motion,
        };
        let turn = angle_delta(start.yaw, walk.way_yaw(0.0)).abs();
        walk.turn_time = TURN_TIME + TURN_HALF * turn / PI;
        walk.begin = walk.turn_time * TURN_LEAD;
        if walk.rise.abs() > 0.05 {
            walk.begin = walk.begin.max(RISE_TIME * 0.5);
        }
        if length < 1e-6 {
            walk.begin = walk.turn_time;
        }
        walk
    }

    /// The walk that ends looking down by `pitch` (at most [`END_PITCH_MAX`]) instead of
    /// [`WALK_PITCH`]: at the chair and the table where the user sits down.
    pub fn ending_pitch(mut self, pitch: f64) -> Walk {
        self.end_pitch = pitch.max(-END_PITCH_MAX);
        self
    }

    pub fn duration(&self) -> f64 {
        self.begin + self.motion
    }

    pub fn length(&self) -> f64 {
        self.curve.length()
    }

    pub fn cruise_speed(&self) -> f64 {
        self.speed
    }

    pub fn begin(&self) -> f64 {
        self.begin
    }

    /// The distance along the way at the time `t`. The speed rises as half a cosine wave
    /// from rest, cruises, and falls the same way to rest.
    pub fn distance_at(&self, t: f64) -> f64 {
        let (v, u, d, m) = (self.speed, self.up, self.down, self.motion);
        let t = (t - self.begin).clamp(0.0, m);
        let ramp = |t: f64, r: f64| v * (t / 2.0 - r / (2.0 * PI) * (PI * t / r).sin());
        let s = if t < u {
            ramp(t, u)
        } else if t <= m - d {
            v * u / 2.0 + v * (t - u)
        } else {
            self.length() - ramp(m - t, d)
        };
        s.clamp(0.0, self.length())
    }

    /// The yaw of the way at the distance `s`: toward the point [`LOOK_AHEAD`] further on.
    /// Past the end, the way goes on along its last direction.
    pub fn way_yaw(&self, s: f64) -> f64 {
        let length = self.length();
        let here = self.curve.point_at(s.min(length));
        let ahead = s + LOOK_AHEAD;
        let target = if ahead <= length {
            self.curve.point_at(ahead)
        } else {
            let end = self.curve.end();
            let back = self.curve.point_at((length - 0.3).max(0.0));
            let dir = end - back;
            let l = dir.flat_length();
            if l < 1e-6 {
                return self.start.yaw;
            }
            end + dir * ((ahead - length) / l)
        };
        let d = target - here;
        if d.flat_length() < 1e-6 {
            return self.start.yaw;
        }
        yaw_of(d)
    }

    pub fn pose_at(&self, t: f64) -> Pose {
        let s = self.distance_at(t);
        let length = self.length();
        let mut eye = self.curve.point_at(s);
        eye.y += self.rise * (1.0 - smooth(t / RISE_TIME));
        let way = self.way_yaw(s);
        // The body turns from the start toward the way, the head first.
        let k = smooth(t / self.turn_time);
        let mut yaw = self.start.yaw + angle_delta(self.start.yaw, way) * k;
        // Near the end the view turns toward the end direction, as far as a person looks
        // aside while they still walk.
        let w = smooth((s - (length - END_TURN)) / END_TURN);
        let rest = angle_delta(yaw, self.end_yaw).clamp(-END_TURN_MAX, END_TURN_MAX);
        yaw += rest * w;
        let pk = smooth(t / self.turn_time.max(0.4));
        let mut pitch = self.start.pitch + (WALK_PITCH - self.start.pitch) * pk;
        pitch += (self.end_pitch - pitch) * w;
        Pose {
            eye,
            yaw,
            pitch: pitch.clamp(-MAX_PITCH, MAX_PITCH),
        }
    }

    pub fn end(&self) -> Pose {
        self.pose_at(self.duration())
    }
}

/// The sit down from the stand point to the seat, or the stand up from the seat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sit {
    pub from: Pose,
    pub to: Pose,
    duration: f64,
    /// True for the sit down; false for the stand up.
    down: bool,
}

/// The time of a sit down or a stand up without a turn and with a short step.
pub const SIT_TIME: f64 = 0.8;
/// The time that a half turn adds.
pub const SIT_TURN: f64 = 0.45;
/// The time that each metre of a step beyond [`SIT_STEP`] adds.
pub const SIT_WALK: f64 = 0.3;
pub const SIT_STEP: f64 = 0.5;

impl Sit {
    fn new(from: Pose, to: Pose, down: bool) -> Sit {
        let turn = angle_delta(from.yaw, to.yaw).abs();
        let step = (to.eye - from.eye).flat_length();
        let duration = SIT_TIME + SIT_TURN * turn / PI + SIT_WALK * (step - SIT_STEP).max(0.0);
        Sit {
            from,
            to,
            duration,
            down,
        }
    }

    /// The sit down from the camera `standing` to the camera `seated`: the body turns to
    /// the seat first, the eye goes forward (or back) and then down, and the view comes
    /// down to the book.
    pub fn down(standing: Pose, seated: Pose) -> Sit {
        Sit::new(standing, seated, true)
    }

    /// The stand up from the camera `seated` to the camera `standing`: the eye goes up
    /// first and then back, the view comes up, and the body turns last.
    pub fn up(seated: Pose, standing: Pose) -> Sit {
        Sit::new(seated, standing, false)
    }

    pub fn duration(&self) -> f64 {
        self.duration
    }

    pub fn pose_at(&self, t: f64) -> Pose {
        let u = (t / self.duration).clamp(0.0, 1.0);
        if u >= 1.0 {
            return self.to;
        }
        // The share of the step on the floor, of the way down or up, of the turn, and of
        // the pitch.
        let (step, height, turn, pitch) = if self.down {
            (
                smooth(u / 0.8),
                smooth((u - 0.2) / 0.8),
                smooth(u / 0.6),
                smooth((u - 0.1) / 0.9),
            )
        } else {
            (
                smooth((u - 0.2) / 0.8),
                smooth(u / 0.8),
                smooth((u - 0.3) / 0.7),
                smooth(u / 0.7),
            )
        };
        let (a, b) = (self.from.eye, self.to.eye);
        let eye = Vec3::new(
            a.x + (b.x - a.x) * step,
            a.y + (b.y - a.y) * height,
            a.z + (b.z - a.z) * step,
        );
        Pose {
            eye,
            yaw: self.from.yaw + angle_delta(self.from.yaw, self.to.yaw) * turn,
            pitch: self.from.pitch + (self.to.pitch - self.from.pitch) * pitch,
        }
    }
}

#[cfg(test)]
#[path = "walk_tests.rs"]
mod tests;
