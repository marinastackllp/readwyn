//! The furnishing of the grand hall (`docs/library/3d.md`, "Grand hall"): the reading rooms,
//! the things beside the bays of the book rooms, the pieces along the walls of the hall and
//! of the galleries, and the corners beside the stair. Each room is furnished as people use
//! it: no two neighbours alike, and nothing mirrored about its middle.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::movement::Vec3;

use super::draft::{Draft, v};
use super::hall::{HallShape, ROOM_DEPTH, ROOM_HEIGHT, ROOM_WIDTH, STOREY, WALL};
use super::nook::{plant_size, vase_size};
use super::scene::{FurnitureKind, ObjectKind, Seats};

/// The sizes of the new furniture: width, height, depth.
const SOFA: Vec3 = v(2.0, 0.85, 0.9);
const COAT_STAND: Vec3 = v(0.55, 1.85, 0.55);
const UMBRELLAS: Vec3 = v(0.3, 0.6, 0.3);
const NOTICE: Vec3 = v(1.0, 0.75, 0.03);
const TROLLEY: Vec3 = v(0.9, 0.95, 0.45);
const MAGAZINES: Vec3 = v(1.2, 1.25, 0.4);
const STOOL: Vec3 = v(0.36, 0.45, 0.36);
const ARMCHAIR: Vec3 = v(0.78, 0.95, 0.78);

/// A room of the grand hall in its own coordinates: `d` from the opening toward the back
/// wall (0 to 6 m), `w` across it (-3.5 to 3.5 m), turned by `t` so that a room and its
/// neighbour are furnished on different sides.
pub(crate) struct RoomFrame {
    pub s: f64,
    pub t: f64,
    pub y: f64,
    pub zc: f64,
    pub front: f64,
}

impl RoomFrame {
    pub fn at(&self, d: f64, w: f64) -> Vec3 {
        v(self.s * (self.front + d), self.y, self.zc + self.t * w)
    }

    /// The facing of a thing whose front looks along (dd, dw).
    pub fn facing(&self, dd: f64, dw: f64) -> f64 {
        (self.s * dd).atan2(self.t * dw)
    }

    /// The facing of a thing at (d, w) that looks toward (d2, w2).
    pub fn toward(&self, d: f64, w: f64, d2: f64, w2: f64) -> f64 {
        self.facing(d2 - d, w2 - w)
    }

    /// The middle of a thing on the face of the side wall at `w` = ±3.5, at `d`.
    pub fn on_side_wall(&self, d: f64, side: f64, height: f64) -> Vec3 {
        let mut p = self.at(d, side * (ROOM_WIDTH / 2.0 - 0.012));
        p.y += height;
        p
    }
}

/// A piece of furniture with a solid under it (see `Draft::against_wall`).
fn piece(d: &mut Draft, kind: FurnitureKind, p: Vec3, facing: f64, size: Vec3) {
    d.against_wall(kind, p, facing, size, 0.0);
}

fn armchair(d: &mut Draft, p: Vec3, facing: f64) {
    d.arch
        .furniture(FurnitureKind::Armchair, p, facing, ARMCHAIR);
    d.solid(
        v(p.x - 0.45, p.y, p.z - 0.45),
        v(p.x + 0.45, p.y + 0.95, p.z + 0.45),
        true,
    );
}

fn side_table(d: &mut Draft, p: Vec3, vase: bool) {
    d.arch
        .furniture(FurnitureKind::SideTable, p, 0.3, v(0.48, 0.55, 0.48));
    if vase {
        d.table_object(p + v(0.0, 0.552, 0.0), ObjectKind::Vase, vase_size(0.16));
    }
    d.solid(
        v(p.x - 0.26, p.y, p.z - 0.26),
        v(p.x + 0.26, p.y + 0.56, p.z + 0.26),
        true,
    );
}

fn floor_lamp(d: &mut Draft, p: Vec3, light_toward: Vec3) {
    // The arm (local +x, `facing_right`) reaches toward the seat.
    let dir = light_toward - p;
    d.arch.floor_lamp(p, (-dir.z).atan2(dir.x));
    d.solid(
        v(p.x - 0.17, p.y, p.z - 0.17),
        v(p.x + 0.17, p.y + 1.6, p.z + 0.17),
        true,
    );
}

fn plant(d: &mut Draft, p: Vec3, scale: f64) {
    d.floor_object(p, ObjectKind::Plant, plant_size(scale), 0.0);
    let r = 0.06 * scale.max(4.0);
    d.solid(
        v(p.x - r, p.y, p.z - r),
        v(p.x + r, p.y + 1.6, p.z + r),
        true,
    );
}

fn low_table(d: &mut Draft, p: Vec3, diameter: f64) {
    d.arch
        .furniture(FurnitureKind::LowTable, p, 0.0, v(diameter, 0.42, diameter));
}

fn rug(d: &mut Draft, p: Vec3, facing: f64, w: f64, l: f64) {
    d.arch
        .furniture(FurnitureKind::Rug, p, facing, v(w, 0.008, l));
}

/// The coat stand and the umbrellas just inside an opening, on the side `w`.
fn by_the_door(d: &mut Draft, r: &RoomFrame, w: f64) {
    piece(
        d,
        FurnitureKind::CoatStand,
        r.at(0.4, w),
        r.facing(1.0, 0.0),
        COAT_STAND,
    );
    let u = w - w.signum() * 0.6;
    piece(
        d,
        FurnitureKind::UmbrellaStand,
        r.at(0.3, u),
        r.facing(1.0, 0.2),
        UMBRELLAS,
    );
}

/// A notice board on the inside of the front wall of a room, beside the opening at `w`.
fn notice_on_front(d: &mut Draft, r: &RoomFrame, w: f64) {
    let mut p = r.at(0.012, w);
    p.y += 1.55;
    d.arch
        .furniture(FurnitureKind::NoticeBoard, p, r.facing(1.0, 0.0), NOTICE);
}

fn notice_on_side(d: &mut Draft, r: &RoomFrame, at: f64, side: f64) {
    let p = r.on_side_wall(at, side, 1.55);
    d.arch
        .furniture(FurnitureKind::NoticeBoard, p, r.facing(0.0, -side), NOTICE);
}

/// A thing with its back to the side wall `side`, its middle at `at` along the wall.
fn on_side(d: &mut Draft, r: &RoomFrame, kind: FurnitureKind, at: f64, side: f64, size: Vec3) {
    let p = r.at(at, side * (ROOM_WIDTH / 2.0 - size.z / 2.0 - 0.02));
    piece(d, kind, p, r.facing(0.0, -side), size);
}

/// A print on the side wall `side` at `at`, its middle `height` over the floor.
fn print_on_side(d: &mut Draft, r: &RoomFrame, at: f64, side: f64, height: f64, w: f64, h: f64) {
    let p = r.on_side_wall(at, side, height);
    d.wall_object(p, r.facing(0.0, -side), v(w, h, 0.02));
}

fn print_on_back(d: &mut Draft, r: &RoomFrame, w: f64, height: f64, size: (f64, f64)) {
    let mut p = r.at(ROOM_DEPTH - 0.012, w);
    p.y += height;
    d.wall_object(p, r.facing(-1.0, 0.0), v(size.0, size.1, 0.02));
}

/// A reading room of the grand hall: room `i` on `side`, floor height `y`, middle `zc`, the
/// front of the rooms at `front` from the axis of the hall. Four plans, chosen so that the
/// rooms beside each other differ: a lounge with a sofa across the room; a study with a long
/// table and its lamps; a corner for two by a tiled stove; seats toward the window. Each has a
/// writing desk by the opening, a low bookcase under the window, a coat stand and umbrellas
/// by the door, a notice board, magazines or a trolley of returned books, prints, and plants.
pub(crate) fn reading_room(d: &mut Draft, i: usize, side: f64, y: f64, zc: f64, front: f64) {
    let t = if (i / 2).is_multiple_of(2) { 1.0 } else { -1.0 };
    let r = RoomFrame {
        s: side,
        t,
        y,
        zc,
        front,
    };
    let half = ROOM_WIDTH / 2.0;
    let depth = ROOM_DEPTH;
    let top = y + ROOM_HEIGHT;
    // The plan: neighbours along a side (i ± 2) and across the hall (i ± 1) differ.
    let plan = (i / 2 + (i % 2) * 2 + (y / STOREY).round() as usize) % 4;
    // Each plan has the desk on the +w side by the opening.
    d.against_wall(
        FurnitureKind::Desk,
        r.at(1.85, half - 0.275),
        r.facing(0.0, -1.0),
        v(1.1, 0.76, 0.55),
        0.45,
    );
    match plan {
        0 => {
            // A lounge: a sofa across the room facing two armchairs over a low table.
            rug(d, r.at(3.6, -0.1), r.facing(1.0, 0.0), 2.6, 3.2);
            let sofa = r.at(3.6, -1.15);
            piece(d, FurnitureKind::Sofa, sofa, r.facing(0.0, 1.0), SOFA);
            low_table(d, r.at(3.65, 0.1), 0.85);
            let table = r.at(3.65, 0.1);
            for (dd, ww) in [(3.0, 1.2), (4.35, 1.05)] {
                let a = r.at(dd, ww);
                armchair(d, a, r.toward(dd, ww, 3.65, 0.1) + 0.12 * (dd - 3.6));
            }
            floor_lamp(d, r.at(2.35, -1.35), sofa);
            on_side(d, &r, FurnitureKind::MagazineRack, 3.6, -1.0, MAGAZINES);
            plant(d, r.at(depth - 0.55, -(half - 0.55)), 6.5);
            on_side(d, &r, FurnitureKind::Trolley, 4.6, 1.0, TROLLEY);
            plant(d, r.at(depth - 0.5, half - 0.5), 4.6);
            by_the_door(d, &r, -2.9);
            notice_on_front(d, &r, 2.65);
            print_on_side(d, &r, 3.6, -1.0, 1.95, 1.3, 0.9);
            print_on_side(d, &r, 3.3, 1.0, 1.6, 0.6, 0.8);
            print_on_back(d, &r, -1.55, 1.45, (0.75, 0.95));
            let _ = table;
        }
        1 => {
            // A study: a long table along the room with its chairs and lamps, a corner of
            // armchairs, magazines on the wall.
            let rect = d.arch.reading_table(
                r.at(3.4, 0.0).x,
                r.at(3.4, 0.0).z,
                y,
                2.4,
                true,
                Seats::Chairs,
            );
            d.solid(v(rect[0], y, rect[1]), v(rect[2], y + 0.76, rect[3]), true);
            let a = r.at(4.7, -2.85);
            armchair(d, a, r.facing(-1.0, 0.6));
            side_table(d, r.at(4.0, -3.1), false);
            floor_lamp(d, r.at(5.45, -3.05), a);
            on_side(d, &r, FurnitureKind::MagazineRack, 3.6, 1.0, MAGAZINES);
            plant(d, r.at(depth - 0.5, half - 0.55), 6.0);
            plant(d, r.at(1.0, -(half - 0.45)), 4.4);
            by_the_door(d, &r, 2.95);
            notice_on_front(d, &r, -2.6);
            print_on_side(d, &r, 4.7, -1.0, 1.75, 1.0, 0.75);
            print_on_side(d, &r, 3.6, 1.0, 1.95, 0.6, 0.8);
            print_on_back(d, &r, 1.5, 1.45, (0.75, 0.95));
        }
        2 => {
            // A corner for two: one armchair square to the room, the other turned toward
            // it, a tiled stove in a back corner, a sofa on the other wall.
            rug(d, r.at(3.3, -0.4), r.facing(0.0, 1.0), 3.2, 2.6);
            let (da, wa, db, wb) = (3.3, -1.3, 4.3, 0.3);
            let a = r.at(da, wa);
            armchair(d, a, r.toward(da, wa, db, wb) - 0.5 * side * t);
            armchair(d, r.at(db, wb), r.toward(db, wb, da, wa) + 0.15);
            side_table(d, r.at(3.95, -0.45), true);
            floor_lamp(d, r.at(4.15, -2.0), a);
            d.against_wall(
                FurnitureKind::Stove,
                r.at(depth - 0.62, -(half - 0.7)),
                r.facing(-1.0, 0.0),
                v(1.17, 2.36, 1.24),
                0.0,
            );
            on_side(d, &r, FurnitureKind::Sofa, 4.25, 1.0, SOFA);
            on_side(d, &r, FurnitureKind::Trolley, 2.2, -1.0, TROLLEY);
            plant(d, r.at(0.6, -(half - 0.6)), 6.0);
            by_the_door(d, &r, 2.95);
            notice_on_side(d, &r, 1.25, -1.0);
            print_on_side(d, &r, 3.4, -1.0, 1.65, 1.1, 1.4);
            print_on_side(d, &r, 4.25, 1.0, 1.65, 1.3, 0.85);
            print_on_back(d, &r, 1.3, 1.45, (0.75, 0.95));
        }
        _ => {
            // Seats toward the window: two armchairs side by side, a sofa against the wall
            // behind a card catalogue, magazines under a notice board.
            rug(d, r.at(3.9, 0.3), r.facing(1.0, 0.0), 2.6, 2.2);
            let window = (depth, 0.3);
            let (da, wa, db, wb) = (3.9, -0.5, 4.05, 1.05);
            let a = r.at(da, wa);
            armchair(d, a, r.toward(da, wa, window.0, window.1) + 0.2);
            armchair(d, r.at(db, wb), r.toward(db, wb, window.0, window.1) - 0.32);
            side_table(d, r.at(4.3, 0.32), true);
            floor_lamp(d, r.at(4.6, -1.25), a);
            d.against_wall(
                FurnitureKind::Cabinet,
                r.at(1.7, -(half - 0.225)),
                r.facing(0.0, 1.0),
                v(0.9, 0.95, 0.45),
                0.0,
            );
            on_side(d, &r, FurnitureKind::Sofa, 3.6, -1.0, SOFA);
            on_side(d, &r, FurnitureKind::MagazineRack, 3.45, 1.0, MAGAZINES);
            on_side(d, &r, FurnitureKind::Trolley, 4.95, 1.0, TROLLEY);
            plant(d, r.at(depth - 0.55, -(half - 0.55)), 7.0);
            plant(d, r.at(0.6, half - 0.6), 5.0);
            by_the_door(d, &r, -2.95);
            notice_on_side(d, &r, 3.45, 1.0);
            print_on_side(d, &r, 3.6, -1.0, 1.95, 1.4, 0.95);
            print_on_side(d, &r, 1.3, -1.0, 1.75, 0.5, 0.65);
            print_on_back(d, &r, -1.4, 1.45, (0.75, 0.95));
        }
    }
    d.against_wall(
        FurnitureKind::Bookcase,
        r.at(depth - 0.16, 0.8),
        r.facing(-1.0, 0.0),
        v(1.6, 0.86, 0.32),
        0.0,
    );
    d.against_wall(
        FurnitureKind::Bookcase,
        r.at(depth - 0.18, -1.4),
        r.facing(-1.0, 0.0),
        v(1.2, 2.2, 0.34),
        0.0,
    );
    let p = r.at(3.4, -0.3);
    d.arch.pendant(p.x, p.z, top, y + 2.45);
}

/// The things beside the bays of book room `i`. Two book rooms in three have a trolley of
/// returned books in the front corner without the card catalogue. One book room in four
/// has a step stool in front of the back bays: a low solid that does not hide the books
/// from the crosshair.
pub(crate) fn book_room_extras(
    d: &mut Draft,
    i: usize,
    side: f64,
    y: f64,
    zc: f64,
    front: f64,
    cabinet: Option<f64>,
) {
    let r = RoomFrame {
        s: side,
        t: 1.0,
        y,
        zc,
        front,
    };
    let k = (i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 40;
    if !k.is_multiple_of(3) {
        let w_side = -cabinet.unwrap_or(if k.is_multiple_of(2) { 1.0 } else { -1.0 });
        on_side(d, &r, FurnitureKind::Trolley, 1.05, w_side, TROLLEY);
    }
    if k % 4 == 1 {
        let w = if k % 8 < 4 { -1.25 } else { 1.35 };
        // A low stool does not hide the books behind it from the crosshair.
        let p = r.at(ROOM_DEPTH - 0.32 - 0.3, w);
        d.arch
            .furniture(FurnitureKind::Stool, p, r.facing(-1.0, 0.3), STOOL);
        let h = STOOL.x / 2.0 + 0.03;
        d.solid(
            v(p.x - h, p.y, p.z - h),
            v(p.x + h, p.y + STOOL.y, p.z + h),
            false,
        );
    }
}

/// What stands against piece `i` of the hall wall (between the openings `i - 1` and `i`) on
/// each floor: 0 an oak bench of 2 m; 1 a card catalogue and a tall plant; 2 a bench of 1.5 m
/// and a plant; 3 two armchairs at a small table; 4 a rack of magazines under a notice board,
/// and a plant; 5 a sofa and a side table. A fixed shuffle
/// of the kinds, so that the walls are not mirrors of each other, no two pieces side by side
/// are alike, and the galleries differ from the ground floor.
///
/// The route beside the narrow aisle of a hall of one floor runs 1 m from the wall. There
/// (`deep` false on the ground floor), only the pieces that stand within 0.7 m of the wall
/// stand: no armchairs and no sofa.
pub(crate) fn wall_piece_kinds(side: f64, floor: usize, per_side: usize, deep: bool) -> Vec<usize> {
    // Next to a narrow aisle (the ground floor of a hall of one floor, whose route runs 1 m
    // from the wall), only the pieces that stand within 0.7 m of the wall.
    let allowed: &[usize] = match (floor, deep) {
        (0, false) => &[0, 1, 2, 4],
        (0, true) => &[0, 1, 2, 3, 4, 5],
        _ => &[0, 1, 2, 3, 4, 5],
    };
    let kinds = allowed.len();
    let mut out: Vec<usize> = Vec::with_capacity(per_side);
    for i in 0..per_side {
        let h = ((i as u64) * 2 + if side > 0.0 { 1 } else { 0 } + floor as u64 * 131)
            .wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut k = ((h >> 33) % kinds as u64) as usize;
        if i > 1 && out.last() == Some(&allowed[k]) {
            k = (k + 1 + (h >> 50) as usize % (kinds - 1)) % kinds;
        }
        out.push(allowed[k]);
    }
    out
}

/// The pieces of the walls of the hall and of the galleries: piece `i` stands between the
/// openings of the rooms `i - 1` and `i`, its middle at the partition between them. Each
/// piece stands under one or more prints.
pub(crate) fn wall_pieces(d: &mut Draft, h: &HallShape) {
    let n = h.nave;
    for s in [-1.0, 1.0] {
        let facing = if s > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 };
        for fl in 0..h.floors {
            let kinds = wall_piece_kinds(s, fl, h.per_side, h.floors > 1);
            let y = fl as f64 * STOREY;
            for (i, kind) in kinds.iter().enumerate().skip(1) {
                let zp = h.z_wall(i) + WALL / 2.0;
                let at = |off: f64, dz: f64| v(s * (n - off), y, zp + dz);
                let print = |d: &mut Draft, dz: f64, height: f64, w: f64, hh: f64| {
                    d.wall_object(
                        v(s * (n - 0.012), y + height, zp + dz),
                        facing,
                        v(w, hh, 0.02),
                    );
                };
                match kind {
                    0 => {
                        piece(
                            d,
                            FurnitureKind::Bench,
                            at(0.25, 0.0),
                            facing,
                            v(2.0, 0.46, 0.44),
                        );
                        print(d, 0.0, 1.75, 1.1, 1.4);
                    }
                    1 => {
                        piece(
                            d,
                            FurnitureKind::Cabinet,
                            at(0.225, -0.6),
                            facing,
                            v(0.9, 0.95, 0.45),
                        );
                        plant(d, at(0.35, 0.75), if fl == 0 { 5.0 } else { 4.4 });
                        print(d, -0.6, 1.85, 0.9, 1.2);
                    }
                    2 => {
                        piece(
                            d,
                            FurnitureKind::Bench,
                            at(0.25, -0.35),
                            facing,
                            v(1.5, 0.46, 0.44),
                        );
                        plant(d, at(0.35, 1.2), 4.2);
                        print(d, -0.35, 1.7, 1.3, 1.0);
                    }
                    3 => {
                        armchair(d, at(0.5, -0.65), facing + 0.35 * s);
                        armchair(d, at(0.5, 0.65), facing - 0.25 * s);
                        side_table(d, at(0.32, 0.0), false);
                        print(d, -0.4, 1.8, 0.6, 0.8);
                        print(d, 0.45, 1.65, 0.5, 0.65);
                    }
                    4 => {
                        piece(
                            d,
                            FurnitureKind::MagazineRack,
                            at(0.22, -0.3),
                            facing,
                            MAGAZINES,
                        );
                        plant(d, at(0.35, 1.05), 4.6);
                        d.arch.furniture(
                            FurnitureKind::NoticeBoard,
                            v(s * (n - 0.012), y + 1.75, zp - 0.3),
                            facing,
                            NOTICE,
                        );
                    }
                    5 => {
                        piece(d, FurnitureKind::Sofa, at(0.47, 0.1), facing, SOFA);
                        side_table(d, at(0.3, -1.25), true);
                        print(d, 0.1, 1.85, 1.5, 1.05);
                    }
                    _ => {
                        piece(
                            d,
                            FurnitureKind::Bookcase,
                            at(0.16, 0.0),
                            facing,
                            v(1.6, 0.86, 0.32),
                        );
                        print(d, 0.0, 1.85, 1.2, 0.85);
                    }
                }
            }
        }
    }
}

/// The corners beside the stair (more than one floor): on the ground floor, a lounge on one
/// side (a sofa against the hall wall, two armchairs at a low table on a rug, a floor lamp,
/// magazines on the end wall) and a study on the other (a reading table with chairs and
/// lamps, a trolley under a notice board, a coat stand and umbrellas); on the upper floors, a
/// pair of armchairs and a bench on the galleries beside the stair.
pub(crate) fn stair_corners(d: &mut Draft, h: &HallShape, tables: &mut Vec<[f64; 5]>) {
    let n = h.nave;
    let (zs, z1) = (h.zs, h.z1);
    let inner = h.stair_half + 0.15;
    for s in [-1.0, 1.0] {
        let facing_in = if s > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 };
        // x of a point `a` metres from the side wall of the stair toward the hall wall.
        let x = |a: f64| s * (inner + a);
        let width = n - inner;
        plant(d, v(s * (n - 0.6), 0.0, zs - 2.4), 7.5);
        if s < 0.0 {
            let (b0, b1) = (zs + 2.4, zs + 4.4);
            let mid = (b0 + b1) / 2.0;
            rug(d, v(x(width * 0.55), 0.0, mid), 0.0, 2.6, 3.0);
            piece(
                d,
                FurnitureKind::Sofa,
                v(s * (n - 0.47), 0.0, mid),
                facing_in,
                SOFA,
            );
            let table = v(x(width * 0.5), 0.0, mid + 0.05);
            low_table(d, table, 0.9);
            for (a, dz) in [(width * 0.2, -0.75), (width * 0.22, 0.8)] {
                let p = v(x(a), 0.0, mid + dz);
                let f = (table.x - p.x).atan2(table.z - p.z) + 0.1 * dz;
                armchair(d, p, f);
            }
            floor_lamp(
                d,
                v(s * (n - 0.4), 0.0, b0 - 0.45),
                v(s * (n - 0.5), 0.0, mid),
            );
            piece(
                d,
                FurnitureKind::MagazineRack,
                v(x(width * 0.45), 0.0, z1 - 0.22),
                PI,
                MAGAZINES,
            );
            plant(d, v(s * (n - 0.45), 0.0, z1 - 0.5), 6.5);
            plant(d, v(x(0.4), 0.0, zs + 0.5), 4.4);
            d.wall_object(v(s * (n - 0.012), 1.95, mid), facing_in, v(1.6, 1.1, 0.02));
            d.wall_object(
                v(s * (n - 0.012), 1.75, z1 - 1.6),
                facing_in,
                v(0.6, 0.8, 0.02),
            );
        } else {
            let mid = zs + 3.6;
            let rect = d
                .arch
                .reading_table(x(width * 0.48), mid, 0.0, 2.4, false, Seats::Chairs);
            tables.push([rect[0], rect[1], rect[2], rect[3], 0.0]);
            piece(
                d,
                FurnitureKind::Trolley,
                v(s * (n - 0.25), 0.0, zs + 0.9),
                facing_in,
                TROLLEY,
            );
            d.arch.furniture(
                FurnitureKind::NoticeBoard,
                v(s * (n - 0.012), 1.7, zs + 0.9),
                facing_in,
                NOTICE,
            );
            piece(
                d,
                FurnitureKind::CoatStand,
                v(x(0.4), 0.0, zs + 0.45),
                0.4,
                COAT_STAND,
            );
            piece(
                d,
                FurnitureKind::UmbrellaStand,
                v(x(1.0), 0.0, zs + 0.3),
                0.0,
                UMBRELLAS,
            );
            plant(d, v(s * (n - 0.5), 0.0, z1 - 0.55), 6.0);
            d.wall_object(v(s * (n - 0.012), 1.8, mid), facing_in, v(1.1, 1.4, 0.02));
            d.wall_object(
                v(s * (n - 0.012), 1.75, z1 - 1.3),
                facing_in,
                v(0.75, 0.95, 0.02),
            );
        }
        for fl in 1..h.floors {
            let y = fl as f64 * STOREY;
            let b = zs + 3.0 + if s > 0.0 { 0.6 } else { 0.0 };
            armchair(d, v(s * (n - 0.6), y, b - 0.55), facing_in - 0.3 * s);
            armchair(d, v(s * (n - 0.6), y, b + 0.55), facing_in + 0.2 * s);
            side_table(d, v(s * (n - 0.35), y, b), fl % 2 == 0);
            piece(
                d,
                FurnitureKind::Bench,
                v(s * (n - 0.25), y, z1 - 1.6),
                facing_in,
                v(1.5, 0.46, 0.44),
            );
            plant(d, v(s * (n - 0.45), y, z1 - 0.5), 4.4);
            d.wall_object(
                v(s * (n - 0.012), y + 1.8, b),
                facing_in,
                v(1.2, 0.85, 0.02),
            );
        }
    }
    let _ = (ROOM_HEIGHT, ROOM_DEPTH);
}
