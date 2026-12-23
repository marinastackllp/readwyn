//! Bay-local coordinates: x runs along the shelves (to the right, seen from the front), y up, z out
//! of the front. The origin is the front-left-bottom corner; the body of the bay lies at z in
//! [-depth, 0].

use std::ops::Range;

use crate::movement::Vec3;

pub const BAY_WIDTH: f64 = 0.9;
pub const BAY_HEIGHT: f64 = 2.2;
pub const BAY_DEPTH: f64 = 0.32;
pub const BAY_SHELVES: usize = 7;
pub const PLINTH: f64 = 0.08;
pub const SHELF_PITCH: f64 = 0.3;
pub const BOARD: f64 = 0.02;
pub const SIDE: f64 = 0.02;
pub const BACK: f64 = 0.01;

pub fn shelf_y(i: usize) -> f64 {
    PLINTH + i as f64 * SHELF_PITCH
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BayRole {
    Nook,
    Home(usize),
    HomeUpper(usize),
    Run(usize),
    /// 0 and 1 on the left wall from the mouth inward, 2 to 5 on the back wall from left to right,
    /// 6 and 7 on the right wall from the back outward.
    Room(usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shelf {
    pub y: f64,
    pub clear: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bay {
    pub origin: Vec3,
    pub right: Vec3,
    pub normal: Vec3,
    pub shelves: Vec<Shelf>,
    pub role: BayRole,
    pub place: Option<usize>,
    pub floor: usize,
    /// Positions in the shelf order.
    pub books: Range<usize>,
}

impl Bay {
    pub fn new(origin: Vec3, right: Vec3, normal: Vec3, role: BayRole) -> Bay {
        Bay::with_shelves(
            origin,
            right,
            normal,
            role,
            &(0..BAY_SHELVES).map(shelf_y).collect::<Vec<_>>(),
            BAY_HEIGHT,
        )
    }

    pub fn with_shelves(
        origin: Vec3,
        right: Vec3,
        normal: Vec3,
        role: BayRole,
        ys: &[f64],
        top: f64,
    ) -> Bay {
        let shelves = ys
            .iter()
            .enumerate()
            .map(|(i, &y)| {
                let above = ys.get(i + 1).copied().unwrap_or(top);
                Shelf {
                    y,
                    clear: above - BOARD - y,
                }
            })
            .collect();
        Bay {
            origin,
            right,
            normal,
            shelves,
            role,
            place: None,
            floor: 0,
            books: 0..0,
        }
    }

    pub fn up(&self) -> Vec3 {
        let (n, r) = (self.normal, self.right);
        Vec3::new(
            n.y * r.z - n.z * r.y,
            n.z * r.x - n.x * r.z,
            n.x * r.y - n.y * r.x,
        )
    }

    pub fn point(&self, x: f64, y: f64, z: f64) -> Vec3 {
        self.origin + self.right * x + self.up() * y + self.normal * z
    }

    pub fn facing(&self) -> f64 {
        self.normal.x.atan2(self.normal.z)
    }

    pub fn height(&self) -> f64 {
        self.shelves
            .last()
            .map_or(BAY_HEIGHT, |s| s.y + s.clear + BOARD)
    }

    pub fn bounds(&self, front: f64) -> (Vec3, Vec3) {
        let corners = [
            self.point(0.0, 0.0, front),
            self.point(BAY_WIDTH, 0.0, front),
            self.point(0.0, self.height(), -BAY_DEPTH),
            self.point(BAY_WIDTH, self.height(), -BAY_DEPTH),
        ];
        bounds_of(&corners)
    }

    pub fn rect(&self) -> [f64; 4] {
        let (lo, hi) = self.bounds(0.0);
        [lo.x, lo.z, hi.x, hi.z]
    }
}

pub(crate) fn bounds_of(points: &[Vec3]) -> (Vec3, Vec3) {
    let mut lo = Vec3::new(f64::MAX, f64::MAX, f64::MAX);
    let mut hi = Vec3::new(f64::MIN, f64::MIN, f64::MIN);
    for p in points {
        lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
        hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
    }
    (lo, hi)
}

#[cfg(test)]
#[path = "bay_tests.rs"]
mod tests;
