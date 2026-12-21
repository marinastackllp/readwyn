//! The grand hall (5,001 books and more): a wide, tall hall with book rooms of 7 × 6 m on
//! both sides, and more floors for a large library (`docs/library/3d.md`, "Grand hall").
//!
//! The entrance is at z = 0; the hall runs along +z. Seen from the entrance, the left
//! side is x > 0 (`side` +1). Each floor has the same plan, 4.8 m above the floor below.
//! The upper floors open onto the hall through galleries along both sides. A wide stair
//! at the far end connects the floors: flight A climbs toward the end wall to a landing
//! at half the storey, flight B climbs back to a bridge across the void.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::capacity::{ROOM_BAYS, bays_for_length, hall_size};
use crate::movement::{EYE, Rise, Vec3};
use crate::signs::{self, directory, run_labels, sign_lines};

use super::bay::{BAY_DEPTH, BAY_HEIGHT, BAY_SHELVES, BAY_WIDTH, Bay, BayRole};
use super::draft::{Draft, Shape, v};
use super::gallery::fill_place_runs;
use super::nook::{plant_size, vase_size};
use super::rooms;
use super::scene::{
    Door, Flight, FurnitureKind, Material, ObjectKind, Opening, OpeningKind, Part, Railing, Room,
    RoomKind, Seats, View, Window,
};
use super::shelves::{Item, layout_run, shelf_length, top_down};
use super::{
    BoardKind, BoardLine, BoardLineKind, DirectoryBoard, Label, LabelKind, Place, PlaceKind, Route,
    Sign,
};

pub const WALL: f64 = 0.3;
/// A room along the hall and into it.
pub const ROOM_WIDTH: f64 = 7.0;
pub const ROOM_DEPTH: f64 = 6.0;
pub const ROOM_HEIGHT: f64 = 4.2;
pub const OPENING: f64 = 3.6;
pub const OPENING_HEIGHT: f64 = 3.2;
pub const STOREY: f64 = 4.8;
/// From the entrance wall to the first room.
pub const ENTRY: f64 = 3.0;
/// From the last room to the end wall (one floor).
pub const END_GAP: f64 = 3.0;
/// The depth into a room where the side bays start.
pub const BAY_GAP: f64 = 2.1;
/// The width of the galleries of the upper floors.
pub const GALLERY: f64 = 3.4;
/// The stair: two flights side by side, each 2.4 m wide with 16 steps of 0.3 m, on each
/// side of a spine of 0.2 m; a landing of 2.2 m and a bridge of 2.6 m.
pub const FLIGHT_WIDTH: f64 = 2.4;
pub const SPINE: f64 = 0.1;
pub const STEPS: usize = 16;
pub const GOING: f64 = 0.3;
pub const LANDING: f64 = 2.2;
pub const BRIDGE: f64 = 2.6;
pub const RAIL_HEIGHT: f64 = 1.04;

/// The geometry of a hall with `per_side` rooms on each side of each of `floors` floors.
#[derive(Debug, Clone)]
pub(crate) struct HallShape {
    pub floors: usize,
    pub per_side: usize,
    /// |x| of the inner face of the hall walls.
    pub nave: f64,
    /// |x| of the mouth of a room, inside.
    pub front: f64,
    /// |x| of the back wall of a room, inside.
    pub back: f64,
    pub pitch: f64,
    /// |x| of the edge of the galleries.
    pub void_half: f64,
    pub rise: f64,
    pub run_end: f64,
    /// The entrance side of the bridge, the foot of the flights, the top of flight A, and
    /// the end wall.
    pub z_bridge: f64,
    pub zs: f64,
    pub ze: f64,
    pub z1: f64,
    /// |x| of the outer sides of the flights.
    pub stair_half: f64,
    pub win_y0: f64,
    pub win_y1: f64,
    pub height: f64,
    /// The rooms: (side, floor, z of the middle) by place index.
    pub rooms: Vec<(f64, usize, f64)>,
}

impl HallShape {
    /// The hall is 10 m wide (13 m with more than one floor). The clerestory windows are
    /// over the top floor; the ceiling of a hall of one floor is at 11 m.
    pub fn new(per_side: usize, floors: usize) -> HallShape {
        let nave = if floors > 1 { 6.5 } else { 5.0 };
        let front = nave + WALL;
        let pitch = ROOM_WIDTH + WALL;
        let run_end = ENTRY + per_side as f64 * pitch + WALL;
        let flight = STEPS as f64 * GOING;
        let (z_bridge, zs, ze, z1) = if floors > 1 {
            let zb = run_end + 0.4;
            let zs = zb + BRIDGE;
            let ze = zs + flight;
            (zb, zs, ze, ze + LANDING)
        } else {
            (run_end, run_end, run_end, run_end + END_GAP)
        };
        let win_y0 = floors as f64 * STOREY + 0.6;
        let win_y1 = win_y0 + 4.0;
        HallShape {
            floors,
            per_side,
            nave,
            front,
            back: front + ROOM_DEPTH,
            pitch,
            void_half: nave - GALLERY,
            rise: STOREY / 2.0 / STEPS as f64,
            run_end,
            z_bridge,
            zs,
            ze,
            z1,
            stair_half: SPINE + FLIGHT_WIDTH,
            win_y0,
            win_y1,
            height: win_y1 + 1.6,
            rooms: Vec::new(),
        }
    }

    /// The z of the partition before room `i` of a side.
    pub fn z_wall(&self, i: usize) -> f64 {
        ENTRY + i as f64 * self.pitch
    }

    /// The floor of a point at eye height or at the feet.
    pub fn floor_of(&self, y: f64) -> usize {
        (((y - 1.0) / STOREY).round().max(0.0) as usize).min(self.floors - 1)
    }

    /// The way-points at eye height from `from` to the opening of `room`, inside it: out
    /// of the current room through its opening, along the aisle of the hall (beside the
    /// tables) or along a gallery, up or down the stair, and into the target room. If the
    /// target is on the other side, the route crosses the ground floor between two tables at
    /// the partition nearest to the target, and an upper floor over the bridge.
    pub fn path(&self, from: Vec3, room: usize) -> Vec<Vec3> {
        let (tside, to_floor, tz) = self.rooms[room];
        let mouth_in = self.front + 0.9;
        let mouth_out = if self.floors > 1 {
            self.nave - GALLERY / 2.0
        } else {
            self.nave - 1.0
        };
        let at = |x: f64, f: usize, z: f64, dy: f64| v(x, f as f64 * STOREY + EYE + dy, z);
        let from_floor = self.floor_of(from.y);
        let mut from_room: Option<usize> = None;
        if from.x.abs() > self.nave - 0.2 && from.z < self.run_end {
            let s = from.x.signum();
            for (i, &(side, floor, z)) in self.rooms.iter().enumerate() {
                if side == s
                    && floor == from_floor
                    && from_room
                        .is_none_or(|r| (z - from.z).abs() < (self.rooms[r].2 - from.z).abs())
                {
                    from_room = Some(i);
                }
            }
        }
        if from_room == Some(room) {
            return vec![at(tside * mouth_in, to_floor, tz, 0.0)];
        }
        let xa = -(SPINE + FLIGHT_WIDTH / 2.0);
        let xb = SPINE + FLIGHT_WIDTH / 2.0;
        let zb = if self.floors > 1 {
            self.z_bridge + BRIDGE / 2.0
        } else {
            0.0
        };
        let half = STOREY / 2.0;
        let rise = self.rise;
        let mid_landing = self.ze + LANDING / 2.0;
        let on_stair =
            self.floors > 1 && from.z > self.zs - 0.2 && from.x.abs() < self.stair_half + 0.1;
        let mut pts = Vec::new();
        let mut f = from_floor;
        let side: f64;
        if let Some(r) = from_room {
            let (s, _, z) = self.rooms[r];
            pts.push(at(s * mouth_in, f, z, 0.0));
            pts.push(at(s * mouth_out, f, z, 0.0));
            side = s;
        } else if on_stair {
            // From the stair: to the landing of its storey, then on, up or down.
            f = (((from.y - EYE + 0.01) / STOREY).floor().max(0.0) as usize).min(self.floors - 2);
            pts.push(at(xa, f, mid_landing, half));
            if to_floor > f {
                pts.push(at(xb, f, mid_landing, half));
                pts.push(at(xb, f, self.ze - 0.3, half + rise));
                pts.push(at(xb, f + 1, self.zs + 0.3, -rise));
                pts.push(at(xb, f + 1, zb, 0.0));
                f += 1;
            } else {
                pts.push(at(xa, f, self.ze - 0.3, half - rise));
                pts.push(at(xa, f, self.zs + 0.3, rise));
                pts.push(at(xa, f, self.zs - 0.8, 0.0));
            }
            side = 0.0;
        } else {
            side = if from.x.abs() > 0.5 {
                from.x.signum()
            } else {
                tside
            };
            if f > 0 && from.x.abs() < self.void_half {
                pts.push(at(side * mouth_out, f, zb, 0.0));
            } else if from.x.abs() < mouth_out - 0.6 {
                // From the middle of the hall: first to the aisle beside the tables.
                let dir = if tz > from.z { 1.0 } else { -1.0 };
                pts.push(at(
                    side * mouth_out,
                    f,
                    from.z + dir * (tz - from.z).abs().min(1.2),
                    0.0,
                ));
            }
        }
        if f != to_floor {
            if side != 0.0 {
                pts.push(if f == 0 {
                    at(side * mouth_out, 0, self.zs - 1.5, 0.0)
                } else {
                    at(side * mouth_out, f, zb, 0.0)
                });
            }
            while f < to_floor {
                pts.extend(self.stair_up(f));
                f += 1;
            }
            while f > to_floor {
                pts.extend(self.stair_down(f));
                f -= 1;
            }
            pts.push(if f == 0 {
                at(tside * mouth_out, 0, self.zs - 1.5, 0.0)
            } else {
                at(tside * mouth_out, f, zb, 0.0)
            });
        } else if side != 0.0 {
            if side != tside {
                if f == 0 {
                    let mut best = self.z_wall(0) + WALL / 2.0;
                    for i in 0..=self.per_side {
                        let zp = self.z_wall(i) + WALL / 2.0;
                        if (zp - tz).abs() < (best - tz).abs() {
                            best = zp;
                        }
                    }
                    pts.push(at(side * mouth_out, 0, best, 0.0));
                    pts.push(at(tside * mouth_out, 0, best, 0.0));
                } else {
                    pts.push(at(side * mouth_out, f, zb, 0.0));
                    pts.push(at(tside * mouth_out, f, zb, 0.0));
                }
            }
        } else {
            pts.push(if f == 0 {
                at(tside * mouth_out, 0, self.zs - 1.5, 0.0)
            } else {
                at(tside * mouth_out, f, zb, 0.0)
            });
        }
        pts.push(at(tside * mouth_out, to_floor, tz, 0.0));
        pts.push(at(tside * mouth_in, to_floor, tz, 0.0));
        pts
    }

    /// The way-points at eye height up the stair from floor `f` to the bridge of the floor
    /// above: flight A to the landing, across, flight B to the bridge.
    pub fn stair_up(&self, f: usize) -> Vec<Vec3> {
        let (xa, xb, zb, half, rise) = self.stair_values();
        let at = |x: f64, f: usize, z: f64, dy: f64| v(x, f as f64 * STOREY + EYE + dy, z);
        let mid = self.ze + LANDING / 2.0;
        vec![
            if f == 0 {
                at(xa, 0, self.zs - 0.6, 0.0)
            } else {
                at(xa, f, zb, 0.0)
            },
            at(xa, f, self.zs + 0.3, rise),
            at(xa, f, self.ze - 0.3, half - rise),
            at(xa, f, mid, half),
            at(xb, f, mid, half),
            at(xb, f, self.ze - 0.3, half + rise),
            at(xb, f + 1, self.zs + 0.3, -rise),
            at(xb, f + 1, zb, 0.0),
        ]
    }

    /// The way-points at eye height down the stair from the bridge of floor `f` to the
    /// floor below: flight B to the landing, across, flight A down.
    pub fn stair_down(&self, f: usize) -> Vec<Vec3> {
        let (xa, xb, zb, half, rise) = self.stair_values();
        let at = |x: f64, f: usize, z: f64, dy: f64| v(x, f as f64 * STOREY + EYE + dy, z);
        let mid = self.ze + LANDING / 2.0;
        vec![
            at(xb, f, zb, 0.0),
            at(xb, f, self.zs + 0.3, -rise),
            at(xb, f - 1, self.ze - 0.3, half + rise),
            at(xb, f - 1, mid, half),
            at(xa, f - 1, mid, half),
            at(xa, f - 1, self.ze - 0.3, half - rise),
            at(xa, f - 1, self.zs + 0.3, rise),
            if f == 1 {
                at(xa, 0, self.zs - 0.8, 0.0)
            } else {
                at(xa, f - 1, zb, 0.0)
            },
        ]
    }

    /// The x of the middle of flights A and B, the z of the middle of the bridge, half a
    /// storey, and the height of one step.
    fn stair_values(&self) -> (f64, f64, f64, f64, f64) {
        (
            -(SPINE + FLIGHT_WIDTH / 2.0),
            SPINE + FLIGHT_WIDTH / 2.0,
            self.z_bridge + BRIDGE / 2.0,
            STOREY / 2.0,
            self.rise,
        )
    }

    /// The way-points inside and outside the opening of a room.
    pub fn mouth(&self, room: usize) -> (Vec3, Vec3) {
        let (s, floor, z) = self.rooms[room];
        let y = floor as f64 * STOREY + EYE;
        let out = if self.floors > 1 {
            self.nave - GALLERY / 2.0
        } else {
            self.nave - 1.0
        };
        (v(s * (self.front + 0.9), y, z), v(s * out, y, z))
    }

    /// Out of the room of the camera: around its reading table first, by the aisle
    /// between the table and the side bays.
    fn room_exit(&self, cam: Vec3) -> Vec<Vec3> {
        if cam.x.abs() < self.front + 0.5 {
            return Vec::new();
        }
        let sd = cam.x.signum();
        let f = (((cam.y - EYE) / STOREY).round().max(0.0) as usize).min(self.floors - 1);
        let mut room: Option<f64> = None;
        for &(side, floor, z) in &self.rooms {
            if side == sd
                && floor == f
                && room.is_none_or(|rz| (z - cam.z).abs() < (rz - cam.z).abs())
            {
                room = Some(z);
            }
        }
        let Some(rz) = room else {
            return Vec::new();
        };
        if cam.x.abs() - self.front < 1.3 {
            return Vec::new();
        }
        let sz = if cam.z > rz { 1.0 } else { -1.0 };
        let mut out = vec![v(sd * (self.front + 1.4), cam.y, rz + sz * 2.0)];
        if (cam.z - rz).abs() < 1.6 {
            out.insert(0, v(cam.x, cam.y, rz + sz * 2.0));
        }
        out
    }

    /// The route from `from` to the view of the book at `x` of `bay`: out of the current
    /// room, along [`HallShape::path`], and into the target room round its table.
    pub(crate) fn route_to_book(&self, from: Vec3, bay: &Bay, x: f64, target: Vec3) -> Route {
        let room = bay.place.expect("a bay of the hall stands in a room");
        let (s, _, rz) = self.rooms[room];
        let mut eye = bay.point(x, 0.0, 1.1);
        eye.y = bay.origin.y + EYE;
        let mut waypoints = self.room_exit(from);
        waypoints.extend(self.path(from, room));
        let sz = if eye.z > rz { 1.0 } else { -1.0 };
        if from.distance(eye) > 1.5 {
            waypoints.push(v(s * (self.front + 1.4), eye.y, rz + sz * 2.0));
            if matches!(bay.role, BayRole::Room(2..=5)) {
                waypoints.push(v(eye.x, eye.y, rz + sz * 2.0));
            }
        }
        waypoints.push(eye);
        Route { waypoints, target }
    }

    pub(crate) fn route_to_room(&self, from: Vec3, room: usize) -> Route {
        let (s, floor, rz) = self.rooms[room];
        let y = floor as f64 * STOREY;
        let mut waypoints = self.room_exit(from);
        waypoints.extend(self.path(from, room));
        if waypoints.is_empty() {
            waypoints.push(v(s * (self.front + 0.9), y + EYE, rz));
        }
        Route {
            waypoints,
            target: v(s * (self.back - 0.3), y + 1.2, rz),
        }
    }
}

/// The bay place `slot` of a room on `side`, at the middle `zc` of the room and the floor
/// height `y`. Seen from the mouth of the room, right is (0, 0, side).
fn slot_bay(h: &HallShape, side: f64, zc: f64, y: f64, slot: usize) -> Bay {
    let (w, d, s, f) = (BAY_WIDTH, BAY_DEPTH, side, h.front);
    let d0 = BAY_GAP;
    let d1 = d0 + 2.0 * w;
    let half = ROOM_WIDTH / 2.0;
    let k = slot as f64;
    let (origin, right, normal) = if slot < 2 {
        (
            v(s * (f + d0 + k * w), y, zc - s * (half - d)),
            v(s, 0.0, 0.0),
            v(0.0, 0.0, s),
        )
    } else if slot < 6 {
        (
            v(s * (h.back - d), y, zc - s * 2.0 * w + s * (k - 2.0) * w),
            v(0.0, 0.0, s),
            v(-s, 0.0, 0.0),
        )
    } else {
        (
            v(s * (f + d1 - (k - 6.0) * w), y, zc + s * (half - d)),
            v(-s, 0.0, 0.0),
            v(0.0, 0.0, -s),
        )
    };
    Bay::new(origin, right, normal, BayRole::Room(slot))
}

/// Builds the grand hall.
///
/// - The numbers of bays, rooms, and floors come from `hall_size`. The bays fill the rooms
///   in walking order, each room from slot 0 to slot 7.
/// - Each room is a place, with the number of its position in the walking order. The sign
///   over the opening starts with the number: "3 · Science fiction A–Kh". A room without
///   books is a reading room with the sign "Reading room". A label above the first bay of
///   a section in each room names the genre.
/// - The directory at the entrance stands on the right wall by the door. It has a column
///   for each floor.
/// - If the hall has more than one floor, each floor has a directory at the stair. On the
///   ground floor it is on the face of the stair. On the upper floors it is on the wall
///   beside the bridge. This directory has a line for each room with books and a line for
///   the reading rooms.
pub(crate) fn build(d: &mut Draft) -> bool {
    // Each genre is one section that takes whole bays. The sections run on from bay to
    // bay, from room to room, and from floor to floor.
    let sections = d.genre_runs();
    let lengths: Vec<(ryn_api::Genre, f64)> = sections
        .iter()
        .map(|s| {
            (
                d.order[s.range.start].genre,
                shelf_length(&d.items[s.range.clone()]),
            )
        })
        .collect();
    let size = hall_size(&lengths);
    let (floors, per_side) = (size.floors, size.rooms_per_side);
    let mut h = HallShape::new(per_side, floors);
    for f in 0..floors {
        for i in 0..per_side {
            for side in [1.0, -1.0] {
                h.rooms
                    .push((side, f, h.z_wall(i) + WALL + ROOM_WIDTH / 2.0));
            }
        }
    }
    for (index, &(side, floor, z)) in h.rooms.iter().enumerate() {
        d.places.push(Place {
            kind: PlaceKind::ReadingRoom,
            floor,
            side: side as i8,
            number: index + 1,
            bays: 0..0,
            runs: Vec::new(),
            sign: Vec::new(),
            centre: v(
                side * (h.front + ROOM_DEPTH / 2.0),
                floor as f64 * STOREY,
                z,
            ),
        });
    }
    let mut first_bay = 0;
    let mut section_bays = Vec::with_capacity(sections.len());
    for sec in &sections {
        let n = bays_for_length(shelf_length(&d.items[sec.range.clone()]));
        section_bays.push(first_bay..first_bay + n);
        first_bay += n;
    }
    for g in 0..first_bay {
        let room = g / ROOM_BAYS;
        let (side, floor, z) = h.rooms[room];
        let mut bay = slot_bay(&h, side, z, floor as f64 * STOREY, g % ROOM_BAYS);
        bay.place = Some(room);
        bay.floor = floor;
        d.bays.push(bay);
        let place = &mut d.places[room];
        if place.bays.is_empty() {
            place.bays = g..g + 1;
            place.kind = PlaceKind::Room;
        } else {
            place.bays.end = g + 1;
        }
    }
    let items: &[Item] = d.items;
    let mut placed = Vec::with_capacity(items.len());
    for (sec, bays) in sections.iter().zip(&section_bays) {
        let shelves = top_down(bays.clone().map(|b| (b, BAY_SHELVES)));
        layout_run(&items[sec.range.clone()], &shelves, &mut placed);
        // A small brass label above the first bay of the section in each room.
        let mut last_room = None;
        for b in bays.clone() {
            let bay = &d.bays[b];
            if bay.place != last_room {
                d.labels.push(Label {
                    kind: LabelKind::AboveBay,
                    text: sec.text.clone(),
                    bay: b,
                    shelf: None,
                    position: bay.point(BAY_WIDTH / 2.0, BAY_HEIGHT + 0.11, -BAY_DEPTH + 0.006),
                    facing: bay.facing(),
                    width: 0.62,
                    height: 0.08,
                });
            }
            last_room = bay.place;
        }
    }
    d.placed = placed;
    fill_place_runs(d);

    let sign_places: Vec<signs::Place> = d
        .places
        .iter()
        .map(|p| signs::Place {
            floor: p.floor,
            runs: p.runs.clone(),
        })
        .collect();
    let labels = run_labels(&sign_places);
    for (i, place_labels) in labels.iter().enumerate() {
        let mut lines = sign_lines(place_labels);
        if !d.places[i].runs.is_empty() {
            lines[0] = format!("{} · {}", i + 1, lines[0]);
        }
        let (side, floor, z) = h.rooms[i];
        d.places[i].sign = lines.clone();
        d.signs.push(Sign {
            place: i,
            lines,
            position: v(
                side * (h.nave - 0.012),
                floor as f64 * STOREY + OPENING_HEIGHT + 0.5,
                z,
            ),
            facing: if side > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 },
            width: 2.6,
            height: 0.42,
        });
    }
    let dir = directory(&sign_places, d.books.len());
    let entrance_width = (0.75 + 0.95 * floors as f64).min(2.6);
    let columns: Vec<(Option<String>, Vec<BoardLine>)> = dir
        .floors
        .iter()
        .map(|fd| {
            (
                Some(format!("{} · {}", fd.name, fd.rooms)),
                lines_of(&fd.entrance_lines),
            )
        })
        .collect();
    d.boards.push(board(
        BoardKind::Entrance,
        ryn_text::text!("library3d-directory").into(),
        dir.subtitle.clone(),
        v(-(h.nave - 0.015), 1.55, (h.z_wall(0) + WALL) / 2.0),
        FRAC_PI_2,
        (entrance_width, 1.7),
        columns,
    ));
    if floors > 1 {
        for fd in &dir.floors {
            let mut lines = lines_of(&fd.room_lines);
            lines.extend(
                lines_of(&fd.entrance_lines)
                    .into_iter()
                    .filter(|l| signs::is_reading_line(&l.text)),
            );
            let (position, facing) = if fd.floor == 0 {
                (v((SPINE + h.stair_half) / 2.0, 1.6, h.zs - 0.015), PI)
            } else {
                (
                    v(h.nave - 0.015, fd.floor as f64 * STOREY + 1.55, h.zs + 1.4),
                    -FRAC_PI_2,
                )
            };
            d.boards.push(board(
                BoardKind::Floor(fd.floor),
                fd.name.clone(),
                fd.subtitle.clone(),
                position,
                facing,
                (1.3, 1.8),
                vec![(None, lines)],
            ));
        }
    }
    d.directory = Some(dir);

    architecture(d, &h);
    furniture(d, &h);
    solids(d, &h);
    views(d, &h);
    d.bounds = (
        v(-h.back - WALL, 0.0, 0.0),
        v(h.back + WALL, h.height, h.z1),
    );
    d.shape = Shape::Hall(Box::new(h));
    true
}

fn lines_of(lines: &[signs::DirectoryLine]) -> Vec<BoardLine> {
    lines
        .iter()
        .map(|l| BoardLine {
            kind: BoardLineKind::Line,
            rooms: l.rooms.clone(),
            text: l.text.clone(),
            range: l.range.clone(),
            place: Some(l.target),
            rect: [0.0; 4],
        })
        .collect()
}

/// A directory board, with the place of each line on its face: a title band, then the
/// columns, each with an optional heading and its lines.
fn board(
    kind: BoardKind,
    title: String,
    subtitle: String,
    position: Vec3,
    facing: f64,
    (width, height): (f64, f64),
    columns: Vec<(Option<String>, Vec<BoardLine>)>,
) -> DirectoryBoard {
    const MARGIN: f64 = 0.06;
    const TITLE: f64 = 0.22;
    const HEADING: f64 = 0.07;
    let count = columns.len().max(1);
    let col_w = (width - 2.0 * MARGIN) / count as f64;
    let mut lines = Vec::new();
    for (c, (heading, col)) in columns.into_iter().enumerate() {
        let u0 = MARGIN + c as f64 * col_w;
        let u1 = u0 + col_w - 0.02;
        let mut top = MARGIN + TITLE;
        if let Some(text) = heading {
            lines.push(BoardLine {
                kind: BoardLineKind::Heading,
                rooms: String::new(),
                text,
                range: None,
                place: None,
                rect: [u0, top, u1, top + HEADING],
            });
            top += HEADING;
        }
        let room = (height - MARGIN - top).max(0.01);
        let lh = (room / col.len().max(1) as f64).min(0.075);
        for (k, mut line) in col.into_iter().enumerate() {
            let v0 = top + k as f64 * lh;
            line.rect = [u0, v0, u1, v0 + lh];
            lines.push(line);
        }
    }
    DirectoryBoard {
        kind,
        title,
        subtitle,
        position,
        facing,
        width,
        height,
        lines,
    }
}

/// x of a pair (a, b) on the side `s`: (a, b) on the left side, (-b, -a) on the right.
fn sx(s: f64, a: f64, b: f64) -> (f64, f64) {
    if s > 0.0 { (a, b) } else { (-b, -a) }
}

fn architecture(d: &mut Draft, h: &HallShape) {
    let (n, f, bk, t) = (h.nave, h.front, h.back, WALL);
    let (floors, per_side) = (h.floors, h.per_side);
    let (z0, z1) = (0.0, h.z1);
    let a = &mut d.arch;
    a.rooms.push(Room {
        kind: RoomKind::Hall,
        floor: 0,
        min: v(-n, 0.0, z0),
        max: v(n, h.height, z1),
    });
    for (i, p) in d.places.iter().enumerate() {
        let (s, floor, z) = h.rooms[i];
        let (x0, x1) = sx(s, f, bk);
        let y = floor as f64 * STOREY;
        a.rooms.push(Room {
            kind: if p.kind == PlaceKind::Room {
                RoomKind::BookRoom(i)
            } else {
                RoomKind::ReadingRoom(i)
            },
            floor,
            min: v(x0, y, z - ROOM_WIDTH / 2.0),
            max: v(x1, y + ROOM_HEIGHT, z + ROOM_WIDTH / 2.0),
        });
    }
    a.slab(
        v(-bk - t, -0.1, z0),
        v(bk + t, 0.0, z1),
        Material::Floor,
        Part::Floor,
    );
    for s in [-1.0, 1.0] {
        let (hx0, hx1) = sx(s, n, f);
        for fl in 0..floors {
            let ya = fl as f64 * STOREY;
            let yb = if fl == floors - 1 {
                h.win_y0
            } else {
                (fl + 1) as f64 * STOREY
            };
            let wall = a.wall(v(hx0, ya, z0), v(hx1, yb, z1), v(-s, 0.0, 0.0));
            for i in 0..per_side {
                let zc = h.z_wall(i) + t + ROOM_WIDTH / 2.0;
                let (o0, o1) = (zc - OPENING / 2.0, zc + OPENING / 2.0);
                a.walls[wall].openings.push(Opening {
                    kind: OpeningKind::Doorway,
                    from: o0,
                    to: o1,
                    bottom: ya,
                    top: ya + OPENING_HEIGHT,
                });
                let (fx0, fx1) = sx(s, n - 0.04, f + 0.04);
                a.slab(
                    v(fx0, ya, o0),
                    v(fx1, ya + OPENING_HEIGHT, o0 + 0.08),
                    Material::Oak,
                    Part::DoorFrame,
                );
                a.slab(
                    v(fx0, ya, o1 - 0.08),
                    v(fx1, ya + OPENING_HEIGHT, o1),
                    Material::Oak,
                    Part::DoorFrame,
                );
                a.slab(
                    v(fx0, ya + OPENING_HEIGHT - 0.08, o0 + 0.08),
                    v(fx1, ya + OPENING_HEIGHT, o1 - 0.08),
                    Material::Oak,
                    Part::DoorFrame,
                );
            }
            let top = if fl == floors - 1 {
                ya + ROOM_HEIGHT + 0.3
            } else {
                ya + STOREY
            };
            let (px0, px1) = sx(s, f, bk + t);
            for i in 0..=per_side {
                a.wall(
                    v(px0, ya, h.z_wall(i)),
                    v(px1, top, h.z_wall(i) + t),
                    v(0.0, 0.0, 1.0),
                );
            }
            let (bx0, bx1) = sx(s, bk, bk + t);
            let back = a.wall(
                v(bx0, ya, h.z_wall(0) + t),
                v(bx1, top, h.z_wall(per_side)),
                v(-s, 0.0, 0.0),
            );
            for i in 0..per_side {
                let zc = h.z_wall(i) + t + ROOM_WIDTH / 2.0;
                let (wy0, wy1) = (ya + 2.55, ya + 3.85);
                a.walls[back].openings.push(Opening {
                    kind: OpeningKind::Window,
                    from: zc - 2.0,
                    to: zc + 2.0,
                    bottom: wy0,
                    top: wy1,
                });
                a.windows.push(Window {
                    centre: v(s * (bk + 0.12), (wy0 + wy1) / 2.0, zc),
                    width: 4.0,
                    height: wy1 - wy0,
                    inward: v(-s, 0.0, 0.0),
                    depth: t,
                    mullions: 3,
                    transoms: Vec::new(),
                    view: View::Sky,
                });
                let (qx0, qx1) = sx(s, bk - 0.08, bk + 0.02);
                a.slab(
                    v(qx0, wy0 - 0.035, zc - 2.05),
                    v(qx1, wy0, zc + 2.05),
                    Material::Oak,
                    Part::Sill,
                );
            }
            let (cx0, cx1) = sx(s, f, bk + t);
            let ceiling_top = if fl == floors - 1 {
                ya + ROOM_HEIGHT + 0.3
            } else {
                ya + STOREY - 0.02
            };
            a.slab(
                v(cx0, ya + ROOM_HEIGHT, h.z_wall(0) + t),
                v(cx1, ceiling_top, h.z_wall(per_side)),
                Material::Plaster,
                Part::Ceiling,
            );
            if fl > 0 {
                let (rx0, rx1) = sx(s, f, bk);
                a.slab(
                    v(rx0, ya - 0.02, h.z_wall(0) + t),
                    v(rx1, ya, h.z_wall(per_side)),
                    Material::Floor,
                    Part::Floor,
                );
            }
        }
        let clere = a.wall(v(hx0, h.win_y0, z0), v(hx1, h.height, z1), v(-s, 0.0, 0.0));
        for i in 0..per_side {
            let zc = h.z_wall(i) + t + ROOM_WIDTH / 2.0;
            a.walls[clere].openings.push(Opening {
                kind: OpeningKind::Window,
                from: zc - 2.0,
                to: zc + 2.0,
                bottom: h.win_y0,
                top: h.win_y1,
            });
            a.windows.push(Window {
                centre: v(s * (n + 0.12), (h.win_y0 + h.win_y1) / 2.0, zc),
                width: 4.0,
                height: h.win_y1 - h.win_y0,
                inward: v(-s, 0.0, 0.0),
                depth: t,
                mullions: 2,
                transoms: vec![2.0],
                view: View::Sky,
            });
        }
        let roof = (floors - 1) as f64 * STOREY + ROOM_HEIGHT + 0.3;
        let (rx0, rx1) = sx(s, f, bk + t);
        a.slab(
            v(rx0, 0.0, z0),
            v(rx1, roof, h.z_wall(0)),
            Material::Plaster,
            Part::Mass,
        );
        a.slab(
            v(rx0, 0.0, h.z_wall(per_side) + t),
            v(rx1, roof, z1),
            Material::Plaster,
            Part::Mass,
        );
    }

    if floors > 1 {
        let (vh, sh, sp) = (h.void_half, h.stair_half, SPINE);
        let (zs, ze, zb) = (h.zs, h.ze, h.z_bridge);
        for fl in 1..floors {
            let y = fl as f64 * STOREY;
            for s in [-1.0, 1.0] {
                let (gx0, gx1) = sx(s, vh, n);
                a.slab(
                    v(gx0, y - 0.45, z0),
                    v(gx1, y - 0.02, z1),
                    Material::Plaster,
                    Part::Gallery,
                );
                a.slab(
                    v(gx0, y - 0.02, z0),
                    v(gx1, y, z1),
                    Material::Floor,
                    Part::Gallery,
                );
                for (za, zb2) in [(z0, zb), (zs, z1)] {
                    let (ex0, ex1) = sx(s, vh - 0.035, vh);
                    a.slab(
                        v(ex0, y - 0.5, za),
                        v(ex1, y + 0.04, zb2),
                        Material::Oak,
                        Part::Fascia,
                    );
                }
                for i in 0..=per_side {
                    let zp = h.z_wall(i) + t / 2.0;
                    a.slab(
                        v(gx0, y - 0.72, zp - 0.09),
                        v(gx1, y - 0.45, zp + 0.09),
                        Material::Oak,
                        Part::Joist,
                    );
                }
                a.railings.push(Railing {
                    from: v(s * vh, y, z0 + 0.02),
                    to: v(s * vh, y, zb),
                    height: RAIL_HEIGHT,
                });
                a.railings.push(Railing {
                    from: v(s * vh, y, zs),
                    to: v(s * vh, y, z1 - 0.02),
                    height: RAIL_HEIGHT,
                });
            }
            a.slab(
                v(-vh, y - 0.45, zb),
                v(vh, y - 0.02, zs),
                Material::Plaster,
                Part::Bridge,
            );
            a.slab(
                v(-vh, y - 0.02, zb),
                v(vh, y, zs),
                Material::Floor,
                Part::Bridge,
            );
            a.slab(
                v(-vh, y - 0.5, zb - 0.035),
                v(vh, y + 0.04, zb),
                Material::Oak,
                Part::Fascia,
            );
            a.railings.push(Railing {
                from: v(-vh + 0.05, y, zb),
                to: v(vh - 0.05, y, zb),
                height: RAIL_HEIGHT,
            });
            let up_here = fl < floors - 1;
            a.railings.push(Railing {
                from: v(-vh + 0.05, y, zs),
                to: v(if up_here { -sh - 0.15 } else { -sp }, y, zs),
                height: RAIL_HEIGHT,
            });
            a.railings.push(Railing {
                from: v(sh + 0.15, y, zs),
                to: v(vh - 0.05, y, zs),
                height: RAIL_HEIGHT,
            });
        }
        for k in 0..floors - 1 {
            let yk = k as f64 * STOREY;
            let tl = yk + STOREY / 2.0;
            a.flights.push(Flight {
                min: v(-sh, yk, zs),
                max: v(-sp, tl, ze),
                climbs: 1.0,
                steps: STEPS,
                rise: h.rise,
                going: GOING,
                foot: yk,
                top: tl,
            });
            a.flights.push(Flight {
                min: v(sp, tl, zs),
                max: v(sh, yk + STOREY, ze),
                climbs: -1.0,
                steps: STEPS,
                rise: h.rise,
                going: GOING,
                foot: tl,
                top: yk + STOREY,
            });
            let base = if k == 0 { 0.0 } else { tl - 0.42 };
            a.slab(
                v(-sh, base, ze),
                v(sh, tl, z1),
                Material::Oak,
                Part::Landing,
            );
            a.slab(
                v(-sh - 0.15, base, ze),
                v(-sh, tl + 1.0, z1),
                Material::Plaster,
                Part::Parapet,
            );
            a.slab(
                v(sh, base, ze),
                v(sh + 0.15, tl + 1.0, z1),
                Material::Plaster,
                Part::Parapet,
            );
            a.slab(
                v(-sp, if k == 0 { 0.0 } else { yk - 0.42 }, zs),
                v(sp, yk + STOREY + 1.0, ze),
                Material::Plaster,
                Part::Spine,
            );
        }
    }

    a.wall(
        v(-bk - t, 0.0, z0 - 0.3),
        v(bk + t, h.height, z0),
        v(0.0, 0.0, 1.0),
    );
    a.doors.push(Door {
        position: v(0.0, 0.0, z0),
        width: 1.8,
        height: 2.8,
        facing: 0.0,
        double: true,
    });
    let ew = if floors > 1 {
        [-2.0, 2.0, 3.6, h.height - 1.4]
    } else {
        [-2.0, 2.0, 3.6, 9.6]
    };
    let end = a.wall(v(-n, 0.0, z1), v(n, h.height, z1 + 0.3), v(0.0, 0.0, -1.0));
    a.walls[end].openings.push(Opening {
        kind: OpeningKind::Window,
        from: ew[0],
        to: ew[1],
        bottom: ew[2],
        top: ew[3],
    });
    let mut transoms = Vec::new();
    let mut ty = ew[2] + 2.0;
    while ty < ew[3] - 0.5 {
        transoms.push(ty - ew[2]);
        ty += 2.0;
    }
    a.windows.push(Window {
        centre: v(0.0, (ew[2] + ew[3]) / 2.0, z1 + 0.12),
        width: ew[1] - ew[0],
        height: ew[3] - ew[2],
        inward: v(0.0, 0.0, -1.0),
        depth: 0.3,
        mullions: 2,
        transoms,
        view: View::Sky,
    });
    a.slab(
        v(-f, h.height, z0 - 0.3),
        v(f, h.height + 0.2, z1 + 0.3),
        Material::Plaster,
        Part::Ceiling,
    );
    for i in 0..=per_side {
        let zp = h.z_wall(i) + t / 2.0;
        a.slab(
            v(-n, h.height - 0.45, zp - 0.12),
            v(n, h.height, zp + 0.12),
            Material::Oak,
            Part::Beam,
        );
    }
    a.sun_from(
        v(30.0, 26.0 + (floors - 1) as f64 * STOREY, z1 * 0.35),
        v(-2.0, 2.0, z1 * 0.55),
        z1.max(2.0 * bk) * 0.62 + 2.0,
    );
}

/// The furniture of the hall and of its book rooms.
///
/// - The ground floor has long reading tables down the middle. A group stands on a rug
///   between the entrance and the first long table, a little off the middle: three
///   armchairs around a low round table (`FurnitureKind::LowTable`), a floor lamp, and a
///   large plant. The crossings and the aisles of the routes stay clear of the group.
/// - A book room has a reading table with two benches under two pendants, a rug, prints on
///   its side walls, and plants in its back corners. Two book rooms in three have a card
///   catalogue against a side wall beside the opening. A print takes the place of a
///   missing side bay. Two prints take the back wall if it has no bays.
fn furniture(d: &mut Draft, h: &HallShape) {
    let (f, bk, t, per_side, floors) = (h.front, h.back, WALL, h.per_side, h.floors);
    let mut tables: Vec<[f64; 5]> = Vec::new(); // rect and floor height
    for i in 1..per_side.saturating_sub(1) {
        let rect = d.arch.reading_table(
            0.0,
            h.z_wall(i) + t + ROOM_WIDTH / 2.0,
            0.0,
            3.6,
            false,
            Seats::Benches,
        );
        tables.push([rect[0], rect[1], rect[2], rect[3], 0.0]);
    }
    d.floor_object(v(2.2, 0.0, 0.6), ObjectKind::Vase, vase_size(0.5), 0.0);
    d.floor_object(v(3.6, 0.0, 1.0), ObjectKind::Plant, plant_size(4.2), 0.0);
    d.solid(v(3.25, 0.0, 0.65), v(3.95, 1.3, 1.35), true);
    let lz = ENTRY + 3.6;
    d.arch.furniture(
        FurnitureKind::Rug,
        v(-0.3, 0.0, lz),
        0.12,
        v(3.4, 0.008, 2.8),
    );
    d.arch.furniture(
        FurnitureKind::LowTable,
        v(-0.35, 0.0, lz + 0.1),
        0.0,
        v(0.9, 0.42, 0.9),
    );
    for (x, z) in [(-1.45, lz - 0.5), (0.55, lz + 1.05), (0.75, lz - 0.85)] {
        let facing = (-0.35_f64 - x).atan2(lz + 0.1 - z) + 0.15;
        d.arch.furniture(
            FurnitureKind::Armchair,
            v(x, 0.0, z),
            facing,
            v(0.78, 0.95, 0.78),
        );
    }
    d.arch.floor_lamp(v(-1.65, 0.0, lz + 0.75), -0.4);
    let p = v(1.55, 0.0, lz + 0.2);
    d.floor_object(p, ObjectKind::Plant, plant_size(5.5), 0.0);
    d.solid(
        v(p.x - 0.3, 0.0, p.z - 0.3),
        v(p.x + 0.3, 1.6, p.z + 0.3),
        true,
    );
    rooms::wall_pieces(d, h);
    for i in 0..d.places.len() {
        let (s, floor, zc) = h.rooms[i];
        let y = floor as f64 * STOREY;
        let dx = |depth: f64| s * (f + depth);
        let face_in = if s > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 };
        let top = y + ROOM_HEIGHT;
        let stocked = d.places[i].kind == PlaceKind::Room;
        let bays = d.places[i].bays.clone();
        let has_slot =
            |d: &Draft, slot: usize| bays.clone().any(|b| d.bays[b].role == BayRole::Room(slot));
        if stocked {
            d.arch.furniture(
                FurnitureKind::Rug,
                v(dx(3.0), y, zc),
                FRAC_PI_2,
                v(3.0, 0.008, 2.2),
            );
            let rect = d
                .arch
                .reading_table(dx(3.0), zc, y, 2.4, true, Seats::Benches);
            tables.push([rect[0], rect[1], rect[2], rect[3], y]);
            d.arch.pendant(dx(2.4), zc, top, y + 2.45);
            d.arch.pendant(dx(3.6), zc, top, y + 2.45);
            for dz in [-1.0, 1.0] {
                d.wall_object(
                    v(dx(1.0), y + 1.55, zc + dz * (ROOM_WIDTH / 2.0 - 0.012)),
                    if dz < 0.0 { 0.0 } else { PI },
                    v(0.7, 0.9, 0.02),
                );
            }
            let back_bays = (2..6).any(|k| has_slot(d, k));
            for dz in [-1.0, 1.0] {
                if !back_bays {
                    d.wall_object(
                        v(s * (bk - 0.012), y + 1.5, zc + dz * 1.2),
                        face_in,
                        v(0.8, 1.0, 0.02),
                    );
                }
                let p = v(s * (bk - 0.55), y, zc + dz * (ROOM_WIDTH / 2.0 - 0.55));
                d.floor_object(p, ObjectKind::Plant, plant_size(6.5), 0.0);
                d.solid(
                    v(p.x - 0.32, y, p.z - 0.32),
                    v(p.x + 0.32, y + 1.8, p.z + 0.32),
                    true,
                );
            }
            // A print takes the place of a missing side bay.
            for k in [0usize, 6] {
                if has_slot(d, k) {
                    continue;
                }
                let dz = if k == 0 { -1.0 } else { 1.0 };
                d.wall_object(
                    v(
                        dx(BAY_GAP + BAY_WIDTH),
                        y + 1.5,
                        zc + dz * s * (ROOM_WIDTH / 2.0 - 0.012),
                    ),
                    if dz * s < 0.0 { 0.0 } else { PI },
                    v(0.9, 1.15, 0.02),
                );
            }
        } else {
            rooms::reading_room(d, i, s, y, zc, f);
        }
        let mut cabinet = None;
        if stocked && i % 3 != 2 {
            let t = if (i / 3) % 2 == 0 { 1.0 } else { -1.0 };
            d.against_wall(
                FurnitureKind::Cabinet,
                v(dx(1.0), y, zc + t * (ROOM_WIDTH / 2.0 - 0.225)),
                if t > 0.0 { PI } else { 0.0 },
                v(0.9, 0.95, 0.45),
                0.0,
            );
            cabinet = Some(t);
        }
        if stocked {
            rooms::book_room_extras(d, i, s, y, zc, f, cabinet);
        }
    }
    if floors > 1 {
        rooms::stair_corners(d, h, &mut tables);
    }
    for t in tables {
        d.solid(v(t[0], t[4], t[1]), v(t[2], t[4] + 0.76, t[3]), true);
    }
}

fn solids(d: &mut Draft, h: &HallShape) {
    let (n, f, bk, t, per_side, floors) = (h.nave, h.front, h.back, WALL, h.per_side, h.floors);
    let (z0, z1) = (0.0, h.z1);
    d.solid(
        v(-bk - 2.0, -0.4, z0 - 1.0),
        v(bk + 2.0, 0.0, z1 + 1.0),
        true,
    );
    for s in [-1.0, 1.0] {
        let (hx0, hx1) = sx(s, n, f);
        // The hall wall is solid from the floor to the roof, except at the openings.
        for (za, zb) in [(z0, h.z_wall(0) + t), (h.z_wall(per_side), z1)] {
            d.solid(v(hx0, 0.0, za), v(hx1, 40.0, zb), true);
        }
        for i in 0..per_side {
            let zc = h.z_wall(i) + t + ROOM_WIDTH / 2.0;
            let pz0 = if i == 0 {
                h.z_wall(0) + t
            } else {
                zc - h.pitch + OPENING / 2.0
            };
            d.solid(v(hx0, 0.0, pz0), v(hx1, 40.0, zc - OPENING / 2.0), true);
            if i == per_side - 1 {
                d.solid(
                    v(hx0, 0.0, zc + OPENING / 2.0),
                    v(hx1, 40.0, h.z_wall(per_side)),
                    true,
                );
            }
        }
        let (bx0, bx1) = sx(s, bk, bk + 2.0);
        d.solid(v(bx0, 0.0, z0), v(bx1, 40.0, z1), true);
        let (px0, px1) = sx(s, f, bk + t);
        for i in 0..=per_side {
            d.solid(
                v(px0, 0.0, h.z_wall(i)),
                v(px1, 40.0, h.z_wall(i) + t),
                true,
            );
        }
        for fl in 1..floors {
            let ya = fl as f64 * STOREY;
            let (ux0, ux1) = sx(s, h.void_half, bk + t);
            d.solid(v(ux0, ya - 0.45, z0), v(ux1, ya, z1), true);
        }
    }
    if floors > 1 {
        let (vh, sh, sp) = (h.void_half, h.stair_half, SPINE);
        let (zs, ze, zb) = (h.zs, h.ze, h.z_bridge);
        for fl in 1..floors {
            let y = fl as f64 * STOREY;
            d.solid(v(-vh, y - 0.45, zb), v(vh, y, zs), true);
        }
        let railings = d.arch.railings.clone();
        for r in railings {
            let (a, b) = (r.from, r.to);
            let along_x = (b.x - a.x).abs() > (b.z - a.z).abs();
            let (lo, hi) = if along_x {
                (
                    v(a.x.min(b.x), a.y, a.z - 0.05),
                    v(a.x.max(b.x), a.y + r.height, a.z + 0.05),
                )
            } else {
                (
                    v(a.x - 0.05, a.y, a.z.min(b.z)),
                    v(a.x + 0.05, a.y + r.height, a.z.max(b.z)),
                )
            };
            d.solid(lo, hi, false);
        }
        for k in 0..floors - 1 {
            let yk = k as f64 * STOREY;
            let tl = yk + STOREY / 2.0;
            let rise = h.rise;
            d.ramp(
                v(-sh, if k == 0 { 0.0 } else { yk - 0.45 }, zs),
                v(-sp, tl, ze),
                Rise::PosZ,
                yk + rise / 2.0,
            );
            d.ramp(
                v(sp, if k == 0 { 0.0 } else { tl - 0.45 }, zs),
                v(sh, yk + STOREY, ze),
                Rise::NegZ,
                tl + rise / 2.0,
            );
            d.solid(
                v(-sh, if k == 0 { 0.0 } else { tl - 0.45 }, ze),
                v(sh, tl, z1),
                true,
            );
        }
        d.solid(v(-sh - 0.15, 0.0, zs), v(-sh, 40.0, z1), false);
        d.solid(v(sh, 0.0, zs), v(sh + 0.15, 40.0, z1), false);
        d.solid(v(-sp, 0.0, zs), v(sp, 40.0, ze), false);
    }
    d.solid(v(-bk - 2.0, 0.0, z0 - 1.0), v(bk + 2.0, 40.0, z0), true);
    d.solid(v(-bk - 2.0, 0.0, z1), v(bk + 2.0, 40.0, z1 + 1.0), true);
    for b in 0..d.bays.len() {
        let (lo, hi) = d.bays[b].bounds(0.0);
        d.solid(lo, hi, false);
    }
    let furniture = d.arch.furniture.clone();
    for item in furniture {
        let p = item.position;
        match item.kind {
            FurnitureKind::Armchair => d.solid(
                v(p.x - 0.45, p.y, p.z - 0.45),
                v(p.x + 0.45, p.y + 0.95, p.z + 0.45),
                true,
            ),
            FurnitureKind::FloorLamp => d.solid(
                v(p.x - 0.2, p.y, p.z - 0.2),
                v(p.x + 0.2, p.y + 1.6, p.z + 0.2),
                true,
            ),
            FurnitureKind::SideTable => d.solid(
                v(p.x - 0.26, p.y, p.z - 0.26),
                v(p.x + 0.26, p.y + 0.6, p.z + 0.26),
                true,
            ),
            FurnitureKind::LowTable => {
                let r = item.size.x / 2.0;
                d.solid(
                    v(p.x - r, p.y, p.z - r),
                    v(p.x + r, p.y + item.size.y, p.z + r),
                    true,
                )
            }
            _ => {}
        }
    }
}

fn views(d: &mut Draft, h: &HallShape) {
    let last_z = h.rooms.last().map_or(0.0, |r| r.2);
    let reading_z = h.rooms.iter().rfind(|r| r.1 == 0).map_or(0.0, |r| r.2);
    let first_z = h.z_wall(0) + WALL + ROOM_WIDTH / 2.0;
    let n = h.nave;
    d.spawn = d.pose(0.0, 0.0, 1.6, PI, 0.04);
    let mut views = vec![
        ("overview", d.pose(0.0, 0.0, 1.6, PI, 0.04)),
        ("far", d.pose(0.0, 0.0, last_z + 4.0, 0.0, 0.1)),
        ("room", d.pose(n - 2.0, 0.0, first_z, -FRAC_PI_2, -0.02)),
        (
            "inside",
            d.pose(h.front + 0.6, 0.0, first_z + 2.9, -0.62, -0.06),
        ),
        (
            "near",
            d.pose(h.back - 0.64, 0.0, first_z - 0.45, -FRAC_PI_2, -0.3),
        ),
        (
            "table",
            d.pose(h.back - 1.1, 0.0, first_z + 2.1, FRAC_PI_2 - 0.45, 0.02),
        ),
        (
            "reading",
            d.pose(-(n - 2.0), 0.0, reading_z, FRAC_PI_2, -0.02),
        ),
        ("nave", d.pose(-(n - 1.0), 0.0, 12.0, PI - 0.55, 0.12)),
        (
            "directory",
            d.pose(
                -(n - 1.7),
                0.0,
                (h.z_wall(0) + WALL) / 2.0,
                FRAC_PI_2,
                -0.06,
            ),
        ),
    ];
    if h.floors > 1 {
        views.extend([
            ("up", d.pose(-1.2, 0.0, h.run_end * 0.42, PI + 0.12, 0.5)),
            (
                "gallery",
                d.pose(n - 1.5, STOREY, h.run_end * 0.3, PI - 0.32, -0.12),
            ),
            ("stairfoot", d.pose(-2.6, 0.0, h.zs - 6.5, PI + 0.25, 0.22)),
            (
                "stair",
                d.pose(-1.3, STOREY * 0.25, (h.zs + h.ze) / 2.0, PI, 0.18),
            ),
            ("landing", d.pose(0.0, STOREY / 2.0, h.ze + 1.2, 0.0, -0.02)),
            ("bridge", d.pose(0.4, STOREY, h.z_bridge + 1.0, 0.0, -0.18)),
            (
                "stairdir",
                d.pose((SPINE + h.stair_half) / 2.0, 0.0, h.zs - 2.0, PI, -0.04),
            ),
            (
                "floordir",
                d.pose(n - 1.9, STOREY, h.zs + 1.4, -FRAC_PI_2, -0.04),
            ),
            (
                "upper",
                d.pose(-(n - 1.5), STOREY, h.run_end * 0.55, PI + 0.45, -0.05),
            ),
        ]);
    }
    d.views = views;
}
