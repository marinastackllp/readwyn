//! The gallery library (1,201 to 5,000 books): one long, tall room, 9 m wide, under oak
//! beams. Runs of bays stand along both long walls, between tall windows. Reading tables
//! stand in the middle, two armchairs by the tall window at the far end. The room has
//! bays only for its books: a larger library gets a longer room (`docs/library/3d.md`,
//! "Gallery library").
//!
//! The entrance is at z = 0; the room runs along +z. Seen from the entrance, the left
//! wall is at x = +4.5.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::movement::{EYE, Vec3};
use crate::order::sort_name;
use crate::signs::{self, run_labels, sign_lines};

use super::bay::{BAY_DEPTH, BAY_HEIGHT, BAY_SHELVES, BAY_WIDTH, Bay, BayRole};
use super::draft::{Draft, Shape, v};
use super::nook::{plant_size, vase_size};
use super::scene::{
    Door, FurnitureKind, Material, ObjectKind, Opening, OpeningKind, Part, Room, RoomKind, Seats,
    View, Window,
};
use super::shelves::{SHELF_FILL, layout_shelf_sections, section_shelves, top_down};
use super::{Place, PlaceKind, Route, Sign};

pub const HALF_WIDTH: f64 = 4.5;
/// The long walls are deep, so that the windows have deep reveals.
pub const WALL: f64 = 0.45;
pub const HEIGHT: f64 = 5.8;
/// From the entrance wall to the first window.
pub const ENTRY: f64 = 1.8;
pub const WINDOW: f64 = 1.5;
/// The plaster between a window and a run.
pub const PIER: f64 = 0.3;
/// From the last window to the far wall: the armchairs.
pub const FAR: f64 = 5.2;
/// The most bays of one run of the gallery library: the bays between two windows of a
/// long wall. A wall with more bays gets more runs (`docs/library/3d.md`, "Gallery
/// library").
pub const MAX_RUN: usize = 4;
pub const WINDOW_BOTTOM: f64 = 0.55;
pub const WINDOW_TOP: f64 = 4.75;
/// Half the width of a reading table with its chairs.
pub const TABLE_HALF: f64 = 1.04;
/// The narrowest aisle that the gallery keeps.
pub const AISLE: f64 = 2.5;

/// A thing that stands in the way, for the check of the aisles.
#[derive(Debug, Clone, PartialEq)]
pub struct Obstacle {
    pub name: String,
    /// The kind: "run", "table", or "lounge".
    pub kind: &'static str,
    pub rect: [f64; 4],
}

/// What the routes of the gallery need.
#[derive(Debug, Clone)]
pub(crate) struct GalleryShape {
    /// The x of the aisle between the tables and the runs of the left wall.
    pub aisle_x: f64,
    /// The z where a glide crosses the room between two tables.
    pub crossings: Vec<f64>,
    pub obstacles: Vec<Obstacle>,
}

struct RunPlan {
    side: f64,
    z0: f64,
    z1: f64,
    bays: std::ops::Range<usize>,
}

fn split(n: usize, r: usize) -> Vec<usize> {
    (0..r).map(|k| n / r + usize::from(k < n % r)).collect()
}

/// Builds the gallery library.
///
/// - Each genre is one section, and a section takes whole shelves, filled to 86 %. The bays
///   are the shelves divided by 7, rounded up. The left wall gets half of the bays, rounded
///   up. A run has at most 4 bays ([`MAX_RUN`]). The left wall has as many runs as its bays
///   divided by 4, rounded up; the right wall has its runs in the same places along the
///   room. The bays of a wall spread evenly over its runs.
/// - The order of the bays: the left wall from the entrance inward, then the right wall
///   from the far end back to the entrance. Each bay is read from the top shelf down. A
///   label on the shelf edge starts each section.
/// - A reading table with chairs stands in the middle opposite each slot, 1.2 to 3.0 m
///   long, under two pendants. A low bookcase (0.32 m deep) stands against the left wall
///   beside the armchairs at the far end. A tall bookcase of other books that are not in
///   the library (0.34 m deep) and a coat stand stand against the right wall, nearer the
///   door than the armchairs. No aisle is narrower than 2.5 m ([`AISLE`]). Things side by
///   side against the same wall have no aisle between them.
/// - A sign above each run, at 2.62 m, names its genres (`crate::signs`).
/// - The free shelves of the last bay hold linen boxes and objects.
pub(crate) fn build(d: &mut Draft) -> bool {
    let hw = HALF_WIDTH;
    let (w, depth) = (BAY_WIDTH, BAY_DEPTH);
    let sections = d.genre_runs();
    let shelves_needed: usize = sections
        .iter()
        .map(|s| section_shelves(&d.items[s.range.clone()], SHELF_FILL))
        .sum();
    let total = shelves_needed.div_ceil(BAY_SHELVES).max(1);
    let left = total.div_ceil(2);
    let right = total - left;
    let r_count = left.div_ceil(MAX_RUN).max(1);
    let left_sizes = split(left, r_count);
    let right_sizes = split(right, r_count);
    let max_run = left_sizes.iter().copied().max().unwrap_or(1);
    let slot = max_run as f64 * w;
    let pitch = WINDOW + 2.0 * PIER + slot;
    let length = ENTRY + r_count as f64 * pitch + WINDOW + FAR;
    let slot_z = |r: usize| ENTRY + r as f64 * pitch + WINDOW + PIER;
    let windows: Vec<f64> = (0..=r_count).map(|r| ENTRY + r as f64 * pitch).collect();

    // The runs: the left wall from the entrance to the far end, then the right wall from
    // the far end back, so that each wall reads from left to right.
    let mut runs: Vec<RunPlan> = Vec::new();
    let mut add_run = |d: &mut Draft, side: f64, r: usize, n: usize| {
        if n == 0 {
            return;
        }
        let z0 = slot_z(r) + (slot - n as f64 * w) / 2.0;
        let first = d.bays.len();
        for k in 0..n {
            let bay = if side > 0.0 {
                Bay::new(
                    v(hw - depth, 0.0, z0 + k as f64 * w),
                    v(0.0, 0.0, 1.0),
                    v(-1.0, 0.0, 0.0),
                    BayRole::Run(k),
                )
            } else {
                Bay::new(
                    v(-hw + depth, 0.0, z0 + (n - k) as f64 * w),
                    v(0.0, 0.0, -1.0),
                    v(1.0, 0.0, 0.0),
                    BayRole::Run(k),
                )
            };
            let mut bay = bay;
            bay.place = Some(runs.len());
            d.bays.push(bay);
        }
        runs.push(RunPlan {
            side,
            z0,
            z1: z0 + n as f64 * w,
            bays: first..d.bays.len(),
        });
    };
    for (r, &n) in left_sizes.iter().enumerate() {
        add_run(d, 1.0, r, n);
    }
    for r in (0..r_count).rev() {
        add_run(d, -1.0, r, right_sizes[r]);
    }

    let shelves = top_down((0..d.bays.len()).map(|b| (b, BAY_SHELVES)));
    let Some((placed, parts)) = layout_shelf_sections(d.items, &sections, &shelves, SHELF_FILL)
    else {
        return false;
    };
    d.placed = placed;
    d.section_marks(&parts, 0.12, 0.14);

    for (i, run) in runs.iter().enumerate() {
        d.places.push(Place {
            kind: PlaceKind::Run,
            floor: 0,
            side: run.side as i8,
            number: i + 1,
            bays: run.bays.clone(),
            runs: Vec::new(),
            sign: Vec::new(),
            centre: v(run.side * (hw - depth), 0.0, (run.z0 + run.z1) / 2.0),
        });
    }
    fill_place_runs(d);
    let sign_places: Vec<signs::Place> = d
        .places
        .iter()
        .map(|p| signs::Place {
            floor: 0,
            runs: p.runs.clone(),
        })
        .collect();
    for (i, labels) in run_labels(&sign_places).iter().enumerate() {
        let run = &runs[i];
        let lines = sign_lines(labels);
        d.places[i].sign = lines.clone();
        d.signs.push(Sign {
            place: i,
            lines,
            position: v(
                run.side * (hw - 0.012),
                BAY_HEIGHT + 0.42,
                (run.z0 + run.z1) / 2.0,
            ),
            facing: if run.side > 0.0 {
                -FRAC_PI_2
            } else {
                FRAC_PI_2
            },
            width: (run.z1 - run.z0 - 0.4).min(2.4),
            height: 0.32,
        });
    }

    // The shelves of the last bays that the books do not need hold a few objects.
    for b in 0..d.bays.len() {
        let with_books = d.shelves_with_books(b);
        if with_books.len() < BAY_SHELVES {
            d.dress_bay(b, 300 + 7 * b as u64, true, &with_books);
        }
    }

    let h = HEIGHT;
    let a = &mut d.arch;
    a.rooms.push(Room {
        kind: RoomKind::Gallery,
        floor: 0,
        min: v(-hw, 0.0, 0.0),
        max: v(hw, h, length),
    });
    a.slab(
        v(-hw, -0.1, 0.0),
        v(hw, 0.0, length),
        Material::Floor,
        Part::Floor,
    );
    for s in [1.0, -1.0] {
        let (x0, x1) = if s > 0.0 {
            (hw, hw + WALL)
        } else {
            (-hw - WALL, -hw)
        };
        let wall = a.wall(v(x0, 0.0, -WALL), v(x1, h, length + WALL), v(-s, 0.0, 0.0));
        for &z in &windows {
            a.walls[wall].openings.push(Opening {
                kind: OpeningKind::Window,
                from: z,
                to: z + WINDOW,
                bottom: WINDOW_BOTTOM,
                top: WINDOW_TOP,
            });
            a.windows.push(Window {
                centre: v(
                    s * (hw + 0.23),
                    (WINDOW_BOTTOM + WINDOW_TOP) / 2.0,
                    z + WINDOW / 2.0,
                ),
                width: WINDOW,
                height: WINDOW_TOP - WINDOW_BOTTOM,
                inward: v(-s, 0.0, 0.0),
                depth: WALL,
                mullions: 1,
                transoms: vec![2.35 - WINDOW_BOTTOM, 3.95 - WINDOW_BOTTOM],
                view: View::Landscape,
            });
            let (q0, q1) = if s > 0.0 {
                (hw - 0.05, hw + WALL)
            } else {
                (-hw - WALL, -hw + 0.05)
            };
            a.slab(
                v(q0, WINDOW_BOTTOM - 0.035, z - 0.03),
                v(q1, WINDOW_BOTTOM, z + WINDOW + 0.03),
                Material::Oak,
                Part::Sill,
            );
        }
        let (k0, k1) = if s > 0.0 {
            (hw - 0.014, hw)
        } else {
            (-hw, -hw + 0.014)
        };
        let mut spans: Vec<(f64, f64)> = runs
            .iter()
            .filter(|r| r.side == s)
            .map(|r| (r.z0 - 0.02, r.z1 + 0.02))
            .collect();
        spans.sort_by(|p, q| p.0.total_cmp(&q.0));
        spans.push((length, length));
        let mut kz = 0.0;
        for (r0, r1) in spans {
            if r0 > kz + 0.01 {
                a.slab(
                    v(k0, 0.0, kz),
                    v(k1, 0.1, r0),
                    Material::Oak,
                    Part::Skirting,
                );
            }
            kz = r1;
        }
        let (c0, c1) = if s > 0.0 {
            (hw - 0.06, hw)
        } else {
            (-hw, -hw + 0.06)
        };
        a.slab(
            v(c0, h - 0.12, 0.0),
            v(c1, h, length),
            Material::Oak,
            Part::Cornice,
        );
    }
    a.wall(v(-hw, 0.0, -WALL), v(hw, h, 0.0), v(0.0, 0.0, 1.0));
    a.doors.push(Door {
        position: v(0.0, 0.0, 0.0),
        width: 1.9,
        height: 2.75,
        facing: 0.0,
        double: true,
    });
    let far = a.wall(
        v(-hw, 0.0, length),
        v(hw, h, length + WALL),
        v(0.0, 0.0, -1.0),
    );
    let ew = [-1.9, 1.9, 0.45, 4.95];
    a.walls[far].openings.push(Opening {
        kind: OpeningKind::Window,
        from: ew[0],
        to: ew[1],
        bottom: ew[2],
        top: ew[3],
    });
    a.windows.push(Window {
        centre: v(0.0, (ew[2] + ew[3]) / 2.0, length + 0.23),
        width: ew[1] - ew[0],
        height: ew[3] - ew[2],
        inward: v(0.0, 0.0, -1.0),
        depth: WALL,
        mullions: 2,
        transoms: vec![2.35 - ew[2], 3.95 - ew[2]],
        view: View::Landscape,
    });
    a.slab(
        v(ew[0] - 0.03, ew[2] - 0.035, length - 0.06),
        v(ew[1] + 0.03, ew[2], length + WALL),
        Material::Oak,
        Part::Sill,
    );
    a.slab(
        v(-hw, h, -WALL),
        v(hw, h + 0.2, length + WALL),
        Material::Plaster,
        Part::Ceiling,
    );
    let mut beams: Vec<f64> = windows.iter().map(|z| z + WINDOW / 2.0).collect();
    beams.extend((0..r_count).map(|r| slot_z(r) + slot / 2.0));
    beams.sort_by(f64::total_cmp);
    for zb in beams {
        a.slab(
            v(-hw, h - 0.3, zb - 0.1),
            v(hw, h, zb + 0.1),
            Material::Oak,
            Part::Beam,
        );
    }
    // A cornice over each run, so that the run reads as one built-in piece.
    for run in &runs {
        let (c0, c1) = if run.side > 0.0 {
            (hw - depth - 0.03, hw)
        } else {
            (-hw, -hw + depth + 0.03)
        };
        a.slab(
            v(c0, BAY_HEIGHT, run.z0 - 0.025),
            v(c1, BAY_HEIGHT + 0.07, run.z1 + 0.025),
            Material::Birch,
            Part::Cornice,
        );
    }

    let table_length = (pitch - AISLE - 0.2).clamp(1.2, 3.0);
    let tables: Vec<f64> = (0..r_count).map(|r| slot_z(r) + slot / 2.0).collect();
    let lounge = length - 2.3;
    let mut obstacles = Vec::new();
    for (i, run) in runs.iter().enumerate() {
        let rect = if run.side > 0.0 {
            [hw - depth, run.z0, hw, run.z1]
        } else {
            [-hw, run.z0, -hw + depth, run.z1]
        };
        obstacles.push(Obstacle {
            // Not UI text: a name in the log of a layout check.
            name: format!("run {}", i + 1),
            kind: "run",
            rect,
        });
    }
    let mut table_rects = Vec::new();
    for (k, &tz) in tables.iter().enumerate() {
        let rect = a.reading_table(0.0, tz, 0.0, table_length, false, Seats::Chairs);
        table_rects.push(rect);
        obstacles.push(Obstacle {
            // Not UI text: a name in the log of a layout check.
            name: format!("table {}", k + 1),
            kind: "table",
            rect: [
                -TABLE_HALF,
                tz - table_length / 2.0 - 0.02,
                TABLE_HALF,
                tz + table_length / 2.0 + 0.02,
            ],
        });
        for dz in [-0.28, 0.28] {
            a.pendant(0.0, tz + dz * table_length, h - 0.3, 2.55);
        }
        a.furniture(
            FurnitureKind::Rug,
            v(0.0, 0.0, tz),
            0.0,
            v(3.0, 0.008, table_length + 1.6),
        );
    }
    obstacles.push(Obstacle {
        name: "lounge".into(),
        kind: "lounge",
        rect: [-1.65, lounge - 0.55, 1.65, lounge + 0.85],
    });
    let case_x = HALF_WIDTH - 0.16;
    a.furniture(
        FurnitureKind::Bookcase,
        v(case_x, 0.0, lounge + 0.1),
        -FRAC_PI_2,
        v(1.6, 0.86, 0.32),
    );
    obstacles.push(Obstacle {
        name: "bookcase".into(),
        kind: "case",
        rect: [HALF_WIDTH - 0.32, lounge - 0.7, HALF_WIDTH, lounge + 0.9],
    });
    let tall_z = lounge - 1.35;
    a.furniture(
        FurnitureKind::Bookcase,
        v(-HALF_WIDTH + 0.17, 0.0, tall_z),
        FRAC_PI_2,
        v(1.2, 2.2, 0.34),
    );
    obstacles.push(Obstacle {
        // Not UI text: a name in the log of a layout check.
        name: "tall bookcase".into(),
        kind: "case",
        rect: [-HALF_WIDTH, tall_z - 0.6, -HALF_WIDTH + 0.34, tall_z + 0.6],
    });
    a.furniture(
        FurnitureKind::CoatStand,
        v(-HALF_WIDTH + 0.35, 0.0, tall_z - 1.05),
        0.6,
        v(0.55, 1.85, 0.55),
    );
    obstacles.push(Obstacle {
        // Not UI text: a name in the log of a layout check.
        name: "coat stand".into(),
        kind: "case",
        rect: [
            -HALF_WIDTH,
            tall_z - 1.35,
            -HALF_WIDTH + 0.65,
            tall_z - 0.75,
        ],
    });
    for s in [1.0, -1.0] {
        a.furniture(
            FurnitureKind::Armchair,
            v(s * 1.15, 0.0, lounge),
            -s * (FRAC_PI_2 - 0.55),
            v(0.78, 0.95, 0.78),
        );
    }
    a.furniture(
        FurnitureKind::SideTable,
        v(0.0, 0.0, lounge + 0.45),
        0.0,
        v(0.48, 0.55, 0.48),
    );
    a.floor_lamp(v(1.55, 0.0, lounge + 0.72), 2.6);
    a.furniture(
        FurnitureKind::Rug,
        v(0.0, 0.0, lounge + 0.15),
        0.0,
        v(3.6, 0.008, 2.6),
    );
    a.sun_from(
        v(hw + 16.0, 15.0, length * 0.3),
        v(-2.0, 0.0, length * 0.5),
        length.max(12.0) * 0.62 + 2.0,
    );
    d.table_object(
        v(0.05, 0.552, lounge + 0.43),
        ObjectKind::Vase,
        vase_size(0.15),
    );
    let corners = [
        (hw - 0.5, 0.55),
        (-hw + 0.5, 0.55),
        (hw - 0.55, length - 0.6),
        (-hw + 0.55, length - 0.6),
    ];
    for (k, &(x, z)) in corners.iter().enumerate() {
        let scale = if k < 2 { 5.5 } else { 7.0 };
        d.floor_object(v(x, 0.0, z), ObjectKind::Plant, plant_size(scale), 0.0);
    }
    for (x, y, z, facing, pw, ph) in [
        (
            hw - 0.012,
            1.7,
            length - FAR / 2.0 + 0.2,
            -FRAC_PI_2,
            1.2,
            1.55,
        ),
        (
            -hw + 0.012,
            1.7,
            length - FAR / 2.0 + 0.2,
            FRAC_PI_2,
            1.2,
            1.55,
        ),
        (-2.6, 1.6, 0.012, 0.0, 0.9, 1.15),
        (2.6, 1.6, 0.012, 0.0, 0.9, 1.15),
    ] {
        d.wall_object(v(x, y, z), facing, v(pw, ph, 0.02));
    }

    d.solid(
        v(-hw - 2.0, -0.4, -2.0),
        v(hw + 2.0, 0.0, length + 2.0),
        true,
    );
    d.solid(v(hw, 0.0, -2.0), v(hw + 2.0, 20.0, length + 2.0), true);
    d.solid(v(-hw - 2.0, 0.0, -2.0), v(-hw, 20.0, length + 2.0), true);
    d.solid(v(-hw - 2.0, 0.0, -2.0), v(hw + 2.0, 20.0, 0.0), true);
    d.solid(
        v(-hw - 2.0, 0.0, length),
        v(hw + 2.0, 20.0, length + 2.0),
        true,
    );
    for b in 0..d.bays.len() {
        let (lo, hi) = d.bays[b].bounds(0.0);
        d.solid(lo, hi, false);
    }
    for rect in table_rects {
        d.solid(v(rect[0], 0.0, rect[1]), v(rect[2], 0.86, rect[3]), true);
    }
    for s in [1.0, -1.0] {
        d.solid(
            v(s * 1.15 - 0.5, 0.0, lounge - 0.5),
            v(s * 1.15 + 0.5, 0.95, lounge + 0.5),
            true,
        );
    }
    d.solid(
        v(-0.26, 0.0, lounge + 0.19),
        v(0.26, 0.56, lounge + 0.71),
        true,
    );
    d.solid(
        v(1.38, 0.0, lounge + 0.55),
        v(1.72, 1.6, lounge + 0.89),
        true,
    );
    for &(x, z) in &corners {
        d.solid(v(x - 0.32, 0.0, z - 0.32), v(x + 0.32, 1.6, z + 0.32), true);
    }
    d.solid(
        v(HALF_WIDTH - 0.32, 0.0, lounge - 0.7),
        v(HALF_WIDTH, 0.9, lounge + 0.9),
        true,
    );
    d.solid(
        v(-HALF_WIDTH, 0.0, lounge - 1.95),
        v(-HALF_WIDTH + 0.34, 2.2, lounge - 0.75),
        true,
    );
    d.solid(
        v(-HALF_WIDTH + 0.07, 0.0, lounge - 2.68),
        v(-HALF_WIDTH + 0.63, 1.85, lounge - 2.12),
        true,
    );

    let mut crossings = Vec::new();
    if let (Some(&first), Some(&last)) = (tables.first(), tables.last()) {
        crossings.push(first - table_length / 2.0 - 1.25);
        for pair in tables.windows(2) {
            crossings.push((pair[0] + pair[1]) / 2.0);
        }
        crossings.push(last + table_length / 2.0 + 1.25);
    }
    let first_run_z = runs.first().map_or(length / 2.0, |r| (r.z0 + r.z1) / 2.0);
    let first_run_z1 = runs.first().map_or(length / 2.0, |r| r.z1);
    let first_table = tables.first().copied().unwrap_or(length / 2.0);
    d.spawn = d.pose(0.0, 0.0, 1.2, PI, 0.02);
    d.views = vec![
        ("overview", d.pose(0.0, 0.0, 1.0, PI, 0.05)),
        (
            "run",
            d.pose(hw - depth - 2.7, 0.0, first_run_z, -FRAC_PI_2, 0.0),
        ),
        (
            "near",
            d.pose(hw - depth - 0.36, 0.0, first_run_z - 0.2, -FRAC_PI_2, -0.32),
        ),
        ("aisle", d.pose(-2.8, 0.0, 1.6, PI + 0.32, 0.06)),
        (
            "table",
            d.pose(1.9, 0.0, first_table - 2.2, PI - 0.9, -0.12),
        ),
        ("lounge", d.pose(-2.2, 0.0, length - 6.6, PI + 0.3, 0.02)),
        ("back", d.pose(0.6, 0.0, length - 3.4, 0.08, 0.06)),
        (
            "window",
            d.pose(2.6, 0.0, first_run_z1 + 0.9, -FRAC_PI_2 - 0.5, 0.18),
        ),
    ];
    d.shape = Shape::Gallery(GalleryShape {
        aisle_x: hw - depth - 1.45,
        crossings,
        obstacles,
    });
    d.bounds = (v(-hw, 0.0, 0.0), v(hw, h, length));
    true
}

/// Splits the books of each section into the places (runs or rooms) of their bays, and
/// gives each place its runs of genres for the signs.
pub(crate) fn fill_place_runs(d: &mut Draft) {
    let mut start = 0;
    while start < d.placed.len() {
        let genre = d.order[start].genre;
        let place = d.bays[d.placed[start].shelf.bay].place;
        let mut end = start + 1;
        while end < d.placed.len()
            && d.order[end].genre == genre
            && d.bays[d.placed[end].shelf.bay].place == place
        {
            end += 1;
        }
        if let Some(p) = place {
            let name = |pos: usize| sort_name(&d.books[d.order[pos].book]).to_owned();
            let run = signs::Run {
                genre,
                first: name(start),
                last: name(end - 1),
            };
            d.places[p].runs.push(run);
        }
        start = end;
    }
}

impl GalleryShape {
    /// The way to `end` on the side `side` of the room: along the aisle, or across the
    /// room between two tables.
    fn path_to(&self, from: Vec3, side: f64, end: Vec3) -> Vec<Vec3> {
        let here = if from.x.abs() > TABLE_HALF + 0.15 {
            from.x.signum()
        } else {
            0.0
        };
        let mut pts = Vec::new();
        if here != side && !self.crossings.is_empty() {
            let cost = |c: f64| (from.z - c).abs() + (c - end.z).abs();
            let mut gz = self.crossings[0];
            for &c in &self.crossings {
                if cost(c) < cost(gz) {
                    gz = c;
                }
            }
            pts.push(v(here * self.aisle_x, EYE, gz));
            pts.push(v(side * self.aisle_x, EYE, gz));
        }
        pts.push(end);
        pts
    }

    pub(crate) fn route_to_book(&self, from: Vec3, bay: &Bay, x: f64, target: Vec3) -> Route {
        let mut eye = bay.point(x, 0.0, 1.1);
        eye.y = EYE;
        let side = -bay.normal.x.signum();
        Route {
            waypoints: self.path_to(from, side, eye),
            target,
        }
    }

    pub(crate) fn route_to_run(&self, from: Vec3, place: &Place) -> Route {
        let s = f64::from(place.side);
        let z = place.centre.z;
        let eye = v(s * (HALF_WIDTH - BAY_DEPTH - 2.4), EYE, z);
        Route {
            waypoints: self.path_to(from, s, eye),
            target: v(s * (HALF_WIDTH - 0.2), 1.35, z),
        }
    }

    /// The gaps between the things that stand in the room, narrowest first: between the
    /// furniture and the runs, between two pieces of furniture, and between the armchairs
    /// and the long walls.
    pub(crate) fn aisles(&self) -> Vec<(f64, String, String)> {
        let gap = |a: &[f64; 4], b: &[f64; 4]| {
            let dx = (a[0] - b[2]).max(b[0] - a[2]).max(0.0);
            let dz = (a[1] - b[3]).max(b[1] - a[3]).max(0.0);
            dx.hypot(dz)
        };
        let mut out = Vec::new();
        let obs = &self.obstacles;
        for i in 0..obs.len() {
            for j in i + 1..obs.len() {
                let (a, b) = (&obs[i], &obs[j]);
                if a.kind == "run" && b.kind == "run" {
                    continue;
                }
                // Two things against the same wall stand side by side: no aisle between them.
                let at_wall = |o: &Obstacle| o.kind == "run" || o.kind == "case";
                let same_wall =
                    (a.rect[0] - b.rect[0]).abs() < 0.01 || (a.rect[2] - b.rect[2]).abs() < 0.01;
                if at_wall(a) && at_wall(b) && same_wall {
                    continue;
                }
                out.push((gap(&a.rect, &b.rect), a.name.clone(), b.name.clone()));
            }
        }
        for o in obs.iter().filter(|o| o.kind == "lounge") {
            // Not UI text: a name in the log of a layout check.
            out.push((HALF_WIDTH - o.rect[2], o.name.clone(), "left wall".into()));
            // Not UI text: a name in the log of a layout check.
            out.push((o.rect[0] + HALF_WIDTH, o.name.clone(), "right wall".into()));
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }
}
