use crate::movement::{EYE, Pose, VIEW_FOV_DEGREES, Vec3, World};

use super::path;
use super::scene::{Architecture, FurnitureKind, facing_right, facing_vector};

pub const READ_REACH: f64 = 12.0;
pub const SEAT_BACK: f64 = 0.42;
pub const SEAT_UP: f64 = 0.44;
/// Half sizes for the widest open book (two covers of 0.24 m) and the tallest (0.27 m).
pub const CLEAR_ACROSS: f64 = 0.26;
pub const CLEAR_ALONG: f64 = 0.16;
/// Half of the 1 m top that `Builder::reading_table` of ryn-scene3d builds.
pub const READING_TABLE_HALF: f64 = 0.5;
const TABLE_SPOT: f64 = 0.27;
const STAND_MARGIN: f64 = 0.1;
pub const ARMCHAIR_EYE: f64 = 1.08;
pub const ARMCHAIR_FORWARD: f64 = 0.02;
pub const HOLD_FORWARD: f64 = 0.36;
pub const HOLD_DOWN: f64 = 0.22;
/// So that the room shows over the pages.
const HOLD_LOOK_UP: f64 = 0.06;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    ReadingTable,
    Desk,
    SideTable,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReadingPlace {
    pub surface: Surface,
    pub furniture: usize,
    pub floor_y: f64,
    pub spot: Vec3,
    pub facing: Vec3,
    pub eye: Vec3,
    pub hold: Option<Vec3>,
    pub look: Vec3,
    pub stand: Vec3,
}

impl ReadingPlace {
    /// At a reading table, the view ends at the near edge of the top: the floor under the table
    /// lies in deep shade, and it was a black band across the bottom of the picture.
    pub fn seated(&self) -> Pose {
        Pose::looking_at(self.eye, self.look)
    }

    pub fn book(&self) -> Vec3 {
        self.hold.unwrap_or(self.spot)
    }

    pub fn in_hands(&self) -> bool {
        self.hold.is_some()
    }

    pub fn right(&self) -> Vec3 {
        Vec3::new(-self.facing.z, 0.0, self.facing.x)
    }

    pub fn covers(&self, p: Vec3, radius: f64) -> bool {
        let d = p - self.spot;
        if d.y.abs() > 0.3 {
            return false;
        }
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
    pub place: usize,
    pub route: super::Route,
    pub length: f64,
}

fn flat_unit(v: Vec3) -> Vec3 {
    let l = v.flat_length().max(1e-9);
    Vec3::new(v.x / l, 0.0, v.z / l)
}

/// The reader in an armchair holds the book: a view down at the low side table, at about 45°, did
/// not read as a person in an armchair.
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
                // Between each two lamps, which stand on the middle line
                // (`Architecture::reading_table`).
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
                let top = floor_y + f.size.y;
                let front = f.size.z / 2.0;
                let spot = Vec3::new(f.position.x, top, f.position.z) + z * (front - 0.16);
                let seat = Vec3::new(f.position.x, floor_y, f.position.z) + z * (front + 0.4);
                add(Surface::Desk, spot, z * -1.0, seat, z);
            }
            FurnitureKind::SideTable if side_tables => {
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
    Vec3::new(spot.x, eye.y - to_spot * down.tan(), spot.z)
}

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
