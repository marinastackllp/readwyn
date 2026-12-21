//! The glide of the camera to a book or a room, and the fade that replaces it with
//! Reduce Motion (`docs/library/3d.md`, "Camera and movement").
//!
//! The caller gives the way-points at eye height: the openings of the rooms, the foot and
//! the top of a stair, and last the place to view from. The glide follows a smooth curve
//! through them (centripetal Catmull-Rom), with a speed that rises and falls smoothly, and
//! ends looking at the target.

use super::player::{MAX_PITCH, Pose};
use super::{Vec3, angle_delta};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlideOptions {
    pub min_speed: f64,
    pub max_speed: f64,
    /// The cruise speed is the length of the path divided by this time, between the two
    /// speeds above: a long path goes faster, up to the highest speed.
    pub cruise_time: f64,
    /// The longest time to reach the cruise speed and to stop from it.
    pub ramp_time: f64,
    /// The shortest time of the first turn of the view, to the direction of the path. A
    /// short glide that starts away from its path turns no faster than this.
    pub turn_time: f64,
}

impl Default for GlideOptions {
    fn default() -> Self {
        GlideOptions {
            min_speed: 3.0,
            max_speed: 8.0,
            cruise_time: 5.0,
            ramp_time: 1.0,
            turn_time: 0.0,
        }
    }
}

/// A smooth curve through way-points (centripetal Catmull-Rom), as points close together
/// with the distance along the curve to each.
#[derive(Debug, Clone)]
pub struct Curve {
    points: Vec<Vec3>,
    lengths: Vec<f64>,
    length: f64,
}

impl Curve {
    /// The curve from `start` through `waypoints`. It drops a way-point within 5 cm of the
    /// one before it, and adds a point every 4 m on a long straight part, so that the curve
    /// does not swing wide at a corner.
    pub fn new(start: Vec3, waypoints: &[Vec3]) -> Curve {
        let mut control = vec![start];
        let mut last = start;
        for &p in waypoints {
            if p.distance(last) > 0.05 {
                control.push(p);
                last = p;
            }
        }
        let mut dense = vec![control[0]];
        for pair in control.windows(2) {
            let n = (pair[0].distance(pair[1]) / 4.0).floor().max(1.0) as usize;
            for k in 1..=n {
                dense.push(pair[0].lerp(pair[1], k as f64 / n as f64));
            }
        }
        let mut points = vec![dense[0]];
        for i in 0..dense.len().saturating_sub(1) {
            let p1 = dense[i];
            let p2 = dense[i + 1];
            let p0 = if i == 0 { p1 * 2.0 - p2 } else { dense[i - 1] };
            let p3 = dense.get(i + 2).copied().unwrap_or(p2 * 2.0 - p1);
            let n = (p1.distance(p2) / 0.05).ceil().max(4.0) as usize;
            for k in 1..=n {
                points.push(catmull_rom(p0, p1, p2, p3, k as f64 / n as f64));
            }
        }
        let mut length = 0.0;
        let mut lengths = vec![length];
        for pair in points.windows(2) {
            length += pair[0].distance(pair[1]);
            lengths.push(length);
        }
        Curve {
            points,
            lengths,
            length,
        }
    }

    pub fn length(&self) -> f64 {
        self.length
    }

    pub fn point_at(&self, s: f64) -> Vec3 {
        if self.points.len() < 2 {
            return self.points[0];
        }
        let i = self
            .lengths
            .partition_point(|&l| l < s)
            .clamp(1, self.points.len() - 1);
        let (l0, l1) = (self.lengths[i - 1], self.lengths[i]);
        let t = if l1 > l0 { (s - l0) / (l1 - l0) } else { 1.0 };
        self.points[i - 1].lerp(self.points[i], t)
    }

    pub fn end(&self) -> Vec3 {
        *self
            .points
            .last()
            .expect("Curve::new starts the points with the first one")
    }
}

#[derive(Debug, Clone)]
pub struct Glide {
    curve: Curve,
    length: f64,
    speed: f64,
    ramp: f64,
    duration: f64,
    /// The share of the time of the first turn.
    turn: f64,
    start: Pose,
    end: Pose,
    time: f64,
    /// A short move (`Glide::ease`): one turn from the start to the end.
    ease: bool,
}

/// A centripetal Catmull-Rom point between `p1` and `p2` at `t` in [0, 1].
fn catmull_rom(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f64) -> Vec3 {
    let knot = |a: Vec3, b: Vec3| a.distance(b).sqrt().max(1e-6);
    let t0 = 0.0;
    let t1 = t0 + knot(p0, p1);
    let t2 = t1 + knot(p1, p2);
    let t3 = t2 + knot(p2, p3);
    let u = t1 + (t2 - t1) * t;
    let mix = |a: Vec3, b: Vec3, ta: f64, tb: f64| {
        a * ((tb - u) / (tb - ta)) + b * ((u - ta) / (tb - ta))
    };
    let a1 = mix(p0, p1, t0, t1);
    let a2 = mix(p1, p2, t1, t2);
    let a3 = mix(p2, p3, t2, t3);
    let b1 = mix(a1, a2, t0, t2);
    let b2 = mix(a2, a3, t1, t3);
    mix(b1, b2, t1, t2)
}

fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Glide {
    /// A short move of the shelf navigation (`docs/library/3d.md`, "Shelf navigation"):
    /// the eye goes straight to `end`, and the view turns straight to it, both on one
    /// smooth curve of 0.28 to 0.6 s. The view does not turn to the direction of the path.
    pub fn ease(start: Pose, end: Pose) -> Glide {
        let curve = Curve::new(start.eye, &[end.eye]);
        let length = start.eye.distance(end.eye);
        let duration = (0.28 + 0.12 * length).min(0.6);
        let ramp = duration / 2.0;
        Glide {
            curve,
            length,
            speed: (length / ramp).max(1e-6),
            ramp,
            duration,
            turn: 0.0,
            start,
            end,
            time: 0.0,
            ease: true,
        }
    }

    /// A glide from the camera at `start` through `waypoints` to the last way-point, which
    /// ends looking at `target`.
    pub fn new(start: Pose, waypoints: &[Vec3], target: Vec3, options: GlideOptions) -> Glide {
        let curve = Curve::new(start.eye, waypoints);
        let length = curve.length();
        let mut speed = (length / options.cruise_time).clamp(options.min_speed, options.max_speed);
        // A short path: a shorter ramp, and no cruise if the ramps cover it.
        let ramp = options.ramp_time.min((length / speed).max(0.4));
        speed = speed.min(length / ramp).max(1e-6);
        let duration = 2.0 * ramp + (length - speed * ramp).max(0.0) / speed;
        let end_eye = curve.end();
        Glide {
            curve,
            length,
            speed,
            ramp,
            duration,
            turn: (options.turn_time / duration.max(1e-6)).clamp(0.18, 0.5),
            start,
            end: Pose::looking_at(end_eye, target),
            time: 0.0,
            ease: false,
        }
    }

    pub fn duration(&self) -> f64 {
        self.duration
    }

    pub fn length(&self) -> f64 {
        self.length
    }

    pub fn cruise_speed(&self) -> f64 {
        self.speed
    }

    /// The distance along the path at the time `t`. The speed rises as half a cosine
    /// wave over the ramp time, cruises, and falls the same way.
    pub fn distance_at(&self, t: f64) -> f64 {
        let (v, r, d) = (self.speed, self.ramp, self.duration);
        let t = t.clamp(0.0, d);
        let ramp_len = |t: f64| {
            v * (t / 2.0 - r / (2.0 * std::f64::consts::PI) * (std::f64::consts::PI * t / r).sin())
        };
        let s = if t < r {
            ramp_len(t)
        } else if t <= d - r {
            v * r / 2.0 + v * (t - r)
        } else {
            // The stop mirrors the start: the two ramps and the cruise make the length.
            self.length - ramp_len(d - t)
        };
        s.clamp(0.0, self.length)
    }

    fn point_at(&self, s: f64) -> Vec3 {
        self.curve.point_at(s)
    }

    /// The camera at the time `t` of the glide. The view turns from the start direction
    /// to the direction of the path in the first part, and to the target in the last
    /// half.
    pub fn pose_at(&self, t: f64) -> Pose {
        let u = (t / self.duration).clamp(0.0, 1.0);
        let s = self.distance_at(t);
        let eye = self.point_at(s);
        if self.ease {
            if u >= 1.0 {
                return self.end;
            }
            let k = smoothstep(0.0, 1.0, u);
            return Pose {
                eye: self.start.eye.lerp(self.end.eye, k),
                yaw: self.start.yaw + angle_delta(self.start.yaw, self.end.yaw) * k,
                pitch: self.start.pitch + (self.end.pitch - self.start.pitch) * k,
            };
        }
        let ahead = self.point_at((s + 1.0).min(self.length));
        let dir = ahead - eye;
        let (mut yaw, mut pitch) = (self.start.yaw, self.start.pitch);
        if dir.length() > 1e-3 {
            let path = Pose::looking_at(eye, eye + Vec3::new(dir.x, dir.y * 0.4, dir.z));
            let k = smoothstep(0.0, self.turn, u);
            yaw += angle_delta(yaw, path.yaw) * k;
            pitch += (path.pitch - pitch) * k;
        }
        let k = smoothstep(0.5, 0.95, u);
        yaw += angle_delta(yaw, self.end.yaw) * k;
        pitch += (self.end.pitch - pitch) * k;
        if u >= 1.0 {
            return self.end;
        }
        Pose {
            eye,
            yaw,
            pitch: pitch.clamp(-MAX_PITCH, MAX_PITCH),
        }
    }

    pub fn advance(&mut self, dt: f64) -> Pose {
        self.time = (self.time + dt).min(self.duration);
        self.pose_at(self.time)
    }

    /// The camera now: where the player takes over if a key stops the glide.
    pub fn pose(&self) -> Pose {
        self.pose_at(self.time)
    }

    pub fn is_done(&self) -> bool {
        self.time >= self.duration
    }
}

/// The fade of Reduce Motion: the view fades out at the start, cuts to the end, and
/// fades in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fade {
    pub from: Pose,
    pub to: Pose,
    pub out: f64,
    pub back: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FadeFrame {
    pub pose: Pose,
    /// How much the frame is covered: 0 is the clear view, 1 is fully covered.
    pub cover: f64,
}

impl Fade {
    pub const OUT: f64 = 0.18;
    pub const BACK: f64 = 0.24;

    pub fn new(from: Pose, to: Pose) -> Fade {
        Fade {
            from,
            to,
            out: Fade::OUT,
            back: Fade::BACK,
        }
    }

    pub fn duration(&self) -> f64 {
        self.out + self.back
    }

    /// The frame at the time `t`. The camera stays at the start while the view fades
    /// out, and is at the end while it fades in.
    pub fn at(&self, t: f64) -> FadeFrame {
        if t < self.out {
            FadeFrame {
                pose: self.from,
                cover: smoothstep(0.0, self.out, t),
            }
        } else {
            FadeFrame {
                pose: self.to,
                cover: 1.0 - smoothstep(self.out, self.out + self.back, t),
            }
        }
    }
}

/// The move to a view: a glide, or a fade with Reduce Motion.
#[derive(Debug, Clone)]
pub enum Transition {
    Glide(Glide),
    Fade(Fade),
}

impl Transition {
    /// The move from `start` through `waypoints` to a view of `target`. With
    /// `reduce_motion`, a fade from the start to the end pose of the glide.
    pub fn new(start: Pose, waypoints: &[Vec3], target: Vec3, reduce_motion: bool) -> Transition {
        let glide = Glide::new(start, waypoints, target, GlideOptions::default());
        if reduce_motion {
            Transition::Fade(Fade::new(start, glide.pose_at(glide.duration())))
        } else {
            Transition::Glide(glide)
        }
    }

    pub fn duration(&self) -> f64 {
        match self {
            Transition::Glide(g) => g.duration(),
            Transition::Fade(f) => f.duration(),
        }
    }
}

#[cfg(test)]
#[path = "glide_tests.rs"]
mod tests;
