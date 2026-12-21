//! The places to read (`docs/library/3d.md`, "Reading at a table"): a reading table, a
//! writing desk, or a side table by an armchair, with the seat in front of it. "Read"
//! carries the book to the nearest of them that the user can walk to, lays it down there
//! and opens it, or, in the armchair, opens it in the hands.

use crate::movement::{EYE, Pose, VIEW_FOV_DEGREES, Vec3, World};

use super::path;
use super::scene::{Architecture, FurnitureKind, facing_right, facing_vector};

/// The longest walk to a place to read. A table farther away is not "near": the book
/// opens in the hand.
pub const READ_REACH: f64 = 12.0;
/// How far the eye of a seated reader is back from the book, along the table, and how high
/// it is above the top of the table: the reader looks down at the book at about 46°.
pub const SEAT_BACK: f64 = 0.42;
pub const SEAT_UP: f64 = 0.44;
/// The half size of the part of the top that the open book takes, across the view of the
/// reader and along it: the widest open book (two covers of 0.24 m) and the tallest
/// (0.27 m), with a little room. Nothing else stands there.
pub const CLEAR_ACROSS: f64 = 0.26;
pub const CLEAR_ALONG: f64 = 0.16;
/// The half width of the top of a reading table (`Builder::reading_table` of ryn-scene3d
/// builds a top of 1 m).
pub const READING_TABLE_HALF: f64 = 0.5;
/// The spot of the book at a reading table: this far in from the middle line, toward the
/// reader.
const TABLE_SPOT: f64 = 0.27;
/// The room that the stand point keeps beyond the radius of the player, as a glide does.
const STAND_MARGIN: f64 = 0.1;
/// The eye of a reader who sits back in an armchair: this high above the floor (a soft
/// seat about 0.42 m high, and the eye about 0.68 m above it), and this far in front of
/// the middle of the armchair (over the seat, in front of the back).
pub const ARMCHAIR_EYE: f64 = 1.08;
pub const ARMCHAIR_FORWARD: f64 = 0.02;
/// The open book in the hands of a reader in an armchair: the middle of its spine this far
/// in front of the eye and this far below it, about 0.42 m away and 31° down, its pages
/// tilted toward the face.
pub const HOLD_FORWARD: f64 = 0.36;
pub const HOLD_DOWN: f64 = 0.22;
/// The seated view in an armchair looks this far above the book, so that the room shows
/// over the pages.
const HOLD_LOOK_UP: f64 = 0.06;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    ReadingTable,
    Desk,
    /// A side table, read from the armchair beside it.
    SideTable,
}

/// A place to read: where the book lies, and the seat in front of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReadingPlace {
    pub surface: Surface,
    /// The index of the furniture in [`Architecture::furniture`].
    pub furniture: usize,
    pub floor_y: f64,
    /// The middle of the spine of the open book, on the top of the furniture.
    pub spot: Vec3,
    /// The direction in which the reader looks at the book, flat (a unit vector).
    pub facing: Vec3,
    pub eye: Vec3,
    /// In an armchair: the middle of the spine of the book open in the hands. The reader
    /// does not lay the book on the side table.
    pub hold: Option<Vec3>,
    /// The point at which the seated view looks: the spot, or at a reading table a point a
    /// little beyond it, so that the view ends at the near edge of the top (see
    /// [`ReadingPlace::seated`]).
    pub look: Vec3,
    /// The place at eye height where the walk ends, before the reader sits down: free for
    /// the player, with the room of a glide.
    pub stand: Vec3,
}

impl ReadingPlace {
    /// The seated view: from the eye, looking at [`ReadingPlace::look`]. At a reading table
    /// the lowest ray of a view of [`VIEW_FOV_DEGREES`] meets the near edge of the top: the
    /// floor under a long table lies in the deep shade of the top and of the bench or the
    /// chairs pushed under it, where a reader sees their own lap, and it was a black band
    /// across the bottom of the picture.
    pub fn seated(&self) -> Pose {
        Pose::looking_at(self.eye, self.look)
    }

    /// The middle of the spine of the open book: on the top, or in the hands.
    pub fn book(&self) -> Vec3 {
        self.hold.unwrap_or(self.spot)
    }

    pub fn in_hands(&self) -> bool {
        self.hold.is_some()
    }

    /// The direction to the right of the reader, flat.
    pub fn right(&self) -> Vec3 {
        Vec3::new(-self.facing.z, 0.0, self.facing.x)
    }

    /// True if a thing of radius `radius` at `p` (on the top of the furniture) stands in
    /// the part of the top that the open book takes. That part stays free: the layout takes
    /// the objects out of it, and the dressing of the scene puts nothing there
    /// (`Builder::on_reading_spot` of ryn-scene3d). A side table that is a place to read
    /// holds nothing else.
    pub fn covers(&self, p: Vec3, radius: f64) -> bool {
        let d = p - self.spot;
        if d.y.abs() > 0.3 {
            return false;
        }
        // At a side table, the clear part lies along the way from the armchair to the table.
        let facing = if self.in_hands() {
            let chair = self.eye - self.facing * ARMCHAIR_FORWARD;
            flat_unit(self.spot - chair)
        } else {
            self.facing
        };
        let right = Vec3::new(-facing.z, 0.0, facing.x);
        let across = d.dot(right).abs();
        let along = d.dot(facing).abs();
        across < CLEAR_ACROSS + radius && along < CLEAR_ALONG + radius
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReadRoute {
    /// The index of the place in [`super::Library3d::reading_places`].
    pub place: usize,
    /// The way-points at eye height to the stand point, then the eye of the seat; the
    /// route ends looking at the spot of the book.
    pub route: super::Route,
    /// The length of the walk to the stand point.
    pub length: f64,
}

fn flat_unit(v: Vec3) -> Vec3 {
    let l = v.flat_length().max(1e-9);
    Vec3::new(v.x / l, 0.0, v.z / l)
}

/// The places to read of a layout.
///
/// - A reading table: a place on each side between each two of its lamps. The reader looks
///   across the table.
/// - A writing desk: a place in front of its chair. A desk keeps the view of the spot,
///   because the floor beside it is lit.
/// - A side table with an armchair beside it (at most 1.4 m away): only in the tiers without
///   reading tables (`side_tables`), the nook and the home library. The reader sits back in
///   the armchair and opens the book in the hands, not on the low side table
///   ([`ReadingPlace::hold`]). From a seat over the side table, the camera looked down at
///   the low table at about 45°, and that view did not read as a person in an armchair.
pub(crate) fn places(arch: &Architecture, world: &World, side_tables: bool) -> Vec<ReadingPlace> {
    let mut out = Vec::new();
    for (i, f) in arch.furniture.iter().enumerate() {
        let (z, x) = (facing_vector(f.facing), facing_right(f.facing));
        let floor_y = f.position.y;
        let mut add = |surface: Surface, spot: Vec3, facing: Vec3, seat: Vec3, approach: Vec3| {
            if let Some(place) = place(world, surface, i, floor_y, spot, facing, seat, approach) {
                out.push(place);
            }
        };
        match f.kind {
            FurnitureKind::ReadingTable { .. } => {
                // A place on each side between each two lamps (the lamps stand on the
                // middle line, `Architecture::reading_table`).
                let length = f.size.z;
                let lamps = (length / 1.1).round().max(2.0) as usize;
                let top = floor_y + 0.76;
                for j in 0..lamps - 1 {
                    let along = -length / 2.0 + length * (j + 1) as f64 / lamps as f64;
                    for side in [-1.0, 1.0] {
                        let base = f.position + z * along;
                        let spot = Vec3::new(base.x, top, base.z) + x * (side * TABLE_SPOT);
                        let out_of_table = x * side;
                        let seat = Vec3::new(base.x, floor_y, base.z) + x * (side * 0.85);
                        add(
                            Surface::ReadingTable,
                            spot,
                            out_of_table * -1.0,
                            seat,
                            out_of_table,
                        );
                    }
                }
            }
            FurnitureKind::Desk => {
                // The chair stands in front of the desk (local +z).
                let top = floor_y + f.size.y;
                let front = f.size.z / 2.0;
                let spot = Vec3::new(f.position.x, top, f.position.z) + z * (front - 0.16);
                let seat = Vec3::new(f.position.x, floor_y, f.position.z) + z * (front + 0.4);
                add(Surface::Desk, spot, z * -1.0, seat, z);
            }
            FurnitureKind::SideTable if side_tables => {
                // Read from the nearest armchair beside it.
                let chair = arch
                    .furniture
                    .iter()
                    .filter(|c| c.kind == FurnitureKind::Armchair)
                    .filter(|c| (c.position.y - floor_y).abs() < 0.1)
                    .map(|c| (c.position.distance(f.position), c))
                    .filter(|(d, _)| *d < 1.4)
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, chair)) = chair {
                    let to_table = flat_unit(f.position - chair.position);
                    let top = floor_y + f.size.y.max(0.45);
                    let spot = Vec3::new(f.position.x, top, f.position.z) - to_table * 0.02;
                    let facing = facing_vector(chair.facing);
                    if let Some(place) =
                        armchair_place(world, i, floor_y, spot, chair.position, facing)
                    {
                        out.push(place);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// The point to look at from `eye` so that the lowest ray of the view meets the plane of
/// the top 1 cm inside its near edge, `edge` metres from `spot` toward the reader; `spot` if
/// the view of the spot shows no floor already.
fn frame_to_edge(eye: Vec3, spot: Vec3, edge: f64) -> Vec3 {
    let h = eye.y - spot.y;
    let to_spot = (spot - eye).flat_length();
    let to_edge = (to_spot - edge + 0.01).max(0.01);
    let half = VIEW_FOV_DEGREES.to_radians() / 2.0;
    let down = (h / to_edge).atan() - half;
    let at_spot = (h / to_spot).atan();
    if down >= at_spot {
        return spot;
    }
    // The point above the spot on the ray of that pitch.
    Vec3::new(spot.x, eye.y - to_spot * down.tan(), spot.z)
}

/// The place to read at `spot`, if the player can stand near its seat.
#[allow(clippy::too_many_arguments)]
fn place(
    world: &World,
    surface: Surface,
    furniture: usize,
    floor_y: f64,
    spot: Vec3,
    facing: Vec3,
    seat: Vec3,
    approach: Vec3,
) -> Option<ReadingPlace> {
    let mut eye = spot - facing * SEAT_BACK + Vec3::new(0.0, SEAT_UP, 0.0);
    // Over the back of a seat, not in it.
    for _ in 0..6 {
        if !world.contains(eye) {
            break;
        }
        eye.y += 0.05;
    }
    if world.contains(eye) {
        return None;
    }
    let stand = stand_point(world, floor_y, seat, approach)?;
    let look = match surface {
        Surface::ReadingTable => frame_to_edge(eye, spot, READING_TABLE_HALF - TABLE_SPOT),
        Surface::Desk | Surface::SideTable => spot,
    };
    Some(ReadingPlace {
        surface,
        furniture,
        floor_y,
        spot,
        facing,
        eye,
        hold: None,
        look,
        stand,
    })
}

/// The stand point at eye height: in front of the seat, as near to it as the furniture
/// lets the player stand with the room of a glide.
fn stand_point(world: &World, floor_y: f64, seat: Vec3, approach: Vec3) -> Option<Vec3> {
    let side = Vec3::new(-approach.z, 0.0, approach.x);
    let mut best: Option<(f64, Vec3)> = None;
    for step in 0..=12 {
        let d = 0.4 + 0.1 * f64::from(step);
        for lateral in [0.0, -0.3, 0.3, -0.6, 0.6, -0.9, 0.9] {
            let p = seat + approach * d + side * lateral;
            let cost = d + 1.5 * f64::abs(lateral);
            if best.is_some_and(|(c, _)| c <= cost) {
                continue;
            }
            if path::clear(world, p.x, p.z, floor_y, STAND_MARGIN) {
                best = Some((cost, p));
            }
        }
    }
    let (_, stand) = best?;
    Some(Vec3::new(stand.x, floor_y + EYE, stand.z))
}

/// The place to read in the armchair at `chair` (its middle on the floor), which faces
/// `facing`, beside the side table with the spot `spot`: the reader sits back in the
/// armchair and opens the book in the hands. The side table keeps its top free.
fn armchair_place(
    world: &World,
    furniture: usize,
    floor_y: f64,
    spot: Vec3,
    chair: Vec3,
    facing: Vec3,
) -> Option<ReadingPlace> {
    let up = Vec3::new(0.0, 1.0, 0.0);
    let eye = Vec3::new(chair.x, floor_y + ARMCHAIR_EYE, chair.z) + facing * ARMCHAIR_FORWARD;
    let hold = eye + facing * HOLD_FORWARD - up * HOLD_DOWN;
    // The hands are over the knees, inside the box of the armchair: only the eye counts.
    if world.contains(eye) {
        return None;
    }
    let stand = stand_point(world, floor_y, chair, facing)?;
    Some(ReadingPlace {
        surface: Surface::SideTable,
        furniture,
        floor_y,
        spot,
        facing,
        eye,
        hold: Some(hold),
        look: hold + up * HOLD_LOOK_UP,
        stand,
    })
}
