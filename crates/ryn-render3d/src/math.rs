//! The small amount of linear algebra that the renderer needs: vectors, column-major 4×4
//! matrices in the layout of Metal's `float4x4`, the camera, and frustum culling.
//!
//! The world is right-handed with +y up, in metres. Clip space is Metal's: x and y in
//! [-1, 1] with +y up, z in [0, 1]. The camera uses reverse Z: the near plane maps to
//! z = 1 and the far plane to z = 0 (docs/engine/render3d.md, "Depth").

use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);
    pub const Y: Vec3 = Vec3::new(0.0, 1.0, 0.0);

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// The unit vector in the same direction. A zero vector stays zero.
    pub fn normalize(self) -> Vec3 {
        let len = self.length();
        if len > 0.0 { self * (1.0 / len) } else { self }
    }

    pub fn abs(self) -> Vec3 {
        Vec3::new(self.x.abs(), self.y.abs(), self.z.abs())
    }

    pub fn min(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }

    pub fn max(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }

    pub fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

impl From<[f32; 3]> for Vec3 {
    fn from(a: [f32; 3]) -> Self {
        Vec3::new(a[0], a[1], a[2])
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

impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, s: f32) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }
}

impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}

/// Rotates `v` by the unit quaternion `q` (x, y, z, w).
pub fn rotate(q: [f32; 4], v: Vec3) -> Vec3 {
    let u = Vec3::new(q[0], q[1], q[2]);
    let w = q[3];
    let t = u.cross(v) * 2.0;
    v + t * w + u.cross(t)
}

pub fn quat_from_yaw(angle: f32) -> [f32; 4] {
    let (s, c) = (angle * 0.5).sin_cos();
    [0.0, s, 0.0, c]
}

/// A 4×4 matrix, column-major: `cols[c][r]`, as Metal's `float4x4`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Mat4 {
    pub cols: [[f32; 4]; 4],
}

impl Mat4 {
    pub const IDENTITY: Mat4 = Mat4 {
        cols: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };

    pub fn at(&self, r: usize, c: usize) -> f32 {
        self.cols[c][r]
    }

    pub fn row(&self, r: usize) -> [f32; 4] {
        [
            self.cols[0][r],
            self.cols[1][r],
            self.cols[2][r],
            self.cols[3][r],
        ]
    }

    /// A view matrix whose rows are the camera axes `right`, `up`, and `back`, for a camera
    /// at `eye`. The camera looks along -`back`.
    pub fn from_axes(eye: Vec3, right: Vec3, up: Vec3, back: Vec3) -> Mat4 {
        Mat4 {
            cols: [
                [right.x, up.x, back.x, 0.0],
                [right.y, up.y, back.y, 0.0],
                [right.z, up.z, back.z, 0.0],
                [-right.dot(eye), -up.dot(eye), -back.dot(eye), 1.0],
            ],
        }
    }

    /// A right-handed view matrix for a camera at `eye` that looks along `forward`.
    pub fn look_to(eye: Vec3, forward: Vec3, up: Vec3) -> Mat4 {
        let back = (-forward).normalize();
        let mut right = up.cross(back);
        if right.length() < 1e-6 {
            right = Vec3::new(1.0, 0.0, 0.0).cross(back);
        }
        let right = right.normalize();
        let up = back.cross(right);
        Mat4::from_axes(eye, right, up, back)
    }

    /// A perspective projection with reverse Z: `near` maps to z = 1, `far` to z = 0. The
    /// depth test is "greater". Reverse Z with Depth32Float keeps the depth precise far from
    /// the camera, for the long views of the grand hall.
    pub fn perspective_reverse_z(fov_y: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
        let f = 1.0 / (fov_y * 0.5).tan();
        let a = near / (far - near);
        let b = far * near / (far - near);
        Mat4 {
            cols: [
                [f / aspect, 0.0, 0.0, 0.0],
                [0.0, f, 0.0, 0.0],
                [0.0, 0.0, a, -1.0],
                [0.0, 0.0, b, 0.0],
            ],
        }
    }

    /// An orthographic projection of the view-space box, with z in [0, 1] from `near` to
    /// `far` (no reverse Z: the shadow map uses it).
    pub fn orthographic(l: f32, r: f32, b: f32, t: f32, near: f32, far: f32) -> Mat4 {
        Mat4 {
            cols: [
                [2.0 / (r - l), 0.0, 0.0, 0.0],
                [0.0, 2.0 / (t - b), 0.0, 0.0],
                [0.0, 0.0, -1.0 / (far - near), 0.0],
                [
                    -(r + l) / (r - l),
                    -(t + b) / (t - b),
                    -near / (far - near),
                    1.0,
                ],
            ],
        }
    }

    pub fn mul(&self, o: &Mat4) -> Mat4 {
        let mut cols = [[0.0; 4]; 4];
        for (c, col) in cols.iter_mut().enumerate() {
            for (r, v) in col.iter_mut().enumerate() {
                *v = (0..4).map(|k| self.cols[k][r] * o.cols[c][k]).sum();
            }
        }
        Mat4 { cols }
    }

    pub fn transform(&self, p: Vec3) -> [f32; 4] {
        let mut out = [0.0; 4];
        for (r, v) in out.iter_mut().enumerate() {
            *v = self.cols[0][r] * p.x
                + self.cols[1][r] * p.y
                + self.cols[2][r] * p.z
                + self.cols[3][r];
        }
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub const EMPTY: Aabb = Aabb {
        min: Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY),
        max: Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY),
    };

    pub fn add_point(&mut self, p: Vec3) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }

    pub fn union(&mut self, o: &Aabb) {
        self.min = self.min.min(o.min);
        self.max = self.max.max(o.max);
    }

    pub fn is_empty(&self) -> bool {
        self.min.x > self.max.x
    }

    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn half_extent(&self) -> Vec3 {
        (self.max - self.min) * 0.5
    }

    pub fn of_rotated_box(center: Vec3, q: [f32; 4], size: Vec3) -> Aabb {
        let h = size * 0.5;
        let ax = rotate(q, Vec3::new(h.x, 0.0, 0.0)).abs();
        let ay = rotate(q, Vec3::new(0.0, h.y, 0.0)).abs();
        let az = rotate(q, Vec3::new(0.0, 0.0, h.z)).abs();
        let e = ax + ay + az;
        Aabb {
            min: center - e,
            max: center + e,
        }
    }
}

/// The six planes of a view frustum, each as (a, b, c, d) with a·x + b·y + c·z + d ≥ 0
/// inside.
#[derive(Clone, Copy, Debug)]
pub struct Frustum {
    planes: [[f32; 4]; 6],
}

impl Frustum {
    /// The frustum of a view-projection matrix with Metal clip space (z in [0, w]).
    pub fn from_view_projection(m: &Mat4) -> Frustum {
        let r0 = m.row(0);
        let r1 = m.row(1);
        let r2 = m.row(2);
        let r3 = m.row(3);
        let add = |a: [f32; 4], b: [f32; 4]| [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]];
        let sub = |a: [f32; 4], b: [f32; 4]| [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]];
        Frustum {
            planes: [
                add(r3, r0),
                sub(r3, r0),
                add(r3, r1),
                sub(r3, r1),
                r2,
                sub(r3, r2),
            ],
        }
    }

    /// False only if the box is fully outside one plane. The test is conservative: a box
    /// near a corner of the frustum can pass while it is outside.
    pub fn intersects(&self, b: &Aabb) -> bool {
        self.planes.iter().all(|p| {
            let x = if p[0] >= 0.0 { b.max.x } else { b.min.x };
            let y = if p[1] >= 0.0 { b.max.y } else { b.min.y };
            let z = if p[2] >= 0.0 { b.max.z } else { b.min.z };
            p[0] * x + p[1] * y + p[2] * z + p[3] >= 0.0
        })
    }
}

/// A first-person camera. Yaw 0 looks along -z; a positive yaw turns to the left (counter-
/// clockwise seen from above). A positive pitch looks up. Angles are in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub position: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    /// The vertical field of view, in radians.
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
    /// A vertical shift of the lens, as a fraction of the half height of the picture:
    /// positive shows more above, as a shift lens of an architectural camera does. With
    /// the pitch 0, the verticals of the room stay vertical in the picture. The screen-space
    /// occlusion takes the shift into account when it finds the point of a pixel.
    pub shift: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            position: [0.0, 1.65, 0.0],
            yaw: 0.0,
            pitch: 0.0,
            fov_y: 55f32.to_radians(),
            near: 0.05,
            far: 200.0,
            shift: 0.0,
        }
    }
}

impl Camera {
    pub fn forward(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(-sy * cp, sp, -cy * cp)
    }

    pub fn view(&self) -> Mat4 {
        Mat4::look_to(self.position.into(), self.forward(), Vec3::Y)
    }

    pub fn projection(&self, aspect: f32) -> Mat4 {
        let mut p = Mat4::perspective_reverse_z(self.fov_y, aspect, self.near, self.far);
        // The picture moves down by `shift` of its half height: clip y gains shift × w,
        // and w is minus the view z.
        p.cols[2][1] += self.shift;
        p
    }

    /// The camera of a photograph of the view of `pitch`: level, with the lens shifted so
    /// that the picture shows what the pitch shows in its middle, and the verticals stay
    /// vertical. A pitch beyond `max_shift_pitch` keeps the rest as a pitch.
    pub fn levelled(self, max_shift_pitch: f32) -> Camera {
        let shifted = self.pitch.clamp(-max_shift_pitch, max_shift_pitch);
        Camera {
            pitch: self.pitch - shifted,
            shift: shifted.tan() / (self.fov_y / 2.0).tan(),
            ..self
        }
    }

    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        self.projection(aspect).mul(&self.view())
    }

    /// The pixel of an image of `width` × `height` where the world point `p` appears, with
    /// (0, 0) at the top left. `None` if the point is behind the camera.
    pub fn project(&self, p: [f32; 3], width: u32, height: u32) -> Option<[f32; 2]> {
        let clip = self
            .view_projection(width as f32 / height as f32)
            .transform(p.into());
        if clip[3] <= 0.0 {
            return None;
        }
        let x = clip[0] / clip[3];
        let y = clip[1] / clip[3];
        Some([
            (x * 0.5 + 0.5) * width as f32,
            (0.5 - y * 0.5) * height as f32,
        ])
    }
}

#[cfg(test)]
#[path = "math_tests.rs"]
mod tests;
