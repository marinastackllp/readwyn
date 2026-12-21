//! The collision world: the solids that stop the player (`docs/library/3d.md`,
//! "Camera and movement").
//!
//! The player is an upright cylinder: a circle of [`RADIUS`] on the floor, [`HEIGHT`]
//! tall. A solid is an axis-aligned box, or a ramp: a box whose top rises along one axis.
//! A wall at an angle is a row of small boxes. A stair is a row of boxes, one for each
//! step.

use super::{HEIGHT, RADIUS, STEP, Vec3};

/// The direction in which the top of a ramp rises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rise {
    /// A box: the top is flat.
    Flat,
    PosX,
    NegX,
    PosZ,
    NegZ,
}

/// A box, or a ramp whose top goes from `low_top` at one side to `max.y` at the other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solid {
    pub min: Vec3,
    pub max: Vec3,
    pub rise: Rise,
    pub low_top: f64,
}

impl Solid {
    pub fn cuboid(min: Vec3, max: Vec3) -> Solid {
        Solid {
            min,
            max,
            rise: Rise::Flat,
            low_top: max.y,
        }
    }

    /// A ramp over the floor rectangle of `min` and `max`. Its top rises from `low_top`
    /// to `max.y` in the direction `rise`.
    pub fn ramp(min: Vec3, max: Vec3, rise: Rise, low_top: f64) -> Solid {
        Solid {
            min,
            max,
            rise,
            low_top,
        }
    }

    fn nearest(&self, x: f64, z: f64) -> (f64, f64) {
        (
            x.clamp(self.min.x, self.max.x),
            z.clamp(self.min.z, self.max.z),
        )
    }

    /// True if the circle of the player at (x, z) overlaps the floor rectangle by more
    /// than `margin`.
    fn overlaps(&self, x: f64, z: f64, margin: f64) -> bool {
        let (nx, nz) = self.nearest(x, z);
        (x - nx).hypot(z - nz) < RADIUS - margin
    }

    /// The highest point of the top under the circle of the player at (x, z). For a ramp,
    /// this is the top at the edge of the circle on the high side.
    pub fn top_under(&self, x: f64, z: f64) -> f64 {
        let along = |p: f64, lo: f64, hi: f64| ((p - lo) / (hi - lo)).clamp(0.0, 1.0);
        let t = match self.rise {
            Rise::Flat => return self.max.y,
            Rise::PosX => along(x + RADIUS, self.min.x, self.max.x),
            Rise::NegX => 1.0 - along(x - RADIUS, self.min.x, self.max.x),
            Rise::PosZ => along(z + RADIUS, self.min.z, self.max.z),
            Rise::NegZ => 1.0 - along(z - RADIUS, self.min.z, self.max.z),
        };
        self.low_top + (self.max.y - self.low_top) * t
    }

    /// The top over the point (x, z): for a ramp, its slope there.
    fn top_at(&self, x: f64, z: f64) -> f64 {
        let along = |p: f64, lo: f64, hi: f64| ((p - lo) / (hi - lo)).clamp(0.0, 1.0);
        let t = match self.rise {
            Rise::Flat => return self.max.y,
            Rise::PosX => along(x, self.min.x, self.max.x),
            Rise::NegX => 1.0 - along(x, self.min.x, self.max.x),
            Rise::PosZ => along(z, self.min.z, self.max.z),
            Rise::NegZ => 1.0 - along(z, self.min.z, self.max.z),
        };
        self.low_top + (self.max.y - self.low_top) * t
    }

    /// True if the solid stops the circle of a player whose feet are at `feet_y`: its top
    /// is more than a step above the feet, and its bottom is below the head.
    fn blocks(&self, x: f64, z: f64, feet_y: f64) -> bool {
        self.min.y < feet_y + HEIGHT && self.top_under(x, z) > feet_y + STEP
    }

    /// The direction out of the solid and the depth of the circle inside it, on the
    /// floor. `None` if the circle does not overlap it.
    fn push_out(&self, x: f64, z: f64) -> Option<(f64, f64, f64)> {
        let (nx, nz) = self.nearest(x, z);
        let (dx, dz) = (x - nx, z - nz);
        let d = dx.hypot(dz);
        if d >= RADIUS {
            return None;
        }
        if d > 1e-9 {
            return Some((dx / d, dz / d, RADIUS - d));
        }
        // The centre is inside the rectangle: out through the nearest side.
        let sides = [
            (x - self.min.x, -1.0, 0.0),
            (self.max.x - x, 1.0, 0.0),
            (z - self.min.z, 0.0, -1.0),
            (self.max.z - z, 0.0, 1.0),
        ];
        let (dist, ox, oz) =
            sides.into_iter().fold(
                (f64::MAX, 0.0, 0.0),
                |best, s| if s.0 < best.0 { s } else { best },
            );
        Some((ox, oz, dist + RADIUS))
    }
}

/// A position out of the solids, and the normals of the contacts on the way out.
pub(crate) type Resolved = (f64, f64, Vec<(f64, f64)>);

/// The solids of one space, with a grid of 1 m cells on the floor, so that a query looks
/// only at the solids near the player.
#[derive(Debug, Clone, Default)]
pub struct World {
    solids: Vec<Solid>,
    /// The cells of the grid, row by row over z, and the cell of the first one.
    cells: Vec<Vec<u32>>,
    origin: (i32, i32),
    size: (i32, i32),
}

const CELL: f64 = 1.0;

fn cell_range(lo: f64, hi: f64) -> std::ops::RangeInclusive<i32> {
    ((lo / CELL).floor() as i32)..=((hi / CELL).floor() as i32)
}

/// How far a player may overlap a solid and still count as outside it: rounding of the
/// collision pass.
pub const TOLERANCE: f64 = 1e-4;

impl World {
    pub fn new(solids: Vec<Solid>) -> World {
        let mut world = World::default();
        for solid in solids {
            world.push(solid);
        }
        world
    }

    pub fn push(&mut self, solid: Solid) {
        self.solids.push(solid);
        let (xs, zs) = (
            cell_range(solid.min.x, solid.max.x),
            cell_range(solid.min.z, solid.max.z),
        );
        let inside = |c: i32, o: i32, n: i32| c >= o && c < o + n;
        if self.solids.len() > 1
            && inside(*xs.start(), self.origin.0, self.size.0)
            && inside(*xs.end(), self.origin.0, self.size.0)
            && inside(*zs.start(), self.origin.1, self.size.1)
            && inside(*zs.end(), self.origin.1, self.size.1)
        {
            self.add_to_cells(self.solids.len() - 1);
        } else {
            self.rebuild();
        }
    }

    fn rebuild(&mut self) {
        let lo_x = self
            .solids
            .iter()
            .map(|s| (s.min.x / CELL).floor() as i32)
            .min()
            .unwrap_or(0);
        let lo_z = self
            .solids
            .iter()
            .map(|s| (s.min.z / CELL).floor() as i32)
            .min()
            .unwrap_or(0);
        let hi_x = self
            .solids
            .iter()
            .map(|s| (s.max.x / CELL).floor() as i32)
            .max()
            .unwrap_or(0);
        let hi_z = self
            .solids
            .iter()
            .map(|s| (s.max.z / CELL).floor() as i32)
            .max()
            .unwrap_or(0);
        self.origin = (lo_x, lo_z);
        self.size = (hi_x - lo_x + 1, hi_z - lo_z + 1);
        self.cells = vec![Vec::new(); (self.size.0 * self.size.1) as usize];
        for i in 0..self.solids.len() {
            self.add_to_cells(i);
        }
    }

    fn add_to_cells(&mut self, i: usize) {
        let s = self.solids[i];
        for cx in cell_range(s.min.x, s.max.x) {
            for cz in cell_range(s.min.z, s.max.z) {
                let k = self.cell_index(cx, cz).expect("a solid is inside the grid");
                self.cells[k].push(i as u32);
            }
        }
    }

    fn cell_index(&self, cx: i32, cz: i32) -> Option<usize> {
        let (x, z) = (cx - self.origin.0, cz - self.origin.1);
        (x >= 0 && z >= 0 && x < self.size.0 && z < self.size.1)
            .then(|| (z * self.size.0 + x) as usize)
    }

    pub fn solids(&self) -> &[Solid] {
        &self.solids
    }

    /// The solids whose floor rectangle can overlap the circle of the player at (x, z).
    /// A solid in more than one cell of the query counts once: in the first of its cells.
    fn near(&self, x: f64, z: f64) -> impl Iterator<Item = &Solid> {
        self.within(x, z, RADIUS)
    }

    /// The solids whose floor rectangle can come within `r` of (x, z).
    fn within(&self, x: f64, z: f64, r: f64) -> impl Iterator<Item = &Solid> {
        let xs = cell_range(x - r, x + r);
        let zs = cell_range(z - r, z + r);
        let (x0, z0) = (*xs.start(), *zs.start());
        xs.flat_map(move |cx| zs.clone().map(move |cz| (cx, cz)))
            .filter_map(|(cx, cz)| self.cell_index(cx, cz).map(|k| ((cx, cz), &self.cells[k])))
            .flat_map(move |((cx, cz), list)| {
                list.iter()
                    .map(|&i| &self.solids[i as usize])
                    .filter(move |s| {
                        let first_x = ((s.min.x / CELL).floor() as i32).max(x0);
                        let first_z = ((s.min.z / CELL).floor() as i32).max(z0);
                        (first_x, first_z) == (cx, cz)
                    })
            })
    }

    /// The highest top under the circle of the player at (x, z) that is not above
    /// `limit`. `None` if no solid is under the circle.
    pub fn ground(&self, x: f64, z: f64, limit: f64) -> Option<f64> {
        self.near(x, z)
            .filter(|s| s.overlaps(x, z, TOLERANCE))
            .map(|s| s.top_under(x, z))
            .filter(|top| *top <= limit + 1e-9)
            .reduce(f64::max)
    }

    /// The lowest bottom above `from` of a solid over the circle of the player at (x, z):
    /// the ceiling for a jump.
    pub fn ceiling(&self, x: f64, z: f64, from: f64) -> Option<f64> {
        self.near(x, z)
            .filter(|s| s.overlaps(x, z, TOLERANCE) && s.min.y >= from - 1e-9)
            .map(|s| s.min.y)
            .reduce(f64::min)
    }

    /// True if the point `p` is inside a solid or less than `margin` from it: for
    /// example an eye that would see through a surface in front of the near plane.
    pub fn is_near(&self, p: Vec3, margin: f64) -> bool {
        self.within(p.x, p.z, margin).any(|s| {
            p.x > s.min.x - margin
                && p.x < s.max.x + margin
                && p.z > s.min.z - margin
                && p.z < s.max.z + margin
                && p.y > s.min.y - margin
                && p.y < s.top_at(p.x, p.z) + margin
        })
    }

    /// Where the segment from `from` to `to` first enters a solid, as a share of its length
    /// (0 to 1). `None` if it meets no solid. A ramp counts as its box. For example, the
    /// part of the way from the eye to the book in the hand that is in the open.
    pub fn segment_hit(&self, from: Vec3, to: Vec3) -> Option<f64> {
        let d = to - from;
        let reach = (to - from).flat_length() / 2.0;
        let mid = from + d * 0.5;
        self.within(mid.x, mid.z, reach + 1e-6)
            .filter_map(|s| {
                let (mut t0, mut t1) = (0.0f64, 1.0f64);
                for (o, v, lo, hi) in [
                    (from.x, d.x, s.min.x, s.max.x),
                    (from.y, d.y, s.min.y, s.max.y),
                    (from.z, d.z, s.min.z, s.max.z),
                ] {
                    if v.abs() < 1e-12 {
                        if o <= lo || o >= hi {
                            return None;
                        }
                        continue;
                    }
                    let (a, b) = ((lo - o) / v, (hi - o) / v);
                    t0 = t0.max(a.min(b));
                    t1 = t1.min(a.max(b));
                }
                (t0 < t1).then_some(t0)
            })
            .reduce(f64::min)
    }

    /// True if a player with the feet at `feet` stands inside a solid: the circle
    /// overlaps it, and its height overlaps the body above the feet.
    pub fn is_inside(&self, feet: Vec3) -> bool {
        self.near(feet.x, feet.z).any(|s| {
            s.overlaps(feet.x, feet.z, TOLERANCE)
                && s.min.y < feet.y + HEIGHT - TOLERANCE
                && s.top_under(feet.x, feet.z) > feet.y + TOLERANCE
        })
    }

    /// True if the point `p` lies inside a solid: under its top and above its bottom. The
    /// eye of a camera must never be there.
    pub fn contains(&self, p: Vec3) -> bool {
        let xs = cell_range(p.x, p.x);
        let zs = cell_range(p.z, p.z);
        let cell = self.cell_index(*xs.start(), *zs.start());
        cell.is_some_and(|k| {
            self.cells[k].iter().any(|&i| {
                let s = &self.solids[i as usize];
                p.x > s.min.x
                    && p.x < s.max.x
                    && p.z > s.min.z
                    && p.z < s.max.z
                    && p.y > s.min.y
                    && p.y < s.max.y.min(s.top_under(p.x, p.z).max(s.low_top))
            })
        })
    }

    /// True if the solids let a player with the feet at height `feet_y` stand at (x, z):
    /// no solid blocks there.
    pub fn is_free(&self, x: f64, z: f64, feet_y: f64) -> bool {
        !self
            .near(x, z)
            .any(|s| s.overlaps(x, z, TOLERANCE) && s.blocks(x, z, feet_y))
    }

    /// Moves the circle at (x, z) out of the solids that block a player with the feet at
    /// `feet_y`. Returns the new position and the normals of the contacts. `None` if the
    /// circle is still blocked after a few passes (a gap narrower than the player).
    pub(crate) fn resolve(&self, mut x: f64, mut z: f64, feet_y: f64) -> Option<Resolved> {
        let mut normals = Vec::new();
        for _ in 0..8 {
            let deepest = self
                .near(x, z)
                .filter(|s| s.blocks(x, z, feet_y))
                .filter_map(|s| s.push_out(x, z))
                .filter(|&(_, _, depth)| depth > TOLERANCE / 2.0)
                .reduce(|a, b| if b.2 > a.2 { b } else { a });
            let Some((nx, nz, depth)) = deepest else {
                return Some((x, z, normals));
            };
            x += nx * (depth + TOLERANCE / 4.0);
            z += nz * (depth + TOLERANCE / 4.0);
            normals.push((nx, nz));
        }
        self.is_free(x, z, feet_y).then_some((x, z, normals))
    }
}

#[cfg(test)]
#[path = "world_tests.rs"]
mod tests;
