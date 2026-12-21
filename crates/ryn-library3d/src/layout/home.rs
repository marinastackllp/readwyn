//! The home library (201 to 1,200 books): a room of 6.0 × 5.2 m with a ceiling of 3.4 m.
//! Its north wall is built-in shelving from the floor to the ceiling: 6 bays and an upper
//! tier above them, with a brass rail and an oak ladder (`docs/library/3d.md`, "Home
//! library").

use std::f64::consts::FRAC_PI_2;

use super::bay::{BAY_DEPTH, BAY_HEIGHT, BAY_SHELVES, BAY_WIDTH, Bay, BayRole, SIDE};
use super::draft::{Draft, Shape, v};
use super::nook::{plant_size, vase_size};
use super::scene::{
    Door, FurnitureKind, Material, ObjectKind, Opening, OpeningKind, Part, Room, RoomKind, View,
    Window,
};
use super::shelves::{SHELF_FILL, ShelfRef, layout_shelf_sections, section_shelves, top_down};

const X0: f64 = -3.0;
const X1: f64 = 3.0;
const Z0: f64 = -2.6;
const Z1: f64 = 2.6;
const HEIGHT: f64 = 3.4;
const WALL: f64 = 0.2;
/// The east wall is thinner, so that the sun reaches far into the room.
const EAST_WALL: f64 = 0.12;
/// The high window of the east wall: z and y.
const WIN: [f64; 4] = [-1.5, 1.1, 2.0, 2.95];
pub const HOME_BAYS: usize = 6;
/// The origin of the columns of the upper tier above the bays, and their shelves: three
/// in each column, at 2.2, 2.6, and 3.0 m.
pub const UPPER_BASE: f64 = 2.12;
pub const UPPER_SHELVES: [f64; 3] = [0.08, 0.48, 0.88];
/// The height of the brass rail, and how far it stands in front of the bays.
const RAIL_Y: f64 = 2.38;
const RAIL_OUT: f64 = 0.07;
const LADDER_X: f64 = 1.25;
const LADDER_FOOT: f64 = 0.85;

/// Builds the home library.
///
/// - Each genre family is one section, and a section takes whole shelves, filled to 86 %
///   (88 % if the books do not fit at 86 %). The sections run from the left bay to the
///   right bay, each bay from shelf 7 down.
/// - If the sections need at most 28 shelves, they stand in the 4 middle bays. If they need
///   at most 42 shelves, they stand in the 6 bays. If they need more, they stand in the 6
///   bays, then in the upper tier.
/// - A bay without books holds linen boxes on its two lowest shelves and three objects. In
///   a bay with books, the free lowest shelf holds linen boxes, and two bays out of three
///   hold one more object (`Draft::dress_bay`).
/// - A vase stands after the last book of a section if its shelf has room.
/// - Each column of the upper tier holds a vase on its middle shelf or on its top shelf, by
///   turns, if that shelf has no books. The lowest shelf of a column stores two linen
///   boxes; in every third column, a print leans there instead. In two columns of three,
///   the shelf that the vase leaves free holds a plant or a print, so that the upper tier
///   does not look bare above the books.
pub(crate) fn build(d: &mut Draft) -> bool {
    let x0 = -(HOME_BAYS as f64 * BAY_WIDTH) / 2.0;
    let front = Z0 + BAY_DEPTH;
    for k in 0..HOME_BAYS {
        d.bays.push(Bay::new(
            v(x0 + k as f64 * BAY_WIDTH, 0.0, front),
            v(1.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            BayRole::Home(k),
        ));
    }
    for k in 0..HOME_BAYS {
        d.bays.push(Bay::with_shelves(
            v(x0 + k as f64 * BAY_WIDTH, UPPER_BASE, front),
            v(1.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            BayRole::HomeUpper(k),
            &UPPER_SHELVES,
            HEIGHT - UPPER_BASE,
        ));
    }

    // Each genre family is one section that takes whole shelves. The sections run from
    // the left bay to the right bay, each bay from shelf 7 down. With few books (the
    // sections fit in 4 bays), they stand in the 4 middle bays. The upper tier holds
    // books only when the 6 lower bays are full.
    let sections = d.family_runs();
    let need: usize = sections
        .iter()
        .map(|s| section_shelves(&d.items[s.range.clone()], SHELF_FILL))
        .sum();
    let lower = |range: std::ops::Range<usize>| top_down(range.map(|b| (b, BAY_SHELVES)));
    let shelves: Vec<ShelfRef> = if need <= 4 * BAY_SHELVES {
        lower(1..5)
    } else if need <= 6 * BAY_SHELVES {
        lower(0..6)
    } else {
        let mut all = lower(0..6);
        all.extend(top_down((6..12).map(|b| (b, UPPER_SHELVES.len()))));
        all
    };
    let Some((placed, parts)) = layout_shelf_sections(d.items, &sections, &shelves, SHELF_FILL)
        .or_else(|| layout_shelf_sections(d.items, &sections, &shelves, 0.88))
    else {
        return false;
    };
    d.placed = placed;
    d.section_marks(&parts, 0.11, 0.14);

    // The shelves without books hold a few objects, so that the wall looks styled.
    for k in 0..HOME_BAYS {
        let with_books = d.shelves_with_books(k);
        d.dress_bay(k, 101 + 7 * k as u64, with_books.is_empty(), &with_books);
    }
    for (k, sec) in parts.iter().enumerate() {
        let last = sec.range.end - 1;
        let p = d.placed[last];
        let end = p.x + d.items[last].size.thickness / 2.0;
        if end > BAY_WIDTH - SIDE - 0.24 {
            continue;
        }
        let kind = if k % 2 == 1 {
            ObjectKind::Vase
        } else {
            ObjectKind::GlazedVase
        };
        let h = 0.12 + (k % 2) as f64 * 0.04;
        d.shelf_object(
            p.shelf.bay,
            p.shelf.shelf,
            (end + 0.14).min(0.78),
            -0.15,
            kind,
            vase_size(h),
            0.0,
        );
    }
    // The upper tier: one vase in each column, out of reach, where it holds no books.
    for k in 0..HOME_BAYS {
        let level = 1 + k % 2;
        if d.shelves_with_books(6 + k).contains(&level) {
            continue;
        }
        let x = BAY_WIDTH / 2.0 + if k % 2 == 1 { 0.18 } else { -0.2 };
        let kind = if k % 2 == 1 {
            ObjectKind::Vase
        } else {
            ObjectKind::GlazedVase
        };
        let h = 0.22 + (k % 3) as f64 * 0.04;
        d.shelf_object(6 + k, level, x, 0.16 - BAY_DEPTH, kind, vase_size(h), 0.0);
        // The lowest shelf of the column stores linen boxes, or a print leans there; the
        // shelf that the vase leaves free holds a plant or a print in two columns of three.
        let books = d.shelves_with_books(6 + k);
        if !books.contains(&0) {
            if k % 3 == 1 {
                let w = 0.24 + (k % 2) as f64 * 0.04;
                d.shelf_object(
                    6 + k,
                    0,
                    0.3,
                    -0.27,
                    ObjectKind::Print,
                    v(w, w * 1.25, 0.02),
                    -0.12,
                );
            } else {
                let height = (UPPER_SHELVES[1] - UPPER_SHELVES[0] - 0.06).min(0.24);
                let (a, b) = if k % 2 == 0 {
                    (0.36, 0.42)
                } else {
                    (0.42, 0.34)
                };
                d.shelf_object(
                    6 + k,
                    0,
                    0.06 + a / 2.0,
                    -0.16,
                    ObjectKind::StorageBox,
                    v(a, height, 0.27),
                    0.0,
                );
                d.shelf_object(
                    6 + k,
                    0,
                    0.1 + a + b / 2.0,
                    -0.16,
                    ObjectKind::StorageBox,
                    v(b, height * 0.9, 0.27),
                    0.0,
                );
            }
        }
        let other = 3 - level;
        if !books.contains(&other) && k % 3 != 2 {
            if k % 3 == 0 {
                d.shelf_object(
                    6 + k,
                    other,
                    0.62,
                    -0.15,
                    ObjectKind::Plant,
                    plant_size(1.1),
                    0.0,
                );
            } else {
                d.shelf_object(
                    6 + k,
                    other,
                    0.55,
                    -0.27,
                    ObjectKind::Print,
                    v(0.22, 0.275, 0.02),
                    -0.12,
                );
            }
        }
    }

    let a = &mut d.arch;
    a.rooms.push(Room {
        kind: RoomKind::Home,
        floor: 0,
        min: v(X0, 0.0, Z0),
        max: v(X1, HEIGHT, Z1),
    });
    let east = a.wall(
        v(X1, 0.0, Z0 - WALL),
        v(X1 + EAST_WALL, HEIGHT, Z1 + WALL),
        v(-1.0, 0.0, 0.0),
    );
    a.walls[east].openings.push(Opening {
        kind: OpeningKind::Window,
        from: WIN[0],
        to: WIN[1],
        bottom: WIN[2],
        top: WIN[3],
    });
    a.wall(
        v(X0 - WALL, 0.0, Z0 - WALL),
        v(X1, HEIGHT, Z0),
        v(0.0, 0.0, 1.0),
    );
    a.wall(
        v(X0 - WALL, 0.0, Z0 - WALL),
        v(X0, HEIGHT, Z1 + WALL),
        v(1.0, 0.0, 0.0),
    );
    a.wall(v(X0, 0.0, Z1), v(X1, HEIGHT, Z1 + WALL), v(0.0, 0.0, -1.0));
    a.slab(
        v(X0, -0.05, Z0),
        v(X1, 0.0, Z1),
        Material::Floor,
        Part::Floor,
    );
    a.slab(
        v(X0 - WALL, HEIGHT, Z0 - WALL),
        v(X1 + WALL, HEIGHT + 0.1, Z1 + WALL),
        Material::Plaster,
        Part::Ceiling,
    );
    a.slab(
        v(X0, 0.0, Z1 - 0.012),
        v(X1, 0.07, Z1),
        Material::Oak,
        Part::Skirting,
    );
    a.slab(
        v(X0, 0.0, Z0),
        v(X0 + 0.012, 0.07, Z1),
        Material::Oak,
        Part::Skirting,
    );
    a.slab(
        v(X1 - 0.012, 0.0, Z0),
        v(X1, 0.07, Z1),
        Material::Oak,
        Part::Skirting,
    );
    a.slab(
        v(X1 - 0.05, WIN[2] - 0.03, WIN[0] - 0.02),
        v(X1 + EAST_WALL, WIN[2], WIN[1] + 0.02),
        Material::Oak,
        Part::Sill,
    );
    a.windows.push(Window {
        centre: v(X1 + 0.075, (WIN[2] + WIN[3]) / 2.0, (WIN[0] + WIN[1]) / 2.0),
        width: WIN[1] - WIN[0],
        height: WIN[3] - WIN[2],
        inward: v(-1.0, 0.0, 0.0),
        depth: EAST_WALL,
        mullions: 2,
        transoms: Vec::new(),
        view: View::Sky,
    });
    for (a0, a1) in [(X0, x0), (-x0, X1)] {
        a.slab(
            v(a0, 0.0, Z0),
            v(a1, HEIGHT, front),
            Material::Birch,
            Part::Surround,
        );
    }
    for k in 0..=HOME_BAYS {
        let x = x0 + k as f64 * BAY_WIDTH;
        a.slab(
            v(x - 0.01, BAY_HEIGHT, Z0),
            v(x + 0.01, HEIGHT, front),
            Material::Birch,
            Part::UpperTier,
        );
    }
    for y in [BAY_HEIGHT + 0.4, BAY_HEIGHT + 0.8] {
        a.slab(
            v(x0, y - 0.02, Z0 + 0.01),
            v(-x0, y, front),
            Material::Birch,
            Part::UpperTier,
        );
    }
    a.slab(
        v(x0, BAY_HEIGHT, Z0),
        v(-x0, HEIGHT, Z0 + 0.01),
        Material::Birch,
        Part::UpperTier,
    );
    a.slab(
        v(X0, HEIGHT - 0.08, front - 0.01),
        v(X1, HEIGHT, front + 0.03),
        Material::Birch,
        Part::Cornice,
    );
    a.doors.push(Door {
        position: v(-1.6, 0.0, Z1),
        width: 0.9,
        height: 2.1,
        facing: std::f64::consts::PI,
        double: false,
    });

    let rail_z = front + RAIL_OUT;
    a.furniture(
        FurnitureKind::Rail,
        v(0.0, RAIL_Y, rail_z),
        0.0,
        v(-2.0 * x0, 0.032, 0.032),
    );
    a.furniture(
        FurnitureKind::Ladder,
        v(LADDER_X, 0.0, rail_z + LADDER_FOOT),
        0.0,
        v(0.48, RAIL_Y, LADDER_FOOT),
    );
    a.furniture(
        FurnitureKind::Armchair,
        v(1.75, 0.0, 0.35),
        -2.25,
        v(0.78, 0.95, 0.78),
    );
    a.floor_lamp(v(2.5, 0.0, 1.05), 2.4);
    a.furniture(
        FurnitureKind::SideTable,
        v(1.2, 0.0, -0.45),
        0.0,
        v(0.48, 0.55, 0.48),
    );
    a.furniture(
        FurnitureKind::Rug,
        v(0.7, 0.0, 0.2),
        0.0,
        v(2.8, 0.008, 2.0),
    );
    a.sun_from(v(9.0, 9.5, 1.8), v(0.2, 0.0, -0.6), 5.0);
    d.table_object(v(1.15, 0.552, -0.42), ObjectKind::Vase, vase_size(0.13));
    d.floor_object(v(-2.5, 0.0, 1.9), ObjectKind::Plant, plant_size(3.2), 0.0);
    d.wall_object(v(X0 + 0.012, 1.6, 0.0), FRAC_PI_2, v(0.7, 0.92, 0.02));
    d.against_wall(
        FurnitureKind::Desk,
        v(X0 + 0.275, 0.0, -0.3),
        FRAC_PI_2,
        v(1.1, 0.76, 0.55),
        0.45,
    );

    d.solid(v(-5.0, -0.3, -5.0), v(5.0, 0.0, 5.0), true);
    d.solid(v(X0 - 1.0, 0.0, Z0 - 1.0), v(X1 + 1.0, 5.0, Z0), true);
    d.solid(v(X0 - 1.0, 0.0, Z0 - 1.0), v(X0, 5.0, Z1 + 1.0), true);
    d.solid(v(X1, 0.0, Z0 - 1.0), v(X1 + 1.0, 5.0, Z1 + 1.0), true);
    d.solid(v(X0 - 1.0, 0.0, Z1), v(X1 + 1.0, 5.0, Z1 + 1.0), true);
    d.solid(v(X0, 0.0, Z0), v(X1, HEIGHT, front), false);
    d.solid(
        v(LADDER_X - 0.26, 0.0, front),
        v(LADDER_X + 0.26, 2.4, rail_z + LADDER_FOOT + 0.05),
        false,
    );
    d.solid(v(1.25, 0.0, -0.15), v(2.25, 0.95, 0.85), true);
    d.solid(v(2.33, 0.0, 0.88), v(2.67, 1.6, 1.22), true);
    d.solid(v(0.94, 0.0, -0.71), v(1.46, 0.56, -0.19), true);
    d.solid(v(-2.75, 0.0, 1.65), v(-2.25, 1.2, 2.15), true);

    d.spawn = d.pose(0.0, 0.0, 2.15, 0.0, 0.03);
    d.views = vec![
        ("overview", d.pose(0.0, 0.0, 2.15, 0.0, 0.03)),
        ("shelf", d.pose(-0.9, 0.0, -1.5, 0.0, -0.28)),
        ("near", d.pose(-1.35, 0.0, -1.9, 0.0, -0.55)),
        ("chair", d.pose(-1.4, 0.0, 1.6, -1.05, -0.05)),
        ("ladder", d.pose(2.3, 0.0, 0.6, 0.7, 0.28)),
    ];
    d.shape = Shape::Room {
        view_distance: 0.75,
    };
    d.bounds = (v(X0, 0.0, Z0), v(X1, HEIGHT, Z1));
    true
}
