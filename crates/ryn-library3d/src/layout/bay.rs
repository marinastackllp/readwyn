//! One bay: a bookcase unit of 0.9 × 2.2 × 0.32 m with 7 shelves (`docs/library/3d.md`,
//! "The bay").
//!
//! Bay-local coordinates: x runs along the shelves (to the right, seen from the front),
//! y up, z out of the front. The origin is the front-left-bottom corner; the body of the
//! bay lies at z in [-depth, 0].

use std::ops::Range;

use crate::movement::Vec3;

pub const BAY_WIDTH: f64 = 0.9;
pub const BAY_HEIGHT: f64 = 2.2;
pub const BAY_DEPTH: f64 = 0.32;
pub const BAY_SHELVES: usize = 7;
/// The height of the plinth: the top of the lowest shelf.
pub const PLINTH: f64 = 0.08;
/// From the top of one shelf to the top of the next.
pub const SHELF_PITCH: f64 = 0.3;
/// The thickness of a shelf board.
pub const BOARD: f64 = 0.02;
/// The thickness of a side panel.
pub const SIDE: f64 = 0.02;
/// The thickness of the back panel.
pub const BACK: f64 = 0.01;

/// The top of shelf `i` in bay-local y (0 is the lowest shelf).
pub fn shelf_y(i: usize) -> f64 {
    PLINTH + i as f64 * SHELF_PITCH
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BayRole {
    Nook,
    /// A bay of the wall of shelving of the home library, 0 to 5 from the left.
    Home(usize),
    /// A column of the upper tier of the home library, above bay `n`.
    HomeUpper(usize),
    /// Bay `k` of a run of the gallery library, from the left.
    Run(usize),
    /// The bay place `slot` (0 to 7) of a book room of the grand hall: 0 and 1 on the left
    /// wall from the mouth inward, 2 to 5 on the back wall from left to right, 6 and 7 on
    /// the right wall from the back outward.
    Room(usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shelf {
    /// The top of the shelf board, in bay-local y.
    pub y: f64,
    /// The free height above the shelf, to the board above.
    pub clear: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bay {
    /// The front-left-bottom corner.
    pub origin: Vec3,
    /// The unit vector along the shelves.
    pub right: Vec3,
    /// The unit vector out of the front.
    pub normal: Vec3,
    pub shelves: Vec<Shelf>,
    pub role: BayRole,
    /// The run (gallery library) or the room (grand hall) that holds the bay: an index
    /// into [`super::Library3d::places`].
    pub place: Option<usize>,
    pub floor: usize,
    /// The positions in the shelf order of the books in this bay.
    pub books: Range<usize>,
}

impl Bay {
    /// A bay of 7 shelves.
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

    /// A bay with its own shelves at the bay-local heights `ys`, under a top at `top`.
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

    /// The unit vector up: normal × right.
    pub fn up(&self) -> Vec3 {
        let (n, r) = (self.normal, self.right);
        Vec3::new(
            n.y * r.z - n.z * r.y,
            n.z * r.x - n.x * r.z,
            n.x * r.y - n.y * r.x,
        )
    }

    /// A world point from bay-local coordinates.
    pub fn point(&self, x: f64, y: f64, z: f64) -> Vec3 {
        self.origin + self.right * x + self.up() * y + self.normal * z
    }

    /// The turn about y that takes local +z to the front of the bay: the facing of an
    /// object that stands in the bay.
    pub fn facing(&self) -> f64 {
        self.normal.x.atan2(self.normal.z)
    }

    /// The height of the body of the bay: the top of its highest shelf space.
    pub fn height(&self) -> f64 {
        self.shelves
            .last()
            .map_or(BAY_HEIGHT, |s| s.y + s.clear + BOARD)
    }

    /// The world box of the body of the bay, from `front` in front of it to its back.
    pub fn bounds(&self, front: f64) -> (Vec3, Vec3) {
        let corners = [
            self.point(0.0, 0.0, front),
            self.point(BAY_WIDTH, 0.0, front),
            self.point(0.0, self.height(), -BAY_DEPTH),
            self.point(BAY_WIDTH, self.height(), -BAY_DEPTH),
        ];
        bounds_of(&corners)
    }

    /// The floor rectangle of the body of the bay: (x0, z0, x1, z1).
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
