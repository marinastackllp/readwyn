//! First-person movement through the 3D library, without a renderer
//! (`docs/library/3d.md`, "Camera and movement").
//!
//! The axes are those of the scene: x and z on the floor, y up. A yaw of 0 looks along
//! -z; a positive yaw turns to the left. All lengths are in metres, all times in seconds,
//! all angles in radians.

pub mod glide;
pub mod player;
pub mod run;
pub mod trace;
pub mod walk;
pub mod world;

use std::ops::{Add, Mul, Sub};

pub use glide::{Fade, FadeFrame, Glide, GlideOptions, Transition};
pub use player::{Input, Player, Pose, Stance};
pub use trace::{Event, Frame, Key, Trace};
pub use walk::{Sit, Walk};
pub use world::{Rise, Solid, World};

pub const RADIUS: f64 = 0.28;
pub const HEIGHT: f64 = 1.8;
/// The height of the eye above the feet.
pub const EYE: f64 = 1.65;
/// The vertical field of view of the camera of the 3D library, in degrees: natural, without
/// a wide-angle stretch. The seated view of a place to read frames the table with it.
pub const VIEW_FOV_DEGREES: f64 = 55.0;
/// A solid whose top is at most this far above the feet is a step: the player walks up
/// onto it. A higher solid blocks.
pub const STEP: f64 = 0.36;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    pub const fn new(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3 { x, y, z }
    }

    pub fn dot(self, o: Vec3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn flat_length(self) -> f64 {
        self.x.hypot(self.z)
    }

    pub fn lerp(self, o: Vec3, t: f64) -> Vec3 {
        self + (o - self) * t
    }

    pub fn distance(self, o: Vec3) -> f64 {
        (o - self).length()
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f64> for Vec3 {
    type Output = Vec3;
    fn mul(self, k: f64) -> Vec3 {
        Vec3::new(self.x * k, self.y * k, self.z * k)
    }
}

/// The shortest signed turn from angle `a` to angle `b`, in (-π, π].
pub fn angle_delta(a: f64, b: f64) -> f64 {
    let d = (b - a).rem_euclid(std::f64::consts::TAU);
    if d > std::f64::consts::PI {
        d - std::f64::consts::TAU
    } else {
        d
    }
}

/// The step of a critically damped spring: the value `x` with the rate `v` moves toward
/// `target` with the angular frequency `omega` for the time `h`. The exact solution: no
/// overshoot, and the rate stays continuous when the target changes.
pub(crate) fn spring(x: f64, v: f64, target: f64, omega: f64, h: f64) -> (f64, f64) {
    let e = (-omega * h).exp();
    let d = x - target;
    let k = v + omega * d;
    (target + (d + k * h) * e, (v - omega * k * h) * e)
}
